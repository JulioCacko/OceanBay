// Copyright (C) 2026 the OceanBay contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Hash-scoped finite decal math adapted from Mandy 2.1.0.

use super::bitcode::{Bin, Cast, V, pred};
use super::shader::Shader;

pub(super) fn level(hash: u64) -> u8 {
    if std::env::var_os("OCEANBAY_DECAL_FINITE_MATH").is_some_and(|value| value == "0") {
        return 0;
    }
    match hash {
        0xb968_8048_2a17_f632 => 1,
        0xc418_3d3c_bee2_8e8e => 2,
        _ => 0,
    }
}

fn finite(s: &mut Shader, block: usize, value: V) -> V {
    let bits = s.m.cast(block, Cast::Bitcast, value, s.t.i32);
    let exponent = s.m.i32(0x7f800000);
    let masked = s.m.bin(block, Bin::And, bits, exponent);
    s.m.cmp(block, pred::NE, masked, exponent)
}

/// `operation`: 0 reciprocal, 24 square root, 25 reciprocal square root.
/// Other shaders and operations retain their existing arithmetic unchanged.
pub(super) fn guard(
    s: &mut Shader,
    block: usize,
    input: V,
    result: V,
    operation: u32,
    level: u8,
) -> V {
    if !((level >= 1 && matches!(operation, 24 | 25)) || (level >= 2 && operation == 0)) {
        return result;
    }
    let zero = s.m.f32(0);
    let domain = s.m.cmp(
        block,
        if operation == 0 { pred::ONE } else { pred::OGT },
        input,
        zero,
    );
    let finite_input = finite(s, block, input);
    let valid = s.m.bin(block, Bin::And, domain, finite_input);
    let mut result = s.m.select(block, valid, result, zero);
    if operation != 24 {
        let finite_result = finite(s, block, result);
        result = s.m.select(block, finite_result, result, zero);
    }
    result
}
