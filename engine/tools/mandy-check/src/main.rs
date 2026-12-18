#[cfg(test)]
mod cache_tests;

// The standalone cache checks inject an unavailable volume query. Tests that
// load a store supply explicit space readings; write-batch tests verify that
// an unavailable reading stops growth. Production uses the real OS query.
#[cfg(test)]
mod modules { pub mod storage { pub mod local {
    pub fn host_space(_: &std::path::Path) -> Option<(u64, u64)> { None }
} } }

fn main() {
    let count = ocean_bay_shader::emit::mandy_probe::check_legacy_constants()
        .expect("emitted shader IR must preserve the legacy multiply contract");
    println!("{count} emitted-IR legacy multiply cases passed");
    let median_count = ocean_bay_shader::emit::mandy_probe::check_constant_medians()
        .expect("emitted median clamp must preserve the existing contract");
    println!("{median_count} emitted-IR constant median cases passed");
    if std::env::args().any(|s| s == "--gpu") {
        let host = ocean_bay_shader::emit::host::Host::new().expect("hardware D3D12 device required");
        let validator_path = ocean_bay_shader::emit::validator::Validator::default_path();
        let mut validator = ocean_bay_shader::emit::validator::Validator::load(validator_path.as_deref())
            .expect("DXIL validator required");
        let kernels = ocean_bay_shader::emit::mandy_probe::pipeline_kernels();
        for mut kernel in kernels {
            validator.validate(&mut kernel.dxil).expect("generated shader must validate");
            host.compute_pipeline(&kernel).expect("driver must accept generated compute pipeline");
        }
        println!("2 baseline/candidate kernels passed DXIL validation and hardware pipeline creation");
    }
}
