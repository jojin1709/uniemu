// Copyright (c) 2026 JOJIN JOHN. All rights reserved. See LICENSE.
use std::path::{Path, PathBuf};

pub const DEFAULT_FPKG_PASSCODE: &str = "00000000000000000000000000000000";
const PKGTOOL_ZIP_URL: &str =
    "https://github.com/maxton/LibOrbisPkg/releases/download/v0.2/PkgTool-0.2.231.zip";

/// Ensures `PkgTool.exe` (from `maxton/LibOrbisPkg`) is present under `<tools_dir>/pkgtool/`.
pub fn ensure_pkg_tool(tools_dir: &Path, on_status: impl Fn(&str)) -> Result<PathBuf, String> {
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (tools_dir, on_status);
        Err("In-app .pkg extraction is currently supported on Windows".to_string())
    }

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;

        let tool_dir = tools_dir.join("pkgtool");
        let exe = tool_dir.join("PkgTool.exe");
        if exe.is_file() {
            return Ok(exe);
        }

        on_status("Downloading PkgTool...");
        std::fs::create_dir_all(&tool_dir).map_err(|e| e.to_string())?;
        let zip_path = std::env::temp_dir().join("uniemu_pkgtool.zip");
        let zip_str = zip_path.to_string_lossy().replace('\'', "''");
        let dest_str = tool_dir.to_string_lossy().replace('\'', "''");

        let ps = format!(
            "[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; \
             Invoke-WebRequest -Uri '{PKGTOOL_ZIP_URL}' -OutFile '{zip_str}' -Headers @{{'User-Agent'='UniEmu'}} -UseBasicParsing; \
             Expand-Archive -Path '{zip_str}' -DestinationPath '{dest_str}' -Force"
        );
        let out = std::process::Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", &ps])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| e.to_string())?;
        let _ = std::fs::remove_file(&zip_path);

        if !out.status.success() || !exe.is_file() {
            return Err("Failed to download PkgTool.exe from LibOrbisPkg".to_string());
        }
        Ok(exe)
    }
}

/// Extracts a PS4 `.pkg` into `<pkg_parent>/<stem>_unpacked/` using `PkgTool.exe`
/// and the provided `passcode` (defaults to 32 zeros for standard fake PKGs).
pub fn extract_pkg_with_passcode(
    pkg_path: &Path,
    passcode: &str,
    tools_dir: &Path,
    on_status: impl Fn(&str),
) -> Result<PathBuf, String> {
    if !pkg_path.is_file() {
        return Err("Selected .pkg file does not exist".to_string());
    }

    let pkg_tool = ensure_pkg_tool(tools_dir, &on_status)?;
    let parent = pkg_path
        .parent()
        .ok_or_else(|| "Invalid .pkg path".to_string())?;
    let stem = pkg_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("game");
    let out_dir = parent.join(format!("{stem}_unpacked"));
    std::fs::create_dir_all(&out_dir).map_err(|e| e.to_string())?;

    let pass = if passcode.trim().is_empty() {
        DEFAULT_FPKG_PASSCODE
    } else {
        passcode.trim()
    };

    if pass.len() != 32 {
        return Err(format!(
            "PKG passcode must be 32 characters (got {}). Keep the default 32 zeros for fake PKGs — website passwords like \"SuperPSX\" are for .rar/.7z archives, not .pkg files.",
            pass.len()
        ));
    }

    on_status("Extracting .pkg (this may take a moment)...");

    #[cfg(target_os = "windows")]
    let out = {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        std::process::Command::new(&pkg_tool)
            .args(["pkg_extract", "--passcode", pass])
            .arg(pkg_path)
            .arg(&out_dir)
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| e.to_string())?
    };

    #[cfg(not(target_os = "windows"))]
    let out = std::process::Command::new(&pkg_tool)
        .args(["pkg_extract", "--passcode", pass])
        .arg(pkg_path)
        .arg(&out_dir)
        .output()
        .map_err(|e| e.to_string())?;

    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let stdout = String::from_utf8_lossy(&out.stdout);
        let raw_detail = if !stderr.trim().is_empty() {
            stderr.trim()
        } else {
            stdout.trim()
        };
        let detail = raw_detail
            .lines()
            .next()
            .unwrap_or("")
            .trim()
            .to_string();
        if detail.to_ascii_lowercase().contains("passcode")
            || detail.to_ascii_lowercase().contains("decrypt")
            || detail.to_ascii_lowercase().contains("key")
        {
            return Err(format!(
                "Invalid passcode or encrypted retail .pkg ({detail}). Try the default 32 zeros if this is a fake PKG."
            ));
        }
        return Err(if detail.is_empty() {
            "PkgTool failed to extract .pkg (check passcode or file integrity)".to_string()
        } else {
            format!("Extraction failed: {detail}")
        });
    }

    normalize_pkgtool_layout(&out_dir);

    if !contains_eboot(&out_dir) {
        return Err(
            "Extraction finished, but no eboot.bin was found (check passcode or if this is a patch/DLC .pkg)"
                .to_string(),
        );
    }

    Ok(out_dir)
}

/// Flattens `PkgTool`'s `uroot/` and `Sc0/` layout into `<out_dir>/eboot.bin` + `<out_dir>/sce_sys/`
/// so `shadPS4` and UniEmu's scanner see a clean unpacked PS4 game folder directly.
fn normalize_pkgtool_layout(out_dir: &Path) {
    let uroot = out_dir.join("uroot");
    if uroot.is_dir() {
        if let Ok(entries) = std::fs::read_dir(&uroot) {
            for entry in entries.flatten() {
                let src = entry.path();
                let dst = out_dir.join(entry.file_name());
                if !dst.exists() {
                    let _ = std::fs::rename(&src, &dst);
                }
            }
        }
        let _ = std::fs::remove_dir(&uroot);
    }

    let sc0 = out_dir.join("Sc0");
    if sc0.is_dir() {
        let sce_sys = out_dir.join("sce_sys");
        let _ = std::fs::create_dir_all(&sce_sys);
        if let Ok(entries) = std::fs::read_dir(&sc0) {
            for entry in entries.flatten() {
                let src = entry.path();
                let dst = sce_sys.join(entry.file_name());
                if !dst.exists() {
                    let _ = std::fs::rename(&src, &dst);
                }
            }
        }
        let _ = std::fs::remove_dir(&sc0);
    }
}

fn contains_eboot(dir: &Path) -> bool {
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&d) else { continue };
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                stack.push(p);
            } else if p
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.eq_ignore_ascii_case("eboot.bin"))
            {
                return true;
            }
        }
    }
    false
}
