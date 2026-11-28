// Copyright (c) 2026 JOJIN JOHN. All rights reserved. See LICENSE.
use image::{imageops, Rgba, RgbaImage};
use slint::{Image, Rgba8Pixel, SharedPixelBuffer};
use std::path::Path;

/// Generates a deterministic, atmospheric cover image and blurred background
/// from a game's ID/title when no external cover image is set.
pub fn load_or_generate_cover_and_bg(
    cover_path: Option<&Path>,
    seed_key: &str,
) -> (Image, Image) {
    if let Some(path) = cover_path {
        if let Ok(dyn_img) = image::open(path) {
            let rgba = dyn_img.to_rgba8();
            let cover = rgba_to_slint_image(&rgba);
            let bg = make_blurred_background(&rgba);
            return (cover, bg);
        }
    }

    let generated = generate_gradient_cover(seed_key, 280, 280);
    let cover = rgba_to_slint_image(&generated);
    let bg = make_blurred_background(&generated);
    (cover, bg)
}

/// Converts an `RgbaImage` into a `slint::Image`.
pub fn rgba_to_slint_image(img: &RgbaImage) -> Image {
    let buffer = SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(
        img.as_raw(),
        img.width(),
        img.height(),
    );
    Image::from_rgba8(buffer)
}

/// Generates a blurred, dimmed widescreen background from cover artwork.
fn make_blurred_background(src: &RgbaImage) -> Image {
    let small = imageops::resize(src, 320, 180, imageops::FilterType::Triangle);
    let mut blurred = imageops::blur(&small, 14.0);

    // Dim slightly so foreground white typography remains high-contrast.
    for pixel in blurred.pixels_mut() {
        pixel[0] = ((pixel[0] as u16 * 155) / 255) as u8;
        pixel[1] = ((pixel[1] as u16 * 165) / 255) as u8;
        pixel[2] = ((pixel[2] as u16 * 185) / 255) as u8;
    }

    rgba_to_slint_image(&blurred)
}

/// Generates a rich procedural gradient + geometric silhouette cover placeholder.
fn generate_gradient_cover(seed_key: &str, width: u32, height: u32) -> RgbaImage {
    let hash = fnv1a_hash(seed_key.as_bytes());
    let palettes: [([u8; 3], [u8; 3], [u8; 3]); 8] = [
        ([18, 36, 88], [76, 132, 232], [180, 215, 255]),   // Cobalt Moon
        ([22, 58, 48], [62, 138, 96], [190, 224, 150]),    // Elder Canopy
        ([10, 26, 62], [38, 108, 206], [140, 210, 255]),   // Orbital Blue
        ([78, 22, 44], [198, 68, 72], [250, 170, 110]),    // Crimson Dusk
        ([28, 48, 38], [88, 126, 78], [218, 226, 168]),    // Moss Ruins
        ([42, 24, 78], [134, 72, 196], [238, 140, 220]),   // Neon Spire
        ([18, 42, 76], [84, 142, 210], [232, 244, 255]),   // Alpine Crest
        ([32, 34, 58], [94, 110, 178], [198, 210, 246]),   // Astral Citadel
    ];

    let (top, mid, glow) = palettes[(hash as usize) % palettes.len()];
    let mut img = RgbaImage::new(width, height);

    let cx = width as f32 * (0.35 + ((hash >> 8) % 35) as f32 / 100.0);
    let cy = height as f32 * (0.28 + ((hash >> 16) % 25) as f32 / 100.0);
    let max_r = (width as f32) * 0.65;

    for y in 0..height {
        let ty = y as f32 / height as f32;
        for x in 0..width {
            let tx = x as f32 / width as f32;

            // Base vertical + slight diagonal blend
            let blend = (ty * 0.8 + tx * 0.2).clamp(0.0, 1.0);
            let mut r = lerp(top[0], mid[0], blend);
            let mut g = lerp(top[1], mid[1], blend);
            let mut b = lerp(top[2], mid[2], blend);

            // Soft radial celestial glow
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            let halo = (1.0 - (dist / max_r).clamp(0.0, 1.0)).powf(2.2);
            r = lerp_f(r, glow[0] as f32, halo * 0.72);
            g = lerp_f(g, glow[1] as f32, halo * 0.72);
            b = lerp_f(b, glow[2] as f32, halo * 0.72);

            // Layered mountain / horizon silhouette at the bottom 32%
            let wave1 = 0.68 + 0.06 * ((tx * 5.5 + (hash % 7) as f32).sin());
            let wave2 = 0.78 + 0.05 * ((tx * 9.2 + 1.4).cos());
            if ty > wave2 {
                r *= 0.25;
                g *= 0.28;
                b *= 0.36;
            } else if ty > wave1 {
                r *= 0.45;
                g *= 0.48;
                b *= 0.58;
            }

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

    img
}

fn lerp(a: u8, b: u8, t: f32) -> f32 {
    a as f32 + (b as f32 - a as f32) * t
}

fn lerp_f(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn fnv1a_hash(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}
