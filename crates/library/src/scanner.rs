// Copyright (c) 2026 JOJIN JOHN. All rights reserved. See LICENSE.
use emu_core::Console;
use std::fs;
use std::path::{Path, PathBuf};

/// Supported game image / executable extensions (lowercase, without leading dot).
pub const SUPPORTED_EXTENSIONS: &[&str] = &["iso", "pkg", "xex", "elf", "bin"];

/// A game discovered by scanning a folder on disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScannedGame {
    pub id: String,
    pub title: String,
    pub console: Console,
    pub rom_path: PathBuf,
}

/// Recursively scans `folders` for game files matching [`SUPPORTED_EXTENSIONS`].
pub fn scan_folders(folders: &[PathBuf]) -> Vec<ScannedGame> {
    let mut found = Vec::new();
    for root in folders {
        if root.is_dir() {
            scan_dir_recursive(root, &mut found);
        }
    }
    found
}

fn scan_dir_recursive(dir: &Path, out: &mut Vec<ScannedGame>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            scan_dir_recursive(&path, out);
        } else if path.is_file() && is_supported_rom(&path) {
            let console = guess_console(&path);
            let title = title_from_filename(&path);
            let id = stable_game_id(&path);
            out.push(ScannedGame {
                id,
                title,
                console,
                rom_path: path,
            });
        }
    }
}

/// Returns `true` if `path` has one of the supported game extensions.
pub fn is_supported_rom(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .is_some_and(|ext| SUPPORTED_EXTENSIONS.contains(&ext.as_str()))
}

/// Guesses the target [`Console`] from ancestor folder names first, then file extension.
pub fn guess_console(path: &Path) -> Console {
    // Check ancestor folder names from closest parent upwards
    for ancestor in path.ancestors().skip(1) {
        if let Some(name) = ancestor.file_name().and_then(|n| n.to_str()) {
            let lower = name.to_ascii_lowercase();
            if lower.contains("ps5") || lower.contains("playstation 5") || lower.contains("playstation5") {
                return Console::Ps5;
            }
            if lower.contains("ps4") || lower.contains("playstation 4") || lower.contains("playstation4") {
                return Console::Ps4;
            }
            if lower.contains("xbox series") || lower.contains("xboxseries") || lower.contains("xsx") {
                return Console::XboxSeries;
            }
            if lower.contains("xbox one") || lower.contains("xboxone") || lower.contains("xbone") {
                return Console::XboxOne;
            }
            if lower.contains("xbox 360") || lower.contains("xbox360") || lower.contains("x360") {
                return Console::Xbox360;
            }
        }
    }

    // Fallback by extension
    match path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .as_deref()
    {
        Some("xex") => Console::Xbox360,
        Some("pkg") | Some("elf") => Console::Ps4,
        Some("iso") | Some("bin") => Console::Xbox360,
        _ => Console::Ps4,
    }
}

/// Derives a clean display title from a game's filename.
pub fn title_from_filename(path: &Path) -> String {
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Untitled Game");

    // Strip parenthesized / bracketed region or serial tags like (USA) or [CUSA00001]
    let mut cleaned = String::with_capacity(stem.len());
    let mut paren_depth = 0usize;
    let mut bracket_depth = 0usize;

    for ch in stem.chars() {
        match ch {
            '(' => paren_depth += 1,
            ')' => paren_depth = paren_depth.saturating_sub(1),
            '[' => bracket_depth += 1,
            ']' => bracket_depth = bracket_depth.saturating_sub(1),
            _ if paren_depth == 0 && bracket_depth == 0 => {
                if ch == '_' || ch == '.' {
                    cleaned.push(' ');
                } else {
                    cleaned.push(ch);
                }
            }
            _ => {}
        }
    }

    let collapsed: Vec<&str> = cleaned.split_whitespace().collect();
    if collapsed.is_empty() {
        stem.to_string()
    } else {
        collapsed.join(" ")
    }
}

/// Produces a deterministic hex ID for a ROM path.
pub fn stable_game_id(path: &Path) -> String {
    let normalized = path.to_string_lossy().to_ascii_lowercase();
    let mut hash: u64 = 0xcbf29ce484222325;
    for b in normalized.as_bytes() {
        hash ^= *b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("game-{hash:016x}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{self, File};
    use tempfile::tempdir;

    #[test]
    fn title_from_filename_strips_tags_and_underscores() {
        let p = Path::new("C:/Games/PS5/Eclipse_Realms_(USA)_[PPSA01234].pkg");
        assert_eq!(title_from_filename(p), "Eclipse Realms");
    }

    #[test]
    fn guess_console_prefers_folder_then_extension() {
        assert_eq!(
            guess_console(Path::new("/roms/PS5/Solaris.pkg")),
            Console::Ps5
        );
        assert_eq!(
            guess_console(Path::new("/roms/Xbox Series/Aether.iso")),
            Console::XboxSeries
        );
        assert_eq!(
            guess_console(Path::new("/roms/misc/halo.xex")),
            Console::Xbox360
        );
    }

    #[test]
    fn scan_folders_finds_supported_files_recursively() {
        let dir = tempdir().expect("tempdir");
        let ps5_dir = dir.path().join("PS5");
        let x360_dir = dir.path().join("Xbox 360");
        fs::create_dir_all(&ps5_dir).expect("mkdir ps5");
        fs::create_dir_all(&x360_dir).expect("mkdir x360");

        File::create(ps5_dir.join("Eclipse_Realms.pkg")).expect("pkg");
        File::create(x360_dir.join("Frostpeak.xex")).expect("xex");
        File::create(x360_dir.join("readme.txt")).expect("txt");

        let scanned = scan_folders(&[dir.path().to_path_buf()]);
        assert_eq!(scanned.len(), 2);
        assert!(scanned.iter().any(|g| g.console == Console::Ps5 && g.title == "Eclipse Realms"));
        assert!(scanned.iter().any(|g| g.console == Console::Xbox360 && g.title == "Frostpeak"));
    }
}
