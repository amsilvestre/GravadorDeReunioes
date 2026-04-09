# Project Research Summary

**Project:** AMS Gravador de Reuniões — GPU-Accelerated Whisper Transcription
**Domain:** Rust desktop app (brownfield) — adding Vulkan/CUDA GPU acceleration to existing whisper-rs transcription
**Researched:** 2026-04-09
**Confidence:** HIGH

## Executive Summary

This project adds GPU-accelerated Whisper transcription to an existing Rust/Slint meeting recorder. The core insight from research is that **whisper-rs already supports GPU acceleration via compile-time Cargo feature flags** (`vulkan`, `cuda`), and the existing `LocalEngine` architecture needs minimal changes — `use_gpu: bool` is already implemented, and the `TranscriptionEngine` trait requires zero modifications. The recommended approach is to enable the `vulkan` feature first (covers AMD, Intel, and NVIDIA GPUs via a single binary), add a startup GPU detection step, implement graceful CPU fallback on GPU failure, and expand the UI settings from a two-option (CPU/GPU) toggle to "Auto / CPU" with detected backend display.

The biggest risk is a **Windows long path build failure** (whisper-rs issue #252) that will block the first Vulkan build on MSVC. This must be resolved before any GPU work proceeds. The second critical risk is **silent GPU-to-CPU fallback** — whisper.cpp falls back to CPU without error if GPU init fails, so the app must independently detect and report which backend is actually in use. A secondary architectural constraint is that **Cargo feature flags are compile-time, not runtime** — users cannot switch between Vulkan and CUDA backends at runtime. For MVP, this is fine (Vulkan covers all vendors), but the UI must not promise more granularity than the API delivers. A critical correction: **GGUF model format is NOT required for GPU inference** — the existing GGML `.bin` models work on all backends.

## Key Findings

### Recommended Stack

The recommended approach is a **single binary with both `vulkan` and `cuda` feature flags**, shipped in two phases: Vulkan first (covers all GPU vendors), CUDA later (optimized NVIDIA path). The existing stack (Slint, cpal, hound, rusqlite, whisper-rs) remains unchanged except for the whisper-rs feature flags and addition of `sysinfo` for GPU detection. The existing GGML `.bin` model format works for GPU inference — no model format change needed.

**Core technologies:**
- **whisper-rs `vulkan` feature** — Enable GPU acceleration for all vendors (AMD, Intel, NVIDIA) via single feature flag
- **whisper-rs `cuda` feature** — Optional optimized path for NVIDIA GPUs; deferred to Phase 5 due to build/distribution complexity
- **`sysinfo` crate v0.33** — GPU hardware detection (vendor, VRAM) for settings UI and auto-configuration
- **Vulkan SDK ≥1.3.296** — Already installed at `C:\VulkanSDK\1.3.296.0`; needed at build time for shader compilation
- **CUDA Toolkit ≥12.x** — Required on build machine only for CUDA feature; deferred to Phase 5
- **`vulkan-1.dll`** — Must be bundled in installer; pre-installed on Windows 10+ via GPU drivers but cannot be assumed

### Expected Features

**Must have (table stakes):**
- Vulkan GPU backend — single feature flag enables cross-vendor GPU acceleration with `use_gpu(true)`
- CPU fallback on GPU failure — try GPU, catch error, retry CPU; notify user via progress callback
- Auto GPU detection — `sysinfo` crate at startup; immutable `GpuInfo` stored in `AppState`
- GPU settings in UI — "Auto / CPU" dropdown (MVP); "Auto / Vulkan / CUDA / CPU" in later phase

**Should have (competitive):**
- Flash attention on GPU — one-line `WhisperContextParameters::flash_attn(true)`, significant speedup for longer audio
- GPU status display — show detected GPU name and active backend ("Using Vulkan — AMD Radeon RX 570")
- GPU device selection — `gpu_device(n)` API exists for multi-GPU systems

**Defer (v2+):**
- CUDA support — separate optimized build; large DLL redistribution (~500MB+)
- Manual backend selection — requires `raw-api` feature or env var workaround
- Quantized models (GGUF Q5_0) — extends model_downloader; optimization, not prerequisite
- VAD pre-filtering — complex; whisper.cpp built-in VAD not yet exposed in whisper-rs

### Architecture Approach

The existing `LocalEngine` → `TranscriptionEngine` trait pattern is well-suited for GPU integration. GPU acceleration is an implementation detail of `LocalEngine`, not a separate engine. Two new modules are needed: `src/gpu/` (GPU detection, `GpuBackend` enum, `GpuInfo` struct) and `src/transcription/model_resolver.rs` (select model file based on backend). The `TranscriptionEngine` trait needs zero changes. Startup GPU detection populates an immutable `GpuInfo` in `AppState`, and `LocalEngine` uses a fail-fast pattern: try GPU context creation first, fall back to CPU on error, notify the user.

**Major components:**
1. **GpuDetector** (`src/gpu/detector.rs`) — New module; probes Vulkan DLL and nvidia-smi at startup; returns `GpuInfo` (immutable after init)
2. **LocalEngine** (extended) — Accept `GpuBackend` enum; implement fail-fast GPU init with CPU fallback; `use_gpu(true/false)` already in place
3. **ModelResolver** (`src/transcription/model_resolver.rs`) — New module; resolve model path based on backend preference (GGUF quantized for GPU preferred, GGML fallback)
4. **AppConfig** (expanded) — `hardware_index`: 0=Auto, 1=CPU, 2=GPU-Vulkan, 3=GPU-CUDA (MVP: only Auto and CPU)
5. **Slint UI** — Expanded hardware dropdown; GPU status label showing detected backend and device

### Critical Pitfalls

1. **Compile-time feature flags ≠ runtime GPU selection** — Cargo features (`vulkan`, `cuda`) are baked in at compile time. `use_gpu(true)` merely enables GPU; it does NOT select which backend. For MVP, offer "Auto" and "CPU" only. Do not promise "Vulkan" / "CUDA" selection in UI.
2. **Windows long path build failure (FTK1011)** — whisper-rs with `vulkan` feature fails on MSVC due to deeply nested CMake paths exceeding 260 chars. Apply `TrackFileAccess=false` workaround or enable long path support. This blocks all Windows development.
3. **Silent GPU-to-CPU fallback** — whisper.cpp silently falls back to CPU if GPU init fails. The app must independently detect and report GPU usage via log capture or detection, not rely on whisper-rs API.
4. **GGML vs GGUF format confusion** — GPU inference works with both formats. The existing GGML `.bin` models are GPU-compatible. Don't build a two-format system unless quantized GGUF models are specifically needed.
5. **Vulkan runtime DLL must be bundled** — `vulkan-1.dll` is not guaranteed on all user machines. Must include in installer. CUDA DLLs are even larger (~500MB+).

## Implications for Roadmap

Based on research, suggested phase structure:

### Phase 1: Foundation — Build & Detection
**Rationale:** Must resolve the Windows build blocker before any GPU work. GPU detection has zero dependencies and informs all subsequent UI and engine decisions. The hardcoded Vulkan SDK path must be fixed for other developers.
**Delivers:** Clean Vulkan build on Windows; GPU detection module (`src/gpu/`); expanded `AppConfig` hardware_index; Cargo.toml updated with `vulkan` feature
**Addresses:** Vulkan GPU backend (table stakes); Auto GPU detection (table stakes)
**Avoids:** Pitfall 2 (Windows long path build), Pitfall 7 (hardcoded Vulkan SDK path), Pitfall 10 (build time explosion — address early with sccache)

### Phase 2: Engine Integration — GPU Transcription End-to-End
**Rationale:** GPU transcription must work before adding UI controls. Better to validate the GPU path with testing than add UI for a broken feature. Fail-fast fallback pattern is the core architectural contribution.
**Delivers:** Working GPU transcription with automatic CPU fallback; `GpuBackend` enum in LocalEngine; GPU init error handling and user notification; basic ModelResolver
**Uses:** whisper-rs `vulkan` feature; `sysinfo` for GPU detection; existing `TranscriptionEngine` trait
**Implements:** GpuDetector module; LocalEngine GPU path; ModelResolver (basic)
**Avoids:** Pitfall 1 (runtime vs compile-time confusion — only Auto/CPU), Pitfall 5 (silent fallback — explicitly notify user), Pitfall 9 (LTO issues — test release build early)

### Phase 3: UI & Settings — User-Facing GPU Controls
**Rationale:** Settings and status displays depend on detection and engine plumbing being in place. The UI exposes what already works internally.
**Delivers:** Hardware dropdown (Auto / CPU); GPU status display showing detected backend and device; fallback notification ("GPU failed — using CPU"); hardware_index persisted to SQLite
**Addresses:** GPU settings in UI (table stakes); GPU status display (differentiator)
**Avoids:** Pitfall 5 (silent fallback — now visible in UI)

### Phase 4: Model Enhancements — GGUF & Quantization
**Rationale:** GPU transcription already works with GGML models. GGUF quantized models are a performance optimization (less VRAM), not a prerequisite. This phase adds incremental value.
**Delivers:** GGUF format download support; quantized model variants (Q5_0); ModelResolver logic for format preference (GGUF for GPU, GGML for CPU); extended model_downloader
**Uses:** model_downloader (extended); ModelResolver (from Phase 2)
**Avoids:** Pitfall 3 (GGML/GGUF confusion — both formats supported, no forced migration)

### Phase 5: CUDA Support — Optimized NVIDIA Path
**Rationale:** Vulkan covers all GPU vendors including NVIDIA. CUDA is an optimization that provides ~2-5x faster inference on NVIDIA hardware, but comes with significant build and distribution complexity (CUDA Toolkit dependency, ~500MB DLL redistribution).
**Delivers:** Optional CUDA-enabled build variant; CUDA DLL bundling in installer; "Auto" mode preferring CUDA on NVIDIA hardware
**Uses:** whisper-rs `cuda` feature; CUDA Toolkit on build machine; CUDA redistributable DLLs
**Avoids:** Pitfall 8 (CUDA build explosion — isolated in separate build config)

### Phase Ordering Rationale

- **Detection → Engine → UI** is the correct order because GPU detection informs which options the UI can offer, and engine integration must be validated before adding UI controls for it.
- **GGUF models after engine** because GPU transcription already works with GGML. GGUF is an optimization, not a prerequisite.
- **CUDA last** because Vulkan covers all vendors. CUDA is a performance optimization, not a functional requirement.
- **Build fixes first** because the Windows long path issue (Pitfall 2) blocks all GPU development on Windows. It must be resolved before anything else.

### Research Flags

Phases likely needing deeper research during planning:
- **Phase 1:** Vulkan Windows build workaround — need to verify `TrackFileAccess=false` fix actually works for this project's MSVC setup; may need to patch whisper-rs-sys locally
- **Phase 2:** GPU fallback detection — need to investigate how to capture whisper.cpp log output to verify GPU was actually used (no safe API exists)
- **Phase 5:** CUDA DLL redistribution — need to determine exact DLL set and size for CUDA 12.x redist; may need NVIDIA licensing review

Phases with standard patterns (skip research-phase):
- **Phase 3:** UI dropdown/settings — standard Slint UI patterns, well-documented
- **Phase 4:** Model downloader extension — extending existing download logic, straightforward

## Confidence Assessment

| Area | Confidence | Notes |
|------|------------|-------|
| Stack | HIGH | whisper-rs feature flags verified in source code and crates.io; Vulkan SDK already installed on dev machine; build dependencies documented |
| Features | HIGH | whisper-rs API fully documented on docs.rs; feature flags confirmed; MVP scope well-defined with clear deferrals |
| Architecture | HIGH | Existing codebase analyzed; pattern verified (use_gpu bool already exists); only two new modules needed; anti-patterns clearly identified |
| Pitfalls | HIGH | Pitfalls verified against whisper-rs issue tracker, whisper.cpp docs, and Windows build testing; Windows long path issue has documented workaround |

**Overall confidence:** HIGH

### Gaps to Address

- **whisper-rs GPU log capture:** No safe API to verify which backend whisper.cpp actually used. Need to research `log_backend` feature or stderr capture during Phase 2 implementation.
- **GGUF whisper.cpp model availability:** whisper.cpp's official models are GGML format. Third-party GGUF whisper models exist but their compatibility with whisper.cpp GPU backends needs validation before Phase 4.
- **Vulkan long path workaround stability:** The `TrackFileAccess=false` fix comes from llama-cpp-sys-2, not whisper-rs. Need to verify it works locally and consider contributing upstream to whisper-rs on Codeberg.
- **CUDA redistributable package size:** Exact DLL set for CUDA 12.x redistribution needs measurement. Estimate is 200-500MB but this affects installer decisions for Phase 5.
- **Flash attention stability:** `flash_attn(true)` is available in whisper-rs API but needs testing with Vulkan backend to confirm it doesn't cause errors on all GPU drivers.

## Sources

### Primary (HIGH confidence)
- whisper-rs crates.io v0.16.0 — feature flags `vulkan`, `cuda`, `raw-api` verified
- whisper-rs docs.rs/0.16.0 — `WhisperContextParameters` API (`use_gpu`, `gpu_device`, `flash_attn`)
- whisper-rs GitHub/Codeberg source — build.rs verified showing CMake GPU flags
- whisper.cpp GitHub (ggml-org) — Vulkan and CUDA backend documentation
- whisper.cpp models README — GGML format confirmed as GPU-compatible
- Project codebase — `local.rs`, `config.rs`, `model_downloader.rs`, `.cargo/config.toml` analyzed

### Secondary (MEDIUM confidence)
- whisper-rs issue #252 — Windows MSVC long path build failure and workaround
- whisper-rs issue #160 — Missing GPU device enumeration API (not yet merged)
- Vulkan SDK runtime distribution — `vulkan-1.dll` bundling requirements
- ggml backend auto-selection behavior — CUDA preferred over Vulkan when both compiled
- Quantized GGUF model compatibility with whisper.cpp GPU backends

### Tertiary (LOW confidence)
- CUDA 12.x redistributable DLL set — exact files and sizes need verification
- Flash attention behavior on Vulkan backend — needs runtime testing
- Progress callback granularity differences between CPU and GPU modes — needs empirical testing
- `TrackFileAccess=false` workaround effectiveness for this specific project — needs local verification

---
*Research completed: 2026-04-09*
*Ready for roadmap: yes*