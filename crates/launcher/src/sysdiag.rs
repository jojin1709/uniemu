// Copyright (c) 2026 JOJIN JOHN. All rights reserved. See LICENSE.
use std::path::Path;
use sysinfo::{CpuRefreshKind, MemoryRefreshKind, RefreshKind, System};

/// Snapshot of host CPU, RAM, Primary GPU, and Vulkan runtime availability.
#[derive(Debug, Clone)]
pub struct SystemDiagnostics {
    pub cpu_model: String,
    pub ram_label: String,
    pub ram_ok: bool,
    pub gpu_name: String,
    pub vulkan_available: bool,
}

impl SystemDiagnostics {
    /// Collects CPU, RAM, GPU, and Vulkan readiness on the current machine.
    pub fn collect() -> Self {
        let mut sys = System::new_with_specifics(
            RefreshKind::nothing()
                .with_cpu(CpuRefreshKind::nothing())
                .with_memory(MemoryRefreshKind::nothing().with_ram()),
        );
        sys.refresh_cpu_list(CpuRefreshKind::nothing());
        sys.refresh_memory();

        let cpu_model = sys
            .cpus()
            .first()
            .map(|c| c.brand().trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "Unknown CPU".to_string());

        let total_gb = sys.total_memory() as f64 / (1024.0 * 1024.0 * 1024.0);
        let ram_label = format!("{total_gb:.1} GB");
        let ram_ok = total_gb >= 15.5;

        let gpu_name = detect_primary_gpu();
        let vulkan_available = detect_vulkan();

        Self {
            cpu_model,
            ram_label,
            ram_ok,
            gpu_name,
            vulkan_available,
        }
    }
}

fn detect_vulkan() -> bool {
    #[cfg(target_os = "windows")]
    {
        if let Ok(windir) = std::env::var("WINDIR") {
            let sys32 = Path::new(&windir).join("System32").join("vulkan-1.dll");
            if sys32.is_file() {
                return true;
            }
        }
        Path::new("C:\\Windows\\System32\\vulkan-1.dll").is_file()
    }
    #[cfg(not(target_os = "windows"))]
    {
        Path::new("/usr/lib/libvulkan.so.1").is_file()
            || Path::new("/usr/lib/x86_64-linux-gnu/libvulkan.so.1").is_file()
    }
}

fn detect_primary_gpu() -> String {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        if let Ok(out) = std::process::Command::new("powershell")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "(Get-CimInstance Win32_VideoController | Select-Object -First 1 -ExpandProperty Name)",
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        {
            if out.status.success() {
                let name = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !name.is_empty() {
                    return name;
                }
            }
        }
        "Unknown GPU".to_string()
    }
    #[cfg(not(target_os = "windows"))]
    {
        "Host GPU".to_string()
    }
}
