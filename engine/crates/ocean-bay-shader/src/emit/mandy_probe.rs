// SPDX-License-Identifier: GPL-3.0-or-later
//! Feature-gated checks of the actual emitted IR, without enabling the
//! foundation's unrelated, absent unit-test source modules.

use super::bitcode::interp::{self, End, Event, Trace};
use super::bitcode::{Bin, Cast, Term, pred};
use super::shader::Shader;

/// Exercise the emitted decal guards independently of the arithmetic that
/// produced their result. Non-finite results are allowed in the unchanged paths.
pub fn check_decal_guards() -> Result<usize, String> {
    let inputs = [
        0u32,
        0x80000000,
        1f32.to_bits(),
        4f32.to_bits(),
        (-1f32).to_bits(),
        0x00800000,
        0x7f7fffff,
        0x7f800000,
        0xff800000,
        0x7fc00001,
    ];
    let outputs = [
        0u32,
        1f32.to_bits(),
        (-1f32).to_bits(),
        0x7f800000,
        0xff800000,
        0x7fc00001,
    ];
    let mut checked = 0;
    for level in 0..=2 {
        for operation in [0, 24, 25, 21] {
            for input in inputs {
                for output in outputs {
                    let mut s = Shader::new(false);
                    s.threads = Some([1, 1, 1]);
                    let block = s.entry;
                    let zero = s.m.i32(0);
                    let opaque = |s: &mut Shader, bits| {
                        let raw = s.m.i32(bits);
                        let raw = s.m.bin(block, Bin::Or, raw, zero);
                        s.m.cast(block, Cast::Bitcast, raw, s.t.f32)
                    };
                    let a = opaque(&mut s, input);
                    let r = opaque(&mut s, output);
                    let r = super::decal_math::guard(&mut s, block, a, r, operation, level);
                    let bits = s.m.cast(block, Cast::Bitcast, r, s.t.i32);
                    let handle = s.root_uav_handle(0);
                    let undef = s.m.undef(s.t.i32);
                    let mask = s.m.i8(1);
                    let align = s.m.i32(4);
                    s.op(
                        block,
                        "rawBufferStore.i32",
                        super::bitcode::Attr::NoUnwind,
                        s.t.void,
                        140,
                        &[handle, zero, undef, bits, undef, undef, undef, mask, align],
                    );
                    s.m.terminate(block, Term::Ret);
                    let trace = interp::run(&s.m, 1);
                    let values: Vec<_> = trace
                        .events
                        .iter()
                        .filter_map(|event| match event {
                            Event::Call { name, args } if name == "dx.op.rawBufferStore.i32" => {
                                args[4].bits()
                            }
                            _ => None,
                        })
                        .collect();
                    let guarded = (level >= 1 && matches!(operation, 24 | 25))
                        || (level >= 2 && operation == 0);
                    let a = f32::from_bits(input);
                    let r = f32::from_bits(output);
                    let expected = if !guarded {
                        output
                    } else if !a.is_finite()
                        || (if operation == 0 { a == 0.0 } else { a <= 0.0 })
                        || (operation != 24 && !r.is_finite())
                    {
                        0
                    } else {
                        output
                    };
                    if trace.end != End::Ret || values != vec![u64::from(expected)] {
                        return Err(format!(
                            "decal guard differs: level {level}, op {operation}, input {input:08x}, result {output:08x}, trace {:?}",
                            values
                        ));
                    }
                    checked += 1;
                }
            }
        }
    }
    Ok(checked)
}

fn program(constant: u32, samples: &[u32], optimized: bool, swap: bool) -> (Shader, usize) {
    let mut s = Shader::new(false);
    s.threads = Some([1, 1, 1]);
    let block = s.entry;
    let output = s.root_uav_handle(0);
    let mut changed = 0;
    for (index, &bits) in samples.iter().enumerate() {
        // Keep the input opaque to constant introspection, but deterministic
        // for the IR interpreter. This is not an algebraic correctness oracle.
        let raw = s.m.i32(bits);
        let zero_word = s.m.i32(0);
        let raw = s.m.bin(block, Bin::Or, raw, zero_word);
        let dynamic = s.m.cast(block, Cast::Bitcast, raw, s.t.f32);
        let constant = s.m.f32(constant);
        let (a, b) = if swap {
            (constant, dynamic)
        } else {
            (dynamic, constant)
        };
        let optimized = optimized
            .then(|| super::legacy_constant::product(&mut s, block, a, b))
            .flatten();
        let result = if let Some(result) = optimized {
            changed += 1;
            result
        } else {
            // Previous legacy-product contract: either zero operand yields +0.
            let product = s.m.bin(block, Bin::Mul, a, b);
            let zero = s.m.f32(0);
            let az = s.m.cmp(block, pred::OEQ, a, zero);
            let bz = s.m.cmp(block, pred::OEQ, b, zero);
            let either = s.m.bin(block, Bin::Or, az, bz);
            s.m.select(block, either, zero, product)
        };
        let result = s.m.cast(block, Cast::Bitcast, result, s.t.i32);
        let offset = s.m.i32((index * 4) as u32);
        let undef = s.m.undef(s.t.i32);
        let mask = s.m.i8(1);
        let align = s.m.i32(4);
        s.op(
            block,
            "rawBufferStore.i32",
            super::bitcode::Attr::NoUnwind,
            s.t.void,
            140,
            &[
                output, offset, undef, result, undef, undef, undef, mask, align,
            ],
        );
    }
    s.m.terminate(block, Term::Ret);
    s.flush_denormals();
    (s, changed)
}

/// Compare real emitted instructions against the old contract, including
/// signed zeros, normals, subnormals, infinities and NaNs in either operand.
pub fn check_legacy_constants() -> Result<usize, String> {
    let mut samples = vec![
        0, 0x80000000, 1, 0x80000001, 0x007fffff, 0x807fffff, 0x00800000, 0x80800000, 0x3f800000,
        0xbf800000, 0x7f7fffff, 0xff7fffff, 0x7f800000, 0xff800000, 0x7fc00000, 0xffc00001,
        0x7f800001,
    ];
    let mut seed = 0x71c35a29u32;
    for _ in 0..256 {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        samples.push(seed);
    }
    let mut checked = 0;
    for constant in [
        0u32, 0x80000000, 1, 0x80000001, 0x3f000000, 0xbf000000, 0x3f800000, 0xbf800000,
        0x00800000, 0x80800000, 0x7f7fffff, 0xff7fffff, 0x7f800000, 0xff800000, 0x7fc00000,
    ] {
        for swap in [false, true] {
            let (reference, _) = program(constant, &samples, false, swap);
            let (candidate, changed) = program(constant, &samples, true, swap);
            let expected_changes = if f32::from_bits(constant).is_normal() {
                samples.len()
            } else {
                0
            };
            if changed != expected_changes {
                return Err(format!("unexpected lowering for {constant:08x}"));
            }
            let a = interp::run(&reference.m, 1);
            let b = interp::run(&candidate.m, 1);
            let writes = |trace: &Trace| -> std::collections::BTreeMap<u64, u64> {
                trace
                    .events
                    .iter()
                    .filter_map(|event| match event {
                        Event::Call { name, args }
                            if name == "dx.op.rawBufferStore.i32"
                                && args[0].bits() == Some(140)
                                && args[8].bits() == Some(1)
                                && args[9].bits() == Some(4) =>
                        {
                            Some((args[2].bits()?, args[4].bits()?))
                        }
                        _ => None,
                    })
                    .collect()
            };
            let (outputs_a, outputs_b) = (writes(&a), writes(&b));
            if a.end != End::Ret
                || b.end != End::Ret
                || outputs_a != outputs_b
                || outputs_a.len() != samples.len()
            {
                return Err(format!(
                    "legacy multiply differs for {constant:08x}, swap={swap}: {} / {}, outputs {} / {}",
                    a.end,
                    b.end,
                    outputs_a.len(),
                    outputs_b.len()
                ));
            }
            checked += samples.len();
        }
    }
    Ok(checked)
}

/// Small baseline/candidate kernels for DXIL validation and real driver pipeline creation.
pub fn pipeline_kernels() -> Vec<super::HostShader> {
    [false, true]
        .into_iter()
        .map(|optimized| {
            let (s, _) = program(
                0xbf000000,
                &[0, 0x80000000, 1, 0x7f800000, 0x7fc00000, 0x3f800000],
                optimized,
                false,
            );
            let root_uavs = s.root_uavs.iter().map(|&(slot, _)| slot).collect();
            super::HostShader {
                stage: crate::native::HwStage::Cs,
                dxil: s.finish_with(0),
                user_data: Vec::new(),
                samplers: Vec::new(),
                static_samplers: Vec::new(),
                root_cbvs: Vec::new(),
                root_srvs: Vec::new(),
                root_uavs,
                root_indexed_views: Vec::new(),
                half_views: Vec::new(),
                half_accesses: 0,
                lds_meetings: [0; 2],
                constant_reads: Vec::new(),
                slot_views: Vec::new(),
                direct_cbvs: Vec::new(),
            }
        })
        .collect()
}

pub fn check_constant_medians() -> Result<usize, String> {
    let samples = [
        0, 0x80000000, 1, 0x80000001, 0x007fffff, 0x807fffff, 0x00800000, 0x80800000, 0x3f800000,
        0xbf800000, 0x7f7fffff, 0xff7fffff, 0x7f800000, 0xff800000, 0x7fc00000, 0xffc00001,
        0x7f800001,
    ];
    let mut checked = 0;
    for (left, right) in [
        (1f32.to_bits(), 2f32.to_bits()),
        ((-2f32).to_bits(), (-1f32).to_bits()),
        ((-1f32).to_bits(), 1f32.to_bits()),
        (0x00800000, 0x7f7fffff),
        (0xff7fffff, 0x7f7fffff),
        (1f32.to_bits(), 1f32.to_bits()),
        (0, 1f32.to_bits()),
        (0x80000000, 1f32.to_bits()),
        (0x7f800000, 1f32.to_bits()),
        (0x7fc00000, 1f32.to_bits()),
        (1, 1f32.to_bits()),
    ] {
        for rotation in 0..3 {
            for &input in &samples {
                let mut traces = Vec::new();
                for optimized in [false, true] {
                    let mut s = Shader::new(false);
                    let block = s.entry;
                    let zero = s.m.i32(0);
                    let input = s.m.i32(input);
                    let dynamic = s.m.bin(block, Bin::Or, input, zero);
                    let dynamic = s.m.cast(block, Cast::Bitcast, dynamic, s.t.f32);
                    let mut args = [s.m.f32(left), s.m.f32(right), dynamic];
                    args.rotate_left(rotation);
                    let [a, b, c] = args;
                    let fast = if optimized {
                        super::constant_median::median(&mut s, block, a, b, c)
                    } else {
                        None
                    };
                    let eligible =
                        f32::from_bits(left).is_normal() && f32::from_bits(right).is_normal();
                    if optimized && fast.is_some() != eligible {
                        return Err("median eligibility changed".into());
                    }
                    let result = fast.unwrap_or_else(|| {
                        let mut op = |code, a, b| {
                            s.op(
                                block,
                                "binary.f32",
                                super::bitcode::Attr::ReadNone,
                                s.t.f32,
                                code,
                                &[a, b],
                            )
                        };
                        let ab = op(35, a, b);
                        let ac = op(35, a, c);
                        let bc = op(35, b, c);
                        let least = op(36, ab, ac);
                        op(36, least, bc)
                    });
                    let bits = s.m.cast(block, Cast::Bitcast, result, s.t.i32);
                    let output = s.root_uav_handle(0);
                    let mask = s.m.i8(1);
                    let align = s.m.i32(4);
                    let undef = s.m.undef(s.t.i32);
                    s.op(
                        block,
                        "rawBufferStore.i32",
                        super::bitcode::Attr::NoUnwind,
                        s.t.void,
                        140,
                        &[output, zero, undef, bits, undef, undef, undef, mask, align],
                    );
                    s.m.terminate(block, Term::Ret);
                    s.flush_denormals();
                    let trace = interp::run(&s.m, 1);
                    if trace.end != End::Ret {
                        return Err(format!("median interpreter failed: {}", trace.end));
                    }
                    let values: Vec<_> = trace
                        .events
                        .iter()
                        .filter_map(|event| match event {
                            Event::Call { name, args } if name == "dx.op.rawBufferStore.i32" => {
                                args[4].bits()
                            }
                            _ => None,
                        })
                        .collect();
                    if values.len() != 1 {
                        return Err("median output not observed".into());
                    }
                    traces.push(values);
                }
                if traces[0] != traces[1] {
                    return Err(format!(
                        "median differs for {left:08x}, {right:08x}, {input:08x}, rotation {rotation}"
                    ));
                }
                checked += 1;
            }
        }
    }
    Ok(checked)
}
