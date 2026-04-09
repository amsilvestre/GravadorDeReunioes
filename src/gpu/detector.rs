use crate::gpu::{GpuBackend, GpuInfo};

/// WMI GPU query result parsed from PowerShell JSON output.
#[derive(serde::Deserialize, Debug, Clone)]
struct WmiGpuEntry {
    #[serde(rename = "Name")]
    name: Option<String>,
    #[serde(rename = "AdapterRAM")]
    adapter_ram: Option<u64>,
    #[serde(rename = "VideoProcessor")]
    video_processor: Option<String>,
    #[serde(rename = "DriverVersion")]
    driver_version: Option<String>,
}

/// Detect GPU information by querying WMI and checking Vulkan/CUDA availability.
///
/// This function never panics. On any failure, it returns a GpuInfo with safe defaults
/// (no GPU detected, CPU backend recommended).
pub fn detect_gpu_info() -> GpuInfo {
    let mut info = GpuInfo::default();

    // Step 1: Query WMI for GPU hardware details
    if let Some(wmi_details) = detect_via_wmi() {
        info.gpu_name = wmi_details.name;
        info.gpu_vendor = wmi_details.video_processor;
        info.vram_bytes = wmi_details.adapter_ram;
    }

    // Step 2: Check Vulkan runtime availability
    info.vulkan_available = is_vulkan_available();

    // Step 3: Check CUDA/driver availability
    info.cuda_available = is_cuda_available();

    // Step 4: Determine recommended backend
    info.recommended_backend = if info.vulkan_available || info.cuda_available {
        GpuBackend::Auto
    } else {
        GpuBackend::Cpu
    };

    // Step 5: Log results for debugging
    eprintln!(
        "[GPU Detection] {} | Vulkan: {} | CUDA: {} | Backend: {:?}",
        info.status_text(),
        info.vulkan_available,
        info.cuda_available,
        info.recommended_backend,
    );

    info
}

/// Query Win32_VideoController via PowerShell for GPU name, vendor, and VRAM.
///
/// Uses `-NoProfile` to reduce PowerShell startup overhead and avoid profile scripts.
/// The command string is a compile-time constant — no user input is interpolated.
/// Returns None if PowerShell fails (non-Windows, execution policy, etc.).
fn detect_via_wmi() -> Option<WmiGpuEntry> {
    let output = std::process::Command::new("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "Get-CimInstance Win32_VideoController | Select-Object Name, AdapterRAM, VideoProcessor, DriverVersion | ConvertTo-Json",
        ])
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let json_str = stdout.trim();

    if json_str.is_empty() {
        return None;
    }

    // PowerShell returns a JSON array for multiple GPUs, and a single object for one GPU.
    // Normalize to always be an array for parsing.
    let json_array = if json_str.starts_with('[') {
        json_str.to_string()
    } else {
        format!("[{}]", json_str)
    };

    let entries: Vec<WmiGpuEntry> = match serde_json::from_str(&json_array) {
        Ok(entries) => entries,
        Err(e) => {
            eprintln!("[GPU Detection] WMI parse error: {}", e);
            return None;
        }
    };

    if entries.is_empty() {
        return None;
    }

    // Use the first dedicated GPU found (heuristic: prefer entries with AdapterRAM > 0).
    // If all entries have 0 or None AdapterRAM, use the first entry.
    let dedicated = entries.iter().find(|e| e.adapter_ram.unwrap_or(0) > 0);
    Some(dedicated.unwrap_or(&entries[0]).clone())
}

/// Check if the Vulkan runtime DLL (vulkan-1.dll) is loadable.
///
/// Uses Win32 `LoadLibraryExA` with `LOAD_LIBRARY_SEARCH_SYSTEM32` flag to prevent
/// DLL search order hijacking (per threat model T-01-01). Only searches the System32
/// directory for vulkan-1.dll.
///
/// Loading vulkan-1.dll does NOT initialize any GPU context (per Vulkan spec,
/// only vkCreateInstance does). The DLL is immediately freed via `FreeLibrary`.
fn is_vulkan_available() -> bool {
    #[cfg(target_os = "windows")]
    {
        use std::ffi::CString;

        const LOAD_LIBRARY_SEARCH_SYSTEM32: u32 = 0x00000800;
        type HMODULE = isize;

        // SAFETY: These are stable Win32 API calls. LoadLibraryExA with
        // LOAD_LIBRARY_SEARCH_SYSTEM32 only loads from the System32 directory,
        // preventing DLL search order attacks. This does not initialize any
        // GPU context — it merely checks if the DLL exists and loads.
        unsafe fn load_library_ex_a(
            lp_filename: *const i8,
            h_file: *mut std::ffi::c_void,
            dw_flags: u32,
        ) -> HMODULE {
            windows_targets::link!("kernel32.dll" "system" fn LoadLibraryExA(
                lpFileName: *const i8,
                hFile: *mut std::ffi::c_void,
                dwFlags: u32,
            ) -> isize);
            LoadLibraryExA(lp_filename, h_file, dw_flags)
        }

        unsafe fn free_library(h_lib_module: HMODULE) -> i32 {
            windows_targets::link!("kernel32.dll" "system" fn FreeLibrary(hLibModule: isize) -> i32);
            FreeLibrary(h_lib_module)
        }

        let dll_name = CString::new("vulkan-1.dll").unwrap();
        let handle = unsafe {
            load_library_ex_a(
                dll_name.as_ptr(),
                std::ptr::null_mut(),
                LOAD_LIBRARY_SEARCH_SYSTEM32,
            )
        };

        if handle == 0 {
            return false;
        }

        unsafe {
            free_library(handle);
        }

        true
    }

    #[cfg(not(target_os = "windows"))]
    {
        false
    }
}

/// Check if an NVIDIA GPU driver is present by running `nvidia-smi -L`.
///
/// Mirrors the existing detection logic from ui_bridge.rs.
/// Returns false if nvidia-smi is not found or fails.
fn is_cuda_available() -> bool {
    std::process::Command::new("nvidia-smi")
        .arg("-L")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gpu::{GpuBackend, GpuInfo};

    #[test]
    fn test_default_gpu_info_is_safe() {
        let info = GpuInfo::default();

        // Default should indicate no GPU detected
        assert!(info.gpu_name.is_none(), "Default gpu_name should be None");
        assert!(
            info.gpu_vendor.is_none(),
            "Default gpu_vendor should be None"
        );
        assert!(
            info.vram_bytes.is_none(),
            "Default vram_bytes should be None"
        );
        assert!(
            !info.vulkan_available,
            "Default vulkan_available should be false"
        );
        assert!(
            !info.cuda_available,
            "Default cuda_available should be false"
        );
        assert_eq!(
            info.recommended_backend,
            GpuBackend::Cpu,
            "Default backend should be Cpu"
        );
        assert!(!info.has_gpu(), "Default has_gpu() should return false");
        assert_eq!(info.status_text(), "No GPU detected — using CPU");
    }

    #[test]
    fn test_wmi_parse_handles_invalid_json() {
        // detect_via_wmi should return None for malformed JSON.
        // We verify the parsing logic handles edge cases without panicking.

        // Test with invalid JSON string
        let result: Result<Vec<WmiGpuEntry>, _> = serde_json::from_str("not valid json");
        assert!(result.is_err(), "Should fail to parse invalid JSON");

        // Test with empty array
        let result: Result<Vec<WmiGpuEntry>, _> = serde_json::from_str("[]");
        assert!(result.is_ok(), "Empty array should parse successfully");
        let entries: Vec<WmiGpuEntry> = result.unwrap();
        assert!(
            entries.is_empty(),
            "Empty array should produce empty entries"
        );

        // Test with valid JSON array (how PowerShell outputs multiple GPUs)
        let array_json = r#"[{"Name":"Test GPU","AdapterRAM":8589934592,"VideoProcessor":"Test Processor","DriverVersion":"1.0"}]"#;
        let result: Result<Vec<WmiGpuEntry>, _> = serde_json::from_str(array_json);
        assert!(result.is_ok(), "JSON array should parse successfully");
        let entries: Vec<WmiGpuEntry> = result.unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].name.as_deref(), Some("Test GPU"));
        assert_eq!(entries[0].adapter_ram, Some(8589934592));

        // Test with null fields (PowerShell can output null for missing values)
        let null_json =
            r#"[{"Name":null,"AdapterRAM":null,"VideoProcessor":null,"DriverVersion":null}]"#;
        let result: Result<Vec<WmiGpuEntry>, _> = serde_json::from_str(null_json);
        assert!(result.is_ok(), "JSON with null fields should parse");
        let entries: Vec<WmiGpuEntry> = result.unwrap();
        assert!(entries[0].name.is_none());
        assert!(entries[0].adapter_ram.is_none());
    }

    #[test]
    fn test_vulkan_check_does_not_panic() {
        // On any system, is_vulkan_available() should return a bool without panicking.
        let _result = is_vulkan_available();
        // Just verify it doesn't panic
    }

    #[test]
    fn test_cuda_check_does_not_panic() {
        // On any system, is_cuda_available() should return a bool without panicking.
        let _result = is_cuda_available();
        // Just verify it doesn't panic
    }

    #[test]
    fn test_gpu_info_has_gpu() {
        // Test has_gpu() with Vulkan available
        let info = GpuInfo {
            gpu_name: Some("Test GPU".to_string()),
            gpu_vendor: Some("Test Vendor".to_string()),
            vram_bytes: Some(8589934592), // 8 GB
            vulkan_available: true,
            cuda_available: false,
            recommended_backend: GpuBackend::Auto,
        };
        assert!(info.has_gpu());
        assert_eq!(info.status_text(), "GPU: Test GPU (Vulkan)");

        // Test has_gpu() with both available
        let info_both = GpuInfo {
            gpu_name: Some("NVIDIA RTX 4090".to_string()),
            gpu_vendor: Some("NVIDIA".to_string()),
            vram_bytes: Some(26843545600),
            vulkan_available: true,
            cuda_available: true,
            recommended_backend: GpuBackend::Auto,
        };
        assert!(info_both.has_gpu());
        assert_eq!(
            info_both.status_text(),
            "GPU: NVIDIA RTX 4090 (Vulkan/CUDA)"
        );

        // Test CUDA only
        let info_cuda = GpuInfo {
            gpu_name: Some("NVIDIA GTX 1080".to_string()),
            gpu_vendor: Some("NVIDIA".to_string()),
            vram_bytes: Some(8589934592),
            vulkan_available: false,
            cuda_available: true,
            recommended_backend: GpuBackend::Auto,
        };
        assert!(info_cuda.has_gpu());
        assert_eq!(info_cuda.status_text(), "GPU: NVIDIA GTX 1080 (CUDA)");
    }

    #[test]
    fn test_detect_gpu_info_never_panics() {
        // detect_gpu_info() should never panic, even if PowerShell or DLL loading fails.
        // We run it and verify it returns a valid GpuInfo.
        let info = detect_gpu_info();
        // Should always return a valid GpuInfo — never panic
        let _ = info.status_text();
    }

    #[test]
    fn test_gpu_backend_equality() {
        assert_eq!(GpuBackend::Auto, GpuBackend::Auto);
        assert_eq!(GpuBackend::Cpu, GpuBackend::Cpu);
        assert_ne!(GpuBackend::Auto, GpuBackend::Cpu);
    }

    #[test]
    #[ignore] // Run manually: `cargo test -- --ignored` to test with real PowerShell output
    fn test_real_wmi_detection() {
        // This test calls PowerShell for real — only run manually on Windows
        let result = detect_via_wmi();
        if let Some(entry) = result {
            // On Windows with PowerShell available, should get GPU info
            assert!(entry.name.is_some() || entry.adapter_ram.is_some());
        }
        // On non-Windows or restricted environments, result is None — also valid
    }

    // === active_status_text tests ===

    #[test]
    fn test_active_status_auto_vulkan() {
        // hardware_index=0 (Auto) with Vulkan GPU → "Usando Vulkan — AMD RX 570"
        let info = GpuInfo {
            gpu_name: Some("AMD RX 570".to_string()),
            gpu_vendor: Some("Advanced Micro Devices, Inc.".to_string()),
            vram_bytes: Some(8589934592),
            vulkan_available: true,
            cuda_available: false,
            recommended_backend: GpuBackend::Auto,
        };
        assert_eq!(info.active_status_text(0), "Usando Vulkan — AMD RX 570");
    }

    #[test]
    fn test_active_status_auto_vulkan_cuda() {
        // hardware_index=0 (Auto) with both Vulkan+CUDA → "Usando Vulkan/CUDA — NVIDIA RTX 4090"
        let info = GpuInfo {
            gpu_name: Some("NVIDIA RTX 4090".to_string()),
            gpu_vendor: Some("NVIDIA".to_string()),
            vram_bytes: Some(26843545600),
            vulkan_available: true,
            cuda_available: true,
            recommended_backend: GpuBackend::Auto,
        };
        assert_eq!(
            info.active_status_text(0),
            "Usando Vulkan/CUDA — NVIDIA RTX 4090"
        );
    }

    #[test]
    fn test_active_status_auto_cuda_only() {
        // hardware_index=0 (Auto) with CUDA only → "Usando CUDA — NVIDIA GTX 1080"
        let info = GpuInfo {
            gpu_name: Some("NVIDIA GTX 1080".to_string()),
            gpu_vendor: Some("NVIDIA".to_string()),
            vram_bytes: Some(8589934592),
            vulkan_available: false,
            cuda_available: true,
            recommended_backend: GpuBackend::Auto,
        };
        assert_eq!(info.active_status_text(0), "Usando CUDA — NVIDIA GTX 1080");
    }

    #[test]
    fn test_active_status_auto_no_gpu() {
        // hardware_index=0 (Auto) with no GPU → "Usando CPU — nenhuma GPU detectada"
        let info = GpuInfo {
            gpu_name: None,
            gpu_vendor: None,
            vram_bytes: None,
            vulkan_available: false,
            cuda_available: false,
            recommended_backend: GpuBackend::Cpu,
        };
        assert_eq!(
            info.active_status_text(0),
            "Usando CPU — nenhuma GPU detectada"
        );
    }

    #[test]
    fn test_active_status_cpu_forced_with_gpu() {
        // hardware_index=1 (CPU forced) with GPU available → "Usando CPU — GPU disponível: {gpu_name}"
        let info = GpuInfo {
            gpu_name: Some("AMD RX 570".to_string()),
            gpu_vendor: Some("Advanced Micro Devices, Inc.".to_string()),
            vram_bytes: Some(8589934592),
            vulkan_available: true,
            cuda_available: false,
            recommended_backend: GpuBackend::Auto,
        };
        assert_eq!(
            info.active_status_text(1),
            "Usando CPU — GPU disponível: AMD RX 570"
        );
    }

    #[test]
    fn test_active_status_cpu_forced_no_gpu() {
        // hardware_index=1 (CPU forced) with no GPU → "Usando CPU — nenhuma GPU detectada"
        let info = GpuInfo {
            gpu_name: None,
            gpu_vendor: None,
            vram_bytes: None,
            vulkan_available: false,
            cuda_available: false,
            recommended_backend: GpuBackend::Cpu,
        };
        assert_eq!(
            info.active_status_text(1),
            "Usando CPU — nenhuma GPU detectada"
        );
    }

    #[test]
    fn test_active_status_gpu_name_none_fallback() {
        // hardware_index=0 (Auto) with GPU but gpu_name=None → uses "GPU desconhecida"
        let info = GpuInfo {
            gpu_name: None,
            gpu_vendor: Some("Unknown Vendor".to_string()),
            vram_bytes: None,
            vulkan_available: true,
            cuda_available: false,
            recommended_backend: GpuBackend::Auto,
        };
        assert_eq!(
            info.active_status_text(0),
            "Usando Vulkan — GPU desconhecida"
        );
    }
}
