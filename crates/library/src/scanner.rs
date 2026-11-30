// Copyright (c) 2026 JOJIN JOHN. All rights reserved. See LICENSE.
use emu_core::Console;
use std::fs;
use std::path::{Path, PathBuf};

/// Supported game image / executable extensions (lowercase, without leading dot).
/// Note: `.bin` is only matched when a paired `.cue` sheet exists in the same folder.
pub const SUPPORTED_EXTENSIONS: &[&str] = &["iso", "pkg", "xex", "elf", "bin"];

const IGNORED_DIRS: &[&str] = &["target", ".git", "node_modules", "appdata", "__macosx"];

fn should_skip_dir(dir: &Path) -> bool {
    dir.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|name| IGNORED_DIRS.iter().any(|ignored| name.eq_ignore_ascii_case(ignored)))
}

/// Returns `true` if a previously stored `rom_path` is still valid under current
/// scanner rules (not inside an ignored dev/system folder and not a standalone `.bin`).
pub fn is_valid_library_path(path: &Path) -> bool {
    for ancestor in path.ancestors() {
        if should_skip_dir(ancestor) {
            return false;
        }
    }
    let is_eboot = path
        .file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.eq_ignore_ascii_case("eboot.bin"));
    if is_eboot {
        return true;
    }
    let is_bin = path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("bin"));
    if is_bin {
        return has_matching_cue(path);
    }
    let is_elf = path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("elf"));
    if is_elf && path.is_file() {
        return is_valid_ps4_elf(path);
    }
    true
}

/// Returns `true` if `path` is an ELF binary with `EI_OSABI == 0x09` (FreeBSD/OrbisOS userland).
pub fn is_valid_ps4_elf(path: &Path) -> bool {
    use std::io::Read;
    let Ok(mut file) = fs::File::open(path) else {
        return false;
    };
    let mut header = [0u8; 8];
    if file.read_exact(&mut header).is_err() {
        return false;
    }
    &header[0..4] == b"\x7fELF" && header[7] == 0x09
}

/// A game discovered by scanning a folder on disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScannedGame {
    pub id: String,
    pub title: String,
    pub console: Console,
    pub rom_path: PathBuf,
    pub cover_path: Option<PathBuf>,
}

/// Recursively scans `folders` for game files and unpacked game directories.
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
    if should_skip_dir(dir) {
        return;
    }

    // 1. Check if this directory itself is an unpacked PS4/PS5 or Xbox 360 game folder
    if let Some(unpacked) = detect_unpacked_game_folder(dir) {
        out.push(unpacked);
        return;
    }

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
            let cover_path = find_sidecar_cover(&path);
            out.push(ScannedGame {
                id,
                title,
                console,
                rom_path: path,
                cover_path,
            });
        }
    }
}

/// Detects unpacked PS4/PS5 (`eboot.bin`) or Xbox 360 (`default.xex`) game folders.
fn detect_unpacked_game_folder(dir: &Path) -> Option<ScannedGame> {
    let direct_eboot = find_file_case_insensitive(dir, "eboot.bin");
    let uroot_dir = dir.join("uroot");
    let uroot_eboot = if direct_eboot.is_none() && uroot_dir.is_dir() {
        find_file_case_insensitive(&uroot_dir, "eboot.bin")
    } else {
        None
    };

    if let Some(eboot_path) = direct_eboot.or(uroot_eboot) {
        let is_uroot_dir = dir
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.eq_ignore_ascii_case("uroot"));
        let title_dir = if is_uroot_dir {
            dir.parent().unwrap_or(dir)
        } else {
            dir
        };

        let find_meta = |name: &str| {
            find_sce_sys_file(dir, name)
                .or_else(|| find_named_subdir_file(dir, "Sc0", name))
                .or_else(|| {
                    uroot_dir
                        .is_dir()
                        .then(|| find_sce_sys_file(&uroot_dir, name))
                        .flatten()
                })
                .or_else(|| {
                    is_uroot_dir
                        .then(|| {
                            dir.parent().and_then(|p| {
                                find_sce_sys_file(p, name)
                                    .or_else(|| find_named_subdir_file(p, "Sc0", name))
                            })
                        })
                        .flatten()
                })
        };

        let param_json = find_meta("param.json");
        let param_sfo = find_meta("param.sfo");

        let mut console = guess_console(title_dir);
        if console != Console::Ps5 && console != Console::Ps4 {
            console = if param_json.is_some() {
                Console::Ps5
            } else {
                Console::Ps4
            };
        }

        let title = param_json
            .as_deref()
            .and_then(parse_title_from_param_json)
            .or_else(|| param_sfo.as_deref().and_then(parse_title_from_param_sfo))
            .unwrap_or_else(|| title_from_filename(title_dir));

        let cover_path = find_meta("icon0.png")
            .or_else(|| find_meta("pic1.png"))
            .or_else(|| find_folder_cover(title_dir));

        return Some(ScannedGame {
            id: stable_game_id(&eboot_path),
            title,
            console,
            rom_path: eboot_path,
            cover_path,
        });
    }

    if let Some(xex_path) = find_file_case_insensitive(dir, "default.xex") {
        let console = guess_console(&xex_path);
        let title = title_from_filename(dir);
        let cover_path = find_folder_cover(dir);
        return Some(ScannedGame {
            id: stable_game_id(&xex_path),
            title,
            console,
            rom_path: xex_path,
            cover_path,
        });
    }

    None
}

fn find_file_case_insensitive(dir: &Path, target_name: &str) -> Option<PathBuf> {
    let entries = fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_file() {
            if let Some(name) = p.file_name().and_then(|n| n.to_str()) {
                if name.eq_ignore_ascii_case(target_name) {
                    return Some(p);
                }
            }
        }
    }
    None
}

fn find_sce_sys_file(game_dir: &Path, target_name: &str) -> Option<PathBuf> {
    find_named_subdir_file(game_dir, "sce_sys", target_name)
}

fn find_named_subdir_file(game_dir: &Path, subdir_name: &str, target_name: &str) -> Option<PathBuf> {
    let entries = fs::read_dir(game_dir).ok()?;
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            if let Some(name) = p.file_name().and_then(|n| n.to_str()) {
                if name.eq_ignore_ascii_case(subdir_name) {
                    return find_file_case_insensitive(&p, target_name);
                }
            }
        }
    }
    None
}

fn find_folder_cover(dir: &Path) -> Option<PathBuf> {
    for name in ["icon0.png", "cover.png", "cover.jpg", "folder.jpg", "folder.png"] {
        if let Some(p) = find_file_case_insensitive(dir, name) {
            return Some(p);
        }
    }
    None
}

fn find_sidecar_cover(rom_path: &Path) -> Option<PathBuf> {
    let parent = rom_path.parent()?;
    let stem = rom_path.file_stem()?.to_str()?;
    for ext in ["png", "jpg", "jpeg", "webp"] {
        let candidate = parent.join(format!("{stem}.{ext}"));
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    find_folder_cover(parent)
}

/// Parses `"titleName"`, `"title"`, or `"localizedParameters" -> ... -> "titleName"` from PS5 `param.json`.
pub fn parse_title_from_param_json(path: &Path) -> Option<String> {
    let raw = fs::read_to_string(path).ok()?;
    let val: serde_json::Value = serde_json::from_str(&raw).ok()?;

    if let Some(s) = val.get("titleName").and_then(|v| v.as_str()) {
        let trimmed = s.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
    }
    if let Some(s) = val.get("title").and_then(|v| v.as_str()) {
        let trimmed = s.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
    }
    if let Some(loc) = val.get("localizedParameters").and_then(|v| v.as_object()) {
        if let Some(en) = loc.get("en-US").and_then(|v| v.get("titleName")).and_then(|v| v.as_str()) {
            let trimmed = en.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
        for entry in loc.values() {
            if let Some(s) = entry.get("titleName").and_then(|v| v.as_str()) {
                let trimmed = s.trim();
                if !trimmed.is_empty() {
                    return Some(trimmed.to_string());
                }
            }
        }
    }
    None
}

/// Parses the `TITLE` UTF-8 entry from a Sony `param.sfo` binary file.
pub fn parse_title_from_param_sfo(path: &Path) -> Option<String> {
    let bytes = fs::read(path).ok()?;
    if bytes.len() < 20 || &bytes[0..4] != b"\x00PSF" {
        return None;
    }

    let key_table_offset = u32::from_le_bytes(bytes[8..12].try_into().ok()?) as usize;
    let data_table_offset = u32::from_le_bytes(bytes[12..16].try_into().ok()?) as usize;
    let count = u32::from_le_bytes(bytes[16..20].try_into().ok()?) as usize;

    for i in 0..count {
        let entry_off = 20 + i * 16;
        if entry_off + 16 > bytes.len() {
            break;
        }
        let key_off = u16::from_le_bytes(bytes[entry_off..entry_off + 2].try_into().ok()?) as usize;
        let data_fmt = u16::from_le_bytes(bytes[entry_off + 2..entry_off + 4].try_into().ok()?);
        let data_len = u32::from_le_bytes(bytes[entry_off + 4..entry_off + 8].try_into().ok()?) as usize;
        let data_off = u32::from_le_bytes(bytes[entry_off + 12..entry_off + 16].try_into().ok()?) as usize;

        let k_start = key_table_offset + key_off;
        if k_start >= bytes.len() {
            continue;
        }
        let k_end = bytes[k_start..]
            .iter()
            .position(|&b| b == 0)
            .map(|p| k_start + p)
            .unwrap_or(bytes.len());
        let key = std::str::from_utf8(&bytes[k_start..k_end]).ok()?;

        // data_fmt 0x0204 = UTF-8 string
        if key == "TITLE" && data_fmt == 0x0204 {
            let v_start = data_table_offset + data_off;
            let v_end = (v_start + data_len).min(bytes.len());
            if v_start < v_end {
                let slice = &bytes[v_start..v_end];
                let nul_trimmed = slice.split(|&b| b == 0).next().unwrap_or(slice);
                let title = std::str::from_utf8(nul_trimmed).ok()?.trim();
                if !title.is_empty() {
                    return Some(title.to_string());
                }
            }
        }
    }
    None
}

/// Returns `true` if `path` has one of the supported game extensions.
/// Standalone `.bin` files are ignored unless a matching `.cue` file exists alongside them,
/// and standalone `.elf` files must target OrbisOS (`EI_OSABI == 0x09`).
pub fn is_supported_rom(path: &Path) -> bool {
    let Some(ext) = path.extension().and_then(|e| e.to_str()).map(|e| e.to_ascii_lowercase()) else {
        return false;
    };
    if !SUPPORTED_EXTENSIONS.contains(&ext.as_str()) {
        return false;
    }
    if ext == "bin" {
        return has_matching_cue(path);
    }
    if ext == "elf" {
        return is_valid_ps4_elf(path);
    }
    true
}

fn has_matching_cue(bin_path: &Path) -> bool {
    let Some(parent) = bin_path.parent() else {
        return false;
    };
    let Some(stem) = bin_path.file_stem().and_then(|s| s.to_str()) else {
        return false;
    };
    let Ok(entries) = fs::read_dir(parent) else {
        return false;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_file() {
            let ext_ok = p
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("cue"));
            let stem_ok = p
                .file_stem()
                .and_then(|s| s.to_str())
                .is_some_and(|s| s.eq_ignore_ascii_case(stem));
            if ext_ok && stem_ok {
                return true;
            }
        }
    }
    false
}

/// Guesses the target [`Console`] from ancestor folder names first, then file extension.
pub fn guess_console(path: &Path) -> Console {
    for ancestor in path.ancestors() {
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

    match path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .as_deref()
    {
        Some("xex") | Some("iso") => Console::Xbox360,
        Some("pkg") | Some("elf") | Some("bin") => Console::Ps4,
        _ => Console::Ps4,
    }
}

/// Derives a clean display title from a game's filename or folder name.
pub fn title_from_filename(path: &Path) -> String {
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Untitled");

    let mut cleaned = String::with_capacity(stem.len());
    let mut skip_depth = 0usize;
    let mut skip_bracket = 0usize;

    for ch in stem.replace('_', " ").chars() {
        match ch {
            '(' => skip_depth += 1,
            ')' => skip_depth = skip_depth.saturating_sub(1),
            '[' => skip_bracket += 1,
            ']' => skip_bracket = skip_bracket.saturating_sub(1),
            _ if skip_depth == 0 && skip_bracket == 0 => cleaned.push(ch),
            _ => {}
        }
    }

    let collapsed = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.is_empty() {
        stem.to_string()
    } else {
        collapsed
    }
}

/// Deterministic ID derived from the canonicalized or lowercased ROM path.
pub fn stable_game_id(path: &Path) -> String {
    let norm = path.to_string_lossy().to_ascii_lowercase();
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in norm.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("game-{hash:016x}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn guess_console_prefers_folder_then_extension() {
        assert_eq!(
            guess_console(Path::new("/roms/PS5/DemonGame.bin")),
            Console::Ps5
        );
        assert_eq!(
            guess_console(Path::new("/roms/Xbox 360/Halo3.iso")),
            Console::Xbox360
        );
        assert_eq!(
            guess_console(Path::new("/roms/misc/Bloodborne.pkg")),
            Console::Ps4
        );
        assert_eq!(
            guess_console(Path::new("/roms/misc/Gears.xex")),
            Console::Xbox360
        );
    }

    #[test]
    fn title_from_filename_strips_tags_and_underscores() {
        assert_eq!(
            title_from_filename(Path::new("Eclipse_Realms_(USA)_[v1.2].pkg")),
            "Eclipse Realms"
        );
    }

    #[test]
    fn scan_folders_finds_supported_files_recursively() {
        let dir = tempdir().expect("create tempdir");
        let ps4_dir = dir.path().join("PS4");
        fs::create_dir_all(&ps4_dir).expect("mkdir");
        fs::write(ps4_dir.join("Shadow_Quest.pkg"), b"rom").expect("write pkg");
        fs::write(ps4_dir.join("readme.txt"), b"ignore").expect("write txt");

        let scanned = scan_folders(&[dir.path().to_path_buf()]);
        assert_eq!(scanned.len(), 1);
        assert_eq!(scanned[0].title, "Shadow Quest");
        assert_eq!(scanned[0].console, Console::Ps4);
    }

    #[test]
    fn scans_unpacked_ps5_folder_with_param_json_and_icon0() {
        let dir = tempdir().expect("create tempdir");
        let game_dir = dir.path().join("PS5").join("CUSA00001");
        let sce_sys = game_dir.join("sce_sys");
        let data_dir = game_dir.join("data");
        fs::create_dir_all(&sce_sys).expect("mkdir sce_sys");
        fs::create_dir_all(&data_dir).expect("mkdir data");

        fs::write(game_dir.join("eboot.bin"), b"elf").expect("write eboot");
        fs::write(data_dir.join("chunk0.bin"), b"data").expect("should not scan");
        fs::write(sce_sys.join("icon0.png"), b"png").expect("write icon");
        fs::write(
            sce_sys.join("param.json"),
            r#"{"localizedParameters":{"en-US":{"titleName":"Astro Odyssey"}}}"#,
        )
        .expect("write param.json");

        let scanned = scan_folders(&[dir.path().to_path_buf()]);
        assert_eq!(scanned.len(), 1);
        assert_eq!(scanned[0].title, "Astro Odyssey");
        assert_eq!(scanned[0].console, Console::Ps5);
        assert_eq!(scanned[0].rom_path, game_dir.join("eboot.bin"));
        assert_eq!(scanned[0].cover_path, Some(sce_sys.join("icon0.png")));
    }

    #[test]
    fn scans_unpacked_ps4_folder_with_param_sfo() {
        let dir = tempdir().expect("create tempdir");
        let game_dir = dir.path().join("PS4").join("MyGame");
        let sce_sys = game_dir.join("sce_sys");
        fs::create_dir_all(&sce_sys).expect("mkdir");
        fs::write(game_dir.join("eboot.bin"), b"elf").expect("write eboot");

        // Minimal valid SFO with 1 entry: TITLE = "Crimson Knight"
        let mut sfo = Vec::new();
        sfo.extend_from_slice(b"\x00PSF");
        sfo.extend_from_slice(&0x0101u32.to_le_bytes()); // version
        sfo.extend_from_slice(&36u32.to_le_bytes());     // key_table_offset (20 + 16)
        sfo.extend_from_slice(&44u32.to_le_bytes());     // data_table_offset (36 + 8)
        sfo.extend_from_slice(&1u32.to_le_bytes());      // count
        // Entry 0 (16 bytes)
        sfo.extend_from_slice(&0u16.to_le_bytes());      // key_off
        sfo.extend_from_slice(&0x0204u16.to_le_bytes()); // UTF-8
        sfo.extend_from_slice(&15u32.to_le_bytes());     // len
        sfo.extend_from_slice(&16u32.to_le_bytes());     // max_len
        sfo.extend_from_slice(&0u32.to_le_bytes());      // data_off
        sfo.extend_from_slice(b"TITLE\0\0\0");           // 8 bytes key table
        sfo.extend_from_slice(b"Crimson Knight\0");     // 15 bytes data table
        fs::write(sce_sys.join("param.sfo"), &sfo).expect("write sfo");

        let scanned = scan_folders(&[dir.path().to_path_buf()]);
        assert_eq!(scanned.len(), 1);
        assert_eq!(scanned[0].title, "Crimson Knight");
        assert_eq!(scanned[0].console, Console::Ps4);
    }

    #[test]
    fn scans_unpacked_xbox360_folder_with_default_xex() {
        let dir = tempdir().expect("create tempdir");
        let game_dir = dir.path().join("Halo_3_Extracted");
        fs::create_dir_all(&game_dir).expect("mkdir");
        fs::write(game_dir.join("default.xex"), b"xex").expect("write xex");
        fs::write(game_dir.join("extra.bin"), b"bin").expect("should not scan");

        let scanned = scan_folders(&[dir.path().to_path_buf()]);
        assert_eq!(scanned.len(), 1);
        assert_eq!(scanned[0].title, "Halo 3 Extracted");
        assert_eq!(scanned[0].console, Console::Xbox360);
    }

    #[test]
    fn ignores_dev_dirs_and_standalone_bin_files() {
        let dir = tempdir().expect("create tempdir");
        for ignored in ["target/debug", ".git/objects", "node_modules/pkg", "AppData/Local", "__MACOSX"] {
            let p = dir.path().join(ignored);
            fs::create_dir_all(&p).expect("mkdir ignored");
            fs::write(p.join("dep-graph.bin"), b"bin").expect("write bin");
            fs::write(p.join("fake.pkg"), b"pkg").expect("write pkg");
        }
        fs::write(dir.path().join("standalone.bin"), b"bin").expect("write standalone bin");

        let scanned = scan_folders(&[dir.path().to_path_buf()]);
        assert!(scanned.is_empty(), "expected no games, found {scanned:?}");
    }

    #[test]
    fn scans_bin_with_matching_cue() {
        let dir = tempdir().expect("create tempdir");
        let ps4 = dir.path().join("PS4");
        fs::create_dir_all(&ps4).expect("mkdir");
        fs::write(ps4.join("DiscGame.bin"), b"bin").expect("write bin");
        fs::write(ps4.join("DiscGame.cue"), b"FILE \"DiscGame.bin\" BINARY").expect("write cue");

        let scanned = scan_folders(&[dir.path().to_path_buf()]);
        assert_eq!(scanned.len(), 1);
        assert_eq!(scanned[0].title, "DiscGame");
        assert_eq!(scanned[0].console, Console::Ps4);
    }

    #[test]
    fn ignores_kernel_payload_elf_and_accepts_orbisos_elf() {
        let dir = tempdir().expect("create tempdir");
        let ps4 = dir.path().join("PS4");
        fs::create_dir_all(&ps4).expect("mkdir");

        // Kernel/generic ELF (EI_OSABI = 0x00) -> ignored
        fs::write(ps4.join("KernelPayload.elf"), b"\x7fELF\x02\x01\x01\x00").expect("write");
        // OrbisOS userland ELF (EI_OSABI = 0x09) -> accepted
        fs::write(ps4.join("HomebrewApp.elf"), b"\x7fELF\x02\x01\x01\x09").expect("write");

        let scanned = scan_folders(&[dir.path().to_path_buf()]);
        assert_eq!(scanned.len(), 1);
        assert_eq!(scanned[0].title, "HomebrewApp");
        assert_eq!(scanned[0].console, Console::Ps4);
    }
}
