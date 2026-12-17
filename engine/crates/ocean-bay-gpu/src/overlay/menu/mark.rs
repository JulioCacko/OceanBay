// Copyright (C) 2026 the Kelvaroq contributors.
// SPDX-License-Identifier: GPL-3.0-or-later

// The approved Baylink SVG supplies the same alpha mask as the startup window.
// Keep the overlay's existing foreground tint at every size.
const ALPHA: &[u8; 256 * 256] = include_bytes!("../../../../../assets/brand/oceanbay-alpha.bin");

pub(super) fn raster(height: f32) -> (u32, u32, Vec<u8>) {
    let size = height.max(1.).round() as u32;
    let mut pixels = Vec::with_capacity((size * size) as usize);
    let scale = 1.0 / (4.0 * size as f32);
    for y in 0..size {
        for x in 0..size {
            let mut coverage = 0;
            for dy in 0..4 {
                for dx in 0..4 {
                    let sx = ((4 * x + dx) as f32 + 0.5) * scale;
                    let sy = ((4 * y + dy) as f32 + 0.5) * scale;
                    let column = (sx * 256.0).clamp(0.0, 255.0) as usize;
                    let row = (sy * 256.0).clamp(0.0, 255.0) as usize;
                    coverage += ALPHA[row * 256 + column] as u32;
                }
            }
            pixels.push((coverage / 16) as u8);
        }
    }
    (size, size, pixels)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn baylink_preserves_its_three_counters_at_every_size() {
        for size in [12, 16, 24, 64, 96] {
            let (w, h, pixels) = raster(size as f32);
            assert_eq!((w, h), (size, size));
            assert_eq!(pixels.len(), (w * h) as usize);
            assert!(pixels.iter().any(|&value| value > 200));
            for (x, y) in [(96, 128), (176, 88), (176, 168)] {
                let column = x * size / 256;
                let row = y * size / 256;
                assert!(pixels[(row * w + column) as usize] < 128, "closed counter at size {size}");
            }
        }
    }
}
