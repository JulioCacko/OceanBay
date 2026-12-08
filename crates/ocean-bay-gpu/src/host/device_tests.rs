use super::*;

#[test]
fn failure_text_detects_existing_dred_report() {
    for report in [
        "; page fault at 0x1234",
        "; breadcrumbs (done/count, list) []",
        "; no device-removed data from this D3D12",
        "; no breadcrumbs (0x887A0004)",
    ] {
        assert!(has_dred_report(report), "{report}");
    }
    assert!(!has_dred_report("host GPU device removed after a submission"));
}

#[test]
fn only_a_device_without_ray_tracing_is_refused() {
    let none = Some(D3D12_RAYTRACING_TIER_NOT_SUPPORTED.0);
    assert_eq!(ray_queries(none, false), RayQueries::Refused);
    assert_eq!(ray_queries(none, true), RayQueries::AllowedWithout);
    for allow in [false, true] {
        assert_eq!(ray_queries(Some(D3D12_RAYTRACING_TIER_1_0.0), allow), RayQueries::Partial);
        assert_eq!(ray_queries(Some(D3D12_RAYTRACING_TIER_1_1.0), allow), RayQueries::Supported);
        assert_eq!(ray_queries(Some(D3D12_RAYTRACING_TIER_1_1.0 + 1), allow), RayQueries::Supported);
        assert_eq!(ray_queries(None, allow), RayQueries::Unknown);
    }
}

#[test]
fn the_refusal_names_the_tier_the_cards_and_the_way_round() {
    let native = ray_queries_refusal(D3D12_RAYTRACING_TIER_NOT_SUPPORTED.0, false);
    for part in ["DXR tier 0.0", "tier 1.1", "RX 5000", "OCEAN_BAY_ALLOW_NO_RT=1", "not a lost device", SUPPORTED_GPUS] {
        assert!(native.contains(part), "{part:?} in {native}");
    }
    assert!(!native.contains("vkd3d"), "{native}");
    assert!(ray_queries_refusal(0, true).contains("nodxr"));
    assert!(ray_queries_partial(true).contains("nodxr") && !ray_queries_partial(false).contains("nodxr"));
}

#[test]
fn tiers_are_written_as_their_version() {
    assert_eq!(tier_text(D3D12_RAYTRACING_TIER_1_1.0), "1.1");
    assert_eq!(tier_text(D3D12_RAYTRACING_TIER_1_0.0), "1.0");
    assert_eq!(tier_text(0), "0.0");
}

#[test]
fn windows_pipeline_identity_uses_device_instance_across_luid_changes() {
    let mut desc = DXGI_ADAPTER_DESC1 { VendorId: 1, DeviceId: 2, ..Default::default() };
    let a = adapter_identity(&desc, &[65, 0], 1, false).unwrap();
    desc.AdapterLuid.LowPart = 3;
    desc.AdapterLuid.HighPart = 4;
    let restarted = adapter_identity(&desc, &[65, 0], 1, false).unwrap();
    let recased = adapter_identity(&desc, &[97, 0], 1, false).unwrap();
    let other_adapter = adapter_identity(&desc, &[66, 0], 1, false).unwrap();
    assert_eq!(a.adapter, restarted.adapter);
    assert_eq!(a.adapter, recased.adapter);
    assert_ne!(a.adapter, other_adapter.adapter);
    assert!(adapter_identity(&desc, &[0], 1, false).is_none());
    assert!(adapter_identity(&desc, &[65], 1, false).is_none());
    assert!(adapter_identity(&desc, &[65, 0], 0, false).is_none());
}

#[test]
fn headless_adapters_are_named_by_their_description() {
    let mut desc = DXGI_ADAPTER_DESC1 {
        VendorId: 0x10de,
        DeviceId: 0x1f0b,
        ..Default::default()
    };
    desc.Description[..4].copy_from_slice(&[78, 86, 73, 0]);

    let (fallback, used_description) = adapter_identity_name(&desc, None);
    let expected: Vec<u16> = "desc:NVI".encode_utf16().chain([0]).collect();
    assert!(used_description);
    assert_eq!(fallback, expected);
    let (empty_path, used_description) = adapter_identity_name(&desc, Some(&[0, 0]));
    assert!(used_description);
    assert_eq!(empty_path, fallback);
    let (unterminated_path, used_description) = adapter_identity_name(&desc, Some(&[65]));
    assert!(used_description);
    assert_eq!(unterminated_path, fallback);
    let path = [65, 0];
    let (display_name, used_description) = adapter_identity_name(&desc, Some(&path));
    assert!(!used_description);
    assert_eq!(display_name, path);

    let identity = adapter_identity(&desc, &fallback, 1, false).unwrap();
    desc.AdapterLuid.LowPart = 3;
    desc.AdapterLuid.HighPart = 4;
    let (restarted_name, _) = adapter_identity_name(&desc, None);
    let restarted = adapter_identity(&desc, &restarted_name, 1, false).unwrap();
    assert_eq!(identity.adapter, restarted.adapter);

    desc.Description[0] = 110;
    let (recased_name, _) = adapter_identity_name(&desc, None);
    let recased = adapter_identity(&desc, &recased_name, 1, false).unwrap();
    assert_eq!(identity.adapter, recased.adapter);

    let other = DXGI_ADAPTER_DESC1 { VendorId: 0x10de, DeviceId: 0x1f02, ..desc };
    let (other_name, _) = adapter_identity_name(&other, None);
    let other_identity = adapter_identity(&other, &other_name, 1, false).unwrap();
    assert_ne!(identity.adapter, other_identity.adapter);
}
