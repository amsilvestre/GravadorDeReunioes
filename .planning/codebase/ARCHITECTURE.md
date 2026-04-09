# Architecture

**Analysis Date:** 2026-04-09

## Pattern Overview

**Overall:** Monolithic desktop application with Slint UI frontend and Rust backend connected via callback-based bridge pattern.

**Key Characteristics:**
- Single-process architecture — all audio capture, transcription, and UI run in one process
- Callback-driven UI bridge — Rust backend registers Slint callbacks that spawn threads for long-running work
- Thread-per-operation — recording and transcription each spawn dedicated `std::thread` with `slint::invoke_from_event_loop` / `upgrade_in_event_loop` for thread-safe UI updates
- Shared mutable state via `Arc<Mutex<AppState>>` — single global state object shared across all callback closures
- Ring-buffer audio pipeline — lock-free `ringbuf` buffers connect audio capture threads to the recorder loop

## Layers

**Presentation (Slint UI):**
- Purpose: Declarative UI layout, styling, user interaction
- Location: `ui/*.slint`
- Contains: Window definitions, component markup, style tokens, UI property bindings
- Depends on: Slint runtime, `AppStyle` global for theming
- Used by: Rust `ui_bridge` code reads/writes UI properties and registers callbacks

**UI Bridge:**
- Purpose: Glue between Slint UI and Rust backend logic
- Location: `src/ui_bridge.rs`
- Contains: All callback registrations (`on_start_recording`, `on_transcribe`, `on_save_settings`, etc.), `AppState` struct, thread spawning for async work, UI state sync
- Depends on: All other modules (`audio`, `config`, `db`, `transcription`)
- Used by: `src/main.rs` calls `ui_bridge::setup()`

**Audio Pipeline:**
- Purpose: Capture system audio (mic + loopback), mix, resample, write WAV
- Location: `src/audio/capture.rs`, `src/audio/mixer.rs`, `src/audio/wav_writer.rs`
- Contains: `AudioCapture` (WASAPI via cpal), `Mixer` (downsample + mono mix), `WavFileWriter` (hound WAV output)
- Depends on: `cpal` (platform audio), `ringbuf` (lock-free buffers), `hound` (WAV codec)
- Used by: `ui_bridge.rs` recording callback

**Transcription:**
- Purpose: Convert audio to text via Whisper (local or cloud)
- Location: `src/transcription/mod.rs`, `src/transcription/local.rs`, `src/transcription/cloud.rs`, `src/transcription/model_downloader.rs`
- Contains: `TranscriptionEngine` trait, `LocalEngine` (whisper-rs), `CloudEngine` (OpenAI API), `ensure_model()` (GGML download from HuggingFace)
- Depends on: `whisper-rs`, `async-openai`, `reqwest`, `hound`
- Used by: `ui_bridge.rs` transcription callback

**Persistence:**
- Purpose: Store and retrieve application config and recording metadata
- Location: `src/db.rs`, `src/config.rs`
- Contains: `Database` (SQLite via rusqlite, `Arc<Mutex<Connection>>`), `AppConfig` (config key-value CRUD, default paths)
- Depends on: `rusqlite` (bundled SQLite), `dirs` (OS paths)
- Used by: `main.rs` (init), `ui_bridge.rs` (read/write config, recording CRUD)

## Data Flow

**Recording Flow:**

1. User clicks "Iniciar Gravação" → `on_start_recording` callback in `src/ui_bridge.rs`
2. Optional countdown delay (10s/30s/60s) with UI status updates
3. `AudioCapture::start_with_devices()` creates two `cpal` input streams (mic + loopback), each feeding a `ringbuf` producer
4. Spawns recording thread with main loop (100ms sleep cycle):
   - `Mixer::read_and_mix()` consumes from both ring buffers, converts to mono, downsamples to 16kHz
   - `WavFileWriter::write_samples()` appends to 32-bit float WAV file
   - UI updates via `app_weak.upgrade_in_event_loop()` for duration, audio level, pause state
5. `on_stop_recording` sets `AtomicBool` flag → loop exits → `capture.stop()` + `wav_writer.finalize()`
6. Duration and path saved to SQLite via `Database`

**Transcription Flow:**

1. User clicks "Transcrever" → `on_transcribe` callback in `src/ui_bridge.rs`
2. Spawns thread; reads `engine_type` from `AppState` config
3. **Cloud path** (engine=0): `CloudEngine::transcribe()` — creates tokio runtime, calls OpenAI Whisper API with `whisper-1` model, VerboseJson format
4. **Local path** (engine=1): `ensure_model()` downloads GGML binary from HuggingFace if missing, then `LocalEngine::transcribe()` loads whisper-rs context and runs inference
5. Progress callbacks (`Box<dyn Fn(f32) + Send>`) call `slint::invoke_from_event_loop()` to update progress bar
6. Result segments saved to SQLite, displayed in UI `TranscriptionSegment` list
7. Windows Toast notification sent via `winrt_notification`

**Configuration Flow:**

1. On startup: `Database::init()` → `AppConfig::load(&db)` reads key-value pairs from SQLite
2. `ui_bridge::setup()` populates all Slint UI properties from config values
3. On "Salvar" click: `on_save_settings` reads all UI property values back into `AppConfig` and calls `config.save(&db)`

**History Flow:**

1. `on_load_recordings` → `db.get_all_recordings()` → maps `RecordingRow` to `RecordingItem` Slint structs → `app.set_recordings()`
2. `on_select_recording` → finds row by ID → restores `current_recording_path` and `last_transcription_text` in AppState
3. `on_delete_recording` → `db.delete_recording()` → removes WAV + TXT files from disk
4. `on_rename_recording` → `db.rename_recording()` updates `display_name` column

**State Management:**
- `AppState` struct inside `Arc<Mutex<AppState>>` holds: `AppConfig`, `Database`, `current_recording_id`, `current_recording_path`, `last_transcription_text`, `last_transcription_segments`
- Recording control uses `Arc<AtomicBool>` flags (`recording_flag`, `paused_flag`) for lock-free inter-thread signaling
- All UI mutation from background threads uses `slint::invoke_from_event_loop()` or `app_weak.upgrade_in_event_loop()`

## Key Abstractions

**TranscriptionEngine trait:**
- Purpose: Unified interface for local and cloud transcription backends
- Examples: `src/transcription/mod.rs` (trait definition), `src/transcription/local.rs` (`LocalEngine`), `src/transcription/cloud.rs` (`CloudEngine`)
- Pattern: Trait with `fn transcribe(&self, wav_path, language, on_progress) -> Result<Vec<TranscriptionSegment>>`; progress callback passed as `Box<dyn Fn(f32) + Send>`

**AudioCapture + CaptureHandles:**
- Purpose: Decouple audio stream creation from audio consumption
- Examples: `src/audio/capture.rs`
- Pattern: `AudioCapture` owns the `cpal::Stream` objects (lifecycle), `CaptureHandles` owns the ring buffer consumers (data access). Callers receive both on `start()`.

**Database (Arc<Mutex<Connection>>):**
- Purpose: Thread-safe SQLite access from both main thread and background threads
- Examples: `src/db.rs`
- Pattern: Wrapper struct with `Arc<Mutex<Connection>>`; every method acquires the lock per-operation

**AppConfig:**
- Purpose: Application settings persisted to SQLite config table as key-value pairs
- Examples: `src/config.rs`
- Pattern: Plain struct with `load(&Database)` and `save(&Database)` methods; index-to-value mappings (e.g., `model_index` → `"tiny"/"base"/"small"`)

## Entry Points

**Application start:**
- Location: `src/main.rs`
- Triggers: OS launches executable
- Responsibilities: Init SQLite database, load config, create Slint `AppWindow`, call `ui_bridge::setup()`, load recording history, run event loop

**Build-time entry:**
- Location: `build.rs`
- Triggers: Cargo build
- Responsibilities: Compile Slint UI files via `slint_build::compile("ui/main.slint")`, embed Windows icon via `winres`

## Error Handling

**Strategy:** `anyhow::Result` everywhere; errors propagate up to the UI bridge where they're displayed as status text

**Patterns:**
- Recording errors: `eprintln!` + UI status update with error message; recording flag reset
- Transcription errors: Full error chain propagated via `anyhow`, displayed in `transcription_status` property
- Database errors: `.ok()` suppression in some UI callbacks (e.g., `add_recording`), `unwrap_or_default()` for query failures
- File I/O errors: `.context()` added for descriptive error messages
- Missing model file: `anyhow::bail!` with helpful download URL

## Cross-Cutting Concerns

**Logging:** `eprintln!` for debug output; no structured logging framework. Production errors are shown via UI status text and Windows Toast notifications.

**Validation:** Minimal — file extension check (WAV/MP3/M4A/OGG/FLAC) in transcription callback; OpenAI API key presence check for cloud engine; GPU availability check via `nvidia-smi` command

**Authentication:** OpenAI API key stored in SQLite config table as plaintext. No encryption at rest.

**Threading:** Main thread runs Slint event loop (must not block). All long operations (recording, transcription, model download) spawn `std::thread` and communicate back via `slint::invoke_from_event_loop()` or `app_weak.upgrade_in_event_loop()`.

**Platform:** Windows-only. Uses WASAPI loopback for system audio capture, `winrt_notification` for Toast notifications, `winres` for icon embedding, Inno Setup for installer.