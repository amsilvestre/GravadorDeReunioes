pub mod detector;

pub use detector::detect_gpu_info;

#[derive(Debug, Clone, PartialEq)]
pub enum GpuBackend {
    Auto, // Use best available backend (GPU if detected, CPU otherwise)
    Cpu,  // Force CPU-only inference
}

#[derive(Debug, Clone)]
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

    /// Returns a Portuguese status text indicating the **effective** transcription backend
    /// based on the user's hardware preference (hardware_index) combined with GPU detection.
    ///
    /// - hardware_index=0 (Auto): uses GPU if available, CPU otherwise
    /// - hardware_index=1 (CPU forced): always uses CPU, noting if a GPU is available but bypassed
    pub fn active_status_text(&self, hardware_index: i32) -> String {
        let gpu_name = self.gpu_name.as_deref().unwrap_or("GPU desconhecida");

        if hardware_index == 0 {
            // Auto mode: use best available backend
            if self.has_gpu() {
                let backend = match (self.vulkan_available, self.cuda_available) {
                    (true, true) => "Vulkan/CUDA",
                    (true, false) => "Vulkan",
                    (false, true) => "CUDA",
                    (false, false) => unreachable!(), // has_gpu() is true
                };
                format!("Usando {} — {}", backend, gpu_name)
            } else {
                "Usando CPU — nenhuma GPU detectada".to_string()
            }
        } else {
            // CPU forced mode
            if self.has_gpu() {
                format!("Usando CPU — GPU disponível: {}", gpu_name)
            } else {
                "Usando CPU — nenhuma GPU detectada".to_string()
            }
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
