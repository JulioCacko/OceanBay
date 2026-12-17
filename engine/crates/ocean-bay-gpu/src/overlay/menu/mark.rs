// Copyright (C) 2026 the Kelvaroq contributors.
// SPDX-License-Identifier: GPL-3.0-or-later

// OceanBay sunset. Keep the silhouette readable in the 12 px counter and
// use the overlay's existing foreground tint and animation at every size.
fn inside(x: f32, y: f32) -> bool {
    let dx = x - 0.5;
    if y < 0.51 {
        return dx * dx + (y - 0.46).powi(2) <= 0.39 * 0.39;
    }
    let swell = 0.045 * (std::f32::consts::TAU * x).sin();
    let wave = y - swell;
    ((0.60..0.72).contains(&wave) && dx.abs() <= 0.49)
        || ((0.81..0.92).contains(&wave) && dx.abs() <= 0.33)
}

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
                    if inside(sx, sy) {
                        coverage += 255;
                    }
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
    fn sunset_has_two_separate_waves_at_every_size() {
        for size in [12, 16, 24, 64, 96] {
            let (w, h, pixels) = raster(size as f32);
            assert_eq!((w, h), (size, size));
            assert_eq!(pixels.len(), (w * h) as usize);
            let mut filled = false;
            let mut bands = 0;
            for row in pixels.chunks_exact(w as usize) {
                let next = row[(w / 2) as usize] >= 128;
                if next && !filled {
                    bands += 1;
                }
                filled = next;
            }
            assert_eq!(bands, 3, "size {size}");
        }
    }
}
