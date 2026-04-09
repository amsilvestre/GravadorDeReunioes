# AMS Gravador de Reuniões

## What This Is

A Windows desktop application for recording meetings (microphone + system audio) and transcribing them to text using Whisper. Built with Rust/Slint, it captures audio via WASAPI, mixes mic+loopback into WAV, and transcribes locally (CPU) or via OpenAI cloud API. The user has an AMD/Intel GPU and currently cannot use GPU acceleration for transcription.

## Core Value

Fast, reliable local transcription that leverages any available GPU (Vulkan for AMD/Intel, CUDA for NVIDIA) — not just CPU.

## Requirements

### Validated

- ✓ Microphone + system audio capture via WASAPI loopback — existing
- ✓ Audio mixing (mic + loopback) into mono 16kHz WAV — existing
- ✓ Local CPU Whisper transcription (GGML models via whisper-rs) — existing
- ✓ Cloud transcription via OpenAI Whisper API — existing
- ✓ Recording history CRUD (list, rename, delete, load) — existing
- ✓ Settings management (engine, model, language, output dir, devices) — existing
- ✓ Windows Toast notifications on completion — existing
- ✓ Copy/export transcription text — existing
- ✓ Recording countdown delay — existing

### Active

- [ ] Vulkan GPU acceleration for local Whisper transcription (AMD, Intel, NVIDIA GPUs)
- [ ] CUDA GPU acceleration for local Whisper transcription (NVIDIA GPUs)
- [ ] Auto-detection of available GPU backends at runtime
- [ ] Hardware selection dropdown (Auto / CPU) in settings
- [ ] Flash attention for faster GPU inference on longer audio
- [ ] GPU status display showing active backend and GPU device name
- [ ] CPU fallback when GPU initialization fails

### Out of Scope

- GGUF model format — GGML (.bin) models work on ALL backends (CPU, Vulkan, CUDA); no format change needed
- Manual Vulkan/CUDA backend selection — these are compile-time features, not runtime selectable; ggml auto-selects best backend
- Real-time streaming transcription — complexity too high, not core value
- Linux/macOS support — current platform is Windows-only (WASAPI, winrt)
- Multi-language UI translation update — separate concern

## Context

- **Existing codebase:** Rust 2021 edition, Slint UI, cpal audio, whisper-rs for local inference, async-openai for cloud, SQLite persistence
- **Current architecture:** `TranscriptionEngine` trait in `src/transcription/mod.rs` with `LocalEngine` and `CloudEngine` implementations; `LocalEngine` uses whisper-rs with GGML models running on CPU only
- **GPU motivation:** User has AMD/Intel GPU; current local inference is CPU-only and slow for larger models. Vulkan support enables GPU acceleration on any GPU vendor.
- **Model formats:** GGML (.bin) format works on ALL backends (CPU, Vulkan, CUDA); no format change needed for GPU inference
- **whisper-rs** binds to whisper.cpp which has added Vulkan backend support; need to evaluate if whisper-rs exposes this or if a different approach is needed

## Constraints

- **Platform:** Windows 10/11 only — WASAPI, winrt-notification, winres installer
- **Tech stack:** Rust, Slint UI, SQLite, cpal, whisper-rs — must stay on this stack
- **GPU compatibility:** Must work on AMD, Intel, and NVIDIA GPUs (Vulkan is cross-vendor)
- **Backward compat:** Existing CPU inference must continue working as fallback
- **Build complexity:** GPU support may require additional native dependencies (Vulkan SDK, CUDA toolkit)

## Key Decisions

| Decision | Rationale | Outcome |
|----------|-----------|---------|
| Vulkan + CUDA (not just Vulkan) | NVIDIA users benefit from CUDA's maturity; Vulkan covers AMD/Intel | — Pending |
| Auto/CPU dropdown (not Vulkan/CUDA/_CPU) | Vulkan and CUDA are compile-time features; ggml auto-selects best backend at runtime; no way to force specific backend via safe API | — Pending |
| GGML models for all backends | Research confirmed GGML (.bin) format works on GPU; no need for GGUF format change | — Pending |

## Evolution

This document evolves at phase transitions and milestone boundaries.

**After each phase transition** (via `/gsd-transition`):
1. Requirements invalidated? → Move to Out of Scope with reason
2. Requirements validated? → Move to Validated with phase reference
3. New requirements emerged? → Add to Active
4. Decisions to log? → Add to Key Decisions
5. "What This Is" still accurate? → Update if drifted

**After each milestone** (via `/gsd-complete-milestone`):
1. Full review of all sections
2. Core Value check — still the right priority?
3. Audit Out of Scope — reasons still valid?
4. Update Context with current state

---
*Last updated: 2026-04-09 after initialization*