// Copyright (c) 2026 JOJIN JOHN. All rights reserved. See LICENSE.
use image::{imageops, Rgba, RgbaImage};
use slint::{Image, Rgba8Pixel, SharedPixelBuffer};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

/// Resolves cover art in priority order:
/// 1. Explicit `cover_path`
/// 2. Sidecar art next to `rom_path` (`<stem>.jpg/png`, `cover.jpg/png`, `folder.jpg/png`)
/// 3. Cached cover in `<data_dir>/covers/<game_id>.jpg` or `.png`
/// 4. High-DPI dark gradient fallback (returned with `has_cover = false` so the UI
///    can overlay a crisp vector console badge without baking pixels into the backdrop).
pub fn load_or_generate_cover_and_bg(
    cover_path: Option<&Path>,
    rom_path: Option<&Path>,
    covers_dir: Option<&Path>,
    game_id: &str,
    title: &str,
) -> (Image, Image, bool) {
    if let Some(found) = resolve_cover_file(cover_path, rom_path, covers_dir, game_id) {
        if let Ok(dyn_img) = image::open(&found) {
            let cover_rgba = dyn_img.resize_to_fill(720, 720, imageops::FilterType::Triangle).to_rgba8();
            let bg_rgba = dyn_img.resize_to_fill(960, 540, imageops::FilterType::Triangle).to_rgba8();
            return (rgba_to_slint_image(&cover_rgba), make_cinematic_backdrop(&bg_rgba), true);
        }
    }

    // Attempt to extract embedded icon0.png from PS4 .pkg files and cache it.
    if let Some(rom) = rom_path.filter(|p| {
        p.extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("pkg"))
    }) {
        if let Some(png_bytes) = extract_embedded_png_from_pkg(rom) {
            if let Ok(dyn_img) = image::load_from_memory(&png_bytes) {
                if let Some(dir) = covers_dir {
                    let _ = std::fs::create_dir_all(dir);
                    let _ = std::fs::write(dir.join(format!("{game_id}.png")), &png_bytes);
                }
                let cover_rgba = dyn_img.resize_to_fill(720, 720, imageops::FilterType::Triangle).to_rgba8();
                let bg_rgba = dyn_img.resize_to_fill(960, 540, imageops::FilterType::Triangle).to_rgba8();
                return (rgba_to_slint_image(&cover_rgba), make_cinematic_backdrop(&bg_rgba), true);
            }
        }
    }

    let generated = generate_designed_cover(title, 720, 720);
    let bg_src = generate_designed_cover(title, 960, 540);
    (rgba_to_slint_image(&generated), make_cinematic_backdrop(&bg_src), false)
}

/// Scans the unencrypted metadata region (first 8 MB) of a `.pkg` file for an
/// embedded PNG image (`icon0.png`) and returns its raw bytes if valid.
pub fn extract_embedded_png_from_pkg(pkg_path: &Path) -> Option<Vec<u8>> {
    use std::io::Read;
    const MAX_SCAN: usize = 8 * 1024 * 1024;
    const PNG_SIG: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    const IEND_TRAILER: [u8; 8] = [b'I', b'E', b'N', b'D', 0xAE, 0x42, 0x60, 0x82];

    let file = std::fs::File::open(pkg_path).ok()?;
    let mut buf = Vec::new();
    file.take(MAX_SCAN as u64).read_to_end(&mut buf).ok()?;

    let mut search_from = 0usize;
    while let Some(rel_start) = buf[search_from..].windows(8).position(|w| w == PNG_SIG) {
        let start = search_from + rel_start;
        if let Some(rel_end) = buf[start + 8..].windows(8).position(|w| w == IEND_TRAILER) {
            let end = start + 8 + rel_end + 8;
            if end - start >= 64 && end - start <= 4 * 1024 * 1024 {
                return Some(buf[start..end].to_vec());
            }
        }
        search_from = start + 8;
    }
    None
}

pub fn resolve_cover_file(
    explicit: Option<&Path>,
    rom_path: Option<&Path>,
    covers_dir: Option<&Path>,
    game_id: &str,
) -> Option<PathBuf> {
    if let Some(p) = explicit.filter(|p| p.is_file()) {
        return Some(p.to_path_buf());
    }
    if let Some(rom) = rom_path {
        if let Some(parent) = rom.parent() {
            if let Some(stem) = rom.file_stem().and_then(|s| s.to_str()) {
                for ext in ["jpg", "jpeg", "png", "webp"] {
                    let c = parent.join(format!("{stem}.{ext}"));
                    if c.is_file() {
                        return Some(c);
                    }
                }
            }
            for name in ["cover.jpg", "cover.png", "folder.jpg", "folder.png"] {
                let c = parent.join(name);
                if c.is_file() {
                    return Some(c);
                }
            }
        }
    }
    if let Some(dir) = covers_dir {
        for ext in ["jpg", "jpeg", "png", "webp"] {
            let c = dir.join(format!("{game_id}.{ext}"));
            if c.is_file() {
                return Some(c);
            }
        }
    }
    None
}

/// Removes any cached cover image for `game_id` inside `covers_dir`.
pub fn clear_cached_cover(covers_dir: &Path, game_id: &str) {
    for ext in ["jpg", "jpeg", "png", "webp"] {
        let c = covers_dir.join(format!("{game_id}.{ext}"));
        if c.is_file() {
            let _ = std::fs::remove_file(c);
        }
    }
}

pub fn rgba_to_slint_image(img: &RgbaImage) -> Image {
    let buffer = SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(
        img.as_raw(),
        img.width(),
        img.height(),
    );
    Image::from_rgba8(buffer)
}

/// Produces a mildly blurred, rich cinematic backdrop (brightness preserved for right-side display).
fn make_cinematic_backdrop(src: &RgbaImage) -> Image {
    let blurred = imageops::blur(src, 3.2);
    rgba_to_slint_image(&blurred)
}

/// Curated 12-palette collection for deterministic, non-generic fallback covers.
const PALETTES: [([u8; 3], [u8; 3], [u8; 3]); 12] = [
    ([18, 42, 98], [90, 162, 255], [7, 14, 34]),     // Sapphire Moon
    ([20, 66, 56], [76, 184, 148], [9, 24, 24]),     // Verdant Emerald
    ([64, 24, 96], [168, 108, 255], [14, 8, 32]),    // Royal Amethyst
    ([116, 28, 44], [236, 98, 78], [26, 8, 18]),     // Crimson Ember
    ([22, 54, 96], [110, 198, 245], [8, 18, 36]),    // Glacial Cyan
    ([86, 48, 20], [238, 158, 76], [24, 14, 8]),     // Amber Sunset
    ([24, 34, 82], [96, 126, 248], [8, 10, 28]),     // Cobalt Drift
    ([78, 24, 72], [224, 104, 186], [20, 8, 24]),    // Dusk Rose
    ([32, 62, 46], [148, 186, 96], [12, 22, 16]),    // Moss Sanctum
    ([34, 50, 74], [146, 178, 214], [10, 16, 28]),   // Steel Horizon
    ([96, 36, 28], [228, 128, 88], [24, 10, 10]),    // Terracotta
    ([24, 62, 86], [88, 192, 216], [8, 20, 30]),     // Deep Fjord
];

fn generate_designed_cover(title: &str, width: u32, height: u32) -> RgbaImage {
    let mut hasher = DefaultHasher::new();
    title.to_ascii_lowercase().hash(&mut hasher);
    let h = hasher.finish();

    let (c1, c2, c3) = PALETTES[(h as usize) % PALETTES.len()];
    let angle_flip = ((h >> 8) & 1) == 1;
    let cx1 = 0.25 + (((h >> 12) & 0xff) as f32 / 255.0) * 0.55;
    let cy1 = 0.20 + (((h >> 20) & 0xff) as f32 / 255.0) * 0.50;
    let cx2 = 0.20 + (((h >> 28) & 0xff) as f32 / 255.0) * 0.65;
    let cy2 = 0.35 + (((h >> 36) & 0xff) as f32 / 255.0) * 0.55;

    let mut img = RgbaImage::new(width, height);
    let wf = width.max(1) as f32;
    let hf = height.max(1) as f32;

    for y in 0..height {
        let ty = y as f32 / hf;
        for x in 0..width {
            let tx = x as f32 / wf;
            let grad_t = if angle_flip {
                ((1.0 - tx) * 0.45 + ty * 0.55).clamp(0.0, 1.0)
            } else {
                (tx * 0.45 + ty * 0.55).clamp(0.0, 1.0)
            };

            let d1 = ((tx - cx1).powi(2) + (ty - cy1).powi(2)).sqrt();
            let d2 = ((tx - cx2).powi(2) + (ty - cy2).powi(2)).sqrt();

            // Soft overlapping geometric circles + diagonal light band
            let shape1 = smoothstep(0.46, 0.14, d1) * 0.48;
            let shape2 = smoothstep(0.36, 0.10, d2) * 0.30;
            let band = (1.0 - ((tx * 0.8 + ty * 0.6) - 0.72).abs() * 3.5).clamp(0.0, 1.0) * 0.16;
            let highlight = (shape1 + shape2 + band).clamp(0.0, 0.88);

            let r = lerp(c1[0], c3[0], grad_t) * (1.0 - highlight * 0.35) + c2[0] as f32 * highlight;
            let g = lerp(c1[1], c3[1], grad_t) * (1.0 - highlight * 0.35) + c2[1] as f32 * highlight;
            let b = lerp(c1[2], c3[2], grad_t) * (1.0 - highlight * 0.35) + c2[2] as f32 * highlight;

            // Subtle dark vignette towards the edges for a deep PS5-style dark card look
            let edge_dist = ((tx - 0.5).powi(2) + (ty - 0.5).powi(2)).sqrt();
            let vignette = 1.0 - smoothstep(0.35, 0.85, edge_dist) * 0.38;

            img.put_pixel(
                x,
                y,
                Rgba([
                    (r * vignette).clamp(0.0, 255.0) as u8,
                    (g * vignette).clamp(0.0, 255.0) as u8,
                    (b * vignette).clamp(0.0, 255.0) as u8,
                    255,
                ]),
            );
        }
    }

    img
}

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn lerp(a: u8, b: u8, t: f32) -> f32 {
    a as f32 + (b as f32 - a as f32) * t
}
