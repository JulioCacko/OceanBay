#[cfg(test)]
mod cache_tests;

#[cfg(test)]
mod gpu_trim_tests;

#[cfg(test)]
#[path = "../../../crates/ocean-bay-gpu/src/memory/card_budget/standby.rs"]
mod standby;

#[cfg(test)]
#[path = "../../../crates/ocean-bay-gpu/src/host/removal_mark.rs"]
mod removal_mark;

#[cfg(test)]
#[path = "../../../crates/ocean-bay-hle/src/modules/media/title_priority.rs"]
mod title_priority;

#[cfg(test)]
#[path = "../../../crates/ocean-bay-hle/src/modules/storage/dstorage/archive_retry.rs"]
mod archive_retry;

// The standalone cache checks inject an unavailable volume query. Tests that
// load a store supply explicit space readings; write-batch tests verify that
// an unavailable reading stops growth. Production uses the real OS query.
#[cfg(test)]
mod modules {
    pub mod storage {
        pub mod local {
            pub fn host_space(_: &std::path::Path) -> Option<(u64, u64)> {
                None
            }
        }
    }
}

fn main() {
    let count = ocean_bay_shader::emit::mandy_probe::check_legacy_constants()
        .expect("emitted shader IR must preserve the legacy multiply contract");
    println!("{count} emitted-IR legacy multiply cases passed");
    let median_count = ocean_bay_shader::emit::mandy_probe::check_constant_medians()
        .expect("emitted median clamp must preserve the existing contract");
    println!("{median_count} emitted-IR constant median cases passed");
    let decal_count = ocean_bay_shader::emit::mandy_probe::check_decal_guards()
        .expect("emitted decal guards must preserve the hash-scoped finite-math contract");
    println!("{decal_count} emitted-IR decal guard cases passed");
    if std::env::args().any(|s| s == "--gpu") {
        let host =
            ocean_bay_shader::emit::host::Host::new().expect("hardware D3D12 device required");
        let validator_path = ocean_bay_shader::emit::validator::Validator::default_path();
        let mut validator =
            ocean_bay_shader::emit::validator::Validator::load(validator_path.as_deref())
                .expect("DXIL validator required");
        let kernels = ocean_bay_shader::emit::mandy_probe::pipeline_kernels();
        for mut kernel in kernels {
            validator
                .validate(&mut kernel.dxil)
                .expect("generated shader must validate");
            host.compute_pipeline(&kernel)
                .expect("driver must accept generated compute pipeline");
        }
        println!(
            "2 baseline/candidate kernels passed DXIL validation and hardware pipeline creation"
        );
        let arguments: Vec<_> = std::env::args().collect();
        let nvidia_wave32 = arguments.iter().any(|arg| arg == "--nvidia-wave32");
        if nvidia_wave32 {
            ocean_bay_shader::emit::set_host_vendor(ocean_bay_shader::emit::Vendor::Nvidia);
            ocean_bay_shader::emit::set_host_max_wave(32);
        }
        if let Some(index) = arguments.iter().position(|arg| arg == "--visual-corpus") {
            let path = arguments
                .get(index + 1)
                .expect("--visual-corpus needs created-shaders.bin");
            let bytes = std::fs::read(path).expect("read raw shader containers");
            let mut rest = bytes
                .strip_prefix(b"VICPSHD1")
                .expect("raw shader container store tag");
            let mut found = std::collections::BTreeSet::new();
            while !rest.is_empty() {
                let (size, body) = rest.split_at_checked(4).expect("complete record size");
                let size = u32::from_le_bytes(size.try_into().unwrap()) as usize;
                let (container, after) =
                    body.split_at_checked(size).expect("complete shader record");
                rest = after;
                let digest = blake3::hash(container);
                let key = u64::from_be_bytes(digest.as_bytes()[..8].try_into().unwrap());
                if !matches!(key, 0xb96880482a17f632 | 0xc4183d3cbee28e8e) || !found.insert(key) {
                    continue;
                }
                let translate = || ocean_bay_shader::emit::translate(container);
                let mut shader = if nvidia_wave32 {
                    ocean_bay_shader::emit::with_host_wave(32, translate)
                } else {
                    translate()
                }
                .expect("translate hash-matched decal shader");
                validator
                    .validate(&mut shader.dxil)
                    .expect("decal DXIL must validate");
                if shader.stage == ocean_bay_shader::HwStage::Cs {
                    host.compute_pipeline(&shader)
                        .expect("driver must accept hash-matched compute shader");
                    println!(
                        "{key:016x}: compute shader translated, DXIL validated and hardware pipeline created"
                    );
                } else {
                    println!(
                        "{key:016x}: {:?} translated and DXIL validated; graphics pipeline validation requires its matching game stages",
                        shader.stage
                    );
                }
            }
            assert_eq!(
                found.len(),
                2,
                "both exact decal shader hashes must exist in the captured corpus"
            );
        }
    }
}
