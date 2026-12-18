// SPDX-License-Identifier: GPL-3.0-or-later
// Adapted from Mandy 2.1.0's legacy_product_in, itself crediting longroad
// 630bdb4 and VIctory-RTX 7ef45ba4. See CREDITS.md.

use super::bitcode::{Bin, V, pred};
use super::shader::Shader;

pub(super) fn enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("OCEANBAY_SHADER_CONSTANT_FLOAT").is_ok_and(|v| v.trim() == "1"))
}

/// A finite normal constant cannot compare equal to zero. Keep the other
/// comparison and +0 selection: ordinary multiplication alone changes -0
/// and 0*NaN/Inf behavior. The caller retains NVIDIA and FTZ gating.
pub(super) fn product(s: &mut Shader, block: usize, a: V, b: V) -> Option<V> {
    let normal = |v| s.m.float_bits(v).is_some_and(|bits| f32::from_bits(bits).is_normal());
    let dynamic = if normal(a) { b } else if normal(b) { a } else { return None; };
    let result = s.m.bin(block, Bin::Mul, a, b);
    let zero = s.m.f32(0);
    let is_zero = s.m.cmp(block, pred::OEQ, dynamic, zero);
    Some(s.m.select(block, is_zero, zero, result))
}
