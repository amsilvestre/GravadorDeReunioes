# Requirements: AMS Gravador de Reuniões

**Defined:** 2026-04-09
**Core Value:** Fast, reliable local transcription that leverages any available GPU (Vulkan for AMD/Intel, CUDA for NVIDIA) — not just CPU.

## v1 Requirements

### Build & Distribution

- [ ] **BUILD-01**: Fix Windows MSVC long path build blocker for whisper-rs Vulkan/CUDA features (TrackFileAccess=false workaround)
- [ ] **BUILD-02**: Enable `vulkan` feature flag in whisper-rs Cargo dependency
- [ ] **BUILD-03**: Enable `cuda` feature flag in whisper-rs Cargo dependency
- [ ] **BUILD-04**: Bundle `vulkan-1.dll` in Inno Setup installer for distribution

### GPU Backend

- [x] **GPU-01**: App uses Vulkan GPU for Whisper inference when available and enabled (AMD, Intel, NVIDIA GPUs)
- [ ] **GPU-02**: App uses CUDA GPU for Whisper inference when NVIDIA GPU is available and enabled
- [ ] **GPU-03**: App automatically detects available GPU at startup and selects best backend (CUDA > Vulkan > CPU)
- [x] **GPU-04**: App falls back to CPU inference when GPU initialization fails (driver issues, missing DLLs, VRAM exhaustion)
- [x] **GPU-05**: Flash attention is enabled for GPU inference to improve speed on longer audio

### Settings UI

- [x] **SETT-01**: Hardware selection dropdown in settings with "Auto" and "CPU" options (Auto = use GPU when available)
- [x] **SETT-02**: GPU status display in settings showing detected GPU name and active backend (e.g., "Using Vulkan — AMD Radeon RX 570")

## v2 Requirements

### Advanced Settings

- **ASET-01**: Manual Vulkan/CUDA backend override for power users (requires raw-api feature or environment variables)
- **ASET-02**: GPU device selection when multiple GPUs are available (gpu_device parameter)

### Model Enhancements

- **MODL-01**: Quantized model variants (Q5_0, Q8_0) for smaller downloads and faster GPU inference
- **MODL-02**: GGUF model format support as optimization (better mmap, quantized models)

### Distribution

- **DIST-01**: CUDA redistributable DLL bundling in installer for NVIDIA-only systems
- **DIST-02**: GPU benchmark/test tool for users to verify GPU acceleration is working

## Out of Scope

| Feature | Reason |
|---------|--------|
| GGUF model format change for GPU | GGML (.bin) works on all backends; no format change needed |
| Manual Vulkan/CUDA dropdown | Compile-time features; cannot be selected at runtime via safe API |
| Real-time streaming transcription | Complexity too high, not core value |
| Linux/macOS support | Platform is Windows-only (WASAPI, winrt-notification) |
| ONNX Runtime / DirectML | No advantage over whisper.cpp GPU support |
| Custom CUDA kernel development | whisper.cpp has optimized kernels already |
| Runtime quantization | Too slow and memory-heavy; use pre-quantized downloads |

## Traceability

| Requirement | Phase | Status |
|-------------|-------|--------|
| BUILD-01 | Phase 1 | Pending |
| BUILD-02 | Phase 1 | Pending |
| BUILD-03 | Phase 4 | Pending |
| BUILD-04 | Phase 1 | Pending |
| GPU-01 | Phase 2 | Complete |
| GPU-02 | Phase 4 | Pending |
| GPU-03 | Phase 1 | Pending |
| GPU-04 | Phase 2 | Complete |
| GPU-05 | Phase 2 | Complete |
| SETT-01 | Phase 3 | Complete |
| SETT-02 | Phase 3 | Complete |

**Coverage:**
- v1 requirements: 11 total
- Mapped to phases: 11
- Unmapped: 0 ✓

---
*Requirements defined: 2026-04-09*
*Last updated: 2026-04-09 after initial definition*