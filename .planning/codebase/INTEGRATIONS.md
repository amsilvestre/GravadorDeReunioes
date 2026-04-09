# External Integrations

**Analysis Date:** 2026-04-09

## APIs & External Services

**Speech-to-Text (Cloud):**
- OpenAI Whisper API — Audio transcription via `whisper-1` model
  - SDK/Client: `async-openai` 0.27 crate
  - Auth: API key stored in SQLite config table (`api_key` field), entered by user in Settings UI
  - API: `client.audio().transcribe()` with `VerboseJson` response format
  - Limitation: 25MB file size cap (no chunking implemented)
  - Fallback: Local Whisper engine available as alternative

**Speech-to-Text (Local):**
- whisper.cpp via `whisper-rs` 0.16 — Local speech-to-text inference
  - SDK/Client: Rust FFI bindings to C++ whisper.cpp library
  - Models: GGML format binaries downloaded from `https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-{model}.bin`
  - Available models: tiny, base, small, medium, large
  - GPU support: Detected at runtime via `nvidia-smi -L` command
  - Threading: Uses `num_cpus - 1` threads (leaves 1 for UI)

**Model Download:**
- HuggingFace — Download Whisper GGML model binaries
  - URL pattern: `https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-{model}.bin`
  - Client: `reqwest` 0.12 with streaming (chunked download with progress)
  - Download location: `%APPDATA%/GravadorDeReunioes/models/ggml-{model}.bin`
  - Atomic: Downloads to `.downloading` temp file, then renames on completion

## Data Storage

**Databases:**
- SQLite (bundled via `rusqlite` with `bundled` feature)
  - Location: `%APPDATA%/GravadorDeReunioes/gravador.db`
  - Connection: `Arc<Mutex<Connection>>` for thread-safe access
  - Schema:
    - `config` table: `key TEXT PRIMARY KEY`, `value TEXT NOT NULL`
    - `recordings` table: `id INTEGER PRIMARY KEY AUTOINCREMENT`, `file_path TEXT`, `created_at TEXT`, `duration_secs INTEGER`, `transcription_status TEXT`, `transcription_text TEXT`, `display_name TEXT`
  - ORM/Client: Raw SQL via `rusqlite` prepared statements

**File Storage:**
- WAV recordings: `%USERPROFILE%/Documents/GravadorDeReunioes/recordings/reuniao_YYYY-MM-DD_HH-MM-SS.wav`
- Transcription exports: Same directory as WAV, with `.txt` extension
- Whisper models: `%APPDATA%/GravadorDeReunioes/models/ggml-{model}.bin`

**Caching:**
- None — model files are persisted, no intermediate caching

## Authentication & Identity

**Auth Provider:**
- OpenAI API key — User-provided, stored as plaintext in SQLite
  - Implementation: Simple string field in settings panel (`input-type: password` in Slint)
  - Storage: `config` table with key `api_key`
  - No OAuth, no token refresh, no encryption at rest

## Monitoring & Observability

**Error Tracking:**
- None — errors are displayed in UI status text and sent as Windows Toast notifications

**Logs:**
- `eprintln!` statements scattered through code (recording, transcription, model download)
- No structured logging framework
- No log file output

## CI/CD & Deployment

**Hosting:**
- Windows desktop application (no server component)

**CI Pipeline:**
- GitHub Actions — `build-installer.yml`
  - Trigger: Push/PR to `master` branch
  - Runner: `windows-latest`
  - Steps: Install Rust stable → `cargo build --release` → Install Inno Setup → Compile installer → Upload artifact
  - Output: `AMS_Gravador_Reunioes_Setup.exe` installer

**Distribution:**
- Inno Setup installer (`installer.iss`) — Windows installer with:
  - Brazilian Portuguese language
  - Bundled VC++ Redistributable (installs silently)
  - Desktop icon option
  - Admin privileges required

## Environment Configuration

**Required env vars:**
- `VULKAN_SDK` — Build-time only, hardcoded in `.cargo/config.toml` to `C:\VulkanSDK\1.3.296.0`

**Secrets location:**
- API keys stored in SQLite database at `%APPDATA%/GravadorDeReunioes/gravador.db`
- No secrets manager, no environment variable configuration for secrets

## Webhooks & Callbacks

**Incoming:**
- None

**Outgoing:**
- OpenAI API: `https://api.openai.com/v1/audio/transcriptions`
- HuggingFace: `https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-{model}.bin`

## Platform-Specific Integrations

**Windows Audio (WASAPI):**
- `cpal` crate with WASAPI backend — captures both microphone input and system audio output (loopback mode)
- Loopback: Achieved by calling `build_input_stream` on an output device, which cpal/WASAPI interprets as loopback

**Windows Notifications:**
- `winrt-notification` 0.5 — Windows Toast notifications for recording complete and transcription complete events

**Windows File Dialog:**
- `rfd` 0.15 — Native OS folder picker dialog for output directory selection

**GPU Detection:**
- `nvidia-smi -L` command execution at startup to detect NVIDIA GPU availability
- Used to enable/disable GPU option in local Whisper settings