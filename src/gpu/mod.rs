pub mod detector;

#[derive(Debug, Clone, PartialEq)]
#[allow(dead_code)] // Will be wired into AppState in Plan 02
pub enum GpuBackend {
    Auto, // Use best available backend (GPU if detected, CPU otherwise)
    Cpu,  // Force CPU-only inference
}

#[derive(Debug, Clone)]
#[allow(dead_code)] // Will be wired into AppState in Plan 02
pub struct GpuInfo {
    pub gpu_name: Option<String>,        // e.g., "AMD Radeon RX 570"
    pub gpu_vendor: Option<String>,      // e.g., "Advanced Micro Devices, Inc."
    pub vram_bytes: Option<u64>,         // GPU memory in bytes
    pub vulkan_available: bool,          // Can we use Vulkan for inference?
    pub cuda_available: bool,            // Can we use CUDA for inference?
    pub recommended_backend: GpuBackend, // Best backend given detected hardware
}

impl GpuInfo {
    pub fn has_gpu(&self) -> bool {
        self.vulkan_available || self.cuda_available
    }

    pub fn status_text(&self) -> String {
        match (self.vulkan_available, self.cuda_available) {
            (true, true) => format!(
                "GPU: {} (Vulkan/CUDA)",
                self.gpu_name.as_deref().unwrap_or("Unknown")
            ),
            (true, false) => format!(
                "GPU: {} (Vulkan)",
                self.gpu_name.as_deref().unwrap_or("Unknown")
            ),
            (false, true) => format!(
                "GPU: {} (CUDA)",
                self.gpu_name.as_deref().unwrap_or("Unknown")
            ),
            (false, false) => "No GPU detected — using CPU".to_string(),
        }
    }
}

impl Default for GpuInfo {
    fn default() -> Self {
        Self {
            gpu_name: None,
            gpu_vendor: None,
            vram_bytes: None,
            vulkan_available: false,
            cuda_available: false,
            recommended_backend: GpuBackend::Cpu,
        }
    }
}
