// Copyright (C) 2026 the Kelvaroq contributors.
// SPDX-License-Identifier: GPL-3.0-or-later

use std::io::Write;
use std::sync::Mutex;
use std::sync::OnceLock;

const HEADER: &str = concat!(
    "qpc_ticks,qpc_hz,card_used_mb,card_budget_mb,cache_mb,shared_used_mb,moved_out_mb,private_mb,",
    "commit_mb,past_cap_mb,nvml_used_mb,nvml_total_mb,commit_limit_mb,commit_margin_mb,standby_mode,",
    "standby_pass_allow,standby_pass_vram,standby_pass_commit,standby_pass_unknown,",
    "standby_deny_allow,standby_deny_vram,standby_deny_commit,standby_deny_unknown"
);

static FILE: OnceLock<Option<Mutex<std::fs::File>>> = OnceLock::new();

fn file() -> Option<&'static Mutex<std::fs::File>> {
    static EXPLICIT: OnceLock<Option<std::path::PathBuf>> = OnceLock::new();
    let explicit = EXPLICIT.get_or_init(|| {
        std::env::var_os("OCEANBAY_FRAME_FILE").filter(|p| !p.is_empty()).map(std::path::PathBuf::from)
    });
    // A manual session can begin after the first memory tick.
    if explicit.is_none() && !crate::diag::session::measuring() {
        return None;
    }
    FILE.get_or_init(|| {
        let frames = explicit.clone().or_else(crate::diag::session::frame_path)?;
        let path = frames.parent()?.join("memory.csv");
        match std::fs::File::create(&path) {
            Ok(mut f) => {
                let header = format!("{HEADER}\n");
                if f.write_all(header.as_bytes()).is_err() {
                    return None;
                }
                tracing::info!(path = %path.display(), "card memory: a line a second in memory.csv beside the frame file");
                Some(Mutex::new(f))
            }
            Err(e) => {
                tracing::warn!(path = %path.display(), error = %e, "card memory: memory.csv could not be made (said once)");
                None
            }
        }
    })
    .as_ref()
}

fn qpc() -> (i64, i64) {
    use windows_sys::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};
    let (mut ticks, mut hz) = (0i64, 0i64);
    unsafe {
        QueryPerformanceCounter(&mut ticks);
        QueryPerformanceFrequency(&mut hz);
    }
    (ticks, hz)
}

pub(super) fn row(
    f: &super::super::Figures,
    u: &super::steps::Use,
    memory: Option<&super::steps::Memory>,
    private: fn() -> u64,
) {
    if !crate::diag::session::recording() {
        return;
    }
    let Some(file) = file() else { return };
    let mb = |b: u64| b >> 20;
    let shared = crate::host::host().and_then(|h| h.video_memory_groups()).map_or(0, |[_, shared]| shared[1]);
    let (ticks, hz) = qpc();
    let (nvml_used, nvml_total) = crate::host::create_times::on()
        .then(crate::memory::ballast::card_memory)
        .flatten()
        .map_or((String::new(), String::new()), |(total, used)| (mb(used).to_string(), mb(total).to_string()));
    let room = crate::memory::commit::room();
    let margin = if room == crate::memory::commit::Room::UNKNOWN { String::new() } else { room.margin_mb.to_string() };
    let mode = super::super::standby_mode();
    let [allow, vram, commit, unknown, deny_allow, deny_vram, deny_commit, deny_unknown] =
        super::super::STANDBY.snapshot();
    let line = format!(
        "{ticks},{hz},{},{},{},{},{},{},{},{},{nvml_used},{nvml_total},{},{margin},{mode:?},\
         {allow},{vram},{commit},{unknown},{deny_allow},{deny_vram},{deny_commit},{deny_unknown}\n",
        mb(f.used),
        mb(f.budget),
        mb(u.kept),
        mb(shared),
        mb(u.moved),
        mb(private()),
        mb(memory.map_or(0, |m| m.total)),
        mb(crate::memory::card_budget::past_cap_bytes(f)),
        room.limit_mb,
    );
    let mut w = file.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    static FAILED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if w.write_all(line.as_bytes()).is_err() && !FAILED.swap(true, std::sync::atomic::Ordering::Relaxed) {
        tracing::warn!("card memory: a line of memory.csv could not be written (said once)");
    }
}
