# Architecture Research: GPU-Accelerated Whisper Transcription

**Domain:** Rust desktop app — integrating Vulkan & CUDA GPU backends into existing TranscriptionEngine trait pattern (brownfield)
**Researched:** 2026-04-09
**Confidence:** HIGH for whisper-rs API and component boundaries; MEDIUM for runtime GPU detection specifics; LOW for GGUF model availability on HuggingFace

---

## Critical Findings

### Finding 1: whisper-rs GPU Backend Selection Is Compile-Time, Not Runtime

The `cuda` and `vulkan` features in `whisper-rs` are **Cargo feature flags** — they determine which native GPU backend code is compiled into the binary. At runtime, `WhisperContextParameters` offers only `use_gpu: bool` and `gpu_device: c_int`. **There is no API to select between Vulkan and CUDA at runtime.** When both features are enabled, ggml auto-selects (preferring CUDA for NVIDIA GPUs, then Vulkan, then CPU).

**Implication:** The UI's "hardware backend" dropdown is limited to: **Auto** (use_gpu=true, ggml picks), **CPU** (use_gpu=false). Forcing a specific backend requires environment variables or separate binaries.

### Finding 2: GGUF Is NOT Required for GPU Inference

Both GGML and GGUF model files work with GPU inference. `use_gpu(true)` works with either format. The project's initial assumption ("GGUF for GPU, GGML for CPU") is incorrect. Both formats are loadable by whisper.cpp through ggml's model loader.

**Implication:** GGUF is an *optimization* (better mmap, quantized variants, extensibility), not a *requirement* for GPU. The existing GGML models work on GPU immediately. GGUF support can be added as an enhancement for quantized GPU models.

### Finding 3: Existing Architecture Is Well-Suited for GPU Integration

`LocalEngine` already has `use_gpu: bool` and calls `WhisperContextParameters::use_gpu()`. The `TranscriptionEngine` trait needs zero changes. The work is: enable Cargo GPU features, add runtime detection, handle GPU init failure, and extend config for backend choice.

---

## Recommended Architecture

### System Overview

```
┌─────────────────────────────────────────────────────────────────────┐
│                         Slint UI Layer                              │
│  (Settings: hardware dropdown, GPU status label, progress bar)     │
├─────────────────────────────────────────────────────────────────────┤
│                         UI Bridge                                   │
│  src/ui_bridge.rs — on_transcribe callback, AppState coordination   │
├─────────────────────────────────────────────────────────────────────┤
│                     Transcription Layer                             │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐              │
│  │  LocalEngine │  │  CloudEngine │  │  GpuDetector │              │
│  │  (CPU + GPU) │  │  (OpenAI)    │  │  (new module)│              │
│  └──────┬───────┘  └──────────────┘  └──────┬───────┘              │
│         │                                     │                     │
│  ┌──────┴───────┐                    ┌───────┴────────┐           │
│  │  whisper-rs  │                    │ Detector logic: │           │
│  │ (with vulkan │                    │ Vulkan DLL test │           │
│  │  feature)    │                    │ nvidia-smi/DLL  │           │
│  └──────────────┘                    └─────────────────┘           │
├─────────────────────────────────────────────────────────────────────┤
│                    Model Management Layer                            │
│  ┌──────────────┐  ┌──────────────┐                               │
│  │    Model     │  │    Model     │                                │
│  │  Downloader  │  │  Resolver    │ (new)                          │
│  │  (GGML+GGUF)│  │ (pick format)│                                │
│  └──────────────┘  └──────────────┘                               │
├─────────────────────────────────────────────────────────────────────┤
│                     Persistence Layer                                │
│  ┌──────────────┐  ┌──────────────┐                               │
│  │ AppConfig    │  │ Database     │                                │
│  │ (expanded)   │  │ (SQLite)     │                                │
│  └──────────────┘  └──────────────┘                               │
├─────────────────────────────────────────────────────────────────────┤
│                     Audio Pipeline (unchanged)                       │
│  cpal capture → ringbuf → mixer → wav_writer                       │
└─────────────────────────────────────────────────────────────────────┘
```

### Component Boundaries

| Component | Responsibility | Communicates With | Changes Needed |
|-----------|---------------|-------------------|----------------|
| **TranscriptionEngine** (trait) | Unified transcription interface: `transcribe(wav_path, language, on_progress)` | Callers (`ui_bridge`) | **No change** — GPU is an implementation detail |
| **LocalEngine** | CPU/GPU local inference via whisper-rs | `WhisperContextParameters` for GPU config | Extend: accept `GpuBackend` enum, add CPU fallback on GPU init failure |
| **CloudEngine** | OpenAI API transcription | `async-openai` | **No change** |
| **GpuDetector** (new) | Detect available GPU backends at runtime | `AppState` (startup injection) | **New module** — `src/gpu/mod.rs` + `src/gpu/detector.rs` |
| **ModelResolver** (new) | Select model file path and format based on backend | `model_downloader` for downloads | **New module** — `src/transcription/model_resolver.rs` |
| **model_downloader** | Download models from HuggingFace | `ModelResolver` provides URL | Extend: add GGUF format download URLs |
| **AppConfig** | Persist settings | SQLite, `ui_bridge` | Expand `hardware_index`: 0=Auto, 1=CPU, 2=GPU-Vulkan, 3=GPU-CUDA |
| **AppState** | Shared mutable state | All callbacks via `Arc<Mutex<AppState>>` | Add `gpu_info: GpuInfo` field (immutable after startup) |
| **ui_bridge** | Orchestrate callbacks | `Slint`, `AppState`, all engines | Use `GpuDetector` result at startup, pass backend to `LocalEngine` |

## Recommended Project Structure

```
src/
├── main.rs                    # App init — add GPU detection call before event loop
├── ui_bridge.rs               # Callback orchestration — add GPU backend selection
├── config.rs                  # AppConfig — expand hardware_index semantics
├── db.rs                      # Database — unchanged
├── audio/                     # Audio pipeline — unchanged
│   ├── capture.rs
│   ├── mixer.rs
│   └── wav_writer.rs
├── transcription/
│   ├── mod.rs                 # TranscriptionEngine trait — UNCHANGED
│   ├── local.rs               # LocalEngine — extend for GPU backend + fallback
│   ├── cloud.rs               # CloudEngine — UNCHANGED
│   ├── model_downloader.rs    # Extend for GGUF format downloads
│   └── model_resolver.rs      # NEW — resolve model path & format for backend
├── gpu/                       # NEW module
│   ├── mod.rs                 # GpuBackend enum, GpuInfo struct, re-exports
│   └── detector.rs            # GPU detection (Vulkan DLL check, nvidia-smi)
└── ui/
    └── main.slint             # Add GPU status display, expand hardware dropdown
```

### Structure Rationale

- **`src/gpu/` as a separate module:** GPU detection is a distinct platform concern with zero overlap with transcription logic. Separating it from `transcription/` keeps `LocalEngine` focused on inference, not hardware probing.
- **`model_resolver.rs` inside `transcription/`:** Model path resolution is tightly coupled to the engine (the engine consumes the model). Belongs with its consumers.
- **No change to `TranscriptionEngine` trait:** GPU acceleration is an implementation detail of `LocalEngine`. Different GPU backends are handled inside `LocalEngine` via `WhisperContextParameters`, not via separate trait implementations. This avoids trait explosion.

## Architectural Patterns

### Pattern 1: Fail-Fast GPU Init with CPU Fallback

**What:** When GPU transcription is requested, `LocalEngine` attempts GPU context creation. If it fails (driver missing, out of VRAM, incompatible device), catch the error, create a CPU context instead, and notify the user via the existing progress callback.

**When:** Every GPU transcription call — GPU init is never guaranteed even after successful detection.

**Trade-offs:** Pro: User always gets a result. Con: Silent fallback might confuse users expecting GPU speed. **Mitigation:** Show status message "GPU init failed — using CPU" via the progress callback.

**Example:**
```rust
impl TranscriptionEngine for LocalEngine {
    fn transcribe(&self, wav_path: &Path, language: Option<&str>,
                  on_progress: Box<dyn Fn(f32) + Send>) -> Result<Vec<TranscriptionSegment>> {
        let use_gpu = matches!(self.backend, GpuBackend::Auto | GpuBackend::Vulkan | GpuBackend::Cuda);

        if use_gpu {
            match self.try_gpu_transcribe(wav_path, language, &on_progress) {
                Ok(segments) => return Ok(segments),
                Err(e) if is_gpu_init_error(&e) => {
                    on_progress(0.05);
                    eprintln!("GPU init failed: {}. Falling back to CPU.", e);
                    // Fall through to CPU path below
                }
                Err(e) => return Err(e),
            }
        }

        // CPU path (original behavior)
        self.cpu_transcribe(wav_path, language, &on_progress)
    }
}
```

### Pattern 2: Startup GPU Detection (Immutable After Init)

**What:** Probe GPU availability once at app startup, before the Slint event loop. Store result as immutable `GpuInfo` in `AppState`. UI dropdown shows only available options.

**When:** App initialization. Never inside a transcription call (detection is relatively slow).

**Trade-offs:** Pro: Detection cost paid once. Con: GPU plugged in after startup isn't detected. **Acceptable for a desktop app** — GPU changes require restart.

**Example:**
```rust
// In main.rs, before ui_bridge::setup()
let gpu_info = gpu::detect_available_backends();
eprintln!("GPU detection result: {:?}", gpu_info);

let state = Arc::new(Mutex::new(AppState {
    config: config.clone(),
    db,
    gpu_info,  // NEW field — immutable after this point
    current_recording_id: None,
    // ... rest unchanged
}));
```

### Pattern 3: Compile-Time GPU Features, Runtime Auto-Selection

**What:** Cargo features control which GPU backends are compiled into the binary. The runtime API (`WhisperContextParameters.use_gpu(true)`) lets ggml auto-select the best compiled-in backend.

**When:** Always. This is the only mechanism whisper-rs provides.

**Trade-offs:**
- Pro: Simple API — one `use_gpu(bool)` call.
- Con: Cannot force a specific GPU backend at runtime. If both `cuda` and `vulkan` features are enabled, ggml prefers CUDA on NVIDIA. Users who want Vulkan on an NVIDIA system need workarounds.
- Con: Building with both features requires CUDA SDK + Vulkan SDK on the build machine.

**Recommended strategy:** Start with `features = ["vulkan"]` only. This covers all GPU vendors (AMD, Intel, NVIDIA). Add CUDA later as an optional optimized build.

```toml
# Cargo.toml — Phase 1: Vulkan build (covers ALL GPU vendors)
whisper-rs = { version = "0.16", features = ["vulkan"] }

# Phase 5: Add CUDA for an optimized NVIDIA build
whisper-rs = { version = "0.16", features = ["vulkan", "cuda"] }
```

### Pattern 4: Model Format Resolution by Backend Preference

**What:** `ModelResolver` maps `(model_name, backend)` to the correct model file path and download URL. GGUF is preferred for GPU (quantized variants, less VRAM), GGML works everywhere.

**When:** Before each transcription, when resolving which model file to load.

**Trade-offs:**
- Pro: Clean separation of model selection logic from inference.
- Con: Needs to handle two model formats in download paths.
- **Key insight:** Both formats work on both backends. GGUF is preferred for GPU because it offers quantized variants (smaller VRAM). GGML is sufficient for CPU.

```rust
pub enum ModelFormat {
    Ggml,  // ggml-{model}.bin — legacy, works on CPU and GPU
    Gguf,  // ggml-{model}.gguf — newer, works on CPU and GPU, offers quantization
}

pub fn resolve_model(models_dir: &Path, model_name: &str, backend: &GpuBackend) -> ResolvedModel {
    // For GPU: prefer GGUF quantized if available, fall back to GGML
    // For CPU: use whatever exists; GGML is fine, GGUF also works
    match backend {
        GpuBackend::Auto | GpuBackend::Vulkan | GpuBackend::Cuda => {
            // Try quantized GGUF first (less VRAM), then GGML
            let gguf_path = models_dir.join(format!("ggml-{}-q5_0.gguf", model_name));
            if gguf_path.exists() {
                return ResolvedModel { path: gguf_path, format: ModelFormat::Gguf, /* ... */ };
            }
            let ggml_path = models_dir.join(format!("ggml-{}.bin", model_name));
            if ggml_path.exists() {
                return ResolvedModel { path: ggml_path, format: ModelFormat::Ggml, /* ... */ };
            }
            // Default download: GGUF quantized for GPU
            ResolvedModel { path: models_dir.join(format!("ggml-{}.gguf", model_name)), /* ... */ }
        }
        GpuBackend::Cpu => {
            let ggml_path = models_dir.join(format!("ggml-{}.bin", model_name));
            ResolvedModel { path: ggml_path, format: ModelFormat::Ggml, /* ... */ }
        }
    }
}
```

## Data Flow

### Transcription Flow (GPU — New Path)

```
User clicks "Transcrever"
    ↓
on_transcribe callback spawns thread
    ↓
Read AppState (config: hardware_index, model_name, language)
Read AppState (gpu_info: detected backends)
    ↓
Determine effective backend:
  hardware_index = Auto    → use best detected backend (GpuInfo.recommended)
  hardware_index = CPU     → GpuBackend::Cpu
  hardware_index = Vulkan  → GpuBackend::Vulkan (if available, else fallback)
  hardware_index = CUDA    → GpuBackend::Cuda (if available, else fallback)
    ↓
ModelResolver::resolve(models_dir, model_name, backend)
  → If model file missing → Download with progress
    ↓
Create LocalEngine { model_path, backend }
    ↓
LocalEngine::transcribe()
  ├── GPU path: WhisperContextParameters { use_gpu: true, gpu_device: 0, flash_attn: true }
  │   ├── Context creation OK   → Run GPU inference → Progress callback
  │   └── Context creation ERR → Log, fall back to CPU path below
  └── CPU path: WhisperContextParameters { use_gpu: false, n_threads: num_cpus-1 }
    ↓
Extract segments → Store in AppState → Update UI segments list
    ↓
Send Windows Toast notification
```

### GPU Detection Flow (Startup)

```
App starts
    ↓
gpu::detect_available_backends()
    ├── Probe Vulkan:
    │   ├── Attempt to load vulkan-1.dll
    │   ├── If loaded → try to enumerate physical devices
    │   └── Return: Vulkan available + device name(s)
    │
    ├── Probe CUDA:
    │   ├── Try running nvidia-smi (existing approach)
    │   └── Return: CUDA available + device name
    │
    └── Return GpuInfo {
            vulkan_available: bool,
            vulkan_devices: Vec<String>,
            cuda_available: bool,
            cuda_device: Option<String>,
            recommended: GpuBackend,  // best available
        }
    ↓
Store GpuInfo in AppState (immutable for app lifetime)
    ↓
Configure UI dropdown:
  Vulkan available → show "Auto" and "GPU (Vulkan)"
  CUDA available   → show "Auto" and "GPU (CUDA)"
  Both available   → show "Auto", "GPU (Auto)", "CPU"
  Neither          → show "CPU only" (grey out GPU options)
```

### Model Resolution Flow (New)

```
User selects model size + backend
    ↓
ModelResolver::resolve(models_dir, model_name, backend)
    ├── Check local files:
    │   ├── backend=GPU → prefer GGUF quantized → fall back to GGML
    │   └── backend=CPU → prefer GGML (already downloaded) → GGUF also works
    │
    ├── File exists locally? → Return path
    │
    └── File missing → Determine download target:
        ├── GPU backend → Download GGUF model (quantized preferred)
        └── CPU backend → Download GGML model (legacy format, smaller)
            ↓
        model_downloader::ensure_model(path, url, on_progress)
            ↓ (if file missing)
        Download with progress → Save to models_dir
```

### Config Expansion Flow

```
Current:  hardware_index: 0=CPU, 1=GPU
Proposed: hardware_index: 0=Auto, 1=CPU, 2=GPU-Vulkan, 3=GPU-CUDA

On settings save:
  hardware_index from UI dropdown → config.hardware_index → save to SQLite

On transcription:
  hardware_index + gpu_info → effective GpuBackend → use_gpu(true/false)
```

## Anti-Patterns to Avoid

### Anti-Pattern 1: Separate `TranscriptionEngine` Implementations per GPU Backend

**What people do:** Create `VulkanEngine` and `CudaEngine` as separate `TranscriptionEngine` implementations.
**Why it's wrong:** whisper-rs doesn't expose backend selection at the Rust API level. `LocalEngine` with `use_gpu(true)` already handles Vulkan AND CUDA — the backend is determined by compile-time Cargo features, not by the Rust code. Creating separate engine implementations would duplicate 99% of the code with a one-line difference.
**Instead:** Single `LocalEngine` that takes a `GpuBackend` enum. Internally, `use_gpu(true)` for any GPU backend, `use_gpu(false)` for CPU. Detection informs the UI; fallback handles failure.

### Anti-Pattern 2: Caching `WhisperContext` Across Transcriptions

**What people do:** Store the `WhisperContext` in `AppState` to avoid reloading the model for each transcription.
**Why it's wrong:** `WhisperContext` holds GPU memory (model weights in VRAM). Holding it between transcriptions locks VRAM that the display and other apps need. For a meeting recorder that transcribes intermittently, this wastes resources. Also, `WhisperContext` may not be `Send` in all scenarios, complicating the thread model.
**Instead:** Create a new `WhisperContext` per transcription call. This is the existing pattern in `LocalEngine::transcribe()`. The 1-5 second model loading time is acceptable for batch transcription.

### Anti-Pattern 3: Assuming GPU Detection Is Sufficient

**What people do:** Detect a Vulkan device at startup, set `gpu_available = true`, and assume all transcriptions will use GPU.
**Why it's wrong:** Detection verifies driver presence and device enumeration. But context creation can still fail due to: outdated drivers, insufficient VRAM, shader compilation errors, or CUDA runtime version mismatch. Detection is **necessary but not sufficient**.
**Instead:** Always attempt GPU context creation first, catch failures, fall back to CPU, and notify the user. Detection informs the UI dropdown; runtime fallback ensures reliability.

### Anti-Pattern 4: Mandating GGUF for GPU Inference

**What people do:** Maintain two separate model sets — GGML for CPU and GGUF for GPU — and refuse to run GPU inference on GGML models.
**Why it's wrong:** Both GGML and GGUF model files work with GPU inference in whisper.cpp. The `use_gpu(true)` flag works with either format. GGUF offers benefits (quantization, mmap) but is not a requirement. Mandating GGUF adds unnecessary complexity: separate download paths and dual model storage.
**Instead:** Support both formats. Prefer GGUF for GPU (quantized variants use less VRAM), but allow GGML models to run on GPU without restriction. For CPU, use whichever format is already downloaded.

### Anti-Pattern 5: Complex GPU Backend Selection UI

**What people do:** Offer "Auto", "Vulkan", "CUDA", "CPU" as four radio buttons, implying users can freely choose any backend at any time.
**Why it's wrong:** The whisper-rs API cannot force a specific GPU backend at runtime. When both `cuda` and `vulkan` features are compiled in, ggml auto-selects. Offering "Vulkan" as a choice that silently falls back to whichever ggml prefers creates a disconnect between UI promise and actual behavior.
**Instead:** Offer "Auto (GPU)" and "CPU" as the two primary choices. In the UI, show which backend was actually detected ("Vulkan — AMD Radeon" or "CUDA — NVIDIA GeForce"). Advanced users can set `GGML_VULKAN_DEVICE` environment variable if they need specific control.

## Build Order (Phase Dependencies)

```
Phase 1: Foundation — GPU Detection & Config (no user-facing changes yet)
  ├── 1a. Create src/gpu/ module (GpuInfo, GpuBackend enum, detector)
  │   └── Depends on: nothing new (uses nvidia-smi + vulkan-1.dll test)
  ├── 1b. Expand AppConfig hardware_index semantics
  │   └── Depends on: db.rs (add new config values)
  └── 1c. Add whisper-rs Vulkan feature to Cargo.toml
      └── Depends on: Vulkan SDK install on dev machine

Phase 2: Engine Integration — GPU transcription works end-to-end
  ├── 2a. Extend LocalEngine with GpuBackend enum + CPU fallback
  │   └── Depends on: Phase 1c (whisper-rs GPU feature enabled)
  ├── 2b. Add ModelResolver module (format selection logic)
  │   └── Depends on: Phase 1b (expanded config)
  └── 2c. Wire GPU detection into ui_bridge startup + transcription
      └── Depends on: Phase 1a, 1b, 2a

Phase 3: Model Downloads — GGUF format support
  ├── 3a. Extend model_downloader for GGUF URLs
  │   └── Depends on: Phase 2b (resolver determines format)
  └── 3b. Add quantized model support (Q5_0 variant downloads)
      └── Depends on: Phase 3a (GGUF download working)

Phase 4: UI Polish — Settings & Status
  ├── 4a. Update Slint UI hardware dropdown (Auto / CPU / GPU)
  │   └── Depends on: Phase 1b (expanded hardware_index)
  ├── 4b. Add GPU status display (which backend, which device)
  │   └── Depends on: Phase 2c (GPU detection wired up)
  └── 4c. Add fallback notification in UI ("GPU failed — using CPU")
      └── Depends on: Phase 2a (fallback logic in LocalEngine)

Phase 5: CUDA Support — Optional optimized build
  └── 5a. Add CUDA cargo feature, create CUDA-enabled build variant
      └── Depends on: CUDA Toolkit on build machine; all previous phases working
```

### Why This Order

1. **GPU detection first** because it has zero dependencies and informs everything else. Cannot build UI or select backends without it.
2. **Engine integration before UI** because GPU transcription must work before adding UI controls. Better to validate the GPU path silently than add UI controls for a broken feature.
3. **GGUF downloads after engine** because GPU transcription already works with GGML models. GGUF quantized models are an optimization, not a prerequisite.
4. **UI polish last** because settings and status displays depend on the detection and engine plumbing being in place.
5. **CUDA last** because Vulkan covers ALL GPU vendors including NVIDIA. CUDA is an optimization for NVIDIA, not a prerequisite.

## Scaling Considerations

| Concern | Small Model (tiny/base) | Medium (small) | Large (medium/large) |
|---------|------------------------|-----------------|---------------------|
| VRAM (GPU) | <500 MB | ~1 GB | ~3-4 GB |
| RAM (CPU) | <400 MB | ~1 GB | ~4 GB |
| Download size | 75-150 MB | 150-500 MB | 1.5-3 GB |
| Quantization benefit | Low | Medium | High (enables large on 4GB GPUs) |
| First GPU run | Negligible | Slight shader compile | Noticeable shader compile |

### Scaling Priorities

1. **First bottleneck:** VRAM on low-end GPUs. Quantized GGUF models (Q5_0) cut VRAM by ~50%.
2. **Second bottleneck:** Download size. Progress bar (already implemented) mitigates this.
3. **Third bottleneck:** Vulkan shader compilation on first run. Internal to ggml/driver; document the expected brief delay.

## Integration Points

### External Dependencies

| Dependency | Integration Pattern | Build Requirement | Runtime Requirement |
|-----------|---------------------|-------------------|---------------------|
| whisper-rs `vulkan` feature | Cargo.toml feature flag | Vulkan SDK headers | vulkan-1.dll (pre-installed on Windows 10/11) |
| whisper-rs `cuda` feature | Cargo.toml feature flag | CUDA Toolkit | cudart64_*.dll (bundle or user install) |
| Vulkan runtime | System DLL (vulkan-1.dll) | N/A | Pre-installed via Windows Update / GPU driver |
| CUDA runtime | Bundled DLLs | N/A | cudart64_12.dll (~50-100MB to bundle) |
| `ash` crate (optional) | GPU detection: enumerate Vulkan devices | N/A | vulkan-1.dll (for detection only) |

### Internal Boundaries

| Boundary | Communication | Data Flow |
|----------|---------------|-----------|
| `gpu/detector.rs` ↦ `AppState` | One-time struct injection at startup | `GpuInfo` → `AppState.gpu_info` (immutable) |
| `AppState` ↦ `ui_bridge.rs` | Shared via `Arc<Mutex<AppState>>` | `gpu_info` read when transcription callback runs |
| `ui_bridge.rs` ↦ `LocalEngine` | Engine created per-transcription with backend param | No persistent engine reference |
| `LocalEngine` ↦ `whisper-rs` | Direct API call | `WhisperContextParameters { use_gpu, gpu_device }` |
| `model_resolver.rs` ↦ `model_downloader.rs` | Resolver provides URL and path | URL string → downloader fetches with progress |
| `Slint UI` ↦ `ui_bridge.rs` | Callbacks (existing pattern) | Hardware dropdown change → config save → transcription uses new setting |

## Sources

- **whisper-rs API** (docs.rs/whisper-rs/0.16.0) — `WhisperContextParameters` with `use_gpu`, `gpu_device`, `flash_attn`. HIGH confidence.
- **whisper-rs feature flags** (docs.rs/whisper-rs/0.16.0/features) — Confirmed `cuda`, `vulkan`, `metal`, `hipblas`, `openblas` as Cargo features. HIGH confidence.
- **whisper.cpp README** (github.com/ggerganov/whisper.cpp) — GPU backend documentation, build instructions for Vulkan and CUDA. HIGH confidence.
- **whisper.cpp CMakeLists.txt** — `GGML_CUDA`, `GGML_VULKAN` build options, deprecation mapping from old variable names. HIGH confidence.
- **Existing codebase**: `src/transcription/local.rs`, `src/ui_bridge.rs`, `src/config.rs`, `src/transcription/mod.rs` — Current architecture, `use_gpu` field, `hardware_index` config, `TranscriptionEngine` trait. HIGH confidence.
- **GGUF model format** — whisper.cpp's official download scripts distribute `ggml-*.bin` format. GGUF is supported by the ggml library but is not required for GPU inference. MEDIUM confidence (community GGUF whisper models exist but are not official).
- **ggml backend auto-selection** — When multiple GPU backends are compiled in, ggml prefers CUDA over Vulkan. MEDIUM confidence (based on ggml source code analysis and community reports).

---
*Architecture research for: GPU-accelerated Whisper transcription in a Rust desktop app*
*Researched: 2026-04-09*