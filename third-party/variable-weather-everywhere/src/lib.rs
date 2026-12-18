#![allow(non_snake_case)]
//! VarIable Weather Everywhere: more, and more varied, weather for the game (Xbox Series build
//! 1.0.2.1) running under larp and its forks. A plain DLL for larp's `mods` folder: no launcher,
//! no script hook, no menu.
//!
//! On load it starts a thread that waits for the layer to map the game, binds the script commands
//! it needs, checks the engine sites it uses, and detours one command handler to get a tick on the
//! game's script threads. Everything after that happens in [`runtime`], decided by [`brain`].

pub mod brain;
pub mod config;
pub mod game;
pub mod hook;
pub mod log;
pub mod rain;
pub mod rain_fx;
pub mod runtime;
pub mod state;

use std::ffi::c_void;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use windows_sys::Win32::Foundation::{HINSTANCE, HMODULE};
use windows_sys::Win32::System::LibraryLoader::{DisableThreadLibraryCalls, GetModuleFileNameW};
use windows_sys::Win32::System::SystemInformation::GetTickCount64;
use windows_sys::Win32::System::SystemServices::DLL_PROCESS_ATTACH;
use windows_sys::Win32::System::Threading::{CreateThread, GetCurrentProcessId, Sleep};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const NAME: &str = "VarIableWeather";

static MODULE: AtomicUsize = AtomicUsize::new(0);

/// The folder this DLL is in.
fn own_dir() -> Option<PathBuf> {
    let m = MODULE.load(Ordering::Relaxed);
    let mut buf = [0u16; 1024];
    // SAFETY: our own module handle and a buffer of ours.
    let n = unsafe { GetModuleFileNameW(m as HMODULE, buf.as_mut_ptr(), buf.len() as u32) } as usize;
    if n == 0 || n >= buf.len() {
        return None;
    }
    PathBuf::from(String::from_utf16_lossy(&buf[..n])).parent().map(PathBuf::from)
}

fn load_config(dir: &std::path::Path) -> config::Config {
    let path = dir.join(format!("{NAME}.ini"));
    match std::fs::read_to_string(&path) {
        Ok(text) => {
            let mut problems = Vec::new();
            let c = config::parse(&text, &mut problems);
            for p in problems {
                log!("{NAME}.ini {p}");
            }
            c
        }
        Err(_) => {
            let _ = std::fs::write(&path, config::DEFAULT_INI);
            log!("{NAME}.ini was missing: written with the defaults");
            config::Config::default()
        }
    }
}

fn start() {
    let Some(dir) = own_dir() else { return };
    log::open(dir.join(format!("{NAME}.log")));
    log!("VarIable Weather Everywhere {VERSION} loaded from {}", dir.display());
    let cfg = load_config(&dir);
    log::set_verbose(cfg.dev);
    if !cfg.enabled {
        log!("enabled = 0 in {NAME}.ini: nothing to do");
        return;
    }
    if cfg.dev {
        log!("DEVELOPMENT MODE: fast changes, keys on, detailed log. Set dev = 0 in {NAME}.ini for normal play.");
    }

    // Wait for the layer to map the game (it loads mods first, then the title).
    let mut img = None;
    for i in 0..9000 {
        if let Some(found) = game::find_image() {
            img = Some(found);
            break;
        }
        if i == 0 {
            log!("waiting for the game image");
        }
        // SAFETY: plain sleep.
        unsafe { Sleep(100) };
    }
    let Some(img) = img else {
        log!("no game image after 15 minutes: the mod stays off");
        return;
    };
    // Let the layer finish laying the image out before reading its code.
    // SAFETY: plain sleep.
    unsafe { Sleep(1500) };
    log!(
        "game image {} at {:#x}, {} MB, build {}{}",
        img.name,
        img.base,
        img.size >> 20,
        img.build,
        if img.build == game::KNOWN_BUILD { " (Xbox Series 1.0.2.1)" } else { " (NOT 1.0.2.1: commands bind by id, engine sites will not match)" }
    );

    let natives = game::Natives::new(game::scan_natives(&img));
    log!("script commands bound: {}", natives.len());
    let missing: Vec<&str> = game::id::ALL.iter().filter(|(i, _)| !natives.has(*i)).map(|(_, n)| *n).collect();
    if !missing.is_empty() {
        log!("commands not found: {}", missing.join(", "));
    }
    let Some(target) = natives.handler(game::id::PLAYER_PED_ID) else {
        log!("PLAYER_PED_ID not found: no way to run on the game's script threads, the mod stays off");
        return;
    };
    let eng = game::Engine::find(&img);

    // SAFETY: plain queries.
    let seed = unsafe { GetTickCount64() } ^ ((unsafe { GetCurrentProcessId() } as u64) << 32);
    let mut rt = runtime::Runtime::new(cfg, natives, eng, seed);
    rt.load_state(dir.join(format!("{NAME}.state")));
    if !rt.prepare() {
        log!("nothing the mod can do in this build: it stays off");
        return;
    }
    runtime::install(rt);
    match hook::install(target) {
        Ok(()) => log!("hooked: running on the game's script threads from the next frame"),
        Err(e) => log!("hook failed ({e}): the mod stays off"),
    }
}

unsafe extern "system" fn thread_main(_: *mut c_void) -> u32 {
    if std::panic::catch_unwind(start).is_err() {
        log!("start-up panicked: the mod stays off");
    }
    0
}

/// # Safety
/// Called by the Windows loader.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllMain(module: HINSTANCE, reason: u32, _: *mut c_void) -> i32 {
    if reason == DLL_PROCESS_ATTACH {
        MODULE.store(module as usize, Ordering::Relaxed);
        // SAFETY: our own module; a thread that starts once the loader lock is released.
        unsafe {
            DisableThreadLibraryCalls(module);
            let h = CreateThread(std::ptr::null(), 0, Some(thread_main), std::ptr::null(), 0, std::ptr::null_mut());
            if !h.is_null() {
                windows_sys::Win32::Foundation::CloseHandle(h);
            }
        }
    }
    1
}
