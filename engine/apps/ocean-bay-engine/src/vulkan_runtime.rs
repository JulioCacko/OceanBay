// SPDX-License-Identifier: GPL-3.0-or-later
//! Opt-in app-local NVAPI bridge, loaded before any graphics device is created.

pub(crate) fn preload() -> anyhow::Result<()> {
    if std::env::var("OCEANBAY_RENDER_BACKEND").as_deref() != Ok("vulkan")
        || std::env::var("OCEANBAY_VULKAN_NVAPI").as_deref() != Ok("1")
    {
        return Ok(());
    }
    use anyhow::{Context, bail};
    use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, LoadLibraryW};
    let exe = std::env::current_exe()?;
    let folder = exe.parent().context("no executable directory")?;
    if !folder.join("runtime.json").is_file() || !folder.join("d3d12.dll").is_file() {
        bail!("Vulkan NVAPI requires the isolated translation runtime");
    }
    let path = folder.join("nvapi64.dll");
    if !path.is_file() {
        bail!("Vulkan NVAPI bridge missing: {}", path.display());
    }
    let name: Vec<u16> = "nvapi64.dll\0".encode_utf16().collect();
    let wide: Vec<u16> = path.as_os_str().to_string_lossy().encode_utf16().chain(Some(0)).collect();
    unsafe {
        if !GetModuleHandleW(name.as_ptr()).is_null() {
            bail!("NVAPI was loaded before the Vulkan bridge; refusing to mix implementations");
        }
        // Keep the module loaded for the process lifetime, like the NGX runtime.
        if LoadLibraryW(wide.as_ptr()).is_null() {
            return Err(std::io::Error::last_os_error()).context("Loading app-local Vulkan NVAPI bridge");
        }
    }
    eprintln!("Vulkan NVAPI: preloaded {}", path.display());
    Ok(())
}
