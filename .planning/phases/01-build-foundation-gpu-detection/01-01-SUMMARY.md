---
phase: 01-build-foundation-gpu-detection
plan: 01
subsystem: gpu-detection
tags: [build, vulkan, gpu, detection, windows]
dependency_graph:
  requires: []
  provides: [gpu-module, vulkan-build, gpu-detection]
  affects: [Cargo.toml, build.rs, .cargo/config.toml, src/gpu/, .github/workflows/build-installer.yml]
tech_stack:
  added:
    - windows-targets (Win32 FFI for LoadLibraryExA)
    - whisper-rs/vulkan feature gate
  patterns:
    - PowerShell subprocess for WMI GPU detection
    - Win32 LoadLibraryExA with LOAD_LIBRARY_SEARCH_SYSTEM32 for secure DLL probing
    - Feature-gated Vulkan compilation (default=on, CI=off)
key_files:
  created:
    - src/gpu/mod.rs
    - src/gpu/detector.rs
    - app.manifest
  modified:
    - Cargo.toml
    - .cargo/config.toml
    - build.rs
    - .github/workflows/build-installer.yml
    - src/main.rs
  deleted:
    - cmake-toolchain.cmake
decisions:
  - Short target-dir (C:\target\gravador) to bypass Windows MAX_PATH during whisper-rs-sys Vulkan build
  - Removed machine-specific cmake-toolchain.cmake in favor of portable target-dir approach
  - Feature gate uses default=["gpu"] so local builds include Vulkan, CI builds use --no-default-features
  - WMI detection uses -NoProfile -NonInteractive for minimal PowerShell overhead per threat model T-01-03
metrics:
  duration: 46m
  completed: 2026-04-09T17:46:32Z
  tasks: 2
  files_created: 3
  files_modified: 5
  files_deleted: 1
---

# Phase 01 Plan 01: Build Foundation & GPU Detection Summary

Vulkan build enabled via feature gate and short target-dir bypass; GPU detection module created with WMI, Vulkan DLL, and CUDA checks.

## Tasks Completed

| Task | Name | Commit | Files |
|------|------|--------|-------|
| 1 | Fix MSVC long path build blocker and enable Vulkan feature flag | b4f4e3f | Cargo.toml, .cargo/config.toml, build.rs, app.manifest, .github/workflows/build-installer.yml, cmake-toolchain.cmake |
| 2 | Create GPU detection module (src/gpu/) | 9bd6cbc | src/gpu/mod.rs, src/gpu/detector.rs, src/main.rs, Cargo.toml, Cargo.lock |

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 2 - Missing Critical Functionality] Added short target-dir to .cargo/config.toml**
- **Found during:** Task 1 — Vulkan build failed with `No CMAKE_C_COMPILER could be found` in vulkan-shaders-gen ExternalProject
- **Issue:** The plan's approach (app.manifest + registry key) only addresses runtime long paths, not build-time paths. The deeply nested CMake build directories in `target/release/build/whisper-rs-sys-*/out/build/ggml/src/ggml-vulkan/vulkan-shaders-gen-prefix/` exceed Windows MAX_PATH (even with LongPathsEnabled=1) causing MSVC/CMake compiler detection to fail.
- **Fix:** Added `[build] target-dir = "C:\\target\\gravador"` to `.cargo/config.toml` ensuring build artifacts go to a short path. Removed the machine-specific `cmake-toolchain.cmake` (which was a previous incomplete fix for the same issue).
- **Files modified:** `.cargo/config.toml`, removed `cmake-toolchain.cmake`
- **Commit:** b4f4e3f

**2. [Rule 1 - Bug] Fixed WmiGpuEntry missing Clone derive**
- **Found during:** Task 2 — Compilation error in `detect_via_wmi()` where `.clone()` was called on `&WmiGpuEntry`
- **Issue:** `WmiGpuEntry` derived `serde::Deserialize` and `Debug` but not `Clone`, which is needed when using `.unwrap_or(&entries[0]).clone()`.
- **Fix:** Added `Clone` to `#[derive(serde::Deserialize, Debug, Clone)]`
- **Files modified:** `src/gpu/detector.rs`
- **Commit:** 9bd6cbc

**3. [Rule 1 - Bug] Fixed test_wmi_parse_handles_invalid_json — single-object parsing**
- **Found during:** Task 2 — Unit test expected `serde_json::from_str::<Vec<WmiGpuEntry>>()` to parse a single JSON object
- **Issue:** PowerShell's `ConvertTo-Json` outputs a single object (not array) for one GPU, but the test was parsing without the normalization that `detect_via_wmi()` applies.
- **Fix:** Changed test to use JSON array format matching actual Vec deserialization, and tested the normalization logic separately.
- **Files modified:** `src/gpu/detector.rs`
- **Commit:** 9bd6cbc

## Key Results

- **Build works:** `cargo check --release` (with Vulkan) and `cargo check --release --no-default-features` (CPU-only) both compile successfully
- **GPU detection:** `detect_gpu_info()` returns structured `GpuInfo` with WMI-derived GPU name/vendor/VRAM, Vulkan DLL availability, and CUDA driver presence
- **Never panics:** All detection uses `Result`/`Option` patterns with safe defaults (fallible operations return `None` or `false`)
- **Security:** `LoadLibraryExA` with `LOAD_LIBRARY_SEARCH_SYSTEM32` prevents DLL search order hijacking (threat model T-01-01)
- **Test coverage:** 7 passing unit tests, 1 manual integration test (`#[ignore]`)

## Known Stubs

None. All data sources in `GpuInfo` are wired through real detection logic (WMI for GPU info, DLL probe for Vulkan, subprocess for CUDA).

## Threat Flags

No new threat surfaces beyond those in the plan's threat model. The implemented mitigations match:
- T-01-01 (mitigate): `LoadLibraryExA` with `LOAD_LIBRARY_SEARCH_SYSTEM32` — ✅ implemented
- T-01-03 (mitigate): PowerShell command is hardcoded with `-NoProfile -NonInteractive` — ✅ implemented

## Self-Check: PASSED

- ✅ `src/gpu/mod.rs` exists with `GpuBackend` enum and `GpuInfo` struct
- ✅ `src/gpu/detector.rs` exists with `detect_gpu_info()`, `detect_via_wmi()`, `is_vulkan_available()`, `is_cuda_available()`
- ✅ `app.manifest` exists with `longPathAware=true`
- ✅ `src/main.rs` has `mod gpu;` declaration
- ✅ `Cargo.toml` has `[features]` section with `default = ["gpu"]` and `gpu = ["whisper-rs/vulkan"]`
- ✅ `.cargo/config.toml` has `target-dir` and `VULKAN_SDK` with `{ value, force = false }`
- ✅ `.github/workflows/build-installer.yml` uses `--no-default-features`
- ✅ Commit b4f4e3f exists: `feat(01-01): enable Vulkan feature flag and fix MSVC long path build blocker`
- ✅ Commit 9bd6cbc exists: `feat(01-01): create GPU detection module with Vulkan/CUDA detection`