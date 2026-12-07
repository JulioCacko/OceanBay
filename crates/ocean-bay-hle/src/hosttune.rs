//! The host's process settings a game wants, set once at start.
//!
//! A desktop process starts as one program among many: normal processor and
//! graphics priority, on every processor, under a power plan that may clock
//! the processor down, on a PC that may sleep. The console gives the title
//! the whole machine. [`start`] asks Windows for the nearest thing:
//! - processor priority `high` (`OCEAN_BAY_CPU_PRIORITY`: `high`, `above`,
//!   `normal`);
//! - graphics priority `high`, the scheduler of the card's queue
//!   (`OCEAN_BAY_GPU_PRIORITY`: `high`, `above`, `normal`);
//! - `OCEAN_BAY_EXCLUDE_CORES=0,1`: logical processors the process is kept
//!   off (none by default). The better cores of a mixed processor are
//!   chosen without it (`crate::modules::placement`, `OCEAN_BAY_CORES`);
//! - normal memory priority, so pages of the title stay in memory where the
//!   starter's was lower;
//! - the PC and its display stay awake;
//! - the power plan High performance while the title runs, the plan from
//!   before put back at the end (`OCEAN_BAY_POWER_PLAN=keep`: not touched).
//!   A run that did not end leaves the plan's name in a file beside the
//!   settings; the next start puts that plan back first.
//!
//! No throttling of the process's speed is asked beside the timers
//! (`crate::runtime::use_console_timers`). One line says what was done.
//! `OCEAN_BAY_HOST_TUNE=0`: none of it.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use windows_sys::Win32::Foundation::{HANDLE, LocalFree};
use windows_sys::Win32::System::Power::{
    ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED, PowerGetActiveScheme, PowerSetActiveScheme,
    SetThreadExecutionState,
};
use windows_sys::Win32::System::Threading::{
    ABOVE_NORMAL_PRIORITY_CLASS, GetCurrentProcess, GetProcessAffinityMask, HIGH_PRIORITY_CLASS,
    MEMORY_PRIORITY_INFORMATION, MEMORY_PRIORITY_NORMAL, ProcessMemoryPriority, SetPriorityClass,
    SetProcessAffinityMask, SetProcessInformation,
};
use windows_sys::core::GUID;

#[link(name = "gdi32")]
unsafe extern "system" {
    /// The graphics scheduler's class of a process (2 normal, 3 above
    /// normal, 4 high); an NTSTATUS.
    fn D3DKMTSetProcessSchedulingPriorityClass(process: HANDLE, class: i32) -> i32;
}

/// The power plan High performance (`GUID_MIN_POWER_SAVINGS`).
const HIGH_PERFORMANCE: u128 = 0x8c5e7fda_e8bf_4a96_9a85_a6e23a8c635c;

/// The plan to put back at the end, and the file that names it meanwhile.
static PLAN_BEFORE: Mutex<Option<(u128, PathBuf)>> = Mutex::new(None);

#[derive(Clone, Copy, PartialEq, Debug)]
enum Level {
    Normal,
    Above,
    High,
}

/// A priority switch's value; `high` when unset or not one of the three.
fn level(value: Option<&str>) -> Level {
    match value.map(str::trim) {
        Some("normal" | "0" | "off") => Level::Normal,
        Some("above") => Level::Above,
        _ => Level::High,
    }
}

/// `mask` without the logical processors `list` names (`0,1,5`); `None`
/// where the list is not numbers under 64 or would leave no processor.
fn without(mask: usize, list: &str) -> Option<usize> {
    let mut left = mask;
    for n in list.split(',').map(str::trim).filter(|n| !n.is_empty()) {
        left &= !(1usize << n.parse::<u32>().ok().filter(|n| *n < usize::BITS)?);
    }
    (left != 0).then_some(left)
}

fn to_u128(g: &GUID) -> u128 {
    (u128::from(g.data1) << 96)
        | (u128::from(g.data2) << 80)
        | (u128::from(g.data3) << 64)
        | u128::from(u64::from_be_bytes(g.data4))
}

/// Sets what the module's text lists; `marker` is the file that names the
/// power plan from before while the title runs. Call on the thread that
/// lives for the whole run (the stay-awake request ends with its thread).
pub fn start(marker: PathBuf) {
    let env = |name: &str| std::env::var(name).ok();
    if env("OCEAN_BAY_HOST_TUNE").is_some_and(|v| matches!(v.trim(), "0" | "off")) {
        tracing::info!("host tune: off (OCEAN_BAY_HOST_TUNE)");
        return;
    }
    let mut done: Vec<String> = Vec::new();
    // SAFETY: plain process settings on our own process; every struct
    // outlives its call.
    unsafe {
        let me = GetCurrentProcess();
        let cpu = level(env("OCEAN_BAY_CPU_PRIORITY").as_deref());
        let class = match cpu {
            Level::High => HIGH_PRIORITY_CLASS,
            Level::Above => ABOVE_NORMAL_PRIORITY_CLASS,
            Level::Normal => 0,
        };
        if class != 0 && SetPriorityClass(me, class) != 0 {
            done.push(format!("processor priority {cpu:?}"));
        }
        let gpu = level(env("OCEAN_BAY_GPU_PRIORITY").as_deref());
        if gpu != Level::Normal {
            let status = D3DKMTSetProcessSchedulingPriorityClass(me, if gpu == Level::High { 4 } else { 3 });
            done.push(if status == 0 {
                format!("graphics priority {gpu:?}")
            } else {
                format!("graphics priority refused ({status:#x})")
            });
        }
        if let Some(list) = env("OCEAN_BAY_EXCLUDE_CORES") {
            let (mut mask, mut system) = (0usize, 0usize);
            GetProcessAffinityMask(me, &mut mask, &mut system);
            match without(mask, &list) {
                Some(left) if SetProcessAffinityMask(me, left) != 0 => {
                    done.push(format!("processors {left:#x} of {mask:#x} (OCEAN_BAY_EXCLUDE_CORES={list})"));
                }
                _ => tracing::warn!("host tune: OCEAN_BAY_EXCLUDE_CORES={list} is not a list that leaves a processor of {mask:#x}; ignored"),
            }
        }
        let memory = MEMORY_PRIORITY_INFORMATION { MemoryPriority: MEMORY_PRIORITY_NORMAL };
        if SetProcessInformation(me, ProcessMemoryPriority, (&raw const memory).cast(), size_of_val(&memory) as u32) != 0 {
            done.push("memory priority normal".into());
        }
        if SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED) != 0 {
            done.push("the PC stays awake".into());
        }
    }
    if !env("OCEAN_BAY_POWER_PLAN").is_some_and(|v| matches!(v.trim(), "keep" | "0" | "off")) {
        done.push(power_plan(&marker));
    }
    tracing::info!("host tune: {} (OCEAN_BAY_HOST_TUNE=0: none of it)", done.join(", "));
}

/// The active power plan.
fn active_plan() -> Option<u128> {
    let mut plan: *mut GUID = std::ptr::null_mut();
    // SAFETY: the system allocates the GUID it hands out; freed here.
    unsafe {
        if PowerGetActiveScheme(std::ptr::null_mut(), &mut plan) != 0 || plan.is_null() {
            return None;
        }
        let id = to_u128(&*plan);
        LocalFree(plan.cast());
        Some(id)
    }
}

fn set_plan(plan: u128) -> bool {
    // SAFETY: a plain call with a GUID of ours.
    unsafe { PowerSetActiveScheme(std::ptr::null_mut(), &GUID::from_u128(plan)) == 0 }
}

/// Makes High performance the plan and keeps the one from before for
/// [`restore`]; what was done, for the line.
fn power_plan(marker: &Path) -> String {
    // A run that did not end: its plan from before is the one to go back to.
    let left = std::fs::read_to_string(marker).ok().and_then(|s| u128::from_str_radix(s.trim(), 16).ok());
    let Some(before) = left.or_else(active_plan) else {
        return "power plan not readable, left".into();
    };
    if before == HIGH_PERFORMANCE {
        let _ = std::fs::remove_file(marker);
        return "power plan High performance already".into();
    }
    if std::fs::write(marker, format!("{before:032x}")).is_err() || !set_plan(HIGH_PERFORMANCE) {
        let _ = std::fs::remove_file(marker);
        return "power plan left (this PC has no High performance plan, or it is not allowed)".into();
    }
    *PLAN_BEFORE.lock().unwrap_or_else(|e| e.into_inner()) = Some((before, marker.to_owned()));
    "power plan High performance until the end (OCEAN_BAY_POWER_PLAN=keep: not touched)".into()
}

/// Puts back the power plan from before [`start`]; at the end of the run.
pub fn restore() {
    if let Some((before, marker)) = PLAN_BEFORE.lock().unwrap_or_else(|e| e.into_inner()).take()
        && set_plan(before)
    {
        let _ = std::fs::remove_file(marker);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn priority_switches_default_to_high() {
        assert_eq!(level(None), Level::High);
        assert_eq!(level(Some(" above ")), Level::Above);
        assert_eq!(level(Some("normal")), Level::Normal);
        assert_eq!(level(Some("0")), Level::Normal);
        assert_eq!(level(Some("realtime")), Level::High);
    }

    #[test]
    fn excluded_processors_leave_the_mask_or_are_refused() {
        assert_eq!(without(0xfff, "0,1"), Some(0xffc));
        assert_eq!(without(0xfff, " 11 , "), Some(0x7ff));
        assert_eq!(without(0b11, "0,1"), None);
        assert_eq!(without(0xfff, "a"), None);
        assert_eq!(without(0xfff, "64"), None);
    }

    #[test]
    fn a_plan_name_survives_the_file() {
        let g = GUID::from_u128(HIGH_PERFORMANCE);
        assert_eq!(to_u128(&g), HIGH_PERFORMANCE);
        assert_eq!(u128::from_str_radix(&format!("{HIGH_PERFORMANCE:032x}"), 16), Ok(HIGH_PERFORMANCE));
    }
}
