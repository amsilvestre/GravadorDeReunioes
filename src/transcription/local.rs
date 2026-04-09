use crate::transcription::{TranscriptionEngine, TranscriptionSegment};
use anyhow::{Context, Result};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

pub struct LocalEngine {
    model_path: std::path::PathBuf,
    use_gpu: bool,
    gpu_fallback: Arc<AtomicBool>,
}

impl LocalEngine {
    pub fn new(
        model_path: std::path::PathBuf,
        use_gpu: bool,
        gpu_fallback: Arc<AtomicBool>,
    ) -> Self {
        Self {
            model_path,
            use_gpu,
            gpu_fallback,
        }
    }

    /// Carrega arquivo WAV e converte para 16kHz mono f32 (formato exigido pelo whisper)
    fn load_wav_as_16khz_mono(wav_path: &Path) -> Result<Vec<f32>> {
        let mut reader = hound::WavReader::open(wav_path).context("Falha ao abrir arquivo WAV")?;
        let spec = reader.spec();

        // Le todos os samples como f32
        let samples: Vec<f32> = match spec.sample_format {
            hound::SampleFormat::Float => reader
                .samples::<f32>()
                .collect::<std::result::Result<Vec<_>, _>>()?,
            hound::SampleFormat::Int => {
                let max_val = (1 << (spec.bits_per_sample - 1)) as f32;
                reader
                    .samples::<i32>()
                    .map(|s| s.map(|v| v as f32 / max_val))
                    .collect::<std::result::Result<Vec<_>, _>>()?
            }
        };

        // Converte para mono se stereo
        let mono = if spec.channels > 1 {
            let ch = spec.channels as usize;
            let num_frames = samples.len() / ch;
            let mut mono = Vec::with_capacity(num_frames);
            for frame in 0..num_frames {
                let mut sum = 0.0f32;
                for c in 0..ch {
                    sum += samples[frame * ch + c];
                }
                mono.push(sum / ch as f32);
            }
            mono
        } else {
            samples
        };

        // Resample para 16kHz se necessario
        if spec.sample_rate == 16000 {
            return Ok(mono);
        }

        // Resample simples por interpolacao linear
        let ratio = 16000.0 / spec.sample_rate as f64;
        let output_len = (mono.len() as f64 * ratio) as usize;
        let mut resampled = Vec::with_capacity(output_len);

        for i in 0..output_len {
            let src_pos = i as f64 / ratio;
            let idx = src_pos as usize;
            let frac = (src_pos - idx as f64) as f32;

            let s0 = mono.get(idx).copied().unwrap_or(0.0);
            let s1 = mono.get(idx + 1).copied().unwrap_or(s0);
            resampled.push(s0 + frac * (s1 - s0));
        }

        Ok(resampled)
    }
}

impl TranscriptionEngine for LocalEngine {
    fn transcribe(
        &self,
        wav_path: &Path,
        language: Option<&str>,
        on_progress: Box<dyn Fn(f32) + Send>,
    ) -> Result<Vec<TranscriptionSegment>> {
        on_progress(0.05);

        // Verifica se o modelo existe
        if !self.model_path.exists() {
            anyhow::bail!(
                "Modelo Whisper nao encontrado em: {:?}\n\
                 Baixe um modelo GGML em https://huggingface.co/ggerganov/whisper.cpp/tree/main\n\
                 e coloque na pasta de modelos.",
                self.model_path
            );
        }

        on_progress(0.1);

        // Carrega o modelo whisper — com flash attention para GPU e fallback para CPU
        let ctx = if self.use_gpu {
            // GPU path: try with flash attention enabled
            let mut ctx_params = whisper_rs::WhisperContextParameters::new();
            ctx_params.use_gpu(true).flash_attn(true);

            match whisper_rs::WhisperContext::new_with_params(
                self.model_path.to_str().unwrap_or_default(),
                ctx_params,
            ) {
                Ok(ctx) => ctx,
                Err(_) => {
                    // GPU context creation failed — fall back to CPU
                    eprintln!("[GPU] GPU context creation failed, falling back to CPU");
                    self.gpu_fallback.store(true, Ordering::SeqCst);

                    let mut cpu_params = whisper_rs::WhisperContextParameters::new();
                    cpu_params.use_gpu(false);

                    whisper_rs::WhisperContext::new_with_params(
                        self.model_path.to_str().unwrap_or_default(),
                        cpu_params,
                    )
                    .context("Falha ao carregar modelo Whisper (CPU fallback)")?
                }
            }
        } else {
            // CPU-only path: backward compatible, no flash attention
            let mut ctx_params = whisper_rs::WhisperContextParameters::new();
            ctx_params.use_gpu(false);

            whisper_rs::WhisperContext::new_with_params(
                self.model_path.to_str().unwrap_or_default(),
                ctx_params,
            )
            .context("Falha ao carregar modelo Whisper")?
        };

        on_progress(0.2);

        // Carrega e converte o audio
        let audio_data =
            Self::load_wav_as_16khz_mono(wav_path).context("Falha ao carregar audio WAV")?;

        on_progress(0.3);

        // Configura parametros de transcricao
        let mut params =
            whisper_rs::FullParams::new(whisper_rs::SamplingStrategy::Greedy { best_of: 1 });

        // Define idioma ou auto-detect
        if let Some(lang) = language {
            params.set_language(Some(lang));
        } else {
            params.set_language(None); // Auto-detect
        }

        params.set_print_progress(false);
        params.set_print_realtime(false);
        params.set_print_timestamps(false);

        // Usa n-1 threads para deixar 1 para a UI
        let n_threads = (num_cpus::get() as i32 - 1).max(1);
        params.set_n_threads(n_threads);

        // Callback de progresso
        let progress_cb = on_progress;
        params.set_progress_callback_safe(move |progress| {
            // progress vai de 0 a 100
            let normalized = 0.3 + (progress as f32 / 100.0) * 0.65;
            progress_cb(normalized);
        });

        // Executa transcricao
        let mut state = ctx
            .create_state()
            .context("Falha ao criar estado Whisper")?;
        state
            .full(params, &audio_data)
            .context("Falha durante transcricao Whisper")?;

        // Extrai segmentos
        let num_segments = state.full_n_segments();
        let mut segments = Vec::with_capacity(num_segments as usize);

        for i in 0..num_segments {
            if let Some(segment) = state.get_segment(i) {
                let text = segment
                    .to_str_lossy()
                    .unwrap_or_default()
                    .trim()
                    .to_string();
                let start_cs = segment.start_timestamp(); // centiseconds
                let end_cs = segment.end_timestamp();
                segments.push(TranscriptionSegment {
                    text,
                    start_ms: (start_cs as u64) * 10,
                    end_ms: (end_cs as u64) * 10,
                });
            }
        }

        Ok(segments)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;

    #[test]
    fn test_gpu_fallback_starts_false() {
        // gpu_fallback flag should start as false when LocalEngine is created
        let gpu_fallback = Arc::new(AtomicBool::new(false));
        let engine = LocalEngine::new(
            std::path::PathBuf::from("test_model.bin"),
            true,
            gpu_fallback.clone(),
        );
        assert!(
            !engine.gpu_fallback.load(Ordering::SeqCst),
            "gpu_fallback should start as false"
        );
    }

    #[test]
    fn test_gpu_fallback_can_be_set() {
        // After GPU fallback occurs, the flag should be readable as true
        let gpu_fallback = Arc::new(AtomicBool::new(false));
        let engine = LocalEngine::new(
            std::path::PathBuf::from("test_model.bin"),
            true,
            gpu_fallback.clone(),
        );

        // Simulate GPU fallback setting the flag
        engine.gpu_fallback.store(true, Ordering::SeqCst);
        assert!(
            engine.gpu_fallback.load(Ordering::SeqCst),
            "gpu_fallback should be true after fallback"
        );
    }

    #[test]
    fn test_cpu_only_no_fallback() {
        // CPU-only path: use_gpu=false, gpu_fallback should remain false
        let gpu_fallback = Arc::new(AtomicBool::new(false));
        let engine = LocalEngine::new(
            std::path::PathBuf::from("test_model.bin"),
            false, // CPU only
            gpu_fallback.clone(),
        );

        // GPU fallback should never be set in CPU-only mode
        assert!(
            !engine.gpu_fallback.load(Ordering::SeqCst),
            "gpu_fallback should be false in CPU-only mode"
        );
        assert!(!engine.use_gpu, "use_gpu should be false in CPU-only mode");
    }

    #[test]
    fn test_gpu_mode_use_gpu_true() {
        // GPU mode: use_gpu=true should be stored correctly
        let gpu_fallback = Arc::new(AtomicBool::new(false));
        let engine = LocalEngine::new(
            std::path::PathBuf::from("test_model.bin"),
            true, // GPU mode
            gpu_fallback,
        );

        assert!(engine.use_gpu, "use_gpu should be true in GPU mode");
    }

    #[test]
    fn test_shared_gpu_fallback_across_threads() {
        // gpu_fallback Arc<AtomicBool> should be shareable across threads
        let gpu_fallback = Arc::new(AtomicBool::new(false));

        let engine = LocalEngine::new(
            std::path::PathBuf::from("test_model.bin"),
            true,
            gpu_fallback.clone(),
        );

        let flag_ref = gpu_fallback.clone();
        let handle = std::thread::spawn(move || {
            flag_ref.store(true, Ordering::SeqCst);
        });

        handle.join().unwrap();

        assert!(
            engine.gpu_fallback.load(Ordering::SeqCst),
            "gpu_fallback should be visible across threads"
        );
    }
}
