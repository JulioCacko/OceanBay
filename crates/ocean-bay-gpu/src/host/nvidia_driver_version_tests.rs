use super::Host;

#[test]
fn decodes_the_public_version_from_the_umd_build_components() {
    // UMD 32.0.15.7628 is NVIDIA public driver version 576.28.
    assert_eq!(
        Host::nvidia_driver_version_from_umd(0x0020_0000_000f_1dcc),
        57_628
    );
    // UMD 31.0.15.4617 is NVIDIA public driver version 546.17.
    assert_eq!(
        Host::nvidia_driver_version_from_umd(0x001f_0000_000f_1209),
        54_617
    );
    // UMD 32.0.16.1664 is NVIDIA public driver version 616.64 (pins the build digit).
    assert_eq!(
        Host::nvidia_driver_version_from_umd(0x0020_0000_0010_0680),
        61_664
    );
}
