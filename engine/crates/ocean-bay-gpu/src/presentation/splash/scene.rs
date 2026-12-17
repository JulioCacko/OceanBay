// Copyright (C) 2026 the Kelvaroq contributors.
// SPDX-License-Identifier: GPL-3.0-or-later

// One immutable 64 KiB mask, rendered from the approved Baylink SVG.
pub const LOGO_ALPHA: &[u8; 256 * 256] = include_bytes!("../../../../../assets/brand/oceanbay-alpha.bin");

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vertex {
    pub pos: [f32; 3],
    pub normal: [f32; 3],
    pub material: f32,
}

pub fn mark() -> Vec<Vertex> {
    [(-1.8, 1.8), (-1.8, -1.8), (1.8, -1.8),
     (-1.8, 1.8), (1.8, -1.8), (1.8, 1.8)]
        .map(|(x, y)| Vertex { pos: [x, y, 0.0], normal: [0.0, 0.0, 1.0], material: 0.0 })
        .to_vec()
}

pub type Mat = [f32; 16];

pub fn identity() -> Mat {
    let mut m = [0.0; 16];
    m[0] = 1.0;
    m[5] = 1.0;
    m[10] = 1.0;
    m[15] = 1.0;
    m
}

pub fn mul(a: &Mat, b: &Mat) -> Mat {
    let mut m = [0.0; 16];
    for c in 0..4 {
        for r in 0..4 {
            m[c * 4 + r] = (0..4).map(|k| a[k * 4 + r] * b[c * 4 + k]).sum();
        }
    }
    m
}

pub fn translate(x: f32, y: f32, z: f32) -> Mat {
    let mut m = identity();
    m[12] = x;
    m[13] = y;
    m[14] = z;
    m
}

pub fn scale(s: f32) -> Mat {
    let mut m = identity();
    m[0] = s;
    m[5] = s;
    m[10] = s;
    m
}

pub fn rot_x(a: f32) -> Mat {
    let (s, c) = a.sin_cos();
    let mut m = identity();
    m[5] = c;
    m[6] = s;
    m[9] = -s;
    m[10] = c;
    m
}

pub fn rot_y(a: f32) -> Mat {
    let (s, c) = a.sin_cos();
    let mut m = identity();
    m[0] = c;
    m[2] = -s;
    m[8] = s;
    m[10] = c;
    m
}

pub fn rot_z(a: f32) -> Mat {
    let (s, c) = a.sin_cos();
    let mut m = identity();
    m[0] = c;
    m[1] = s;
    m[4] = -s;
    m[5] = c;
    m
}

pub fn perspective(fov_y: f32, aspect: f32, near: f32, far: f32, shift: f32) -> Mat {
    let f = 1.0 / (fov_y / 2.0).tan();
    let mut m = [0.0; 16];
    m[0] = f / aspect;
    m[5] = f;
    m[9] = -shift;
    m[10] = far / (near - far);
    m[11] = -1.0;
    m[14] = near * far / (near - far);
    m
}

pub const CAMERA_Z: f32 = 7.4;
pub const FOV_Y: f32 = 41.0 * std::f32::consts::PI / 180.0;
pub const SHIFT: f32 = 0.2;
pub const WORDMARK_TOP: f32 = 0.72;

#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub scale: f32,
    pub rig_y: f32,
    pub rot: [f32; 3],
    pub glow: f32,
}

pub fn pose(t: f32, _pointer: (f32, f32)) -> Pose {
    let x = (t / 0.6).clamp(0.0, 1.0);
    let intro = (x * std::f32::consts::FRAC_PI_2).sin();
    Pose { scale: 0.74 + 0.04 * intro, rig_y: 0.0, rot: [0.0; 3], glow: 0.65 }
}

impl Pose {
    pub fn model(&self) -> Mat {
        let r = mul(&mul(&rot_x(self.rot[0]), &rot_y(self.rot[1])), &rot_z(self.rot[2]));
        mul(&mul(&translate(0.0, self.rig_y, 0.0), &scale(self.scale)), &r)
    }

    pub fn glow_quad(&self) -> ([f32; 3], f32) {
        ([0.0, self.rig_y, -1.2 * self.scale], 4.4 * self.scale)
    }
}

pub fn view_projection(aspect: f32) -> Mat {
    mul(&perspective(FOV_Y, aspect, 0.1, 100.0, SHIFT), &translate(0.0, 0.0, -CAMERA_Z))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn baylink_mask_has_three_real_counters_and_transparent_padding() {
        assert!(LOGO_ALPHA.iter().any(|&alpha| alpha == 255));
        for (x, y) in [(96, 128), (176, 88), (176, 168), (0, 0), (255, 255)] {
            assert_eq!(LOGO_ALPHA[y * 256 + x], 0);
        }
        for (x, y) in [(40, 128), (140, 128), (224, 88), (224, 168)] {
            assert!(LOGO_ALPHA[y * 256 + x] > 200);
        }
        let vertices = mark();
        assert_eq!(vertices.len(), 6);
        assert!(vertices.iter().all(|v| v.pos.iter().chain(&v.normal).all(|x| x.is_finite())));
    }

    #[test]
    fn settled_mark_does_not_spin_or_follow_the_pointer() {
        let a = pose(2.0, (-1.0, 1.0));
        let b = pose(90.0, (1.0, -1.0));
        assert_eq!(a.model(), b.model());
        assert_eq!(a.rot, [0.0; 3]);
        assert_eq!(a.rig_y, 0.0);
    }

    #[test]
    fn startup_mark_leaves_room_for_the_wordmark() {
        let model = pose(2.0, (0.0, 0.0)).model();
        for aspect in [1.0, 720.0 / 440.0, 2.0] {
            let transform = mul(&view_projection(aspect), &model);
            for vertex in mark() {
                let point = [vertex.pos[0], vertex.pos[1], vertex.pos[2], 1.0];
                let clip = |row: usize| (0..4).map(|col| transform[col * 4 + row] * point[col]).sum::<f32>();
                let y = (1.0 - clip(1) / clip(3)) * 0.5;
                assert!(y > 0.04 && y < WORDMARK_TOP - 0.03, "mark y={y}");
            }
        }
    }
}
