// Copyright (c) 2026 JOJIN JOHN. All rights reserved. See LICENSE.
use std::path::{Path, PathBuf};

/// Fetches cover art for `title` from Wikipedia's free public API and saves it
/// under `<covers_dir>/<game_id>.<ext>`. Returns `Some(path)` if a valid image was saved.
pub fn fetch_cover_for_game(title: &str, game_id: &str, covers_dir: &Path) -> Option<PathBuf> {
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (title, game_id, covers_dir);
        None
    }

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;

        let clean = title.trim();
        if clean.is_empty() {
            return None;
        }
        std::fs::create_dir_all(covers_dir).ok()?;

        let dest = covers_dir.join(format!("{game_id}.jpg"));
        let dest_str = dest.to_string_lossy().replace('\'', "''");
        let query_str = format!("{clean} video game").replace('\'', "''");

        let ps = format!(
            "[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; \
             $q = [uri]::EscapeDataString('{query_str}'); \
             $api = 'https://en.wikipedia.org/w/api.php?action=query&generator=search&gsrsearch=' + $q + '&gsrlimit=1&prop=pageimages&pithumbsize=600&format=json'; \
             $r = Invoke-RestMethod -Uri $api -Headers @{{'User-Agent'='UniEmu/1.0'}} -TimeoutSec 10; \
             $pages = $r.query.pages; \
             if (-not $pages) {{ exit 1 }}; \
             $first = ($pages.PSObject.Properties | Select-Object -First 1).Value; \
             $imgUrl = $first.thumbnail.source; \
             if (-not $imgUrl) {{ exit 1 }}; \
             Invoke-WebRequest -Uri $imgUrl -OutFile '{dest_str}' -Headers @{{'User-Agent'='UniEmu/1.0'}} -UseBasicParsing"
        );

        let out = std::process::Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", &ps])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .ok()?;

        if !out.status.success() || !dest.is_file() {
            let _ = std::fs::remove_file(&dest);
            return None;
        }

        if image::open(&dest).is_err() {
            let _ = std::fs::remove_file(&dest);
            return None;
        }

        Some(dest)
    }
}
