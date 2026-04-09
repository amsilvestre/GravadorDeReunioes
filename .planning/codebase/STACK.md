# Technology Stack

**Analysis Date:** 2026-04-09

## Languages

**Primary:**
- Rust (2021 Edition) — All backend logic, audio processing, transcription, UI bridge

**Secondary:**
- Slint UI markup (.slint) — Declarative UI layout, styling, component definitions

## Runtime

**Environment:**
- Windows desktop executable (`#![windows_subsystem = "windows"]` suppresses console window)
- Slint runtime renders via the native rendering backend (Skia/femtovg on Windows)

**Package Manager:**
- Cargo (Rust's package manager)
- Lockfile: `Cargo.lock` present

## Frameworks

**Core:**
- Slint 1.x — Declarative UI framework for Rust (compiled at build time via `slint-build`)
- cpal 0.15 — Cross-platform audio I/O (uses WASAPI on Windows for mic + loopback capture)
- hound 3.5 — WAV file encoding/decoding
- whisper-rs 0.16 — Rust bindings for whisper.cpp (local speech-to-text)
- async-openai 0.27 — Async OpenAI API client (Whisper cloud transcription)

**Testing:**
- Not detected — no test framework or test files found in the codebase

**Build/Dev:**
- slint-build 1 — Compiles `.slint` files at build time into Rust code
- winres 0.1 — Embeds Windows icon into executable
- Inno Setup — Windows installer creation (via `installer.iss`)

## Key Dependencies

**Critical:**
- `slint` 1 — UI framework; all UI is Slint markup compiled to Rust
- `cpal` 0.15 — Audio device enumeration and stream capture (WASAPI backend)
- `hound` 3.5 — WAV file reader/writer (used in both recording output and local transcription input)
- `whisper-rs` 0.16 — whisper.cpp Rust bindings for local inference
- `async-openai` 0.27 — OpenAI API client (Whisper-1 model for cloud transcription)
- `rusqlite` 0.32 (bundled) — SQLite database for config and recording metadata
- `ringbuf` 0.4 — Lock-free ring buffer for audio data between capture and recorder threads

**Infrastructure:**
- `tokio` 1 (full) — Async runtime used for OpenAI API calls and model downloads inside `std::thread`
- `serde` 1 + `serde_json` 1 — Serialization (available but minimal current usage)
- `anyhow` 1 — Error handling throughout the codebase
- `chrono` 0.4 — Date/time for recording timestamps
- `dirs` 6 — OS-specific directory paths (Documents, AppData)
- `num_cpus` 1 — Thread count detection for whisper-rs parallelism
- `arboard` 3 — Cross-platform clipboard access (for "copy to clipboard")
- `reqwest` 0.12 (with `stream` feature) — HTTP client for model downloads
- `futures-util` 0.3 — Stream utilities for chunked model download
- `winrt-notification` 0.5 — Windows Toast notifications
- `rfd` 0.15 — Native file/folder dialog (output folder picker)
- `image` 0.25 (ICO, PNG features) — Image handling (icon loading)

## Configuration

**Environment:**
- `VULKAN_SDK` — Set in `.cargo/config.toml` for Skia rendering backend (hardcoded path: `C:\VulkanSDK\1.3.296.0`)
- No `.env` file — configuration is stored in SQLite

**Build:**
- `Cargo.toml` — Dependency declarations, release profile with LTO + size optimization (`opt-level = "z"`, `strip = true`)
- `build.rs` — Compiles `ui/main.slint` via `slint_build::compile()`, embeds Windows icon via `winres`
- `.cargo/config.toml` — Vulkan SDK path for build environment

**Runtime config:**
- SQLite key-value store in `%APPDATA%/GravadorDeReunioes/gravador.db`
- Keys: `engine`, `theme_index`, `model_index`, `language_index`, `hardware_index`, `api_key`, `output_dir`, `input_device_index`, `output_device_index`

## Platform Requirements

**Development:**
- Windows 10+ (WASAPI loopback, winrt-notification)
- Rust stable toolchain
- Vulkan SDK (for Slint Skia rendering backend)
- C++ build tools (for whisper-rs/whisper.cpp native compilation)
- Inno Setup 6 (for installer builds)

**Production:**
- Windows 10+ x64
- Visual C++ Redistributable (bundled: `VC_redist.x64.exe`)
- NVIDIA GPU (optional, for local GPU-accelerated transcription)
- Internet connection (required for cloud transcription, optional for local)
- ~75MB-1.5GB disk per Whisper model (downloaded on first use for local mode)

---

*Stack analysis: 2026-04-09*