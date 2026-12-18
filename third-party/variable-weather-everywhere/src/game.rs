//! The game, as the compatibility layer mapped it: where its image is, its script commands (bound by
//! their own ids), a few engine functions and globals found at verified sites, and guarded calls.
//!
//! Finding the image and binding the script commands by the id each handler carries follows
//! ViceHook (MIT, Ethan Aldrich: github.com/0x000NULL/vicehook). The verified sites and the
//! globals they pin are VIper's layout for the Xbox Series build 1.0.2.1 (GPL-3.0-or-later,
//! github.com/viper-community/viper): each is checked byte for byte before use, and anything
//! that does not match is left alone.

use std::collections::HashMap;
use std::ffi::c_void;

use windows_sys::Win32::Foundation::HMODULE;
use windows_sys::Win32::System::ProcessStatus::{EnumProcessModules, GetModuleBaseNameW};
use windows_sys::Win32::System::Threading::GetCurrentProcess;

use crate::log;

/// The build this was made for: `game_scarlett_master.exe` 1.0.2.1 (PE timestamp).
pub const KNOWN_BUILD: u32 = 1_794_606_036;

#[repr(C)]
pub struct NativeCtx {
    pub args: *mut u64,
    pub ret: *mut u64,
    pub argc: i32,
    pub retc: i32,
}

unsafe extern "C" {
    fn vwe_call_native(handler: *mut c_void, ctx: *mut NativeCtx) -> i32;
    fn vwe_read(dst: *mut c_void, src: *const c_void, n: usize) -> i32;
    fn vwe_call_i32_u32(f: *mut c_void, a: u32, out: *mut i32) -> i32;
    fn vwe_call_void_u8(f: *mut c_void, a: u8) -> i32;
    fn vwe_call_void_u32_u8(f: *mut c_void, a: u32, b: u8) -> i32;
    fn vwe_call_void(f: *mut c_void) -> i32;
    fn vwe_cas_ptr(dst: *mut *mut c_void, expected: *mut c_void, desired: *mut c_void, seen: *mut *mut c_void) -> i32;
    fn vwe_cas_u32(dst: *mut u32, expected: u32, desired: u32, seen: *mut u32) -> i32;
}

pub fn cas_u32(addr: usize, expected: u32, desired: u32) -> bool {
    if addr < 0x10000 || addr & 3 != 0 { return false; }
    let mut seen = 0;
    // SAFETY: aligned access wrapped in the C structured-exception guard.
    unsafe { vwe_cas_u32(addr as *mut u32, expected, desired, &mut seen) == 0 && seen == expected }
}

/// Swaps the pointer at `addr` from `expected` to `desired` atomically: `true` if it held
/// `expected` and now holds `desired`; `false` if it held something else (left alone) or faulted.
pub fn cas_ptr(addr: usize, expected: usize, desired: usize) -> bool {
    if !plausible(addr) {
        return false;
    }
    let mut seen: *mut c_void = std::ptr::null_mut();
    // SAFETY: guarded, aligned (plausible) pointer-sized swap; `seen` is ours.
    let code = unsafe { vwe_cas_ptr(addr as *mut *mut c_void, expected as *mut c_void, desired as *mut c_void, &mut seen) };
    code == 0 && seen as usize == expected
}

/// Reads a `T` from game memory; `None` if the read faulted.
pub fn read<T: Copy + Default>(addr: usize) -> Option<T> {
    if addr < 0x1_0000 {
        return None;
    }
    let mut v = T::default();
    // SAFETY: the copy is guarded; `v` is ours.
    let code = unsafe { vwe_read(&mut v as *mut T as *mut c_void, addr as *const c_void, size_of::<T>()) };
    (code == 0).then_some(v)
}

fn read_bytes(addr: usize, n: usize) -> Option<Vec<u8>> {
    let mut v = vec![0u8; n];
    // SAFETY: guarded copy into our buffer.
    let code = unsafe { vwe_read(v.as_mut_ptr() as *mut c_void, addr as *const c_void, n) };
    (code == 0).then_some(v)
}

/// A pointer value that can point at heap memory.
pub fn plausible(p: usize) -> bool {
    (0x1_0000..0x7FFF_FFFF_0000).contains(&p) && p & 7 == 0
}

// ------------------------------------------------------------------------------------------------
// The image
// ------------------------------------------------------------------------------------------------

/// Module name prefixes the layers give the title's image.
const IMAGE_PREFIXES: [&str; 4] = ["larp-image-", "victory-image-", "darner-image-", "oceanbay-image-"];

#[derive(Clone, Debug)]
pub struct Image {
    pub base: usize,
    pub size: u32,
    pub name: String,
    pub build: u32,
    pub text: (u32, u32),
}

fn pe_header(base: usize) -> Option<usize> {
    let e_lfanew: i32 = read(base + 0x3C)?;
    let nt = base + e_lfanew as usize;
    (read::<u32>(nt)? == 0x0000_4550).then_some(nt) // "PE\0\0"
}

fn size_of_image(nt: usize) -> Option<u32> {
    read(nt + 24 + 56) // OptionalHeader.SizeOfImage
}

/// A data directory (rva, size) of the image.
fn directory(nt: usize, index: usize) -> Option<(u32, u32)> {
    let at = nt + 24 + 112 + index * 8; // PE32+ optional header: data directories at +112
    Some((read(at)?, read(at + 4)?))
}

/// Whether the image's CodeView record names `game_scarlett_master.pdb`.
fn names_game_pdb(base: usize, nt: usize, size: u32) -> bool {
    let Some((rva, len)) = directory(nt, 6) else { return false };
    if rva == 0 || rva as u64 + len as u64 > size as u64 {
        return false;
    }
    for i in 0..(len as usize / 28).min(16) {
        let e = base + rva as usize + i * 28;
        let (ty, n, at): (u32, u32, u32) = match (read(e + 12), read(e + 16), read(e + 20)) {
            (Some(a), Some(b), Some(c)) => (a, b, c),
            _ => continue,
        };
        if ty != 2 || at == 0 || n <= 24 || at as u64 + n as u64 > size as u64 {
            continue;
        }
        let Some(rec) = read_bytes(base + at as usize, n as usize) else { continue };
        if &rec[..4] != b"RSDS" {
            continue;
        }
        let path = &rec[24..];
        let end = path.iter().position(|&b| b == 0).unwrap_or(path.len());
        let p = String::from_utf8_lossy(&path[..end]).to_ascii_lowercase();
        if p.ends_with("game_scarlett_master.pdb") {
            return true;
        }
    }
    false
}

fn text_section(base: usize, nt: usize) -> Option<(u32, u32)> {
    let count: u16 = read(nt + 6)?;
    let opt_size: u16 = read(nt + 20)?;
    let first = nt + 24 + opt_size as usize;
    for i in 0..count as usize {
        let s = first + i * 40;
        let name: [u8; 8] = read(s)?;
        if &name[..6] == b".text\0" {
            let vsize: u32 = read(s + 8)?;
            let va: u32 = read(s + 12)?;
            return Some((va, va + vsize));
        }
    }
    let _ = base;
    None
}

/// The title's image, once the layer mapped it (the largest module that is it, 64 MB or more).
pub fn find_image() -> Option<Image> {
    let mut mods = vec![0 as HMODULE; 2048];
    let mut need = 0u32;
    // SAFETY: the buffer is ours and its size is passed.
    let ok = unsafe {
        EnumProcessModules(GetCurrentProcess(), mods.as_mut_ptr(), (mods.len() * size_of::<HMODULE>()) as u32, &mut need)
    };
    if ok == 0 {
        return None;
    }
    let n = (need as usize / size_of::<HMODULE>()).min(mods.len());
    let mut best: Option<Image> = None;
    for &m in &mods[..n] {
        let base = m as usize;
        let mut name = [0u16; 260];
        // SAFETY: as above.
        let len = unsafe { GetModuleBaseNameW(GetCurrentProcess(), m, name.as_mut_ptr(), name.len() as u32) };
        let name = String::from_utf16_lossy(&name[..len as usize]);
        let Some(nt) = pe_header(base) else { continue };
        let Some(size) = size_of_image(nt) else { continue };
        if size < (64 << 20) {
            continue;
        }
        let lower = name.to_ascii_lowercase();
        let known = IMAGE_PREFIXES.iter().any(|p| lower.starts_with(p)) || names_game_pdb(base, nt, size);
        if !known || best.as_ref().is_some_and(|b| b.size >= size) {
            continue;
        }
        let Some(text) = text_section(base, nt) else { continue };
        let build: u32 = read(nt + 8).unwrap_or(0);
        best = Some(Image { base, size, name, build, text });
    }
    best
}

// ------------------------------------------------------------------------------------------------
// Script commands
// ------------------------------------------------------------------------------------------------

/// Every handler opens with `cmp dword [rcx+10h], 0` (the argument count) and a `js` to a cold
/// block that, for a negative count, stores the handler's 64-bit id with `mov r64, imm64`.
/// Reading that id back binds each command to its handler (ViceHook's method: on 1.0.2.1 it finds
/// 6,820 of 6,829, each id unique). Ids seen twice are dropped.
pub fn scan_natives(img: &Image) -> HashMap<u64, usize> {
    let base = img.base;
    let mut out = HashMap::new();
    let mut seen: HashMap<u64, u32> = HashMap::new();
    let Some(nt) = pe_header(base) else { return out };
    let Some((pd, pd_len)) = directory(nt, 3) else { return out };
    let (t0, t1) = img.text;
    // The exception directory and the text are part of the mapped image: read them in place.
    let Some(funcs) = read_bytes(base + pd as usize, pd_len as usize) else { return out };
    let Some(text) = read_bytes(base + t0 as usize, (t1 - t0) as usize) else { return out };
    let at = |rva: u32| -> Option<&[u8]> {
        if rva < t0 || rva >= t1 {
            return None;
        }
        Some(&text[(rva - t0) as usize..])
    };
    for f in funcs.chunks_exact(12) {
        let begin = u32::from_le_bytes([f[0], f[1], f[2], f[3]]);
        let end = u32::from_le_bytes([f[4], f[5], f[6], f[7]]);
        if begin < t0 || end > t1 || end.saturating_sub(begin) < 0x10 {
            continue;
        }
        let Some(code) = at(begin) else { continue };
        let len = (end - begin).min(0x50) as usize;
        let code = &code[..len.min(code.len())];
        for o in 0..code.len().saturating_sub(3) {
            if code[o..o + 4] != [0x83, 0x79, 0x10, 0x00] {
                continue;
            }
            let mut target: Option<u32> = None;
            let fn_len = (end - begin) as usize;
            for k in o + 4..(o + 16).min(fn_len.saturating_sub(5)) {
                let Some(c) = at(begin + k as u32) else { break };
                if c.len() < 6 {
                    break;
                }
                if c[0] == 0x78 {
                    target = Some((begin as i64 + k as i64 + 2 + c[1] as i8 as i64) as u32);
                    break;
                }
                if c[0] == 0x0F && c[1] == 0x88 {
                    let d = i32::from_le_bytes([c[2], c[3], c[4], c[5]]);
                    target = Some((begin as i64 + k as i64 + 6 + d as i64) as u32);
                    break;
                }
            }
            let Some(tgt) = target else { break };
            let Some(cold) = at(tgt) else { break };
            if cold.len() < 24 {
                break;
            }
            for k in 0..14 {
                if (cold[k] == 0x48 || cold[k] == 0x49) && (0xB8..=0xBF).contains(&cold[k + 1]) {
                    let id = u64::from_le_bytes(cold[k + 2..k + 10].try_into().unwrap());
                    let n = seen.entry(id).or_insert(0);
                    *n += 1;
                    if *n == 1 {
                        out.insert(id, base + begin as usize);
                    } else {
                        out.remove(&id);
                    }
                    break;
                }
            }
            break;
        }
    }
    out
}

/// Script command ids (the game's own 64-bit hashes).
pub mod id {
    pub const PLAYER_PED_ID: u64 = 0x6471_F11F_F69D_8A77;
    pub const GET_GAME_TIMER: u64 = 0x582C_0998_B098_1713;
    pub const GET_CLOCK_HOURS: u64 = 0x3D4E_6E66_37D3_0DF7;
    pub const GET_CLOCK_MINUTES: u64 = 0x47DC_2440_B1E9_DDCE;
    pub const GET_CLOCK_DAY_OF_MONTH: u64 = 0x3ABB_7F5A_20D0_2869;
    pub const GET_CLOCK_MONTH: u64 = 0x8615_4E53_D2BB_1703;
    pub const GET_CLOCK_YEAR: u64 = 0x73B5_B745_1EC9_235D;
    pub const GET_CURR_WEATHER_STATE: u64 = 0xCBD0_EB0D_F539_864D;
    pub const SET_CURR_WEATHER_STATE: u64 = 0x5E21_92A2_05C1_C357;
    pub const SET_WEATHER_TYPE: u64 = 0x01F6_A4A5_A6E8_B0E5;
    pub const CLEAR_WEATHER_TYPE_PERSIST: u64 = 0xECE1_B516_27A2_01A3;
    pub const GET_SEASON: u64 = 0xA8DE_A124_30B4_DBDA;
    pub const GET_SEASON_CYCLE: u64 = 0x3F3A_CBCC_0677_FAF4;
    pub const SET_SEASON_AND_CYCLE: u64 = 0xA1AF_F1EB_FAAD_1345;
    pub const IS_SCREEN_FADED_OUT: u64 = 0x20D0_07B8_0AB8_D37F;
    pub const GET_IS_LOADING_SCREEN_ACTIVE: u64 = 0x6F9A_64F3_8E2B_40A7;
    pub const IS_PLAYER_SWITCH_IN_PROGRESS: u64 = 0xAD68_86E2_12DF_34E0;
    pub const FORCE_LIGHTNING_FLASH: u64 = 0xAEF0_5F7F_C962_4A4D;
    /// `(u32 flag) -> bool`: the read-only story flag lookup (not 0x622C67FF3C2BDB16, which
    /// removes flags).
    pub const IS_STORY_FLAG_SET: u64 = 0xD0D3_FDB7_0A5F_EE95;

    pub const ALL: [(u64, &str); 19] = [
        (PLAYER_PED_ID, "PLAYER_PED_ID"),
        (GET_GAME_TIMER, "GET_GAME_TIMER"),
        (GET_CLOCK_HOURS, "GET_CLOCK_HOURS"),
        (GET_CLOCK_MINUTES, "GET_CLOCK_MINUTES"),
        (GET_CLOCK_DAY_OF_MONTH, "GET_CLOCK_DAY_OF_MONTH"),
        (GET_CLOCK_MONTH, "GET_CLOCK_MONTH"),
        (GET_CLOCK_YEAR, "GET_CLOCK_YEAR"),
        (GET_CURR_WEATHER_STATE, "GET_CURR_WEATHER_STATE"),
        (SET_CURR_WEATHER_STATE, "SET_CURR_WEATHER_STATE"),
        (SET_WEATHER_TYPE, "SET_WEATHER_TYPE"),
        (CLEAR_WEATHER_TYPE_PERSIST, "CLEAR_WEATHER_TYPE_PERSIST"),
        (GET_SEASON, "GET_SEASON"),
        (GET_SEASON_CYCLE, "GET_SEASON_CYCLE"),
        (SET_SEASON_AND_CYCLE, "SET_SEASON_AND_CYCLE"),
        (IS_SCREEN_FADED_OUT, "IS_SCREEN_FADED_OUT"),
        (GET_IS_LOADING_SCREEN_ACTIVE, "GET_IS_LOADING_SCREEN_ACTIVE"),
        (IS_PLAYER_SWITCH_IN_PROGRESS, "IS_PLAYER_SWITCH_IN_PROGRESS"),
        (FORCE_LIGHTNING_FLASH, "FORCE_LIGHTNING_FLASH"),
        (IS_STORY_FLAG_SET, "IS_STORY_FLAG_SET"),
    ];
}

/// One argument slot.
pub fn u32_arg(v: u32) -> u64 {
    v as u64
}
pub fn f32_arg(v: f32) -> u64 {
    v.to_bits() as u64
}
pub fn bool_arg(v: bool) -> u64 {
    v as u64
}

/// The bound commands, and the faults seen.
pub struct Natives {
    map: HashMap<u64, usize>,
    pub faults: u32,
}

impl Natives {
    pub fn new(map: HashMap<u64, usize>) -> Self {
        Natives { map, faults: 0 }
    }

    pub fn has(&self, id: u64) -> bool {
        self.map.contains_key(&id)
    }

    pub fn handler(&self, id: u64) -> Option<usize> {
        self.map.get(&id).copied()
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }

    /// Calls a command with `args`; its result slots, or `None` (unbound, or it faulted).
    ///
    /// # Safety
    /// On a game script thread (inside a command handler), with the arguments the command takes.
    pub unsafe fn call(&mut self, id: u64, args: &[u64]) -> Option<[u64; 4]> {
        let h = self.handler(id)?;
        let mut a = [0u64; 16];
        a[..args.len()].copy_from_slice(args);
        let mut r = [0u64; 4];
        let mut ctx = NativeCtx { args: a.as_mut_ptr(), ret: r.as_mut_ptr(), argc: args.len() as i32, retc: 4 };
        // SAFETY: guarded; the caller vouches for the thread and the arguments.
        let code = unsafe { vwe_call_native(h as *mut c_void, &mut ctx) };
        if code != 0 {
            self.faults += 1;
            log!("command {id:#018x} faulted ({:#010x})", code as u32);
            return None;
        }
        Some(r)
    }

    /// # Safety
    /// As [`Natives::call`].
    pub unsafe fn u32(&mut self, id: u64, args: &[u64]) -> Option<u32> {
        unsafe { self.call(id, args) }.map(|r| r[0] as u32)
    }

    /// # Safety
    /// As [`Natives::call`].
    pub unsafe fn bool(&mut self, id: u64) -> Option<bool> {
        unsafe { self.call(id, &[]) }.map(|r| r[0] & 0xFF != 0)
    }
}

// ------------------------------------------------------------------------------------------------
// Verified sites
// ------------------------------------------------------------------------------------------------

/// A place in the image whose bytes must match before it is used.
pub struct Site {
    pub name: &'static str,
    pub rva: u32,
    pub bytes: &'static [u8],
}

pub const WEATHER_INDEX: Site = Site {
    name: "Weather_GetTypeIndexFromHash",
    rva: 0x01CD_5210,
    bytes: &[0x8b, 0x05, 0xbe, 0x0c, 0xe7, 0x08, 0x48, 0x85, 0xc0, 0x74, 0x1d, 0x48, 0x8b, 0x15, 0xb6, 0x0c, 0xe7, 0x08, 0x45, 0x31, 0xc0, 0x42, 0x39, 0x0c],
};
pub const WEATHER_TYPES_READ: Site = Site {
    name: "weather type table read",
    rva: 0x01CD_5238,
    bytes: &[0x8b, 0x15, 0x42, 0x0c, 0xe7, 0x08, 0xb8, 0xff, 0xff, 0xff, 0xff, 0x48, 0x85, 0xd2, 0x74, 0x1b, 0x4c, 0x8b, 0x0d, 0x69, 0x0c, 0xe7, 0x08],
};
pub const WEATHER_RESET_FORCED: Site = Site {
    name: "Weather_ResetForcedTransition",
    rva: 0x0237_0E20,
    bytes: &[0x31, 0xc0, 0x89, 0x05, 0x98, 0x53, 0x7d, 0x08, 0xc6, 0x05, 0x97, 0x53, 0x7d, 0x08, 0x00, 0x84, 0xc9, 0x75, 0x06, 0x8b, 0x05, 0x8f, 0x53, 0x7d],
};
pub const WEATHER_SET_NOW_PERSIST: Site = Site {
    name: "Weather_SetNowPersist",
    rva: 0x0237_1E60,
    bytes: &[0x56, 0x57, 0x48, 0x83, 0xec, 0x28, 0x39, 0x0d, 0x14, 0x40, 0x7d, 0x08, 0x76, 0x4f, 0x89, 0xd6, 0x89, 0xcf, 0xe8, 0xc9, 0xea, 0xff, 0xff, 0x89],
};
pub const WEATHER_CLEAR_PERSIST: Site = Site {
    name: "Weather_ClearPersist",
    rva: 0x0237_0E70,
    bytes: &[0x48, 0x83, 0xec, 0x28, 0xc5, 0xf0, 0x57, 0xc9, 0xb9, 0xff, 0xff, 0xff, 0xff, 0x41, 0xb0, 0x01, 0xc7, 0x05, 0x42, 0x53, 0x7d, 0x08, 0xff, 0xff],
};
pub const SCRIPT_THREADS_READ: Site = Site {
    name: "script thread table read",
    rva: 0x029D_5EB0,
    bytes: &[0x0f, 0xb7, 0x05, 0xa9, 0x19, 0x42, 0x07, 0x48, 0x85, 0xc0, 0x74, 0x27, 0x48, 0x8b, 0x0d, 0x95, 0x19, 0x42, 0x07, 0x31, 0xd2, 0x4c, 0x8b, 0x04],
};

/// `Season_SetSeasonAndCycle(u32 season, u32 cycle)` (what `SET_SEASON_AND_CYCLE` runs): looks the
/// pair up in the season table, `movzx r9d, word [rip+X] ... mov r10, [rip+Y]`, X = the season
/// count, Y = the seasons (24-byte entries: name hash, `*const` cycles at +8, `u16` count at +16;
/// cycles 40 bytes each, name hash first). Checked against this build's code; only read.
pub const SEASON_TABLE_READ: Site = Site {
    name: "season table read",
    rva: 0x0237_0890,
    bytes: &[0x56, 0x44, 0x0f, 0xb7, 0x0d, 0xa7, 0x5c, 0x7d, 0x08, 0x4d, 0x85, 0xc9, 0x74, 0x40, 0x4c, 0x8b, 0x15, 0x93, 0x5c, 0x7d, 0x08, 0x31, 0xc0, 0x4c],
};

/// The weather engine's rain-at-the-camera value: `vmovss [rip+X], xmm1` in the function that
/// computes it, X = an `f32` the rain effect, wetness and many other systems read (LarpCity #5574
/// measured it as the drop intensity: 0 dry, about 1.3 in mission rain). Only read.
pub const RAIN_WRITE: Site = Site {
    name: "rain intensity write",
    rva: 0x0237_1230,
    bytes: &[
        0xc5, 0xfa, 0x10, 0x05, 0x14, 0xea, 0xaf, 0x07, 0xc5, 0xf0, 0x57, 0xc9, 0xc5, 0xf8, 0x2e, 0xc8, 0x72, 0x09, 0xc5,
        0xfa, 0x11, 0x0d, 0xba, 0x4f, 0x7d, 0x08, 0xc3,
    ],
};

/// Scalar FX-override comparison on the verified 1.0.2.1 image. This input is
/// distinct from the rain-at-camera output and its regional sampling input.
pub const RAIN_FX_READ: Site = Site {
    name: "falling rain override read",
    rva: 0x00E5_FAEF,
    bytes: &[0xc5, 0xf8, 0x2e, 0x05, 0xd9, 0x04, 0x01, 0x09],
};

/// The RVA a `rip`-relative operand points at: its 32-bit displacement sits at `disp_at` (from the
/// site's start) and the instruction ends at `end`.
pub fn rip_target(site_rva: u32, bytes: &[u8], disp_at: usize, end: usize) -> u32 {
    let d = i32::from_le_bytes(bytes[disp_at..disp_at + 4].try_into().unwrap());
    (site_rva as i64 + end as i64 + d as i64) as u32
}

#[cfg(test)]
mod rain_address_tests {
    use super::*;
    #[test]
    fn rain_override_and_observed_output_are_distinct() {
        assert_eq!(rip_target(RAIN_FX_READ.rva, RAIN_FX_READ.bytes, 4, 8), 0x09E6_FFD0);
        let measured = rip_target(RAIN_WRITE.rva, RAIN_WRITE.bytes, 22, 26);
        assert_ne!(measured, 0x09E6_FFD0);
        assert_ne!(rip_target(RAIN_WRITE.rva, RAIN_WRITE.bytes, 4, 8), 0x09E6_FFD0);
    }
}

/// Whether the site's bytes are there.
pub fn verify(img: &Image, s: &Site) -> bool {
    match read_bytes(img.base + s.rva as usize, s.bytes.len()) {
        Some(b) if b == s.bytes => true,
        Some(b) => {
            log!("site {} at rva {:#010x} does not match this build ({:02x?}): left alone", s.name, s.rva, &b[..8.min(b.len())]);
            false
        }
        None => {
            log!("site {} at rva {:#010x} could not be read: left alone", s.name, s.rva);
            false
        }
    }
}

/// The weather engine's functions and globals, each present only if its site matched.
pub struct Engine {
    pub index_fn: Option<usize>,
    pub reset_forced_fn: Option<usize>,
    pub set_now_persist_fn: Option<usize>,
    pub clear_persist_fn: Option<usize>,
    /// `u32` count and `*const [entry; count]` (56-byte entries, the name hash first).
    pub types: Option<(usize, usize)>,
    /// `i32` index of the held weather type (-1: none).
    pub persist: Option<usize>,
    /// `u16` count and `*const *const thread`.
    pub threads: Option<(usize, usize)>,
    /// `u16` count and `*const [season; count]`.
    pub seasons: Option<(usize, usize)>,
    /// `f32` rain at the camera.
    pub rain: Option<usize>,
    /// Input override, distinct from the independently observed rain output.
    pub rain_fx: Option<usize>,
}

pub const WEATHER_TYPE_SIZE: usize = 56;

impl Engine {
    pub fn find(img: &Image) -> Engine {
        let b = img.base;
        let at = |s: &Site| verify(img, s).then_some(b + s.rva as usize);
        let index_fn = at(&WEATHER_INDEX);
        let reset_forced_fn = at(&WEATHER_RESET_FORCED);
        let set_now_persist_fn = at(&WEATHER_SET_NOW_PERSIST);
        let clear_persist_fn = at(&WEATHER_CLEAR_PERSIST);
        let types = verify(img, &WEATHER_TYPES_READ).then(|| {
            let s = &WEATHER_TYPES_READ;
            (b + rip_target(s.rva, s.bytes, 2, 6) as usize, b + rip_target(s.rva, s.bytes, 19, 23) as usize)
        });
        let persist = clear_persist_fn.map(|_| {
            let s = &WEATHER_CLEAR_PERSIST;
            b + rip_target(s.rva, s.bytes, 18, 26) as usize
        });
        let threads = verify(img, &SCRIPT_THREADS_READ).then(|| {
            let s = &SCRIPT_THREADS_READ;
            (b + rip_target(s.rva, s.bytes, 3, 7) as usize, b + rip_target(s.rva, s.bytes, 15, 19) as usize)
        });
        let seasons = verify(img, &SEASON_TABLE_READ).then(|| {
            let s = &SEASON_TABLE_READ;
            (b + rip_target(s.rva, s.bytes, 5, 9) as usize, b + rip_target(s.rva, s.bytes, 17, 21) as usize)
        });
        let rain = verify(img, &RAIN_WRITE).then(|| {
            let s = &RAIN_WRITE;
            b + rip_target(s.rva, s.bytes, 22, 26) as usize
        });
        let rain_fx = verify(img, &RAIN_FX_READ)
            .then(|| b + rip_target(RAIN_FX_READ.rva, RAIN_FX_READ.bytes, 4, 8) as usize);
        Engine { index_fn, reset_forced_fn, set_now_persist_fn, clear_persist_fn, types, persist, threads, seasons, rain, rain_fx }
    }

    /// The game's weather types, by name hash, in its order.
    pub fn weather_types(&self) -> Vec<u32> {
        let Some((count_at, table_at)) = self.types else { return Vec::new() };
        let (Some(n), Some(t)) = (read::<u32>(count_at), read::<usize>(table_at)) else { return Vec::new() };
        if !plausible(t) {
            return Vec::new();
        }
        (0..(n as usize).min(512)).filter_map(|i| read::<u32>(t + WEATHER_TYPE_SIZE * i)).collect()
    }

    /// Where the weather type table is now and how many types it has (`None`: not readable).
    pub fn type_table(&self) -> Option<(usize, u32)> {
        let (count_at, table_at) = self.types?;
        let t = read::<usize>(table_at)?;
        Some((if plausible(t) { t } else { 0 }, read::<u32>(count_at)?))
    }

    /// Rain at the camera now (0 dry), if readable.
    pub fn rain_now(&self) -> Option<f32> {
        read::<f32>(self.rain?).filter(|v| v.is_finite())
    }

    /// Rain amount in the verified table's currently held precipitation preset.
    pub fn held_rain(&self) -> Option<f32> {
        let index = read::<i32>(self.persist?)?;
        let (table, count) = self.type_table()?;
        if index < 0 || index as u32 >= count || count > 512 { return None; }
        let preset = read::<usize>(table + index as usize * WEATHER_TYPE_SIZE + 0x28)?;
        if !plausible(preset) { return None; }
        read::<f32>(preset + 0x18).filter(|v| v.is_finite() && *v >= 0.0).map(|v| v.min(1.0))
    }

    /// Each weather type's sky preset (the pointer at +0x28 of its entry): types sharing one look
    /// alike; LarpCity #5574 found the calendar's rain types share a dry type's sparse preset.
    pub fn sky_presets(&self) -> Vec<(u32, usize)> {
        let Some((count_at, table_at)) = self.types else { return Vec::new() };
        let (Some(n), Some(t)) = (read::<u32>(count_at), read::<usize>(table_at)) else { return Vec::new() };
        if !plausible(t) {
            return Vec::new();
        }
        (0..(n as usize).min(512))
            .filter_map(|i| Some((read::<u32>(t + WEATHER_TYPE_SIZE * i)?, read::<usize>(t + WEATHER_TYPE_SIZE * i + 0x28)?)))
            .collect()
    }

    /// The game's seasons and their cycles (name hashes); empty until its weather data is loaded.
    pub fn season_table(&self) -> Vec<(u32, Vec<u32>)> {
        let Some((count_at, table_at)) = self.seasons else { return Vec::new() };
        let (Some(n), Some(t)) = (read::<u16>(count_at), read::<usize>(table_at)) else { return Vec::new() };
        if !plausible(t) || n > 64 {
            return Vec::new();
        }
        let mut out = Vec::new();
        for i in 0..n as usize {
            let e = t + 24 * i;
            let (Some(season), Some(cycles), Some(count)) = (read::<u32>(e), read::<usize>(e + 8), read::<u16>(e + 16)) else {
                continue;
            };
            let list = if plausible(cycles) && count <= 64 {
                (0..count as usize).filter_map(|j| read::<u32>(cycles + 40 * j)).collect()
            } else {
                Vec::new()
            };
            out.push((season, list));
        }
        out
    }

    /// The game's index for a weather name hash (`None`: no such type, or no verified function).
    pub fn weather_index(&self, hash: u32) -> Option<i32> {
        let f = self.index_fn?;
        let mut out = -1;
        // SAFETY: guarded call of a verified function: (u32) -> i32, no side effects.
        let code = unsafe { vwe_call_i32_u32(f as *mut c_void, hash, &mut out) };
        if code != 0 {
            log!("Weather_GetTypeIndexFromHash faulted ({:#010x})", code as u32);
            return None;
        }
        (out >= 0).then_some(out)
    }

    /// The index of the held weather type: `Some(-1)` when none is held.
    pub fn persisting(&self) -> Option<i32> {
        read::<i32>(self.persist?)
    }

    /// Changes the weather to type `index` now and holds it (what VIper's `set_weather` does).
    /// `false` if a function is missing or faulted.
    pub fn hold(&self, index: i32) -> bool {
        let (Some(reset), Some(set)) = (self.reset_forced_fn, self.set_now_persist_fn) else { return false };
        // SAFETY: guarded calls of verified functions with the arguments they take.
        unsafe {
            let a = vwe_call_void_u8(reset as *mut c_void, 1);
            let b = if a == 0 { vwe_call_void_u32_u8(set as *mut c_void, index as u32, 0) } else { a };
            if b != 0 {
                log!("holding weather index {index} faulted ({:#010x})", b as u32);
            }
            b == 0
        }
    }

    /// Back to the natural weather cycle. `false` if missing or faulted.
    pub fn clear(&self) -> bool {
        let Some(f) = self.clear_persist_fn else { return false };
        // SAFETY: guarded call of a verified function: () -> ().
        let code = unsafe { vwe_call_void(f as *mut c_void) };
        if code != 0 {
            log!("Weather_ClearPersist faulted ({:#010x})", code as u32);
        }
        code == 0
    }

    /// The name hashes of the running script threads (`None`: the table can't be read).
    pub fn running_scripts(&self) -> Option<Vec<u32>> {
        // Script thread fields (VIper's layout): name hash, state (1 to 3 while running), id.
        const NAME_HASH: usize = 0x2B8;
        const STATE: usize = 836;
        const ID: usize = 840;
        let (count_at, table_at) = self.threads?;
        let n = read::<u16>(count_at)? as usize;
        let table = read::<usize>(table_at)?;
        if !plausible(table) || n > 4096 {
            return None;
        }
        let mut out = Vec::with_capacity(n);
        for i in 0..n.min(1024) {
            let Some(p) = read::<usize>(table + 8 * i) else { continue };
            if !plausible(p) {
                continue;
            }
            let id = read::<u32>(p + ID).unwrap_or(0);
            let state = read::<u8>(p + STATE).unwrap_or(0);
            if id == 0 || !(1..=3).contains(&state) {
                continue;
            }
            if let Some(h) = read::<u32>(p + NAME_HASH) {
                out.push(h);
            }
        }
        Some(out)
    }
}
