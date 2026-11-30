// Copyright (c) 2026 JOJIN JOHN. All rights reserved. See LICENSE.
use std::path::{Path, PathBuf};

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

/// Downloads `url` to `dest` on Windows while streaming real-time percentage progress
/// (`on_progress(percent_0_to_100, human_status)`).
pub fn download_file_with_progress(
    url: &str,
    dest: &Path,
    on_progress: impl Fn(u8, &str),
) -> Result<(), String> {
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (url, dest, on_progress);
        Err("Streaming download is only supported on Windows".to_string())
    }

    #[cfg(target_os = "windows")]
    {
        use std::io::{BufRead, BufReader};
        use std::os::windows::process::CommandExt;
        use std::process::Stdio;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;

        if let Some(parent) = dest.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let dest_str = dest.to_string_lossy().replace('\'', "''");
        let url_str = url.replace('\'', "''");

        let ps = format!(
            "$ErrorActionPreference='Stop'; \
             [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; \
             $req = [System.Net.HttpWebRequest]::Create('{url_str}'); \
             $req.UserAgent = 'UniEmu'; \
             $req.AllowAutoRedirect = $true; \
             $resp = $req.GetResponse(); \
             $total = $resp.ContentLength; \
             $in = $resp.GetResponseStream(); \
             $out = [System.IO.File]::Create('{dest_str}'); \
             $buf = New-Object byte[] 65536; \
             $dl = [int64]0; \
             $lastPct = -1; \
             $lastMb = -1; \
             try {{ \
               while (($n = $in.Read($buf, 0, $buf.Length)) -gt 0) {{ \
                 $out.Write($buf, 0, $n); \
                 $dl += $n; \
                 if ($total -gt 0) {{ \
                   $pct = [int][Math]::Min(100, [Math]::Floor(($dl * 100) / $total)); \
                   if ($pct -ne $lastPct) {{ \
                     $lastPct = $pct; \
                     $dlMb = [Math]::Round($dl / 1MB, 1); \
                     $totMb = [Math]::Round($total / 1MB, 1); \
                     Write-Output \"PCT:$pct`:$dlMb/$totMb\"; \
                   }} \
                 }} else {{ \
                   $mb = [int][Math]::Floor($dl / 524288); \
                   if ($mb -ne $lastMb) {{ \
                     $lastMb = $mb; \
                     $dlMb = [Math]::Round($dl / 1MB, 1); \
                     Write-Output \"MB:$dlMb\"; \
                   }} \
                 }} \
               }} \
             }} finally {{ \
               $out.Close(); $in.Close(); $resp.Close(); \
             }}"
        );

        let mut child = std::process::Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", &ps])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| e.to_string())?;

        if let Some(stdout) = child.stdout.take() {
            let reader = BufReader::new(stdout);
            for line in reader.lines().map_while(Result::ok) {
                let trimmed = line.trim();
                if let Some(rest) = trimmed.strip_prefix("PCT:") {
                    let mut parts = rest.splitn(2, ':');
                    let pct = parts
                        .next()
                        .and_then(|s| s.parse::<u8>().ok())
                        .unwrap_or(0)
                        .min(100);
                    let mb = parts.next().unwrap_or("");
                    let msg = if mb.is_empty() {
                        format!("Downloading {pct}%...")
                    } else {
                        format!("Downloading {pct}% ({mb} MB)...")
                    };
                    on_progress(pct, &msg);
                } else if let Some(mb) = trimmed.strip_prefix("MB:") {
                    on_progress(0, &format!("Downloading {mb} MB..."));
                }
            }
        }

        let status = child.wait().map_err(|e| e.to_string())?;
        if !status.success() || !dest.is_file() {
            return Err("Download failed".to_string());
        }
        Ok(())
    }
}

/// Downloads the Windows installer from `download_url` with progress and launches it.
pub fn download_and_launch_installer_with_progress(
    download_url: &str,
    on_progress: impl Fn(u8, &str),
) -> Result<PathBuf, String> {
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (download_url, on_progress);
        Err("Auto-install is only supported on Windows".to_string())
    }

    #[cfg(target_os = "windows")]
    {
        let dest = std::env::temp_dir().join("UniEmu-Setup.exe");
        on_progress(0, "Downloading UniEmu-Setup.exe (0%)...");
        download_file_with_progress(download_url, &dest, &on_progress)?;
        on_progress(100, "Launching installer...");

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
