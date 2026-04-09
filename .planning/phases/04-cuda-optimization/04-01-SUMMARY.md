---
phase: 04-cuda-optimization
plan: 01
subsystem: transcription
tags: [cuda, gpu, whisper-rs, fallback]
dependency_graph:
  requires: []
  provides: []
  affects: [transcription, cargo]
tech_stack:
  added: []
  patterns: []
key_files:
  created: []
  modified:
    - Cargo.toml
    - src/transcription/local.rs
decisions: []
metrics:
  duration: ""
  completed: "2026-04-09"
---

# Phase 4 Plan 1: CUDA Optimization Summary

## One-liner

**Plan blocked: CUDA Toolkit not installed on build environment — whisper-rs cuda feature requires CUDA_PATH at build time**

## Plan Status: INCOMPLETE

This plan could not be completed due to an **environmental blocker**: CUDA Toolkit is not installed on this build machine.

### Blocker Details

**Error encountered:**
```
error: failed to run custom build command for `whisper-rs-sys v0.15.0`
Caused by:
  process didn't exit successfully: 
`C:\target\gravador\release\build\whisper-rs-sys-96ba803b7ebb317d\build-script-build` (exit code: 101)
  --- stderr
  thread 'main' (22600) panicked at 
C:\Users\amsilvestre\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\whisper-rs-sys-0.15.0\build.rs:59:69:
  called `Result::unwrap()` on an `Err` value: NotPresent
```

**Root cause:** The `whisper-rs-sys` crate's build.rs requires `CUDA_PATH` environment variable to be set when the `cuda` feature is enabled. CUDA Toolkit is not installed on this machine.

**Research confirmed:** The CUDA feature for whisper-rs is a **build-time dependency**, not a runtime one. You cannot compile with `cuda` feature without CUDA Toolkit installed.

## What Was Attempted

### Task 1: Enable CUDA feature flag alongside Vulkan in Cargo.toml

**Status:** FAILED (environmental blocker)

**Action taken:** Modified `Cargo.toml` to change:
```toml
gpu = ["whisper-rs/vulkan"]
```
to:
```toml
gpu = ["whisper-rs/vulkan", "whisper-rs/cuda"]
```

**Verification:** `cargo check --release` failed with build error for `whisper-rs-sys`

**Reverted:** Yes - `Cargo.toml` restored to original state (vulkan-only)

### Task 2: Implement three-tier fallback (CUDA -> Vulkan -> CPU) in LocalEngine

**Status:** NOT ATTEMPTED (blocked by Task 1)

**Reason:** Cannot implement code that uses CUDA feature when the feature cannot compile

## Deviation Documentation

### Auto-fix Attempts

**Rule 3 (Auto-fix blocking issues) applied:** Attempted to investigate CUDA availability on the system.

- **Finding:** CUDA Toolkit not installed at any standard location
- **Checking:** Searched C:\ for nvcc.exe, checked CUDA_PATH env var, checked PATH entries
- **Result:** No CUDA installation found - this is a hard blocker

## Requirements Not Met

| Requirement | Status | Notes |
|-------------|--------|-------|
| BUILD-03 (Enable cuda feature flag) | ❌ BLOCKED | CUDA Toolkit required |
| GPU-02 (Use CUDA for NVIDIA) | ❌ BLOCKED | CUDA Toolkit required |

## Truths NOT Established

- [ ] "Project compiles on Windows with whisper-rs cuda feature flag enabled alongside vulkan"
- [ ] "When NVIDIA GPU is detected and CUDA is available, transcription uses the CUDA backend"
- [ ] "If CUDA initialization fails, transcription falls back to Vulkan, then to CPU (three-tier fallback)"

## Artifacts NOT Produced

| Artifact | Status |
|----------|--------|
| Cargo.toml with `whisper-rs/cuda` | ❌ Not created |
| local.rs with three-tier fallback | ❌ Not created |

## Resolution Path

To complete this plan, ONE of the following is required:

### Option 1: Install CUDA Toolkit (Recommended for full support)

1. Download and install **NVIDIA CUDA Toolkit 11.x or later** from: https://developer.nvidia.com/cuda-downloads
2. Set `CUDA_PATH` environment variable to the installation directory (e.g., `C:\Program Files\NVIDIA GPU Computing Toolkit\CUDA\v11.8`)
3. Re-run this plan

### Option 2: Complete on CUDA-capable build machine

Transfer this plan to a Windows machine that has:
- NVIDIA GPU
- CUDA Toolkit installed
- `CUDA_PATH` environment variable set

### Option 3: Defer CUDA support (Accept vulkan-only)

If CUDA acceleration is not critical for the current milestone:
- Close this plan as "Deferred - awaiting CUDA environment"
- Continue with Vulkan-only GPU support (already working)
- Revisit CUDA when build environment is available

## Self-Check

- [x] Summary created with accurate blocker documentation
- [ ] All tasks committed - NO TASKS COMPLETED
- [x] Blocker clearly documented

## Threat Flags

No threat flags - no code was modified due to build failure.

---
*Generated: 2026-04-09T17:02:00Z*
