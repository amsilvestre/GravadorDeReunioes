# Feature Landscape

**Domain:** GPU-accelerated Whisper transcription in a Rust desktop app (brownfield)
**Researched:** 2026-04-09
**Confidence:** HIGH

## Table Stakes

Features users expect. Missing = product feels incomplete or broken.

| Feature | Why Expected | Complexity | Notes |
|---------|--------------|------------|-------|
| Vulkan GPU backend | Users with AMD/Intel GPUs expect their hardware to be utilized; CPU-only inference is slow for larger models | LOW | Enable `vulkan` feature flag in whisper-rs; `use_gpu(true)` already in LocalEngine; ggml handles backend selection automatically |
| CUDA GPU backend | NVIDIA GPU users expect acceleration; CUDA is ~2-5x faster than Vulkan on NVIDIA hardware | MEDIUM | Enable `cuda` feature flag; requires CUDA Toolkit for build + CUDA redist DLLs for distribution |
| CPU fallback on GPU failure | If GPU init fails (driver issues, missing DLLs, VRAM exhaustion), transcription must still work | LOW | Try GPU → catch error → retry with CPU. Already-coded `use_gpu` boolean is the control point |
| Auto GPU detection | App should "just work" — detect GPU and use it without configuration | MEDIUM | Use `sysinfo` crate for GPU detection; or simply try `use_gpu(true)` and handle failures gracefully |
| GPU settings in UI | Users want to verify GPU acceleration is active and control behavior | MEDIUM | Expand `hardware_index` from 0/1 to "Auto/CPU/Vulkan/CUDA" dropdown; persist in SQLite |

## Differentiators

Features that set the product apart. Not expected, but valued.

| Feature | Value Proposition | Complexity | Notes |
|---------|-------------------|------------|-------|
| Flash attention on GPU | `WhisperContextParameters::flash_attn(true)` — significantly faster GPU inference for longer audio | LOW | One-line change when GPU is active; already available in whisper-rs API |
| GPU device selection | Users with integrated + discrete GPUs can choose which GPU | LOW | `WhisperContextParameters::gpu_device(n)` — API already exists |
| GPU status display | Show detected GPU name and active backend ("Using Vulkan — AMD Radeon RX 570") | MEDIUM | `sysinfo` crate for detection; display in settings UI |
| Quantized models (Q5_0, Q8_0) | Smaller model files with minimal quality loss; enables larger models on limited VRAM | MEDIUM | Requires extending `model_downloader.rs` with quantized model URLs; same `.bin` format works on all backends |
| VAD pre-filtering | Skip silence; reduce GPU processing time by 30-50% for meetings with pauses | HIGH | whisper.cpp v1.7+ has built-in VAD; whisper-rs may not expose VAD API yet; complex |

## Anti-Features

Features to explicitly NOT build.

| Anti-Feature | Why Avoid | What to Do Instead |
|--------------|-----------|-------------------|
| GGUF model format for GPU | **GGUF is NOT required for GPU inference.** The existing GGML `.bin` format works on ALL backends (CPU, Vulkan, CUDA). This is a common misconception from the llama.cpp ecosystem. | Keep using existing `ggml-{model}.bin` format; it's GPU-compatible. No format change needed. |
| Separate binaries per GPU backend | Distribution complexity; user confusion about which binary to download | Single binary with both `vulkan`+`cuda` features; ggml auto-selects backend at runtime |
| ONNX Runtime / DirectML for GPU | Requires model format conversion, extra 200MB+ runtime, no quality advantage over whisper.cpp | Stay with whisper-rs/whisper.cpp — direct GPU support already exists |
| Custom CUDA kernel development | Massive complexity; whisper.cpp has optimized kernels already | Use whisper.cpp's built-in CUDA backend via `cuda` feature flag |
| Real-time streaming transcription | Out of scope per PROJECT.md; completely different audio pipeline | Keep batch transcription after recording completes |
| Runtime quantization | Converting models on the fly is slow and memory-heavy | Provide pre-quantized model download options |

## Feature Dependencies

```
Vulkan GPU Backend (Phase 1)
  ├── whisper-rs ["vulkan"] feature flag
  ├── VULKAN_SDK env var (already configured in .cargo/config.toml)
  ├── LocalEngine.use_gpu(true) (already implemented)
  └── GPU init failure → CPU fallback

CUDA GPU Backend (Phase 2)
  ├── Depends on: build infrastructure from Phase 1
  ├── whisper-rs ["cuda"] feature flag
  ├── CUDA_PATH env var on build machine
  ├── CUDA redistributable DLLs for distribution
  └── Testing on NVIDIA hardware

Manual Backend Selection (Phase 3)
  ├── Depends on: both GPU backends working
  ├── "Auto / CPU" for MVP (ggml auto-selects)
  ├── "Vulkan / CUDA" options require raw-api or env var approach
  └── sysinfo crate for GPU detection display
```

## MVP Recommendation

Prioritize:
1. **Vulkan GPU backend** — Enable `features = ["vulkan"]`, set `use_gpu(true)` when GPU detected, handle fallback
2. **"Auto / CPU" settings toggle** — Simple dropdown; "Auto" lets ggml select best available backend
3. **Graceful GPU fallback** — If GPU init fails, fall back to CPU with user notification

Defer:
- **CUDA support**: Requires CUDA Toolkit + DLL bundling; Phase 2 after Vulkan works
- **Manual "Vulkan/CUDA" selection**: Requires `raw-api` feature or environment variables; Phase 3
- **Quantized model variants**: Requires extending model downloader; Phase 2+

## Sources

- whisper-rs 0.16.0 feature flags: `vulkan`, `cuda`, `raw-api` — crates.io verified (HIGH)
- whisper-rs `WhisperContextParameters` API: `use_gpu`, `gpu_device`, `flash_attn` — docs.rs verified (HIGH)
- whisper.cpp model format: GGML `.bin` format works on all backends — models README verified (HIGH)
- whisper-rs-sys build.rs: GPU feature flag passthrough to CMake verified — source verified (HIGH)