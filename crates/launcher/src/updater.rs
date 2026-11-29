// Copyright (c) 2026 JOJIN JOHN. All rights reserved. See LICENSE.
use std::path::PathBuf;

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const REPO_SLUG: &str = "jojin1709/uniemu";
pub const RELEASES_URL: &str = "https://github.com/jojin1709/uniemu/releases/latest";

#[derive(Debug, Clone)]
pub struct UpdateInfo {
    pub latest_tag: String,
    pub download_url: Option<String>,
}

/// Compares two semver-like version strings (e.g. `"v0.1.2"` vs `"0.1.0"`).
pub fn is_newer_version(latest: &str, current: &str) -> bool {
    let parse = |s: &str| -> Vec<u64> {
        s.trim()
            .trim_start_matches(['v', 'V'])
            .split(['.', '-', '+'])
            .take(3)
            .map(|p| p.parse::<u64>().unwrap_or(0))
            .collect()
    };
    let a = parse(latest);
    let b = parse(current);
    for i in 0..3 {
        let av = *a.get(i).unwrap_or(&0);
        let bv = *b.get(i).unwrap_or(&0);
        if av != bv {
            return av > bv;
        }
    }
    false
}

/// Queries GitHub Releases API for the latest UniEmu release.
pub fn check_latest_release() -> Result<Option<UpdateInfo>, String> {
    #[cfg(not(target_os = "windows"))]
    {
        Ok(None)
    }

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;

        let api_url = format!("https://api.github.com/repos/{REPO_SLUG}/releases/latest");
        let ps = format!(
            "[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; \
             $r = Invoke-RestMethod -Uri '{api_url}' -Headers @{{'User-Agent'='UniEmu'}} -TimeoutSec 15; \
             $a = $r.assets | Where-Object {{ $_.name -eq 'UniEmu-Setup.exe' }} | Select-Object -First 1; \
             if (-not $a) {{ $a = $r.assets | Where-Object {{ $_.name -match '\\.exe$' }} | Select-Object -First 1 }}; \
             Write-Output ($r.tag_name + '|' + $(if ($a) {{ $a.browser_download_url }} else {{ '' }}))"
        );

        let out = std::process::Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", &ps])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| e.to_string())?;

        if !out.status.success() {
            return Err("Could not reach GitHub Releases".to_string());
        }

        let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
        let mut parts = text.splitn(2, '|');
        let tag = parts.next().unwrap_or("").trim().to_string();
        let url = parts
            .next()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToString::to_string);

        if tag.is_empty() || !is_newer_version(&tag, APP_VERSION) {
            return Ok(None);
        }

        Ok(Some(UpdateInfo {
            latest_tag: tag,
            download_url: url,
        }))
    }
}

/// Downloads the Windows installer from `download_url` and launches it.
pub fn download_and_launch_installer(download_url: &str) -> Result<PathBuf, String> {
    #[cfg(not(target_os = "windows"))]
    {
        let _ = download_url;
        Err("Auto-install is only supported on Windows".to_string())
    }

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;

        let dest = std::env::temp_dir().join("UniEmu-Setup.exe");
        let dest_str = dest.to_string_lossy().replace('\'', "''");
        let url_str = download_url.replace('\'', "''");
        let ps = format!(
            "[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; \
             Invoke-WebRequest -Uri '{url_str}' -OutFile '{dest_str}' -Headers @{{'User-Agent'='UniEmu'}} -UseBasicParsing"
        );

        let out = std::process::Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", &ps])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| e.to_string())?;

        if !out.status.success() || !dest.is_file() {
            return Err("Failed to download update installer".to_string());
        }

        std::process::Command::new(&dest)
            .spawn()
            .map_err(|e| e.to_string())?;
        Ok(dest)
    }
}

pub fn open_external_url(url: &str) {
    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("cmd")
        .args(["/C", "start", "", url])
        .spawn();
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(url).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = std::process::Command::new("xdg-open").arg(url).spawn();
}

#[cfg(test)]
mod tests {
    use super::is_newer_version;

    #[test]
    fn compares_semver_tags() {
        assert!(is_newer_version("v0.1.2", "0.1.0"));
        assert!(is_newer_version("v0.2.0", "0.1.9"));
        assert!(is_newer_version("1.0.0", "0.9.9"));
        assert!(!is_newer_version("v0.1.0", "0.1.0"));
        assert!(!is_newer_version("v0.0.9", "0.1.0"));
    }
}
