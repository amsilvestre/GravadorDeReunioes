# Phase 4: CUDA Optimization — Research

**Phase:** 4
**Goal:** NVIDIA GPU owners get faster CUDA-accelerated transcription
**Requirements:** BUILD-03 (enable cuda feature flag), GPU-02 (use CUDA for NVIDIA)

## Domain Analysis

### whisper-rs Feature Flags

whisper-rs 0.16 supports these GPU backends via Cargo feature flags:

| Feature | Backend | Vendor |
|---------|---------|--------|
| `vulkan` | Vulkan (via whisper.cpp ggml_vulkan) | AMD, Intel, NVIDIA |
| `cuda` | CUDA (via whisper.cpp ggml_cuda) | NVIDIA only |

**Current state:** Only `vulkan` is enabled in `Cargo.toml`. Adding `cuda` alongside `vulkan` is supported.

### CUDA Backend Selection

In whisper.cpp / whisper-rs:
- Both `vulkan` and `cuda` can be compiled together
- At runtime, `whisper_rs::WhisperContext::new_with_params()` uses the GPU that's available
- CUDA is preferred on NVIDIA GPUs when both are available (CUDA is faster than Vulkan for NVIDIA)
- The `use_gpu(true)` flag attempts to use available GPU backends in priority order

**Key finding:** Enabling `cuda` feature flag does NOT require code changes to `local.rs` — the `use_gpu(true)` call will automatically prefer CUDA on NVIDIA GPUs when available.

### Three-Tier Fallback Strategy

Current implementation: GPU → CPU
Phase 4 requirement: CUDA → Vulkan → CPU

Implementation approach:
1. First attempt: `use_gpu(true)` with CUDA prioritized (automatic in whisper.cpp)
2. If CUDA init fails but Vulkan available: retry with Vulkan only
3. If both fail: fall back to CPU

**Detection mechanism:** The current `gpu_fallback` flag signals CPU fallback. For three-tier, we need to distinguish WHICH GPU backend failed. Options:
- Wrap CUDA context creation in a nested try-handle
- Use `whisper_rs::init_from_file()` with different params per backend

### CUDA Runtime Requirements

For distribution (DIST-01, out of scope but relevant):
- CUDA runtime DLLs must be bundled or installed
- `cudart64_*.dll` from NVIDIA CUDA Toolkit
- Target minimum: CUDA 11.x (whisper.cpp CUDA support)

### Build Considerations

- MSVC build environment already configured (Phase 1)
- CUDA compilation requires NVIDIA CUDA Toolkit installed
- `VULKAN_SDK` already set in `.cargo/config.toml`
- Need `CUDA_PATH` env var for CUDA includes

## Implementation Approach

### Step 1: Enable CUDA feature flag

In `Cargo.toml`:
```toml
[features]
default = ["gpu"]
gpu = ["whisper-rs/vulkan", "whisper-rs/cuda"]  # Both GPU backends
```

### Step 2: Three-tier fallback in local.rs

Modify `LocalEngine::transcribe()` to:
1. Try CUDA first (via `use_gpu(true)`)
2. On CUDA init failure, try Vulkan only (via `use_gpu(true)` with explicit backend)
3. On Vulkan failure, fall back to CPU

**Challenge:** whisper-rs doesn't expose explicit backend selection via `use_gpu()` parameter. The backend priority is hardcoded in whisper.cpp. We may need to:
- Use separate `WhisperContext` creation attempts with different params
- Accept that CUDA→Vulkan→CPU fallback may need platform-specific detection

### Step 3: Detection and routing

Current GPU detection exists in Phase 1. For CUDA:
- NVIDIA GPUs detected via existing GPU detection
- CUDA availability requires CUDA runtime + compatible GPU
- Can check via `nvidia-smi` or CUDA API

## Verification Approach

1. **Build verification:** Compile with both `vulkan` + `cuda` feature flags
2. **Runtime verification:** On NVIDIA GPU system, transcription uses CUDA backend
3. **Fallback verification:** Remove/disable CUDA → system falls back to Vulkan → then CPU

## Open Questions

1. **Backend detection:** Does whisper-rs `use_gpu(true)` automatically prefer CUDA on NVIDIA, or do we need explicit CUDA initialization?
2. **Fallback granularity:** Can we detect CUDA init failure vs Vulkan init failure to implement three-tier fallback?
3. **CUDA toolkit requirement:** Does the build machine need CUDA Toolkit, or just the runtime?

## Recommendations

1. Enable `cuda` feature flag alongside `vulkan` in `Cargo.toml`
2. Test current `use_gpu(true)` on NVIDIA system — it may already prefer CUDA
3. If three-tier fallback is needed, implement explicit backend detection
4. Document CUDA Toolkit requirement for build environment

---

*Research complete: 2026-04-09*
