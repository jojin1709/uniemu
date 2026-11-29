// Copyright (c) 2026 JOJIN JOHN. All rights reserved. See LICENSE.
use std::path::PathBuf;

/// Returns `true` if one-click GitHub download is supported for `emu_id`.
pub fn supports_download(emu_id: &str) -> bool {
    matches!(emu_id, "shadps4" | "kyty" | "xenia")
}

/// Returns `(github_owner_repo, fallback_releases_url)` for supported emulators.
pub fn release_source(emu_id: &str) -> Option<(&'static str, &'static str)> {
    match emu_id {
        "shadps4" => Some((
            "shadps4-emu/shadPS4",
            "https://github.com/shadps4-emu/shadPS4/releases/latest",
        )),
        "kyty" => Some((
            "InoriRus/Kyty",
            "https://github.com/InoriRus/Kyty/releases/latest",
        )),
        "xenia" => Some((
            "xenia-canary/xenia-canary-releases",
            "https://github.com/xenia-canary/xenia-canary-releases/releases/latest",
        )),
        _ => None,
    }
}

/// Fetches the latest Windows `.zip` release from GitHub, downloads it, extracts it
/// into `dest_dir`, and returns the path to the main `.exe`.
pub fn download_and_extract_windows(
    emu_id: &str,
    repo: &str,
    dest_dir: &std::path::Path,
    on_status: impl Fn(&str),
) -> Result<PathBuf, String> {
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (emu_id, repo, dest_dir, on_status);
        Err("Auto-download is only supported on Windows".to_string())
    }

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;

        on_status("Fetching release...");
        let api_url = format!("https://api.github.com/repos/{repo}/releases/latest");
        let ps_fetch = format!(
            "[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; \
             $r = Invoke-RestMethod -Uri '{api_url}' -Headers @{{'User-Agent'='UniEmu'}} -TimeoutSec 20; \
             $a = $r.assets | Where-Object {{ $_.name -match '\\.zip$' -and $_.name -notmatch 'linux|macos|darwin|src' }} | \
             Sort-Object {{ if ($_.name -match 'win64|windows|win') {{ 0 }} else {{ 1 }} }} | Select-Object -First 1; \
             if ($a) {{ Write-Output $a.browser_download_url }}"
        );

        let out = std::process::Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", &ps_fetch])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| e.to_string())?;

        let download_url = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if !out.status.success() || download_url.is_empty() {
            return Err("Could not resolve Windows .zip release asset".to_string());
        }

        on_status("Downloading...");
        let zip_path = std::env::temp_dir().join(format!("uniemu_{emu_id}.zip"));
        let zip_str = zip_path.to_string_lossy().replace('\'', "''");
        let dest_str = dest_dir.to_string_lossy().replace('\'', "''");

        let ps_dl = format!(
            "[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; \
             Invoke-WebRequest -Uri '{download_url}' -OutFile '{zip_str}' -Headers @{{'User-Agent'='UniEmu'}} -UseBasicParsing"
        );
        let dl_out = std::process::Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", &ps_dl])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| e.to_string())?;
        if !dl_out.status.success() || !zip_path.is_file() {
            return Err("Download failed".to_string());
        }

        on_status("Extracting...");
        if dest_dir.exists() {
            let _ = std::fs::remove_dir_all(dest_dir);
        }
        std::fs::create_dir_all(dest_dir).map_err(|e| e.to_string())?;

        let ps_ext = format!(
            "Expand-Archive -Path '{zip_str}' -DestinationPath '{dest_str}' -Force"
        );
        let ext_out = std::process::Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", &ps_ext])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| e.to_string())?;
        let _ = std::fs::remove_file(&zip_path);
        if !ext_out.status.success() {
            return Err("Extraction failed".to_string());
        }

        find_main_exe(dest_dir, emu_id)
            .ok_or_else(|| "No executable (.exe) found in extracted archive".to_string())
    }
}

#[cfg(target_os = "windows")]
fn find_main_exe(dir: &std::path::Path, emu_id: &str) -> Option<PathBuf> {
    let mut exes = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&d) else { continue };
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                stack.push(p);
            } else if p
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("exe"))
            {
                exes.push(p);
            }
        }
    }
    exes.sort_by_key(|p| {
        let name = p
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let is_preferred = match emu_id {
            "kyty" => name == "launcher.exe" || name.contains("kyty"),
            "shadps4" => name.contains("shadps4"),
            "xenia" => name.contains("xenia"),
            _ => name.contains(emu_id),
        };
        let is_helper = name.contains("unins")
            || name.contains("crash")
            || name.contains("fc_script")
            || name.contains("redist");
        (is_helper, !is_preferred, p.components().count())
    });
    exes.into_iter().next()
}

pub fn open_releases_page(url: &str) {
    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("cmd")
        .args(["/C", "start", "", url])
        .spawn();
    #[cfg(target_os = "linux")]
    let _ = std::process::Command::new("xdg-open").arg(url).spawn();
}

/// Downloads an open-source PS4 homebrew `.elf` sample into
/// `<homebrew_dir>/PS4/XAVATAR_Homebrew.elf` so first-time users can test
/// without needing to unpack a `.pkg` file.
pub fn download_homebrew_demo(homebrew_dir: &std::path::Path) -> Result<PathBuf, String> {
    #[cfg(not(target_os = "windows"))]
    {
        let _ = homebrew_dir;
        Err("Homebrew auto-download is only supported on Windows".to_string())
    }

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;

        let ps4_dir = homebrew_dir.join("PS4");
        std::fs::create_dir_all(&ps4_dir).map_err(|e| e.to_string())?;
        // Remove any previously downloaded raw .pkg sample that shadPS4 v0.21+ cannot boot directly.
        let old_pkg = ps4_dir.join("OpenOrbis_Hello_World.pkg");
        if old_pkg.is_file() {
            let _ = std::fs::remove_file(&old_pkg);
        }

        let dest = ps4_dir.join("XAVATAR_Homebrew.elf");
        let dest_str = dest.to_string_lossy().replace('\'', "''");

        let api_url = "https://api.github.com/repos/h5d7r/XAVATAR/releases/latest";
        let ps = format!(
            "[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; \
             $r = Invoke-RestMethod -Uri '{api_url}' -Headers @{{'User-Agent'='UniEmu'}} -TimeoutSec 20; \
             $a = $r.assets | Where-Object {{ $_.name -eq 'XAVATAR.elf' }} | Select-Object -First 1; \
             if (-not $a) {{ $a = $r.assets | Where-Object {{ $_.name -match '\\.elf$' }} | Select-Object -First 1 }}; \
             if (-not $a) {{ throw 'No .elf asset found' }}; \
             Invoke-WebRequest -Uri $a.browser_download_url -OutFile '{dest_str}' -Headers @{{'User-Agent'='UniEmu'}} -UseBasicParsing"
        );

        let out = std::process::Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", &ps])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| e.to_string())?;

        if !out.status.success() || !dest.is_file() {
            return Err("Failed to download homebrew .elf sample".to_string());
        }
        Ok(dest)
    }
}
