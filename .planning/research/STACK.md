# Technology Stack

**Project:** AMS Gravador de Reuniões — GPU-Accelerated Whisper Transcription
**Researched:** 2026-04-09
**Overall confidence:** HIGH

## Recommended Stack

### Core Addition: whisper-rs Feature Flags

| Technology | Version | Purpose | Why |
|------------|---------|---------|-----|
| whisper-rs `vulkan` feature | 0.16 | Enable Vulkan GPU backend for AMD/Intel/NVIDIA GPUs | Only path to cross-vendor GPU acceleration in whisper-rs; VULKAN_SDK already configured in `.cargo/config.toml` for Slint/Skia; Vulkan runtime ships with Windows 10+ and modern GPU drivers |
| whisper-rs `cuda` feature | 0.16 | Enable CUDA GPU backend for NVIDIA GPUs | CUDA provides ~2-5x faster inference than Vulkan on NVIDIA hardware; mature, well-tested in whisper.cpp ecosystem |

**Recommendation: Enable BOTH features simultaneously.**

```toml
whisper-rs = { version = "0.16", features = ["vulkan", "cuda"] }
```

When both backends are compiled in, ggml (the underlying tensor library) automatically selects the best available backend at runtime:
- NVIDIA GPU + CUDA runtime → CUDA is used (fastest)
- AMD/Intel GPU (or NVIDIA without CUDA) → Vulkan is used
- No GPU available → CPU fallback (existing behavior)

This eliminates the need for separate binary distributions per GPU vendor.

**Confidence: HIGH** — Verified through whisper-rs build.rs source code and whisper.cpp documentation. Both features are independent Cargo feature flags that compile separate ggml backend libraries (`ggml-vulkan` and `ggml-cuda`). No conflicts between them.

### Build Dependencies (New)

| Technology | Version | Purpose | Why |
|------------|---------|---------|-----|
| Vulkan SDK | ≥1.3.296 | Build-time dependency for `ggml-vulkan` compilation | Already installed at `C:\VulkanSDK\1.3.296.0` per `.cargo/config.toml`; required for compiling SPIR-V shaders and linking `vulkan-1.lib` |
| CUDA Toolkit | ≥12.x | Build-time dependency for `ggml-cuda` compilation | Required for compiling CUDA kernels and linking `cublas.lib`, `cudart.lib`, `cublasLt.lib`; must set `CUDA_PATH` env var (typically `C:\Program Files\NVIDIA GPU Computing Toolkit\CUDA\v12.x`) |
| CMake | ≥3.21 | Build system for whisper.cpp native compilation | Already required by whisper-rs-sys; version requirement may increase with CUDA support |

### Runtime Dependencies (New)

| Technology | Purpose | Distribution Consideration |
|------------|---------|--------------------------|
| `vulkan-1.dll` | Vulkan loader for GPU inference | Pre-installed on Windows 10+ via GPU drivers; also distributed via Vulkan Runtime installer. **Must bundle or verify presence.** |
| CUDA runtime DLLs (`cublas64_12.dll`, `cudart64_12.dll`, `cublasLt64_12.dll`, `cuBLASLt.dll`, `cuda.dll`) | CUDA libraries for NVIDIA GPU inference | **Must be bundled** — not pre-installed on user machines. ~200-500MB. Use CUDA Runtime redistributable. |
| `ggml-vulkan.dll` / `ggml-cuda.dll` | Compiled GPU backend libraries | Statically linked into the final binary by whisper-rs-sys build system — no separate distribution needed |

**Confidence: HIGH** for Vulkan (it's ubiquitous on Windows), **MEDIUM** for CUDA distribution (need to verify exact DLL set and size for CUDA 12.x redist).

### Existing Stack (Unchanged)

| Technology | Version | Role | Change Required |
|------------|---------|------|-----------------|
| whisper-rs | 0.16 | Whisper transcription bindings | Add `features = ["vulkan", "cuda"]` to Cargo.toml |
| whisper.cpp | (via whisper-rs) | C++ inference engine | Automatically pulled with GPU features |
| ggml | (via whisper.cpp) | Tensor operations, GPU backends | Automatically compiled with GPU backends |
| hound | 3.5 | WAV file handling | None |
| Slint | 1.x | UI framework | None |
| cpal | 0.15 | Audio capture | None |
| rusqlite | 0.32 | SQLite persistence | None |

### Supporting Libraries (New/Modified)

| Library | Purpose | When to Use |
|---------|---------|-------------|
| `sysinfo` | Detect GPU hardware (vendor, VRAM, driver version) | GPU capability detection for settings UI and auto-configuration |
| `raw-api` (whisper-rs feature) | Access low-level ggml/whisper C API for backend enumeration | If fine-grained backend selection (force Vulkan vs CUDA) is needed beyond `use_gpu(bool)` |

## Alternatives Considered

| Category | Recommended | Alternative | Why Not |
|----------|-------------|-------------|---------|
| GPU Backend | whisper-rs `vulkan`+`cuda` features | ONNX Runtime (ort crate) with DirectML | whisper-rs is already integrated; ONNX requires model conversion to ONNX format, extra runtime (~200MB), and DirectML is Windows-only without a clear quality advantage for Whisper |
| GPU Backend | whisper-rs `vulkan`+`cuda` features | Candle (Hugging Face Rust ML) | Candle has no production-ready Whisper GPU inference path; no Vulkan/CUDA backend for audio models; alpha-quality Whisper model support |
| GPU Backend | whisper-rs `vulkan`+`cuda` features | Subprocess calling whisper-cli | Loses progress callback integration; harder UI feedback; inter-process communication complexity; no benefit over in-process API |
| GPU Backend | whisper-rs `vulkan`+`cuda` features | Separate binaries per GPU backend | Distribution and installation complexity; user confusion about which binary to use; single binary with both backends is simpler |
| Model Format | Existing GGML `.bin` format | Switch to GGUF format | **GGUF is NOT required for GPU inference.** The same `.bin` model files work with CPU, CUDA, and Vulkan backends. GGUF offers quantized variants but those are downloadable as separate files, not a format change. |
| GPU Detection | `sysinfo` crate | Windows DXGI/WMI APIs via `windows` crate | `sysinfo` provides cross-platform GPU info with a simple API; raw Windows APIs are more complex and overkill for our needs |
| GPU Detection | `sysinfo` crate | `gpuinfo` crate | `sysinfo` is more mature, widely used (30k+ downloads/day), and provides CPU+memory+GPU info in one crate |

## Model Format Clarification

**Critical correction to PROJECT.md**: The requirement states "GGUF model format support for GPU inference" and "GGML model format retained for CPU inference." This is a misunderstanding.

**The reality:**
- whisper.cpp's `.bin` model files work with **all backends** (CPU, Vulkan, CUDA)
- There is NO format difference between CPU and GPU models
- whisper.cpp's native format is sometimes called "GGML format" but it's specific to whisper.cpp, not the same as the deprecated llama.cpp GGML format
- GGUF is primarily a llama.cpp/llama-ggml container format; whisper.cpp can read GGUF files too, but its official models are distributed as `.bin`
- The existing model downloader (`model_downloader.rs`) already downloads the correct format from `ggerganov/whisper.cpp` on HuggingFace

**Recommendation**: Keep using the existing GGML `.bin` model format. No format change is needed for GPU acceleration. The downloader URL pattern `https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-{model_name}.bin` already produces GPU-compatible models.

**Confidence: HIGH** — Verified through whisper.cpp README, HuggingFace model repository, and whisper.cpp source code.

## Backend Selection Architecture

### Runtime GPU Selection

The `WhisperContextParameters` API provides:
- `use_gpu: bool` — Enable/disable GPU acceleration
- `gpu_device: c_int` — Select GPU device index (default 0)

When both `vulkan` and `cuda` features are compiled in:
- **Automatic selection**: ggml prefers CUDA over Vulkan over CPU
- **`use_gpu(true)`**: Uses best available GPU backend
- **`use_gpu(false)`**: Forces CPU inference

### Settings UI Mapping

| Setting | `use_gpu` | `gpu_device` | Notes |
|---------|-----------|-------------|-------|
| Auto | `true` | `0` | ggml selects best backend automatically |
| CPU | `false` | N/A | Falls back to CPU multi-threaded inference |
| Vulkan | Needs workaround | Needs workaround | Not directly exposed via `WhisperContextParameters` |
| CUDA | Needs workaround | Needs workaround | Not directly exposed via `WhisperContextParameters` |

**The "Vulkan only" and "CUDA only" options require special handling.** The standard whisper-rs API doesn't expose backend selection separately from `use_gpu`. Three approaches:

1. **Simple (recommended for MVP)**: Offer only "Auto" and "CPU" options. Let ggml choose the best GPU backend automatically. Most users don't need manual backend selection.

2. **Environment variable approach**: ggml respects `GGML_VULKAN_DEVICE` and `GGML_CUDA_DEVICE` env vars. Set these before context creation to influence backend selection. However, there's no env var to *disable* a compiled-in backend.

3. **raw-api approach**: Enable the `raw-api` feature and call low-level ggml functions to enumerate and select backends. This requires unsafe code and deep knowledge of ggml's C API.

**Recommendation**: Start with "Auto" and "CPU" options for MVP. Add "Force Backend" options in a follow-up phase using environment variables or raw-api.

## Installation

```toml
# Cargo.toml — Updated whisper-rs dependency
[dependencies]
whisper-rs = { version = "0.16", features = ["vulkan", "cuda"] }
# ... all other existing dependencies unchanged

# Optional: For GPU capability detection
sysinfo = "0.33"  # For detecting GPU hardware info at runtime

# Optional: For fine-grained backend control (Phase 2+)
# whisper-rs = { version = "0.16", features = ["vulkan", "cuda", "raw-api"] }
```

### Build Environment Setup

**Required environment variables** (already partially configured):

```toml
# .cargo/config.toml — Already has Vulkan SDK
[env]
VULKAN_SDK = "C:\\VulkanSDK\\1.3.296.0"

# Add for CUDA (if NVIDIA GPU present on build machine):
# CUDA_PATH = "C:\\Program Files\\NVIDIA GPU Computing Toolkit\\CUDA\\v12.6"
```

**Build machine requirements:**
- Vulkan SDK ≥1.3.296 (already installed)
- CUDA Toolkit ≥12.x (only needed on build machine, not end-user)
- Visual Studio Build Tools with C++ workload (already required for whisper-rs)
- CMake ≥3.21 (already required)

## Sources

- whisper-rs crates.io v0.16.0: https://crates.io/crates/whisper-rs — Verified feature flags `cuda`, `vulkan`, `raw-api` (HIGH confidence)
- whisper-rs GitHub (tazz4843): https://github.com/tazz4843/whisper-rs — Build.rs verified showing `GGML_CUDA=ON` and `GGML_VULKAN=ON` CMake flags (HIGH confidence)
- whisper.cpp GitHub (ggml-org): https://github.com/ggml-org/whisper.cpp — Vulkan and CUDA backend documentation confirmed (HIGH confidence)
- whisper-rs 0.16.0 API docs: https://docs.rs/whisper-rs/0.16.0 — `WhisperContextParameters` with `use_gpu` and `gpu_device` confirmed (HIGH confidence)
- whisper-rs-sys build.rs: Verified Windows-specific Vulkan linking (`vulkan-1.lib`) and CUDA path resolution via `CUDA_PATH` env var (HIGH confidence)
- whisper.cpp models README: https://github.com/ggml-org/whisper.cpp/blob/master/models/README.md — GGML format is the standard; no GGUF requirement for GPU (HIGH confidence)
- whisper-rs-sys Cargo.toml: Feature flags confirmed as passthrough to CMake build system (HIGH confidence)