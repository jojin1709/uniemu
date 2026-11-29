// Copyright (c) 2026 JOJIN JOHN. All rights reserved. See LICENSE.
use std::path::{Path, PathBuf};

/// Returns `true` if online cover lookup should be skipped (homebrew/test/sample entries).
pub fn should_skip_online_lookup(title: &str, rom_path: &Path) -> bool {
    let in_homebrew_dir = rom_path.components().any(|c| {
        c.as_os_str()
            .to_str()
            .is_some_and(|s| s.eq_ignore_ascii_case("homebrew"))
    });
    if in_homebrew_dir {
        return true;
    }

    let lower = title.to_ascii_lowercase();
    ["homebrew", "hello world", "sample", "test"]
        .iter()
        .any(|kw| lower.contains(kw))
}

/// Fetches cover art for `title` from Wikipedia's free public API and saves it
/// under `<covers_dir>/<game_id>.jpg`. Only accepts pages whose description or
/// extract explicitly identifies the subject as a video game.
pub fn fetch_cover_for_game(
    title: &str,
    rom_path: &Path,
    game_id: &str,
    covers_dir: &Path,
) -> Option<PathBuf> {
    if should_skip_online_lookup(title, rom_path) {
        return None;
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = (game_id, covers_dir);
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
             $api = 'https://en.wikipedia.org/w/api.php?action=query&generator=search&gsrsearch=' + $q + '&gsrlimit=1&prop=pageimages|description|extracts&exintro=1&explaintext=1&exsentences=3&pithumbsize=600&format=json'; \
             $r = Invoke-RestMethod -Uri $api -Headers @{{'User-Agent'='UniEmu/1.0'}} -TimeoutSec 10; \
             $pages = $r.query.pages; \
             if (-not $pages) {{ exit 1 }}; \
             $first = ($pages.PSObject.Properties | Select-Object -First 1).Value; \
             $meta = (($first.description + ' ' + $first.extract) | Out-String).ToLowerInvariant(); \
             if ($meta -notmatch 'video game') {{ exit 1 }}; \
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

#[cfg(test)]
mod tests {
    use super::should_skip_online_lookup;
    use std::path::Path;

    #[test]
    fn skips_homebrew_and_test_titles() {
        assert!(should_skip_online_lookup(
            "OpenOrbis Hello World",
            Path::new("C:/Users/test/AppData/Local/UniEmu/homebrew/PS4/XAVATAR.elf")
        ));
        assert!(should_skip_online_lookup(
            "My Sample Game",
            Path::new("C:/Games/PS4/sample.pkg")
        ));
        assert!(!should_skip_online_lookup(
            "Bloodborne",
            Path::new("C:/Games/PS4/Bloodborne/eboot.bin")
        ));
    }
}
