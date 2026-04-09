# Roadmap: AMS Gravador de Reuniões

## Overview

This roadmap adds GPU-accelerated Whisper transcription to an existing meeting recorder app. The journey starts by unblocking the Windows Vulkan build and detecting GPU hardware, then integrating Vulkan GPU inference with automatic CPU fallback, then adding user-facing settings controls, and finally adding CUDA as an optimized path for NVIDIA GPUs. Each phase delivers a coherent, verifiable capability — the app is always functional at phase boundaries.

## Phases

**Phase Numbering:**
- Integer phases (1, 2, 3): Planned milestone work
- Decimal phases (2.1, 2.2): Urgent insertions (marked with INSERTED)

Decimal phases appear between their surrounding integers in numeric order.

- [ ] **Phase 1: Build Foundation & GPU Detection** - Resolve Windows build blocker, enable Vulkan compilation, detect GPU hardware at startup
- [ ] **Phase 2: GPU Transcription Engine** - Vulkan GPU inference with automatic CPU fallback and flash attention
- [x] **Phase 3: Settings UI & Hardware Controls** - User-facing GPU configuration dropdown and status display (completed 2026-04-09)
- [ ] **Phase 4: CUDA Optimization** - NVIDIA-optimized CUDA inference path for faster transcription

## Phase Details

### Phase 1: Build Foundation & GPU Detection
**Goal**: The project compiles with Vulkan support and can detect available GPU hardware at startup
**Depends on**: Nothing (first phase)
**Requirements**: BUILD-01, BUILD-02, BUILD-04, GPU-03
**Success Criteria** (what must be TRUE):
  1. Project compiles on Windows MSVC with whisper-rs `vulkan` feature flag enabled without long path errors
  2. App detects available GPU hardware (vendor, device name, VRAM) at startup and logs it (e.g., "AMD Radeon RX 570 detected with 8192MB VRAM")
  3. App starts successfully whether or not a GPU is present — detection never crashes the app
  4. Inno Setup installer includes vulkan-1.dll so end users have the Vulkan runtime without manual installation
**Plans**: 2 plans

Plans:
- [x] 01-01: Fix MSVC long path build blocker & enable Vulkan feature flag, create GPU detection module
- [x] 01-02: Wire GPU detection into app startup, update settings UI to Auto/CPU, bundle vulkan-1.dll in installer

### Phase 2: GPU Transcription Engine
**Goal**: Transcriptions use Vulkan GPU acceleration when available, falling back to CPU gracefully when not
**Depends on**: Phase 1
**Requirements**: GPU-01, GPU-04, GPU-05
**Success Criteria** (what must be TRUE):
  1. User can transcribe an audio file using Vulkan GPU and receive correct text output matching CPU transcription quality
  2. When GPU initialization fails (missing driver, DLL, or VRAM exhaustion), transcription automatically falls back to CPU and the app informs the user
  3. Flash attention is enabled for GPU transcription, producing correct results on longer audio files
  4. CPU-only transcription continues to work identically to the existing behavior (backward compatible)
**Plans**: 1 plan

Plans:
- [x] 02-01: GPU inference with flash attention and CPU fallback

### Phase 3: Settings UI & Hardware Controls
**Goal**: Users can configure and monitor GPU acceleration from the settings UI
**Depends on**: Phase 2
**Requirements**: SETT-01, SETT-02
**Success Criteria** (what must be TRUE):
  1. User can select "Auto" (use GPU when available) or "CPU" (force CPU-only) from the hardware dropdown in settings
  2. Settings page displays the detected GPU name and active backend (e.g., "Using Vulkan — AMD Radeon RX 570" or "Using CPU — no GPU detected")
  3. The hardware preference persists across app restarts (saved to SQLite)
**Plans**: 1 plan
**UI hint**: yes

Plans:
- [x] 03-01-PLAN.md — Dynamic active backend status display in settings

### Phase 4: CUDA Optimization
**Goal**: NVIDIA GPU owners get faster CUDA-accelerated transcription as an optimized path
**Depends on**: Phase 2
**Requirements**: BUILD-03, GPU-02
**Success Criteria** (what must be TRUE):
  1. Project compiles on Windows with whisper-rs `cuda` feature flag enabled (alongside Vulkan)
  2. When "Auto" is selected and an NVIDIA GPU is detected, transcription uses the CUDA backend and produces correct output
  3. CUDA path falls back to Vulkan then CPU if CUDA initialization fails (graceful three-tier fallback: CUDA → Vulkan → CPU)
**Plans**: 1 plan

Plans:
- [x] 04-01-PLAN.md — Enable CUDA feature flag and implement three-tier fallback

## Progress

**Execution Order:**
Phases execute in numeric order: 1 → 2 → 3, Phase 4 can run after Phase 2

| Phase | Plans Complete | Status | Completed |
|-------|----------------|--------|-----------|
| 1. Build Foundation & GPU Detection | 0/2 | Ready to execute | - |
| 2. GPU Transcription Engine | 0/2 | Not started | - |
| 3. Settings UI & Hardware Controls | 1/1 | Complete    | 2026-04-09 |
| 4. CUDA Optimization | 1/1 | Ready to execute | - |