// SPDX-License-Identifier: GPL-3.0-or-later
//! Structural validation and optional pipeline creation. No translated shader is dispatched or saved.
mod compiler;
use pengvin_shader::{
    Addresses, Container, Descriptors, HwStage, RayNodes, ShaderOptions, Target, Wave64,
    native_programs, selected_native_part, translate_gfx10_to_spirv,
};
use std::io::{Read, Write};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut f = std::io::BufReader::new(std::fs::File::open(
        std::env::args_os().nth(1).ok_or("missing cache file")?,
    )?);
    let mut magic = [0; 8];
    f.read_exact(&mut magic)?;
    if &magic != b"VICPSHD1" {
        return Err("unexpected OceanBay cache format".into());
    }
    let driver = std::env::args_os()
        .nth(2)
        .map(|s| compiler::Compiler::open(&s.to_string_lossy()))
        .transpose()?;
    let mut counts = [0usize; 3];
    for _ in 0..512 {
        let mut size = [0; 4];
        f.read_exact(&mut size)?;
        let len = u32::from_le_bytes(size) as usize;
        if len > 16777216 {
            return Err("bad record length".into());
        }
        let mut data = vec![0; len];
        f.read_exact(&mut data)?;
        let container = Container::parse(&data)?;
        let Some(part) = selected_native_part(&container) else {
            continue;
        };
        for prog in native_programs(part.data)? {
            let (index, kind) = match prog.stage {
                HwStage::Cs => (0, "compute"),
                HwStage::Vs => (1, "vertex"),
                HwStage::Ps => (2, "pixel"),
                _ => continue,
            };
            let n = counts[index];
            if n >= 8 {
                continue;
            }
            let mut opts = ShaderOptions::from_native(&prog);
            opts.target = Target {
                descriptors: Descriptors::Indexed,
                addresses: Addresses::Rebased,
                wave64: Wave64::Paired,
                ray_nodes: RayNodes::Lowered,
                nvidia_shapes: true,
                flushes_f32_denormals: false,
                keeps_f32_denormals: false,
                rounds_halves_toward_zero: false,
                pack_half_not_rtz: true,
                turns: false,
                log2: false,
                keeps_nan_payloads: false,
                split_utof: true,
                f2i_sat: false,
                quad_mask_word: true,
                ..Target::default()
            };
            let shader = translate_gfx10_to_spirv(&prog.patched_code(), &opts)?;
            let bytes: Vec<u8> = shader.words.iter().flat_map(|w| w.to_le_bytes()).collect();

            let mut validator = std::process::Command::new("spirv-val")
                .args(["--target-env", "vulkan1.3", "-"])
                .stdin(std::process::Stdio::piped())
                .spawn()?;
            validator
                .stdin
                .take()
                .ok_or("missing validator pipe")?
                .write_all(&bytes)?;
            let status = validator.wait()?;
            if !status.success() {
                return Err("invalid shader".into());
            }
            if let Some(c) = driver.as_ref().filter(|_| index == 0) {
                c.compile(&shader.words)?;
                println!("Created native compute pipeline {n}");
            }
            println!(
                "validated {kind} stage {n} words={} raw={} bvh64={}",
                shader.words.len(),
                shader.uses_raw_desc,
                shader.uses_bvh64
            );
            counts[index] += 1;
            if counts == [8; 3] {
                return Ok(());
            }
        }
    }
    Err(format!("insufficient stages, compute/vertex/pixel counts {counts:?}").into())
}
