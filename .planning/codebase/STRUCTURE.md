# Codebase Structure

**Analysis Date:** 2026-04-09

## Directory Layout

```
GravadorDeReunioes/
├── .cargo/                  # Cargo build configuration
│   └── config.toml          # Vulkan SDK path for build
├── .github/workflows/       # CI/CD
│   └── build-installer.yml  # GitHub Actions: build + Inno Setup installer
├── models/                  # Whisper GGML model files (gitignored, downloaded at runtime)
├── recordings/              # Default output directory (gitignored)
├── resources/               # (Empty) resource assets
├── src/                     # Rust source code
│   ├── main.rs              # Application entry point
│   ├── ui_bridge.rs         # UI-backend callback bridge (832 lines, largest file)
│   ├── config.rs            # AppConfig load/save
│   ├── db.rs                # SQLite database layer
│   ├── audio/               # Audio capture and processing
│   │   ├── mod.rs           # Module declarations
│   │   ├── capture.rs       # cpal audio capture (mic + WASAPI loopback)
│   │   ├── mixer.rs         # Multi-source mixing, mono conversion, downsampling
│   │   └── wav_writer.rs    # hound WAV file writer
│   └── transcription/       # Speech-to-text engines
│       ├── mod.rs           # TranscriptionEngine trait + TranscriptionSegment
│       ├── local.rs         # whisper-rs local inference
│       ├── cloud.rs          # OpenAI Whisper API
│       └── model_downloader.rs  # GGML model download from HuggingFace
├── ui/                      # Slint UI markup files
│   ├── main.slint           # Root AppWindow + sidebar navigation
│   ├── recording.slint      # Recording controls panel
│   ├── transcription.slint  # Transcription display + search
│   ├── settings.slint       # Settings/configuration panel
│   ├── history.slint        # Recording history list
│   ├── style.slint          # Design tokens (colors, spacing, theming)
│   └── app.ico              # Application icon
├── build.rs                 # Build script: Slint compilation + winres
├── Cargo.toml              # Rust dependencies
├── Cargo.lock              # Dependency lockfile
├── installer.iss            # Inno Setup installer script
├── Double-J-Design-Ravenna-3d-Record.ico  # Windows icon
├── VC_redist.x64.exe        # VC++ Redist bundled for installer
└── README.md
```

## Directory Purposes

**`src/`:**
- Purpose: All Rust application logic
- Contains: Module declarations, business logic, UI bridge code
- Key files: `src/ui_bridge.rs` (central orchestrator), `src/main.rs` (entry point), `src/db.rs` (persistence), `src/config.rs` (settings)

**`src/audio/`:**
- Purpose: Audio capture from OS devices, mixing, and WAV output
- Contains: Platform audio wrapper (`capture.rs`), DSP mixing/mono/resampling (`mixer.rs`), file output (`wav_writer.rs`)
- Key files: `src/audio/capture.rs` (WASAPI loopback capture)

**`src/transcription/`:**
- Purpose: Speech-to-text via local Whisper models or OpenAI cloud API
- Contains: Trait definition, two engine implementations, model downloader
- Key files: `src/transcription/local.rs` (whisper-rs inference), `src/transcription/cloud.rs` (OpenAI API)

**`ui/`:**
- Purpose: Slint declarative UI markup
- Contains: Component definitions (.slint files), shared style tokens
- Key files: `ui/main.slint` (root window + page routing), `ui/style.slint` (theme system)

**`.github/workflows/`:**
- Purpose: CI/CD pipeline
- Contains: GitHub Actions workflow for building Windows installer
- Key files: `build-installer.yml`

**`models/`:**
- Purpose: Runtime storage for downloaded Whisper GGML model binaries
- Generated: Yes (downloaded at first local transcription use)
- Committed: No (gitignored)

**`recordings/`:**
- Purpose: Default output directory for WAV recording files
- Generated: Yes (created by app if missing)
- Committed: No (gitignored)

**`resources/`:**
- Purpose: Intended for bundled resources (currently empty)
- Generated: No
- Committed: Yes

## Key File Locations

**Entry Points:**
- `src/main.rs`: Application bootstrap — init DB, load config, create window, setup callbacks, run event loop
- `build.rs`: Build script — compiles Slint UI, embeds Windows icon

**Configuration:**
- `Cargo.toml`: Rust dependencies and build profile
- `.cargo/config.toml`: Build environment variables (VULKAN_SDK)
- `installer.iss`: Inno Setup installer definition

**Core Logic:**
- `src/ui_bridge.rs`: All UI callback registrations and thread orchestration (832 lines — the application's central nervous system)
- `src/audio/capture.rs`: Platform audio capture via cpal/WASAPI
- `src/audio/mixer.rs`: Audio mixing, mono conversion, downsampling
- `src/transcription/local.rs`: Local Whisper inference
- `src/transcription/cloud.rs`: OpenAI Whisper API client
- `src/transcription/model_downloader.rs`: GGML model download from HuggingFace

**Persistence:**
- `src/db.rs`: SQLite schema + CRUD operations (key-value config + recordings table)
- `src/config.rs`: AppConfig struct with load/save and default paths

**UI Components:**
- `ui/main.slint`: Root window, sidebar, page switching, about dialog
- `ui/recording.slint`: Recording panel (start/stop/pause, timer, audio level meter)
- `ui/transcription.slint`: Transcription panel (progress, segment list, search, copy/export)
- `ui/settings.slint`: Settings panel (engine, language, model, GPU, devices, API key, output folder)
- `ui/history.slint`: History panel (recordings list, rename, delete, load)
- `ui/style.slint`: Design tokens global — colors (light/dark), spacing, dimensions

## Naming Conventions

**Files:**
- Rust modules: `snake_case.rs` (e.g., `wav_writer.rs`, `model_downloader.rs`)
- Slint files: `snake_case.slint` (e.g., `recording.slint`, `style.slint`)
- Slint component files are named after their panel purpose (one file per page/panel)

**Rust structs/traits:**
- PascalCase: `AudioCapture`, `CaptureHandles`, `Mixer`, `MixerOutput`, `WavFileWriter`, `LocalEngine`, `CloudEngine`, `TranscriptionEngine`, `TranscriptionSegment`, `AppConfig`, `Database`, `RecordingRow`, `AppState`

**Slint components/structs:**
- PascalCase: `AppWindow`, `RecordingPanel`, `TranscriptionPanel`, `SettingsPanel`, `HistoryPanel`, `SidebarButton`, `AppStyle` (global), `TranscriptionSegment`, `RecordingItem`

**Slint properties:**
- kebab-case: `is-recording`, `audio-level`, `recording-duration`, `engine-index`, `dark-theme`
- Callbacks: kebab-case: `start-recording`, `copy-to-clipboard`, `save-settings`

**Database tables/columns:**
- Snake_case: `config` table (`key`, `value`), `recordings` table (`id`, `file_path`, `created_at`, `duration_secs`, `transcription_status`, `transcription_text`, `display_name`)

## Where to Add New Code

**New Feature (UI + Backend):**
- Primary UI: Create new `.slint` file in `ui/`, import in `ui/main.slint`
- Primary backend: Add new module in `src/`, declare in `src/main.rs` with `mod`
- Bridge: Add callbacks in `src/ui_bridge.rs::setup()` — register `app.on_*` callbacks, add fields to `AppState` if needed
- Persistence: Add methods to `src/db.rs` if new data needs storage

**New Transcription Engine:**
- Implementation: Add new file `src/transcription/<engine_name>.rs`
- Registration: Add `pub mod <engine_name>;` in `src/transcription/mod.rs`
- Pattern: Implement `TranscriptionEngine` trait from `src/transcription/mod.rs`
- Integration: Add engine selection logic in `src/ui_bridge.rs` transcription callback

**New Audio Processing Step:**
- Implementation: Add new module in `src/audio/`
- Registration: Add `pub mod` in `src/audio/mod.rs`
- Integration: Hook into recording thread loop in `src/ui_bridge.rs`

**New Database Table/Column:**
- Schema: Add `CREATE TABLE IF NOT EXISTS` or `ALTER TABLE` in `src/db.rs::init()`
- CRUD: Add methods to `Database` struct in `src/db.rs`
- Data struct: Add or update `RecordingRow` or create new struct

**New UI Page/Panel:**
- Component: Create `.slint` file in `ui/`
- Import: Add `import` in `ui/main.slint`
- Navigation: Add `SidebarButton` entry and conditional page display in `ui/main.slint`
- State: Add new page index constant and any required properties/callbacks to `AppWindow`
- Bridge: Register new callbacks in `src/ui_bridge.rs::setup()`

**New Setting/Configuration:**
- Config struct: Add field to `AppConfig` in `src/config.rs`
- Load/save: Add `db.get_config()`/`db.set_config()` calls in `AppConfig::load()` and `AppConfig::save()`
- UI: Add property and input widget in `ui/settings.slint`
- Bridge: Add to `on_save_settings` and initial loading in `src/ui_bridge.rs::setup()`

## Special Directories

**`target/`:**
- Purpose: Rust build output
- Generated: Yes (by Cargo)
- Committed: No

**`models/`:**
- Purpose: Whisper GGML model binaries downloaded from HuggingFace at runtime
- Generated: Yes (first local transcription triggers download)
- Committed: No (gitignored)
- Default location: `%APPDATA%/GravadorDeReunioes/models/`

**`recordings/`:**
- Purpose: Default output for WAV recordings
- Generated: Yes (created by app if missing)
- Committed: No (gitignored)
- Default location: `~/Documents/GravadorDeReunioes/recordings/`

**`installer/`:**
- Purpose: Output directory for Inno Setup installer builds
- Generated: Yes (by CI or local build)
- Committed: Partially (contains built .exe artifacts)