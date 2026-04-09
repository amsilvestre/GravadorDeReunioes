<!-- GSD:project-start source:PROJECT.md -->
## Project

**AMS Gravador de Reuniões**

A Windows desktop application for recording meetings (microphone + system audio) and transcribing them to text using Whisper. Built with Rust/Slint, it captures audio via WASAPI, mixes mic+loopback into WAV, and transcribes locally (CPU) or via OpenAI cloud API. The user has an AMD/Intel GPU and currently cannot use GPU acceleration for transcription.

**Core Value:** Fast, reliable local transcription that leverages any available GPU (Vulkan for AMD/Intel, CUDA for NVIDIA) — not just CPU.

### Constraints

- **Platform:** Windows 10/11 only — WASAPI, winrt-notification, winres installer
- **Tech stack:** Rust, Slint UI, SQLite, cpal, whisper-rs — must stay on this stack
- **GPU compatibility:** Must work on AMD, Intel, and NVIDIA GPUs (Vulkan is cross-vendor)
- **Backward compat:** Existing CPU inference must continue working as fallback
- **Build complexity:** GPU support may require additional native dependencies (Vulkan SDK, CUDA toolkit)
<!-- GSD:project-end -->

<!-- GSD:stack-start source:codebase/STACK.md -->
## Technology Stack

## Languages
- Rust (2021 Edition) — All backend logic, audio processing, transcription, UI bridge
- Slint UI markup (.slint) — Declarative UI layout, styling, component definitions
## Runtime
- Windows desktop executable (`#![windows_subsystem = "windows"]` suppresses console window)
- Slint runtime renders via the native rendering backend (Skia/femtovg on Windows)
- Cargo (Rust's package manager)
- Lockfile: `Cargo.lock` present
## Frameworks
- Slint 1.x — Declarative UI framework for Rust (compiled at build time via `slint-build`)
- cpal 0.15 — Cross-platform audio I/O (uses WASAPI on Windows for mic + loopback capture)
- hound 3.5 — WAV file encoding/decoding
- whisper-rs 0.16 — Rust bindings for whisper.cpp (local speech-to-text)
- async-openai 0.27 — Async OpenAI API client (Whisper cloud transcription)
- Not detected — no test framework or test files found in the codebase
- slint-build 1 — Compiles `.slint` files at build time into Rust code
- winres 0.1 — Embeds Windows icon into executable
- Inno Setup — Windows installer creation (via `installer.iss`)
## Key Dependencies
- `slint` 1 — UI framework; all UI is Slint markup compiled to Rust
- `cpal` 0.15 — Audio device enumeration and stream capture (WASAPI backend)
- `hound` 3.5 — WAV file reader/writer (used in both recording output and local transcription input)
- `whisper-rs` 0.16 — whisper.cpp Rust bindings for local inference
- `async-openai` 0.27 — OpenAI API client (Whisper-1 model for cloud transcription)
- `rusqlite` 0.32 (bundled) — SQLite database for config and recording metadata
- `ringbuf` 0.4 — Lock-free ring buffer for audio data between capture and recorder threads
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
- `VULKAN_SDK` — Set in `.cargo/config.toml` for Skia rendering backend (hardcoded path: `C:\VulkanSDK\1.3.296.0`)
- No `.env` file — configuration is stored in SQLite
- `Cargo.toml` — Dependency declarations, release profile with LTO + size optimization (`opt-level = "z"`, `strip = true`)
- `build.rs` — Compiles `ui/main.slint` via `slint_build::compile()`, embeds Windows icon via `winres`
- `.cargo/config.toml` — Vulkan SDK path for build environment
- SQLite key-value store in `%APPDATA%/GravadorDeReunioes/gravador.db`
- Keys: `engine`, `theme_index`, `model_index`, `language_index`, `hardware_index`, `api_key`, `output_dir`, `input_device_index`, `output_device_index`
## Platform Requirements
- Windows 10+ (WASAPI loopback, winrt-notification)
- Rust stable toolchain
- Vulkan SDK (for Slint Skia rendering backend)
- C++ build tools (for whisper-rs/whisper.cpp native compilation)
- Inno Setup 6 (for installer builds)
- Windows 10+ x64
- Visual C++ Redistributable (bundled: `VC_redist.x64.exe`)
- NVIDIA GPU (optional, for local GPU-accelerated transcription)
- Internet connection (required for cloud transcription, optional for local)
- ~75MB-1.5GB disk per Whisper model (downloaded on first use for local mode)
<!-- GSD:stack-end -->

<!-- GSD:conventions-start source:CONVENTIONS.md -->
## Conventions

Conventions not yet established. Will populate as patterns emerge during development.
<!-- GSD:conventions-end -->

<!-- GSD:architecture-start source:ARCHITECTURE.md -->
## Architecture

## Pattern Overview
- Single-process architecture — all audio capture, transcription, and UI run in one process
- Callback-driven UI bridge — Rust backend registers Slint callbacks that spawn threads for long-running work
- Thread-per-operation — recording and transcription each spawn dedicated `std::thread` with `slint::invoke_from_event_loop` / `upgrade_in_event_loop` for thread-safe UI updates
- Shared mutable state via `Arc<Mutex<AppState>>` — single global state object shared across all callback closures
- Ring-buffer audio pipeline — lock-free `ringbuf` buffers connect audio capture threads to the recorder loop
## Layers
- Purpose: Declarative UI layout, styling, user interaction
- Location: `ui/*.slint`
- Contains: Window definitions, component markup, style tokens, UI property bindings
- Depends on: Slint runtime, `AppStyle` global for theming
- Used by: Rust `ui_bridge` code reads/writes UI properties and registers callbacks
- Purpose: Glue between Slint UI and Rust backend logic
- Location: `src/ui_bridge.rs`
- Contains: All callback registrations (`on_start_recording`, `on_transcribe`, `on_save_settings`, etc.), `AppState` struct, thread spawning for async work, UI state sync
- Depends on: All other modules (`audio`, `config`, `db`, `transcription`)
- Used by: `src/main.rs` calls `ui_bridge::setup()`
- Purpose: Capture system audio (mic + loopback), mix, resample, write WAV
- Location: `src/audio/capture.rs`, `src/audio/mixer.rs`, `src/audio/wav_writer.rs`
- Contains: `AudioCapture` (WASAPI via cpal), `Mixer` (downsample + mono mix), `WavFileWriter` (hound WAV output)
- Depends on: `cpal` (platform audio), `ringbuf` (lock-free buffers), `hound` (WAV codec)
- Used by: `ui_bridge.rs` recording callback
- Purpose: Convert audio to text via Whisper (local or cloud)
- Location: `src/transcription/mod.rs`, `src/transcription/local.rs`, `src/transcription/cloud.rs`, `src/transcription/model_downloader.rs`
- Contains: `TranscriptionEngine` trait, `LocalEngine` (whisper-rs), `CloudEngine` (OpenAI API), `ensure_model()` (GGML download from HuggingFace)
- Depends on: `whisper-rs`, `async-openai`, `reqwest`, `hound`
- Used by: `ui_bridge.rs` transcription callback
- Purpose: Store and retrieve application config and recording metadata
- Location: `src/db.rs`, `src/config.rs`
- Contains: `Database` (SQLite via rusqlite, `Arc<Mutex<Connection>>`), `AppConfig` (config key-value CRUD, default paths)
- Depends on: `rusqlite` (bundled SQLite), `dirs` (OS paths)
- Used by: `main.rs` (init), `ui_bridge.rs` (read/write config, recording CRUD)
## Data Flow
- `AppState` struct inside `Arc<Mutex<AppState>>` holds: `AppConfig`, `Database`, `current_recording_id`, `current_recording_path`, `last_transcription_text`, `last_transcription_segments`
- Recording control uses `Arc<AtomicBool>` flags (`recording_flag`, `paused_flag`) for lock-free inter-thread signaling
- All UI mutation from background threads uses `slint::invoke_from_event_loop()` or `app_weak.upgrade_in_event_loop()`
## Key Abstractions
- Purpose: Unified interface for local and cloud transcription backends
- Examples: `src/transcription/mod.rs` (trait definition), `src/transcription/local.rs` (`LocalEngine`), `src/transcription/cloud.rs` (`CloudEngine`)
- Pattern: Trait with `fn transcribe(&self, wav_path, language, on_progress) -> Result<Vec<TranscriptionSegment>>`; progress callback passed as `Box<dyn Fn(f32) + Send>`
- Purpose: Decouple audio stream creation from audio consumption
- Examples: `src/audio/capture.rs`
- Pattern: `AudioCapture` owns the `cpal::Stream` objects (lifecycle), `CaptureHandles` owns the ring buffer consumers (data access). Callers receive both on `start()`.
- Purpose: Thread-safe SQLite access from both main thread and background threads
- Examples: `src/db.rs`
- Pattern: Wrapper struct with `Arc<Mutex<Connection>>`; every method acquires the lock per-operation
- Purpose: Application settings persisted to SQLite config table as key-value pairs
- Examples: `src/config.rs`
- Pattern: Plain struct with `load(&Database)` and `save(&Database)` methods; index-to-value mappings (e.g., `model_index` → `"tiny"/"base"/"small"`)
## Entry Points
- Location: `src/main.rs`
- Triggers: OS launches executable
- Responsibilities: Init SQLite database, load config, create Slint `AppWindow`, call `ui_bridge::setup()`, load recording history, run event loop
- Location: `build.rs`
- Triggers: Cargo build
- Responsibilities: Compile Slint UI files via `slint_build::compile("ui/main.slint")`, embed Windows icon via `winres`
## Error Handling
- Recording errors: `eprintln!` + UI status update with error message; recording flag reset
- Transcription errors: Full error chain propagated via `anyhow`, displayed in `transcription_status` property
- Database errors: `.ok()` suppression in some UI callbacks (e.g., `add_recording`), `unwrap_or_default()` for query failures
- File I/O errors: `.context()` added for descriptive error messages
- Missing model file: `anyhow::bail!` with helpful download URL
## Cross-Cutting Concerns
<!-- GSD:architecture-end -->

<!-- GSD:skills-start source:skills/ -->
## Project Skills

No project skills found. Add skills to any of: `.claude/skills/`, `.agents/skills/`, `.cursor/skills/`, or `.github/skills/` with a `SKILL.md` index file.
<!-- GSD:skills-end -->

<!-- GSD:workflow-start source:GSD defaults -->
## GSD Workflow Enforcement

Before using Edit, Write, or other file-changing tools, start work through a GSD command so planning artifacts and execution context stay in sync.

Use these entry points:
- `/gsd-quick` for small fixes, doc updates, and ad-hoc tasks
- `/gsd-debug` for investigation and bug fixing
- `/gsd-execute-phase` for planned phase work

Do not make direct repo edits outside a GSD workflow unless the user explicitly asks to bypass it.
<!-- GSD:workflow-end -->



<!-- GSD:profile-start -->
## Developer Profile

> Profile not yet configured. Run `/gsd-profile-user` to generate your developer profile.
> This section is managed by `generate-claude-profile` -- do not edit manually.
<!-- GSD:profile-end -->
