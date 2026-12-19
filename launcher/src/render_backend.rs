// SPDX-License-Identifier: GPL-3.0-or-later
//! Keep the optional Vulkan translation runtime isolated from native D3D12.
use std::path::{Path, PathBuf};

pub(crate) fn engine(folder: &Path, mode: &str) -> Result<Option<PathBuf>, String> {
    let folder = match mode {
        "d3d12" => folder.to_owned(),
        "vulkan" => {
            let runtime = folder.join("renderers/vulkan");
            for name in ["oceanbay-engine.exe", "d3d12.dll", "d3d12core.dll", "dxgi.dll", "d3d11.dll", "dxvk.conf", "runtime.json"] {
                if !runtime.join(name).is_file() {
                    return Err(format!("Vulkan runtime is incomplete: {}", runtime.join(name).display()));
                }
            }
            runtime
        }
        _ => return Err(format!("Invalid OCEANBAY_RENDER_BACKEND: {mode:?}; use d3d12 or vulkan")),
    };
    let image = folder.join("oceanbay-engine.exe");
    Ok(image.is_file().then_some(image))
}

pub(crate) fn cache(root: &Path) -> PathBuf {
    let suffix = Path::new("renderers/vulkan");
    if root.ends_with(suffix) { root.to_owned() } else { root.join(suffix) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_vulkan_never_falls_back_to_d3d12() {
        let folder = std::env::temp_dir().join(format!("oceanbay-backend-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("oceanbay-engine.exe"), b"native").unwrap();
        assert_eq!(engine(&folder,"d3d12").unwrap(), Some(folder.join("oceanbay-engine.exe")));
        assert!(engine(&folder,"vulkan").is_err());
        assert!(engine(&folder,"../../other").is_err());
        let runtime = folder.join("renderers/vulkan");
        std::fs::create_dir_all(&runtime).unwrap();
        for name in ["oceanbay-engine.exe", "d3d12.dll", "d3d12core.dll", "dxgi.dll", "d3d11.dll", "dxvk.conf", "runtime.json"] {
            std::fs::write(runtime.join(name), b"fixture").unwrap();
        }
        assert_eq!(engine(&folder,"vulkan").unwrap(), Some(runtime.join("oceanbay-engine.exe")));
        std::fs::remove_file(runtime.join("d3d11.dll")).unwrap();
        assert!(engine(&folder,"vulkan").is_err(), "Do not mix native D3D11 with DXVK DXGI");
        std::fs::remove_dir_all(folder).unwrap();
    }
    #[test]
    fn vulkan_cache_is_separate_and_idempotent() {
        let native = Path::new("cache/series-x");
        assert_ne!(cache(native), native);
        assert_eq!(cache(&cache(native)), cache(native));
    }
}
