---
phase: 02-gpu-transcription-engine
plan: 01
subsystem: transcription
tags: [gpu, vulkan, flash-attention, fallback, whisper]
dependency_graph:
  requires: [01-01, 01-02]
  provides: [gpu-flash-attention, gpu-fallback-detection]
  affects: [local-transcription, ui-transcription-flow]
tech_stack:
  added:
    - Arc<AtomicBool> for thread-safe GPU fallback signaling
    - WhisperContextParameters.flash_attn() for GPU flash attention
  patterns:
    - GPU→CPU fallback with atomic flag notification
    - Conditional context creation based on use_gpu flag
key_files:
  created: []
  modified:
    - src/transcription/local.rs
    - src/ui_bridge.rs
decisions:
  - GPU fallback uses Arc<AtomicBool> for thread-safe signaling between transcription thread and UI
  - Flash attention enabled only on GPU path (use_gpu=true) — CPU path remains unchanged for backward compatibility
  - Fallback notification uses existing winrt-notification toast system
  - GPU/CPU status shown in "Carregando modelo" phase to give user early feedback
metrics:
  duration: 9m55s
  completed: "2026-04-09"
  tasks_completed: 2
  tests_added: 5
  tests_passed: 12
---

# Phase 02 Plan 01: GPU Flash Attention & Fallback Summary

Flash attention enabled for GPU inference with automatic CPU fallback when GPU context creation fails.

## Tasks Completed

| Task | Name | Commit | Key Files |
|------|------|--------|-----------|
| 1 | Add flash attention and GPU fallback detection to LocalEngine | 401997a | src/transcription/local.rs |
| 2 | Wire GPU fallback notification through UI transcription flow | 73580d5 | src/ui_bridge.rs |

## Key Changes

### Task 1: LocalEngine GPU Fallback & Flash Attention

- Added `gpu_fallback: Arc<AtomicBool>` field to `LocalEngine` struct for thread-safe fallback signaling
- Updated `LocalEngine::new()` signature to accept `gpu_fallback: Arc<AtomicBool>` as third parameter
- Implemented GPU fallback logic in `transcribe()`:
  - When `use_gpu=true`: Creates `WhisperContextParameters` with `use_gpu(true).flash_attn(true)`
  - If GPU context creation fails: Logs fallback, sets `gpu_fallback` flag to `true`, retries with `use_gpu(false)`
  - When `use_gpu=false`: Creates parameters with `use_gpu(false)` only (backward compatible)
- Added 5 unit tests covering: flag initialization, flag setting, CPU-only mode, GPU mode, thread-safe flag sharing

### Task 2: UI Notification & GPU/CPU Status

- Created `Arc<AtomicBool>` for `gpu_fallback` before `std::thread::spawn` in transcription callback
- Updated `LocalEngine::new()` call to pass `gpu_fallback.clone()`
- Changed "Carregando modelo..." status to show GPU/CPU: "Carregando modelo (GPU)..." or "Carregando modelo (CPU)..."
- Added toast notification on GPU fallback: "GPU indisponível — transcrição usou CPU"
- Backward compatible: CPU-only path shows "(CPU)" suffix, no fallback notification sent

## Threat Model Coverage

| Threat ID | Category | Disposition | Implementation |
|-----------|----------|-------------|----------------|
| T-02-01 | Denial of Service | Mitigated | GPU context failure falls back to CPU — app never crashes |
| T-02-02 | Information Disclosure | Accepted | Toast reveals GPU status to local user only |
| T-02-03 | Denial of Service | Accepted | Both GPU and CPU failure returns error (expected) |

## Deviations from Plan

None — plan executed exactly as written.

## Known Stubs

No stubs. All data paths are wired to real implementations.

## Self-Check: PASSED

- src/transcription/local.rs: FOUND
- src/ui_bridge.rs: FOUND
- .planning/phases/02-gpu-transcription-engine/02-01-SUMMARY.md: FOUND
- Commit 401997a: FOUND
- Commit 73580d5: FOUND