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
/// 4. Designed deterministic fallback art (unique palette + soft shapes + initials)
pub fn load_or_generate_cover_and_bg(
    cover_path: Option<&Path>,
    rom_path: Option<&Path>,
    covers_dir: Option<&Path>,
    game_id: &str,
    title: &str,
) -> (Image, Image) {
    if let Some(found) = resolve_cover_file(cover_path, rom_path, covers_dir, game_id) {
        if let Ok(dyn_img) = image::open(&found) {
            let cover_rgba = dyn_img.resize_to_fill(360, 360, imageops::FilterType::Triangle).to_rgba8();
            let bg_rgba = dyn_img.resize_to_fill(720, 405, imageops::FilterType::Triangle).to_rgba8();
            return (rgba_to_slint_image(&cover_rgba), make_cinematic_backdrop(&bg_rgba));
        }
    }

    let generated = generate_designed_cover(title, 360, 360);
    let bg_src = generate_designed_cover(title, 720, 405);
    (rgba_to_slint_image(&generated), make_cinematic_backdrop(&bg_src))
}

fn resolve_cover_file(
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

            img.put_pixel(
                x,
                y,
                Rgba([
                    r.clamp(0.0, 255.0) as u8,
                    g.clamp(0.0, 255.0) as u8,
                    b.clamp(0.0, 255.0) as u8,
                    255,
                ]),
            );
        }
    }

    // Draw large, low-opacity initials in the center-right
    let initials = extract_initials(title);
    draw_initials(&mut img, &initials);
    img
}

fn extract_initials(title: &str) -> String {
    let words: Vec<&str> = title
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    match words.len() {
        0 => "UE".to_string(),
        1 => words[0].chars().take(2).collect::<String>().to_ascii_uppercase(),
        _ => {
            let a = words[0].chars().next().unwrap_or('U');
            let b = words[1].chars().next().unwrap_or('E');
            format!("{a}{b}").to_ascii_uppercase()
        }
    }
}

fn draw_initials(img: &mut RgbaImage, text: &str) {
    let chars: Vec<char> = text.chars().take(2).collect();
    if chars.is_empty() {
        return;
    }
    let w = img.width() as i32;
    let h = img.height() as i32;
    let cell = (h / 24).max(4);
    let glyph_w = 5 * cell;
    let glyph_h = 7 * cell;
    let gap = cell * 2;
    let total_w = chars.len() as i32 * glyph_w + (chars.len() as i32 - 1) * gap;
    let start_x = (w - total_w) / 2;
    let start_y = (h - glyph_h) / 2;

    for (idx, ch) in chars.iter().enumerate() {
        let rows = glyph_5x7(*ch);
        let gx = start_x + idx as i32 * (glyph_w + gap);
        for (ry, row_bits) in rows.iter().enumerate() {
            for rx in 0..5 {
                if (row_bits >> (4 - rx)) & 1 == 1 {
                    let px0 = gx + rx * cell;
                    let py0 = start_y + ry as i32 * cell;
                    blend_rect(img, px0, py0, cell, cell, [255, 255, 255], 0.16);
                }
            }
        }
    }
}

fn blend_rect(img: &mut RgbaImage, x0: i32, y0: i32, w: i32, h: i32, rgb: [u8; 3], alpha: f32) {
    let max_x = img.width() as i32;
    let max_y = img.height() as i32;
    for y in y0.max(0)..(y0 + h).min(max_y) {
        for x in x0.max(0)..(x0 + w).min(max_x) {
            let p = img.get_pixel_mut(x as u32, y as u32);
            p.0[0] = ((p.0[0] as f32) * (1.0 - alpha) + (rgb[0] as f32) * alpha) as u8;
            p.0[1] = ((p.0[1] as f32) * (1.0 - alpha) + (rgb[1] as f32) * alpha) as u8;
            p.0[2] = ((p.0[2] as f32) * (1.0 - alpha) + (rgb[2] as f32) * alpha) as u8;
        }
    }
}

fn glyph_5x7(c: char) -> [u8; 7] {
    match c {
        'A' => [0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'B' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110],
        'C' => [0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110],
        'D' => [0b11100, 0b10010, 0b10001, 0b10001, 0b10001, 0b10010, 0b11100],
        'E' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111],
        'F' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000],
        'G' => [0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01110],
        'H' => [0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'I' => [0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        'J' => [0b00111, 0b00010, 0b00010, 0b00010, 0b10010, 0b10010, 0b01100],
        'K' => [0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001],
        'L' => [0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111],
        'M' => [0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001],
        'N' => [0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001],
        'O' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'P' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000],
        'Q' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101],
        'R' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001],
        'S' => [0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110],
        'T' => [0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100],
        'U' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'V' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100],
        'W' => [0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b11011, 0b10001],
        'X' => [0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001],
        'Y' => [0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100],
        'Z' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111],
        '0' => [0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110],
        '1' => [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        '2' => [0b01110, 0b10001, 0b00001, 0b00110, 0b01000, 0b10000, 0b11111],
        '3' => [0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110],
        '4' => [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010],
        '5' => [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110],
        '6' => [0b01110, 0b10000, 0b11110, 0b10001, 0b10001, 0b10001, 0b01110],
        '7' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000],
        '8' => [0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110],
        '9' => [0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00001, 0b01110],
        _ => [0b00000; 7],
    }
}

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn lerp(a: u8, b: u8, t: f32) -> f32 {
    a as f32 + (b as f32 - a as f32) * t
}
