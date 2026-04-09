---
phase: 01-build-foundation-gpu-detection
verified: 2026-04-09T19:30:00Z
status: human_needed
score: 6/6 must-haves verified
overrides_applied: 0
---

# Phase 01: Build Foundation & GPU Detection Verification Report

**Phase Goal:** The project compiles with Vulkan support and can detect available GPU hardware at startup
**Verified:** 2026-04-09T19:30:00Z
**Status:** human_needed
**Re-verification:** No — initial verification

## Goal Achievement

### Observable Truths

| # | Truth | Status | Evidence |
|---|-------|--------|----------|
| 1 | Project compiles on Windows MSVC with whisper-rs `vulkan` feature flag enabled without long path errors | ✓ VERIFIED | `cargo check --release` passes (1 warning: unused field). `--no-default-features` also passes for CPU-only. Cargo.toml has `gpu = ["whisper-rs/vulkan"]`; .cargo/config.toml has short target-dir `C:\target\gravador`; app.manifest has `longPathAware=true`; build.rs embeds manifest |
| 2 | App detects available GPU hardware (vendor, device name, VRAM) at startup and logs it | ✓ VERIFIED | `src/main.rs:16-17` calls `gpu::detect_gpu_info()` and logs via `eprintln!`. `detect_gpu_info()` queries WMI for GPU name/vendor/VRAM, checks Vulkan DLL, checks CUDA via nvidia-smi. Returns structured `GpuInfo` |
| 3 | App starts successfully whether or not a GPU is present — detection never crashes | ✓ VERIFIED | All detection functions use `Result`/`Option` patterns with safe defaults. `GpuInfo::default()` returns `vulkan_available: false, cuda_available: false, recommended_backend: Cpu`. 7 unit tests pass (including `test_detect_gpu_info_never_panics`, `test_vulkan_check_does_not_panic`, `test_cuda_check_does_not_panic`) |
| 4 | Inno Setup installer includes vulkan-1.dll so end users have Vulkan runtime | ✓ VERIFIED | `installer.iss:41` has `Source: "libs\vulkan-1.dll"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist`. `libs/README.md` documents DLL source. `.gitignore` has `libs/*.dll` |
| 5 | Settings dropdown shows 'Auto' and 'CPU' when GPU detected, 'CPU' only when no GPU | ✓ VERIFIED | `ui/settings.slint:107` — `model: root.gpu-available ? ["Auto", "CPU"] : ["CPU"]`. Default `hardware-options: ["Auto", "CPU"]` (line 22). GPU status text shown conditionally (lines 112-123) |
| 6 | hardware_index config semantics changed: 0=Auto, 1=CPU (was 0=CPU, 1=GPU) | ✓ VERIFIED | `src/config.rs:61-86` has migration logic with `hardware_scheme` key guard. `src/ui_bridge.rs:92-97` forces hardware_index to 1 (CPU-only) when no GPU detected. `src/ui_bridge.rs:404` — `use_gpu = hardware_index == 0 && gpu_info.has_gpu()`. Comment documents new semantics at lines 92, 402-403, 640 |

**Score:** 6/6 truths verified

### Required Artifacts

| Artifact | Expected | Status | Details |
|----------|----------|--------|---------|
| `Cargo.toml` | Feature gate for Vulkan | ✓ VERIFIED | Has `[features] default=["gpu"]` and `gpu=["whisper-rs/vulkan"]` plus `windows-targets` dependency for FFI |
| `src/gpu/mod.rs` | GpuBackend enum and GpuInfo struct | ✓ VERIFIED | 56 lines. `GpuBackend { Auto, Cpu }`, `GpuInfo` with all 6 fields, `has_gpu()`, `status_text()`, `Default` impl |
| `src/gpu/detector.rs` | detect_gpu_info function | ✓ VERIFIED | 340 lines. `detect_gpu_info()`, `detect_via_wmi()`, `is_vulkan_available()`, `is_cuda_available()`. 7 unit tests + 1 manual test |
| `src/main.rs` | mod gpu declaration + detection call | ✓ VERIFIED | Line 6: `mod gpu;`. Lines 16-17: `let gpu_info = gpu::detect_gpu_info();` and `eprintln!`. Line 23: passes GpuInfo to `ui_bridge::setup()` |
| `src/ui_bridge.rs` | GpuInfo in AppState, removed detect_gpu_available | ✓ VERIFIED | Line 55: `gpu_info: crate::gpu::GpuInfo` in AppState. Line 66: `gpu_info` param in setup(). Lines 93-104: hardware_index logic + gpu properties. Old `detect_gpu_available()` function removed (grep confirms no matches) |
| `src/config.rs` | hardware_index migration | ✓ VERIFIED | Lines 61-86: migration from old (0=CPU/1=GPU) to new (0=Auto/1=CPU) with `hardware_scheme` guard |
| `ui/settings.slint` | Auto/CPU dropdown + GPU status text | ✓ VERIFIED | Line 22: `hardware-options: ["Auto", "CPU"]`. Lines 106-123: conditional ComboBox model +gpu-status-text display |
| `ui/main.slint` | gpu-available and gpu-status-text properties | ✓ VERIFIED | Lines 102-103: properties declared. Lines 287-288: passed to SettingsPanel |
| `installer.iss` | vulkan-1.dll entry | ✓ VERIFIED | Line 41: `Source: "libs\vulkan-1.dll"` with `skipifsourcedoesntexist` flag |
| `.cargo/config.toml` | Short target-dir + VULKAN_SDK | ✓ VERIFIED | Line 7: `target-dir = "C:\\target\\gravador"`. Line 16: `VULKAN_SDK` with `force = false` |
| `app.manifest` | longPathAware=true | ✓ VERIFIED | Full XML manifest with `longPathAware` set to `true` |
| `.github/workflows/build-installer.yml` | --no-default-features for CI | ✓ VERIFIED | Line 24: `cargo build --release --no-default-features` |

### Key Link Verification

| From | To | Via | Status | Details |
|------|----|-----|--------|---------|
| `Cargo.toml` | whisper-rs/vulkan feature | Feature dependency `gpu = ["whisper-rs/vulkan"]` | ✓ WIRED | Feature flag enables Vulkan backend in whisper-rs |
| `src/gpu/detector.rs` | Win32_VideoController WMI | PowerShell subprocess `Get-CimInstance` | ✓ WIRED | `detect_via_wmi()` uses `-NoProfile -NonInteractive` flags, parses JSON via serde |
| `src/gpu/detector.rs` | vulkan-1.dll | `LoadLibraryExA` FFI with `LOAD_LIBRARY_SEARCH_SYSTEM32` | ✓ WIRED | Secure DLL probing (threat model T-01-01 mitigated). Immediately `FreeLibrary` after probe |
| `src/main.rs` | `src/gpu/detector.rs` | `gpu::detect_gpu_info()` call | ✓ WIRED | Called at line 16, result stored in local var, passed to `ui_bridge::setup()` |
| `src/ui_bridge.rs` | `src/gpu/mod.rs` | `GpuInfo` struct in AppState | ✓ WIRED | `gpu_info: crate::gpu::GpuInfo` field in AppState, `.has_gpu()` and `.status_text()` both called |
| `ui/settings.slint` | `src/ui_bridge.rs` | hardware-options + gpu-available + gpu-status-text properties | ✓ WIRED | Properties flow: ui_bridge sets → AppWindow properties → SettingsPanel binding. Conditional rendering for GPU status |
| `src/config.rs` | SQLite | hardware_index save/load with migration | ✓ WIRED | `hardware_scheme` key prevents double-migration. Old values correctly mapped |

### Data-Flow Trace (Level 4)

| Artifact | Data Variable | Source | Produces Real Data | Status |
|----------|---------------|--------|-------------------|--------|
| `src/main.rs` | `gpu_info` | `gpu::detect_gpu_info()` (WMI + DLL probe + nvidia-smi) | Yes — real system queries | ✓ FLOWING |
| `src/ui_bridge.rs` | `gpu_info.has_gpu()` → `app.set_gpu_available()` | Derived from detection results | Yes — determines hardware dropdown options | ✓ FLOWING |
| `src/ui_bridge.rs` | `gpu_info.status_text()` → `app.set_gpu_status_text()` | `GpuInfo.status_text()` method formats detection | Yes — formatted string passed to UI | ✓ FLOWING |
| `src/ui_bridge.rs` | `use_gpu` for transcription | `hardware_index == 0 && gpu_info.has_gpu()` | Yes — combines user preference + detection | ✓ FLOWING |

### Behavioral Spot-Checks

| Behavior | Command | Result | Status |
|----------|---------|--------|--------|
| Build compiles with Vulkan (default features) | `cargo check --release` | Finished successfully (1 warning: `driver_version` field unused) | ✓ PASS |
| Build compiles CPU-only | `cargo check --release --no-default-features` | Finished successfully | ✓ PASS |
| GPU module unit tests pass | `cargo test gpu` | 7 passed, 0 failed, 1 ignored (manual WMI test) | ✓ PASS |

### Requirements Coverage

| Requirement | Source Plan | Description | Status | Evidence |
|-------------|------------|-------------|--------|----------|
| BUILD-01 | 01-01 | Fix Windows MSVC long path build blocker | ✓ SATISFIED | Short target-dir in .cargo/config.toml, app.manifest with longPathAware, build.rs embeds manifest |
| BUILD-02 | 01-01 | Enable vulkan feature flag in whisper-rs | ✓ SATISFIED | Cargo.toml `[features] default=["gpu"], gpu=["whisper-rs/vulkan"]`. CI uses `--no-default-features` |
| BUILD-04 | 01-02 | Bundle vulkan-1.dll in Inno Setup installer | ✓ SATISFIED | installer.iss line 41. libs/README.md documents source. skipifsourcedoesntexist flag handles dev builds |
| GPU-03 | 01-01, 01-02 | App automatically detects available GPU at startup | ✓ SATISFIED | `gpu::detect_gpu_info()` called in main.rs. WMI + Vulkan DLL + CUDA detection. GpuInfo struct with all fields propagated to UI |

No orphaned requirements found — all REQUIREMENTS.md phase 1 IDs are covered by plan requirements.

### Anti-Patterns Found

| File | Line | Pattern | Severity | Impact |
|------|------|---------|----------|--------|
| `src/gpu/detector.rs` | 13 | `driver_version` field never read (compiler warning) | ℹ️ Info | Field parsed from WMI but unused in current code. Not a stub — data flows through struct correctly, just not rendered in UI. Low priority for cleanup |
| `src/transcription/cloud.rs` | 45 | `TODO: implementar split de arquivo para arquivos grandes` | ℹ️ Info | Pre-existing TODO, not from this phase. Not related to GPU detection |

No blocking or warning-level anti-patterns found. The unused `driver_version` field is a minor style issue, not a functional gap.

### Human Verification Required

### 1. Visual Verification of Settings UI

**Test:** Launch the app on a machine with a GPU, navigate to Settings, verify the Hardware dropdown shows "Auto" and "CPU" options, and that the GPU name appears below in green text.
**Expected:** Hardware dropdown shows ["Auto", "CPU"] when GPU detected. GPU status text shows e.g. "GPU: AMD Radeon RX 570 (Vulkan)" in green. When no GPU, dropdown shows ["CPU"] only and "Nenhuma GPU detectada. Usando CPU." in gray.
**Why human:** Slint UI rendering cannot be verified programmatically — need to visually confirm layout, conditional rendering, and color styling.

### 2. GPU Detection Accuracy on Real Hardware

**Test:** Run the app on a machine with a GPU. Check the console output (stderr) for the GPU detection log line.
**Expected:** Log line like `[GPU Detection] GPU: {name} ({vulkan/cuda}) | Vulkan: true | CUDA: {true/false} | Backend: Auto`. Verify that the GPU name, VRAM, and Vulkan/CUDA availability match the actual hardware.
**Why human:** PowerShell WMI queries, Vulkan DLL probing, and nvidia-smi execution depend on real system state. Automated tests only verify safe defaults, not actual detection accuracy.

### 3. Config Migration from Old Semantics

**Test:** On an existing installation with `hardware_index = 0` (old: CPU) or `hardware_index = 1` (old: GPU) in the SQLite database, launch the app and check that the value is migrated correctly.
**Expected:** Old `hardware_index = 0` (CPU) → new `hardware_index = 1` (CPU-only). Old `hardware_index = 1` (GPU) → new `hardware_index = 0` (Auto). `hardware_scheme = "2"` key written to prevent re-migration.
**Why human:** Requires an existing SQLite database with old config values, which cannot be reliably simulated in a unit test.

### Gaps Summary

**No gaps found.** All 6 must-have truths are verified, all artifacts pass existence/substance/wiring checks at all four levels, all requirements are satisfied, and behavioral spot-checks pass. The only remaining verification items require human interaction with the running application — specifically visual UI confirmation, real-hardware detection testing, and config migration testing.

The phase goal is achieved: **The project compiles with Vulkan support and can detect available GPU hardware at startup.**

---

_Verified: 2026-04-09T19:30:00Z_
_Verifier: the agent (gsd-verifier)_