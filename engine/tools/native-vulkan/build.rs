use std::{env, path::PathBuf, process::Command};

fn main() {
    for shader in ["check.comp", "check.vert", "check.frag"] {
        let input = format!("src/{shader}");
        println!("cargo:rerun-if-changed={input}");
        let out = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join(format!("{shader}.spv"));
        let status = Command::new("glslc")
            .args(["--target-env=vulkan1.3", &input, "-o"])
            .arg(out)
            .status()
            .expect("install glslc from the Vulkan SDK");
        assert!(
            status.success(),
            "Vulkan shader compilation failed for {input}"
        );
    }
}
