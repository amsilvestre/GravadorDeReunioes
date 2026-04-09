---
phase: 01-build-foundation-gpu-detection
plan: 02
subsystem: ui-integration
tags: [gpu, detection, settings, config, installer, vulkan]

# Dependency graph
requires:
  - phase: 01-build-foundation-gpu-detection
    provides: [gpu-module, GpuInfo struct, detect_gpu_info function, GpuBackend enum]
provides:
  - GPU detection wired into app startup and settings UI
  - hardware_index config migration (old 0=CPU/1=GPU → new 0=Auto/1=CPU)
  - Vulkan runtime DLL bundled in installer
  - GPU status text display in settings
affects: [transcription, ui, config, installer]

# Tech tracking
tech-stack:
  added: []
  patterns:
    - GpuInfo stored as immutable field in AppState (Arc<Mutex>)
    - Config versioning with hardware_scheme key to prevent double-migration
    - Conditional UI dropdown model based on gpu-available property
    - skipifsourcedoesntexist Inno Setup flag for optional runtime DLLs

key-files:
  created:
    - libs/README.md
  modified:
    - src/main.rs
    - src/ui_bridge.rs
    - src/config.rs
    - src/gpu/mod.rs
    - src/gpu/detector.rs
    - ui/settings.slint
    - ui/main.slint
    - installer.iss
    - .gitignore

key-decisions:
  - "hardware_index semantics: 0=Auto (GPU when available), 1=CPU-only — old 0=CPU/1=GPU values migrated via hardware_scheme key"
  - "GPU status text shows detected GPU name (e.g. 'GPU: AMD Radeon RX 570 (Vulkan)') instead of generic 'GPU available' message"
  - "vulkan-1.dll bundled with skipifsourcedoesntexist flag — installer doesn't fail if DLL missing during dev builds"

patterns-established:
  - "Config migration pattern: version key prevents double-migration, only runs once when key absent"
  - "GPU detection called once at startup, GpuInfo stored as immutable reference in AppState"
  - "use_gpu = (hardware_index == 0 && gpu_info.has_gpu()) — Auto mode checks both user preference and GPU detection"

requirements-completed:
  - GPU-03
  - BUILD-04

# Metrics
duration: 11min
completed: 2026-04-09T18:01:36Z
---

# Phase 01 Plan 02: GPU Detection Integration & Installer Summary

**GPU detection wired into app startup with Auto/CPU settings dropdown, config migration for hardware_index semantics, and Vulkan runtime DLL bundled in installer.**

## Performance

- **Duration:** 11 min
- **Started:** 2026-04-09T17:50:45Z
- **Completed:** 2026-04-09T18:01:36Z
- **Tasks:** 2
- **Files modified:** 10

## Accomplishments
- Replaced nvidia-smi detection with comprehensive GpuInfo (WMI + Vulkan + CUDA) at app startup
- Changed hardware_index semantics from 0=CPU/1=GPU to 0=Auto/1=CPU with safe config migration
- Settings UI now shows detected GPU name and "Auto/CPU" dropdown when GPU available, "CPU" only when not
- Vulkan runtime DLL bundled in Inno Setup installer with graceful fallback

## Task Commits

Each task was committed atomically:

1. **Task 1: Wire GPU detection into app startup, config, and settings UI** - `e29ca0d` (feat)
2. **Task 2: Bundle vulkan-1.dll in Inno Setup installer** - `a4ce482` (feat)

## Files Created/Modified
- `src/main.rs` — Added gpu::detect_gpu_info() call at startup, pass GpuInfo to ui_bridge::setup()
- `src/ui_bridge.rs` — Removed detect_gpu_available(), added GpuInfo to AppState, updated hardware_index logic, updated use_gpu for transcription
- `src/config.rs` — Added hardware_index migration (0=CPU→1=CPU, 1=GPU→0=Auto) with hardware_scheme version guard
- `src/gpu/mod.rs` — Added detect_gpu_info re-export, removed dead_code attributes
- `src/gpu/detector.rs` — Removed dead_code attributes, kept driver_version warning (pre-existing)
- `ui/settings.slint` — Changed hardware dropdown to Auto/CPU, added gpu-status-text property and status display
- `ui/main.slint` — Added gpu-status-text property, passed to SettingsPanel
- `installer.iss` — Added vulkan-1.dll in [Files] section with skipifsourcedoesntexist flag
- `.gitignore` — Added libs/*.dll entry
- `libs/README.md` — Documented vulkan-1.dll source and placement instructions

## Decisions Made
- Used hardware_scheme config key ("2") to prevent double-migration of hardware_index values — only migrates if key absent
- GPU status text uses GpuInfo.status_text() (e.g., "GPU: AMD Radeon RX 570 (Vulkan)") instead of generic "GPU disponivel" — shows actual detected hardware
- Used skipifsourcedoesntexist Inno Setup flag for vulkan-1.dll — installer doesn't fail during dev when DLL is absent
- Added libs/*.dll to .gitignore rather than committing the DLL binary — it's platform-specific and comes from Vulkan SDK

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] Added detect_gpu_info re-export in gpu/mod.rs**
- **Found during:** Task 1 — Build error `cannot find function detect_gpu_info in module gpu`
- **Issue:** Plan called `gpu::detect_gpu_info()` but the function was in `gpu::detector::detect_gpu_info()` without a re-export
- **Fix:** Added `pub use detector::detect_gpu_info;` to gpu/mod.rs
- **Files modified:** src/gpu/mod.rs
- **Verification:** cargo check --release passed
- **Committed in:** e29ca0d (Task 1 commit)

**2. [Rule 1 - Bug] Removed dead_code attributes from gpu module**
- **Found during:** Task 1 — After wiring GpuInfo into AppState, #[allow(dead_code)] annotations were no longer needed
- **Issue:** Dead code annotations were leftover from Plan 01 when GpuInfo wasn't yet imported by other modules
- **Fix:** Removed #[allow(dead_code)] from GpuBackend, GpuInfo, detect_gpu_info, and WmiGpuEntry
- **Files modified:** src/gpu/mod.rs, src/gpu/detector.rs
- **Verification:** cargo check --release passed
- **Committed in:** e29ca0d (Task 1 commit)

---

**Total deviations:** 2 auto-fixed (1 blocking, 1 bug)
**Impact on plan:** Both auto-fixes necessary for build correctness. No scope creep.

## Known Stubs

None. All data sources are wired through real detection logic.

## Threat Flags

No new threat surfaces beyond those in the plan's threat model. Implemented mitigations:
- T-01-02 (mitigate): vulkan-1.dll bundled from trusted Vulkan SDK source, documented in libs/README.md — ✅ implemented with skipifsourcedoesntexist flag
- T-01-03 (mitigate): hardware_scheme config key prevents double-migration — ✅ implemented
- T-01-04 (accept): GpuInfo stored as immutable field in Arc<Mutex<AppState>> — ✅ no modification after startup

## Next Phase Readiness
- GPU detection fully integrated into app lifecycle and settings UI
- Config migration handles existing users' hardware preferences
- Installer ready for Vulkan runtime DLL distribution
- Ready for Phase 02: GPU-accelerated transcription (using whisper-rs Vulkan backend)

---
## Self-Check: PASSED

- ✅ `src/main.rs` exists with `gpu::detect_gpu_info()` call and `ui_bridge::setup()` passing GpuInfo
- ✅ `src/ui_bridge.rs` has `detect_gpu_available()` removed, `GpuInfo` in AppState, `hardware_index` 0=Auto/1=CPU logic
- ✅ `src/config.rs` has hardware_index migration with `hardware_scheme` guard
- ✅ `src/gpu/mod.rs` has `pub use detector::detect_gpu_info` re-export
- ✅ `ui/settings.slint` has `gpu-status-text` property and Auto/CPU dropdown
- ✅ `ui/main.slint` has `gpu-status-text` property passed to SettingsPanel
- ✅ `installer.iss` contains `vulkan-1.dll` entry with `skipifsourcedoesntexist` flag
- ✅ `libs/README.md` exists with Vulkan SDK source documentation
- ✅ `.gitignore` has `libs/*.dll` entry
- ✅ Commit e29ca0d exists: `feat(01-02): wire GPU detection into app startup, config, and settings UI`
- ✅ Commit a4ce482 exists: `feat(01-02): bundle vulkan-1.dll in Inno Setup installer`
- ✅ `cargo check --release` passes with no errors
- ✅ All 7 unit tests pass (1 ignored — requires real PowerShell)

*Phase: 01-build-foundation-gpu-detection*
*Completed: 2026-04-09*