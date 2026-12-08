/// Whether the device supports `SV_Barycentrics`
/// (`D3D12_OPTIONS3.BarycentricsSupported`), `None` if the query fails.
pub(crate) fn barycentrics_supported(device: &ID3D12Device) -> Option<bool> {
    let mut options = D3D12_FEATURE_DATA_D3D12_OPTIONS3::default();
    // SAFETY: a plain query into a struct of its size.
    let asked = unsafe {
        device.CheckFeatureSupport(
            D3D12_FEATURE_D3D12_OPTIONS3,
            (&raw mut options).cast(),
            size_of_val(&options) as u32,
        )
    };
    asked.is_ok().then_some(options.BarycentricsSupported.as_bool())
}

/// Whether the device runs mesh shaders at shader model 6.6
/// (`D3D12_OPTIONS7.MeshShaderTier` and `D3D12_FEATURE_SHADER_MODEL`), `None`
/// if a required query fails.
pub(crate) fn mesh_shaders_supported(device: &ID3D12Device) -> Option<bool> {
    let mut options = D3D12_FEATURE_DATA_D3D12_OPTIONS7::default();
    // SAFETY: a plain query into a struct of its size.
    unsafe {
        device.CheckFeatureSupport(
            D3D12_FEATURE_D3D12_OPTIONS7,
            (&raw mut options).cast(),
            size_of_val(&options) as u32,
        )
    }
    .ok()?;
    if options.MeshShaderTier == D3D12_MESH_SHADER_TIER_NOT_SUPPORTED {
        return Some(false);
    }
    let mut model = D3D12_FEATURE_DATA_SHADER_MODEL {
        HighestShaderModel: D3D_SHADER_MODEL_6_6,
    };
    // SAFETY: a plain query into a struct of its size.
    let asked = unsafe {
        device.CheckFeatureSupport(
            D3D12_FEATURE_SHADER_MODEL,
            (&raw mut model).cast(),
            size_of_val(&model) as u32,
        )
    };
    asked.is_ok().then_some(model.HighestShaderModel.0 >= D3D_SHADER_MODEL_6_6.0)
}

/// What a host device's non-optional D3D12 shader capabilities
/// (`SV_Barycentrics` and mesh shaders at SM 6.6) mean for a run.
#[derive(Debug, PartialEq, Eq)]
enum RequiredShaderCaps {
    Supported,
    Unknown {
        barycentrics_unknown: bool,
        mesh_shaders_unknown: bool,
    },
    Refused {
        missing_barycentrics: bool,
        missing_mesh_shaders: bool,
    },
}

/// The verdict for a device's `SV_Barycentrics` and SM 6.6 mesh shader probes
/// (`None`: the query failed). Any confirmed `Some(false)` refuses startup even
/// if the other query returned `None`.
fn required_shader_caps(barycentrics: Option<bool>, mesh_shaders: Option<bool>) -> RequiredShaderCaps {
    let missing_barycentrics = barycentrics == Some(false);
    let missing_mesh_shaders = mesh_shaders == Some(false);
    if missing_barycentrics || missing_mesh_shaders {
        return RequiredShaderCaps::Refused {
            missing_barycentrics,
            missing_mesh_shaders,
        };
    }
    let barycentrics_unknown = barycentrics.is_none();
    let mesh_shaders_unknown = mesh_shaders.is_none();
    if barycentrics_unknown || mesh_shaders_unknown {
        return RequiredShaderCaps::Unknown {
            barycentrics_unknown,
            mesh_shaders_unknown,
        };
    }
    RequiredShaderCaps::Supported
}

fn shader_cap_names(barycentrics: bool, mesh_shaders: bool) -> &'static str {
    match (barycentrics, mesh_shaders) {
        (true, true) => "SV_Barycentrics and mesh shaders (SM 6.6)",
        (true, false) => "SV_Barycentrics",
        (false, true) => "mesh shaders (SM 6.6)",
        (false, false) => "required D3D12 shader capabilities",
    }
}

/// Under Wine/Proton these D3D12 shader capabilities come from vkd3d-proton
/// and the underlying Vulkan driver.
const WINE_SHADER_CAPS: &str = " Under Wine/Proton these capabilities come from vkd3d-proton: check that \
                                vkd3d-proton and the Vulkan driver are current.";

/// The text a run refused for missing `SV_Barycentrics` and/or SM 6.6 mesh
/// shaders stops with. There is no software fallback for either capability.
fn shader_caps_refusal(missing_barycentrics: bool, missing_mesh_shaders: bool, wine: bool) -> String {
    let missing = shader_cap_names(missing_barycentrics, missing_mesh_shaders);
    format!(
        "host device: unsupported GPU: it does not support {missing}, which translated pipelines require \
         (D3D12 would refuse them with E_INVALIDARG and the world would not draw). This is a missing GPU \
         capability, not a lost device. GPUs lacking required D3D12 shader capabilities (GTX 10-series, \
         RX 5000 / RDNA 1, Vega, many integrated GPUs) are not supported: {SUPPORTED_GPUS}.{}",
        if wine { WINE_SHADER_CAPS } else { "" }
    )
}

/// Stops the run on a host device missing `SV_Barycentrics` or mesh shaders
/// (SM 6.6), before `require_ray_queries` runs so cards without these
/// capabilities are not told `OCEAN_BAY_ALLOW_NO_RT=1` can bypass them.
fn require_shader_caps(device: &ID3D12Device) {
    let barycentrics = barycentrics_supported(device);
    let mesh_shaders = mesh_shaders_supported(device);
    match required_shader_caps(barycentrics, mesh_shaders) {
        RequiredShaderCaps::Supported => {}
        RequiredShaderCaps::Unknown {
            barycentrics_unknown,
            mesh_shaders_unknown,
        } => {
            tracing::warn!(
                "host device: {} support could not be read; continuing without startup refusal",
                shader_cap_names(barycentrics_unknown, mesh_shaders_unknown),
            );
        }
        RequiredShaderCaps::Refused {
            missing_barycentrics,
            missing_mesh_shaders,
        } => {
            // The log is the process' stderr, so this one line reaches both.
            tracing::error!(
                "{}",
                shader_caps_refusal(missing_barycentrics, missing_mesh_shaders, on_wine())
            );
            // A test binary on such a box fails that test instead of leaving.
            if cfg!(test) {
                panic!("host device missing required shader capabilities");
            }
            std::process::exit(EXIT_UNSUPPORTED_GPU);
        }
    }
}

#[cfg(test)]
#[test]
fn required_shader_caps_covers_all_probe_combinations() {
    assert_eq!(required_shader_caps(Some(true), Some(true)), RequiredShaderCaps::Supported);

    assert_eq!(
        required_shader_caps(Some(false), Some(true)),
        RequiredShaderCaps::Refused {
            missing_barycentrics: true,
            missing_mesh_shaders: false,
        }
    );
    assert_eq!(
        required_shader_caps(Some(true), Some(false)),
        RequiredShaderCaps::Refused {
            missing_barycentrics: false,
            missing_mesh_shaders: true,
        }
    );
    assert_eq!(
        required_shader_caps(Some(false), Some(false)),
        RequiredShaderCaps::Refused {
            missing_barycentrics: true,
            missing_mesh_shaders: true,
        }
    );
    assert_eq!(
        required_shader_caps(Some(false), None),
        RequiredShaderCaps::Refused {
            missing_barycentrics: true,
            missing_mesh_shaders: false,
        }
    );
    assert_eq!(
        required_shader_caps(None, Some(false)),
        RequiredShaderCaps::Refused {
            missing_barycentrics: false,
            missing_mesh_shaders: true,
        }
    );

    assert_eq!(
        required_shader_caps(None, Some(true)),
        RequiredShaderCaps::Unknown {
            barycentrics_unknown: true,
            mesh_shaders_unknown: false,
        }
    );
    assert_eq!(
        required_shader_caps(Some(true), None),
        RequiredShaderCaps::Unknown {
            barycentrics_unknown: false,
            mesh_shaders_unknown: true,
        }
    );
    assert_eq!(
        required_shader_caps(None, None),
        RequiredShaderCaps::Unknown {
            barycentrics_unknown: true,
            mesh_shaders_unknown: true,
        }
    );
}

#[cfg(test)]
#[test]
fn shader_caps_refusal_names_missing_caps_and_cards() {
    for wine in [false, true] {
        let bary_only = shader_caps_refusal(true, false, wine);
        assert!(bary_only.contains("SV_Barycentrics"), "{bary_only}");
        assert!(!bary_only.contains("mesh shaders"), "{bary_only}");

        let mesh_only = shader_caps_refusal(false, true, wine);
        assert!(mesh_only.contains("mesh shaders (SM 6.6)"), "{mesh_only}");
        assert!(!mesh_only.contains("SV_Barycentrics"), "{mesh_only}");

        let both = shader_caps_refusal(true, true, wine);
        assert!(both.contains("SV_Barycentrics"), "{both}");
        assert!(both.contains("mesh shaders (SM 6.6)"), "{both}");

        for msg in [&bary_only, &mesh_only, &both] {
            for part in [
                "E_INVALIDARG",
                "This is a missing GPU capability, not a lost device.",
                "not a lost device",
                SUPPORTED_GPUS,
                "GTX 10-series",
                "RX 5000",
                "RDNA 1",
                "Vega",
                "integrated GPUs",
            ] {
                assert!(msg.contains(part), "{part:?} in {msg}");
            }
            assert!(!msg.contains("OCEAN_BAY_ALLOW_NO_RT"), "{msg}");
            assert!(!msg.contains("nodxr"), "{msg}");
            assert!(!msg.to_ascii_lowercase().contains("dxr"), "{msg}");
            if wine {
                assert!(msg.contains("vkd3d"), "{msg}");
                assert!(msg.contains("Vulkan"), "{msg}");
            } else {
                assert!(!msg.contains("vkd3d"), "{msg}");
            }
        }
    }
}
