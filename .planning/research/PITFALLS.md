# Domain Pitfalls

**Domain:** Adding Vulkan + CUDA GPU acceleration to a Rust desktop Meeting Recorder (whisper-rs / whisper.cpp)
**Researched:** 2026-04-09
**Overall confidence:** HIGH (based on official whisper-rs docs, whisper.cpp README, issue trackers, and codebase analysis)

---

## Critical Pitfalls

Mistakes that cause rewrites, broken builds, or user-visible failures.

### Pitfall 1: Compile-Time Feature Flags ≠ Runtime GPU Selection

**What goes wrong:** The project's `LocalEngine` currently uses `use_gpu: bool` (line 8 of `local.rs`) and `config.hardware_index: i32` (0=CPU, 1=GPU) to toggle GPU at runtime. The assumption is that you can switch between Vulkan, CUDA, and CPU backends by changing a setting in the UI at runtime. **This is impossible with the current whisper-rs architecture.**

**Why it happens:** Cargo features (`vulkan`, `cuda`) in whisper-rs are **compile-time toggles**, not runtime switches. When you compile with `whisper-rs = { version = "0.16", features = ["vulkan"] }`, the Vulkan backend is baked into the binary. The `use_gpu` flag on `WhisperContextParameters` only controls whether whisper.cpp tries to use a GPU at all — it does NOT select which GPU backend (Vulkan vs CUDA) to use. The backend is determined by what was compiled in.

**Consequences:**
- If only `vulkan` feature is enabled, `use_gpu=true` will attempt Vulkan — if the machine has no Vulkan-capable GPU, it silently falls back to CPU.
- If both `vulkan` and `cuda` features are enabled, CUDA takes priority (per whisper.cpp's build system: `GGML_CUDA=1` supersedes `GGML_VULKAN=1`). There is no runtime API to choose between them.
- A "Select Vulkan / CUDA / CPU" dropdown in settings would be **misleading** — the selection can't actually change the backend at runtime.

**Prevention:**
- Decide early: either build **separate binaries** (one with Vulkan, one with CUDA, one CPU-only) or build a **single binary with Vulkan only** (cross-vendor: AMD, Intel, NVIDIA all support Vulkan).
- If a single binary with backend choice is required, implement an **auto-detection flow**: compile with both `vulkan` and `cuda` features, and at runtime, detect which GPU is present (via Vulkan instance enumeration / CUDA device count), then use `ggml_backend_vk_get_device_count` / CUDA equivalents. This requires upstream whisper-rs bindings that don't fully exist yet (see Pitfall 6).
- **Recommended approach for this project:** Build with `vulkan` feature only. Vulkan works on AMD, Intel, AND NVIDIA GPUs. This gives maximum compatibility from a single binary. CUDA can be considered for a separate "NVIDIA-optimized" build later.

**Detection:** If you find yourself designing a settings UI with "Vulkan / CUDA / CPU" radio buttons before verifying runtime switching is possible, you've hit this pitfall.

**Phase:** Phase 1 (architecture design) — must be resolved before coding GPU support.

---

### Pitfall 2: Windows MSVC Long Path Build Failure with Vulkan

**What goes wrong:** Building whisper-rs with the `vulkan` feature on Windows (MSVC toolchain) fails with `error FTK1011: could not create the new file tracking log file` due to paths exceeding 260 characters during the CMake/Vulkan shader compilation step.

**Why it happens:** The Vulkan shader compilation in whisper.cpp's build generates deeply nested paths under `target/debug/build/whisper-rs-sys-{hash}/out/build/ggml/src/ggml-vulkan/vulkan-shaders-gen-prefix/src/vulkan-shaders-gen-build/CMakeFiles/...` that hit the Windows MAX_PATH limit.

**Consequences:** The build simply fails. No workaround exists within the standard MSVC build pipeline. This blocks all development on Windows until resolved.

**Prevention:**
- Apply the workaround documented in whisper-rs issue #252: set `TrackFileAccess=false` and add `/FS` flag in the build configuration.
- Alternatively, move the project directory closer to the drive root (e.g., `C:\dev\GravadorDeReunioes\` instead of `C:\Users\amsilvestre\Documents\05 - Desenvolvimento\GravadorDeReunioes\`).
- Enable Windows long path support system-wide via registry (`HKLM\SYSTEM\CurrentControlSet\Control\FileSystem\LongPathsEnabled = 1`).
- Maintain a patched version of `whisper-rs-sys/build.rs` with the TrackFileAccess workaround (or contribute the fix upstream to Codeberg).

**Detection:** Build fails with `FTK1011` error mentioning long paths in `whisper-rs-sys` build directory. First Windows build attempt with `vulkan` feature.

**Phase:** Phase 1 (first Vulkan build) — must be resolved before any GPU work proceeds on Windows.

---

### Pitfall 3: GGML vs GGUF Model Format Confusion

**What goes wrong:** The current `model_downloader.rs` downloads GGML format models (`ggml-{name}.bin`) from `https://huggingface.co/ggerganov/whisper.cpp/resolve/main/`. The project documentation says "GGUF for GPU, GGML for CPU" — but **whisper.cpp's GPU backends (Vulkan, CUDA) work with both GGML and GGUF format models**. The old GGML format IS still supported for GPU inference.

**Why it happens:** The project's PROJECT.md states "GGUF is the modern format used by llama.cpp/whisper.cpp for GPU inference with Vulkan and CUDA backends" — this is misleading. GGUF is the modern format for the broader ggml ecosystem, but whisper.cpp's own pre-converted models (on HuggingFace) are still in GGML format (.bin files) and work with GPU backends. GGUF format is more commonly used by llama.cpp-based tools.

**Consequences:**
- Unnecessarily downloading different model formats doubles storage and download complexity.
- GGUF models from third-party sources may have compatibility issues with whisper.cpp if they were converted for llama.cpp, not whisper.cpp.
- The model downloader needs careful format selection logic.

**Prevention:**
- **Use the same GGML models for both CPU and GPU inference.** The `ggerganov/whisper.cpp` HuggingFace models work for both.
- If you want GGUF models (for quantization benefits), whisper.cpp can load them too — but ensure they're whisper.cpp-compatible GGUF, not llama.cpp GGUF.
- Don't create a two-format system unless there's a clear reason (e.g., quantized models are only available in GGUF format).

**Detection:** If you find yourself building two download paths (one for GGML, one for GGUF), stop and verify that GGML models don't work with GPU first.

**Phase:** Phase 1 (model management) — affects model downloader design.

---

### Pitfall 4: Vulkan Runtime DLL Distribution

**What goes wrong:** The app builds successfully with Vulkan on the developer's machine, but fails to launch on end-user machines because `vulkan-1.dll` is not present.

**Why it happens:** Vulkan SDK must be installed at build time (project already has `VULKAN_SDK` in `.cargo/config.toml` pointing to `C:\VulkanSDK\1.3.296.0`), but end users won't have the SDK. The Vulkan **loader** (`vulkan-1.dll`) must be present at runtime. It's NOT sufficient to just have a Vulkan-capable driver — you need the Vulkan loader DLL.

**Consequences:** App crashes on startup or whisper initialization fails with missing DLL errors on machines without Vulkan SDK installed.

**Prevention:**
- Ship `vulkan-1.dll` alongside the application executable. The Vulkan loader is redistributable and can be found at `%VULKAN_SDK%\Runtime\vulkan-1.dll`.
- Determine the minimum Vulkan SDK version needed and pin it.
- Include the Vulkan loader in the Inno Setup installer (`installer.iss`).
- For CUDA, ship `cublas64_*.dll`, `cudart64_*.dll` etc. — but these are large (~500MB+ for full CUDA runtime). Consider CUDA's "zlib" redistribution mechanism or require users to install CUDA runtime separately.

**Detection:** App works on developer's machine but fails on a clean Windows install. Missing DLL error messages.

**Phase:** Phase 2 (GPU integration, after basic Vulkan build works) — critical for distribution.

---

### Pitfall 5: Silent GPU-to-CPU Fallback Without User Notification

**What goes wrong:** When `use_gpu=true` is set but no compatible GPU is found (or the compiled backend doesn't match the available hardware), whisper.cpp **silently falls back to CPU** without any error or warning. The user selects "GPU" in settings, sees no error, but gets CPU-level performance.

**Why it happens:** whisper.cpp's GPU initialization is best-effort. If Vulkan initialization fails (no compatible GPU, driver issues), it just uses CPU. The `WhisperContext::new_with_params` call succeeds regardless. There is no API in whisper-rs to query whether GPU was actually used.

**Consequences:**
- Users with AMD/Intel GPUs select "GPU" mode but get CPU performance — they think GPU acceleration is broken.
- No way to report to the user what actually happened.
- Hard to debug: is the GPU working? Is it falling back silently?

**Prevention:**
- After context creation, check whisper.cpp's system_info log output which includes GPU flags (it prints `VULKAN = 1` etc. to stderr).
- Use `log_backend` or `tracing_backend` feature in whisper-rs to capture these log messages into Rust's logging framework.
- Implement a **GPU detection step** before transcription starts:
  1. Try creating a WhisperContext with `use_gpu=true`
  2. Capture the log output to verify GPU was actually initialized
  3. If GPU init failed, inform the user and offer CPU fallback
- Display the detected GPU backend in the UI status bar or settings panel.

**Detection:** GPU transcription speed matches CPU speed; no "Vulkan" or "CUDA" in whisper.cpp log output; user confusion about performance.

**Phase:** Phase 2 (after GPU integration) — essential for UX.

---

## Moderate Pitfalls

### Pitfall 6: No GPU Device Enumeration API in whisper-rs

**What goes wrong:** You want to show users which GPUs are available (e.g., "AMD Radeon RX 6800 — Vulkan") and let them pick one. But whisper-rs doesn't expose `ggml_backend_vk_get_device_count`, `ggml_backend_vk_get_device_description`, or CUDA equivalents as safe Rust APIs.

**Why it happens:** These C API functions exist in whisper.cpp but haven't been fully wrapped in whisper-rs yet. Issue #160 on the whisper-rs Codeberg tracker proposes adding them, and someone implemented Vulkan device enumeration, but it's not merged.

**Prevention:**
- Use `whisper-rs`'s `raw-api` feature to call the C functions directly via `whisper_rs_sys`.
- Monitor the Codeberg issue tracker for when official bindings land.
- For now, implement GPU detection outside of whisper-rs using platform-specific methods (Vulkan instance enumeration via `ash` crate, CUDA runtime via `cudarc` crate).
- The `gpu_device` field on `WhisperContextParameters` lets you select a device by index, but you can't enumerate available devices through the safe API yet.

**Phase:** Phase 2 (GPU backend selection in settings).

---

### Pitfall 7: Hardcoded Vulkan SDK Path in Build Config

**What goes wrong:** The project has `VULKAN_SDK = "C:\\VulkanSDK\\1.3.296.0"` hardcoded in `.cargo/config.toml`. This path only works on the developer's machine. Other developers or CI systems will have Vulkan SDK installed elsewhere.

**Why it happens:** The Slint Skia backend requires the Vulkan SDK at build time. This was set up as a developer-specific config without documenting the dependency.

**Prevention:**
- Use an environment variable reference instead of a hardcoded path: `VULKAN_SDK = "${env:VULKAN_SDK}"` or document that developers must set this.
- For the GPU acceleration feature, the Vulkan SDK is also needed at build time (for shader compilation during whisper-rs-sys build).
- Add a `SETUP.md` or build instructions section explaining the Vulkan SDK requirement.
- Consider using a `build.rs` script that checks for Vulkan SDK and provides clear error messages if missing.

**Phase:** Phase 1 (before any GPU work).

---

### Pitfall 8: CUDA Build Dependency Explosion on Windows

**What goes wrong:** Adding CUDA support requires the CUDA Toolkit (~3GB installed) on the build machine, plus MSVC toolchain configuration including `clang` and specific `LIBCLANG_PATH` settings. The existing BUILDING.md for whisper-rs documents these steps. But CUDA DLLs are also large at runtime (~500MB+ for full redistribution).

**Why it happens:** CUDA compilation requires the full nvcc compiler, which wraps MSVC's cl.exe. The bindgen step needs `LIBCLANG_PATH` set correctly. Runtime requires CUDA runtime DLLs that are not on most user machines.

**Consequences:**
- Build environment setup is complex and error-prone.
- Installer size balloons to 500MB+ if CUDA runtime is bundled.
- Users must install CUDA runtime separately if not bundled.

**Prevention:**
- **Recommendation: Defer CUDA support.** Vulkan works on NVIDIA GPUs too. Start with Vulkan-only support.
- If CUDA is needed later, consider distributing CUDA DLLs via NVIDIA's CUDA Minimal Redistribution, or requiring CUDA runtime as a separate install.
- Use a separate build configuration for CUDA builds (different Cargo features).
- Don't try to support both CUDA and Vulkan in a single binary unless you have a compelling reason (Vulkan alone covers NVIDIA, AMD, and Intel).

**Phase:** Phase 3+ (CUDA support, after Vulkan is working).

---

### Pitfall 9: Release Profile LTO + GPU Native Libraries

**What goes wrong:** The project's `Cargo.toml` has `lto = true` and `strip = true` in the release profile. LTO (Link-Time Optimization) with statically-linked GPU native libraries (Vulkan shaders, CUDA kernels) can cause linking failures or produce broken binaries.

**Why it happens:** whisper-rs-sys compiles whisper.cpp as a static C library via cmake. When LTO tries to optimize across the Rust/C boundary, it can strip symbols that the GPU offload runtime expects, or fail during linking.

**Prevention:**
- Test release builds early with GPU features enabled.
- If LTO causes issues, consider `lto = "thin"` instead of `lto = true` for GPU builds.
- If `strip = true` removes needed symbols from the native library, switch to `strip = "debuginfo"` instead.
- These issues may not appear in debug builds (`dev` profile), only in release.

**Detection:** Release build fails with linker errors, or release binary crashes during GPU initialization while debug binary works fine.

**Phase:** Phase 2 (first release build with GPU support).

---

### Pitfall 10: Build Time Explosion with GPU Features

**What goes wrong:** Enabling `vulkan` or `cuda` features significantly increases build time because:
1. cmake must compile the entire whisper.cpp library with GPU backend support
2. Vulkan shader compilation generates and compiles hundreds of SPIR-V shaders
3. CUDA kernel compilation can take minutes

**Why it happens:** The whisper.cpp CMake build compiles Vulkan compute shaders for every supported operation. CUDA kernels are compiled per GPU architecture (sm_50, sm_60, etc.). This is in addition to the base whisper.cpp compilation.

**Consequences:**
- Developer iteration time increases from ~30s to ~5-10min for each clean build.
- This slows down the entire development cycle, not just GPU-related changes.
- CI build times will increase significantly.

**Prevention:**
- Use Cargo's incremental compilation — avoid `cargo clean` unnecessarily.
- Consider separating GPU builds from regular development: have a `Makefile` or script that builds with GPU features only when needed.
- Use `sccache` or `ccache` to cache C/C++ compilation outputs.
- In development, build without GPU features (CPU-only) for faster iteration. Only enable GPU features for testing and release builds.

**Phase:** Phase 1 (build setup) — affects developer experience throughout.

---

### Pitfall 11: whisper-rs Repository Migration to Codeberg

**What goes wrong:** The project references `whisper-rs = "0.16"` from crates.io, which still works. But the GitHub repository (github.com/tazz4843/whisper-rs) is **archived and read-only** since July 2025. All bug reports, issues, and contributions must go to Codeberg (codeberg.org/tazz4843/whisper-rs).

**Why it happens:** The maintainer migrated away from GitHub. If the project encounters bugs in whisper-rs that need upstream fixes, the PR must be submitted on Codeberg, not GitHub.

**Consequences:**
- Cannot submit issues or PRs on GitHub for whisper-rs bugs.
- The crates.io package is still maintained and updated (version 0.16.0 is current on Codeberg).
- Need to check Codeberg for issues and discussions, not GitHub.

**Prevention:**
- Be aware of the migration. Bookmark the Codeberg repo.
- If contributing fixes upstream (e.g., the TrackFileAccess Windows fix), submit to Codeberg.
- Monitor Codeberg issues for relevant bugs (e.g., GPU detection, build issues).

**Phase:** Ongoing — affects any interaction with whisper-rs.

---

## Minor Pitfalls

### Pitfall 12: Slint UI Thread Blocking During GPU Transcription

**What goes wrong:** The current `TranscriptionEngine::transcribe()` is a synchronous, blocking call. whisper-rs's `state.full()` blocks the current thread. When using GPU acceleration, if the UI runs on the same thread, it will freeze during transcription.

**Why it happens:** The existing code already has this problem with CPU transcription (`num_cpus::get() - 1` threads). But GPU transcription can take longer for initial setup (shader compilation, Vulkan context creation) and users expect UI responsiveness during this time.

**Prevention:**
- The current `on_progress` callback mechanism already provides some feedback, but doesn't solve thread blocking.
- Ensure GPU transcription runs on a background thread (likely already the case given the `Send + Sync` trait bounds on `TranscriptionEngine`).
- The `Slint` UI should remain responsive; verify that the transcription call doesn't happen on the UI thread.

**Phase:** Phase 2 (UX during GPU transcription).

---

### Pitfall 13: `VULKAN_SDK` Environment Variable Needed at Build AND Dev Time

**What goes wrong:** The `.cargo/config.toml` sets `VULKAN_SDK` for the Slint Skia backend. When adding whisper-rs with the `vulkan` feature, the same `VULKAN_SDK` variable is used by whisper-rs-sys's cmake build for finding Vulkan headers and libraries. But if the SDK version changes or isn't installed, builds fail.

**Why it happens:** The Vulkan SDK is needed for BOTH:
1. Slint's Skia rendering backend (already configured)
2. whisper-rs Vulkan shader compilation (new dependency)

**Prevention:**
- Verify the installed Vulkan SDK version matches what the project expects.
- Document the required Vulkan SDK version in build instructions.
- The SDK version in config.toml (`1.3.296.0`) is somewhat old — consider updating to latest stable.

**Phase:** Phase 1 (build setup).

---

### Pitfall 14: GPU Memory Management and Model Size

**What goes wrong:** The user selects a large model (e.g., `large-v3` at 2.9GB) and enables GPU transcription. The model doesn't fit in GPU VRAM, causing OOM errors or crashes.

**Why it happens:** Unlike CPU fallback (which uses system RAM), GPU VRAM is limited. An AMD RX 6600 has 8GB VRAM, integrated Intel GPUs share system memory, and older GPUs may have only 2-4GB.

**Prevention:**
- Detect available GPU memory before loading the model (use `ggml_backend_vk_get_device_memory` if available via raw API).
- Show a warning in the UI when the selected model size exceeds available VRAM.
- Consider model quantization (Q5_0) to reduce VRAM usage for GPU mode.
- For the `large` model on low-VRAM GPUs, automatically fall back to CPU or suggest a smaller model.

**Phase:** Phase 2 (model selection UX).

---

### Pitfall 15: Progress Callback Incompatibility Between CPU and GPU Modes

**What goes wrong:** The `progress_callback` in `FullParams` may behave differently (or not fire at all) during GPU transcription compared to CPU mode. The current code maps progress from 0.3 to 0.95. If GPU mode doesn't send progress callbacks, the UI appears stuck at 30%.

**Why it happens:** Progress callbacks in whisper.cpp are not guaranteed to be called at the same granularity for different backends. GPU offloading may batch more work, resulting in fewer progress updates.

**Prevention:**
- Test progress callback behavior with both CPU and GPU modes.
- If GPU mode provides fewer callbacks, implement an indeterminate progress state rather than a stuck progress bar.
- The progress mapping (0.3 to 0.95) should be adaptive, not linear.

**Phase:** Phase 2 (testing GPU transcription UX).

---

## Phase-Specific Warnings

| Phase Topic | Likely Pitfall | Mitigation |
|-------------|---------------|------------|
| Architecture design | Compile-time feature flags ≠ runtime selection (Pitfall 1) | Decide on single-binary Vulkan-only approach early |
| First Vulkan build | Windows long path failure (Pitfall 2) | Apply TrackFileAccess workaround, shorten paths |
| First Vulkan build | Build time explosion (Pitfall 10) | Use sccache, separate dev/release build configs |
| Model management | GGML/GGUF format confusion (Pitfall 3) | Use existing GGML models for GPU; don't dual-format |
| Distribution | Missing Vulkan DLL on user machines (Pitfall 4) | Bundle vulkan-1.dll in installer |
| GPU settings UI | Silent CPU fallback (Pitfall 5) | Capture and display whisper.cpp GPU init logs |
| GPU settings UI | No device enumeration API (Pitfall 6) | Use raw-api or external Vulkan detection |
| Release build | LTO + native library issues (Pitfall 9) | Test release build early, use thin LTO if needed |
| CUDA support | Build dependency explosion (Pitfall 8) | Defer CUDA; Vulkan covers all GPU vendors |
| Upstream bugs | Codeberg-only issues (Pitfall 11) | Submit PRs to Codeberg, not GitHub |

## Sources

- **whisper-rs Cargo.toml** (Codeberg): Feature flags `vulkan`, `cuda`, `_gpu` — compile-time only — [HIGH confidence]
- **whisper-rs WhisperContextParameters API** (docs.rs/0.16.0): `use_gpu: bool`, `gpu_device: c_int`, `flash_attn: bool` — runtime params, not backend selection — [HIGH confidence]
- **whisper-rs Issue #252**: Windows MSVC long path failure with Vulkan — FTK1011 error — [HIGH confidence, verified reproduction]
- **whisper-rs Issue #194**: Symbol conflicts when linking with llama-cpp-rs with Vulkan — [MEDIUM confidence, specific to multi-library conflict]
- **whisper-rs Issue #160**: Missing GPU device enumeration API — [HIGH confidence, confirmed not yet merged]
- **whisper.cpp README**: Vulkan and CUDA build instructions, model format documentation — [HIGH confidence, official documentation]
- **whisper.cpp models/README.md**: Still uses GGML format (.bin files) — [HIGH confidence]
- **Project codebase analysis**: `local.rs`, `config.rs`, `model_downloader.rs`, `.cargo/config.toml` — [HIGH confidence, direct observation]
- **Pitfall 2 workaround**: `TrackFileAccess=false` + `/FS` cflag from llama-cpp-sys-2 — [MEDIUM confidence, not yet merged into whisper-rs]