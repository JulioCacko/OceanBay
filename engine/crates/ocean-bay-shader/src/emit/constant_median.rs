// SPDX-License-Identifier: GPL-3.0-or-later
// Informed by Mandy 2.1.0's constant-bound median lowering (GPL-3.0-or-later).
// OceanBay initially limits the shortcut to finite normal bounds; zero,
// subnormal, infinite and NaN bounds retain the existing implementation.

use super::bitcode::{Attr, V};
use super::shader::Shader;

pub(super) fn median(s: &mut Shader, block: usize, a: V, b: V, c: V) -> Option<V> {
    for (lo, hi, value) in [(a, b, c), (a, c, b), (b, c, a)] {
        let (Some(lo_bits), Some(hi_bits)) = (s.m.float_bits(lo), s.m.float_bits(hi)) else { continue; };
        let (low, high) = (f32::from_bits(lo_bits), f32::from_bits(hi_bits));
        if !low.is_normal() || !high.is_normal() { continue; }
        let (lo, hi) = if low <= high { (lo, hi) } else { (hi, lo) };
        let clamped = s.op(block, "binary.f32", Attr::ReadNone, s.t.f32, 35, &[value, lo]);
        return Some(s.op(block, "binary.f32", Attr::ReadNone, s.t.f32, 36, &[clamped, hi]));
    }
    None
}
