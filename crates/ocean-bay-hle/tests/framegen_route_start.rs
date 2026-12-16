// Copyright (C) 2026 OceanBay contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
#[test]
fn alternative_generators_disable_the_dlss_route_before_device_creation() {
    use ocean_bay_gpu::presentation::framegen::unlocker;
    let folder = std::env::temp_dir().join(format!("oceanbay-route-test-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join("graphics.json");
    unsafe {
        std::env::set_var("OCEANBAY_GRAPHICS_FILE", &path);
        std::env::remove_var("OCEANBAY_FRAME_GENERATOR");
    }
    let write = |generator: &str| std::fs::write(&path, format!(
        "{{\"format\":\"ocean-bay-graphics\",\"frame_generator\":\"{generator}\",\"dlss_fg_rtx2030\":true}}"
    )).unwrap();
    write("dlss");
    ocean_bay_hle::settings::read_route_setting();
    assert!(unlocker::route_setting());
    write("ditto");
    ocean_bay_hle::settings::read_route_setting();
    assert!(!unlocker::route_setting());
    unsafe { std::env::set_var("OCEANBAY_FRAME_GENERATOR", "dlss"); }
    ocean_bay_hle::settings::read_route_setting();
    assert!(unlocker::route_setting(), "environment choice overrides file");
    unsafe { std::env::set_var("OCEANBAY_FRAME_GENERATOR", "mvfg"); }
    ocean_bay_hle::settings::read_route_setting();
    assert!(!unlocker::route_setting());
    unsafe {
        std::env::remove_var("OCEANBAY_FRAME_GENERATOR");
        std::env::remove_var("OCEANBAY_GRAPHICS_FILE");
    }
    std::fs::remove_dir_all(folder).unwrap();
}
