//! GIMZZY V4: the memory in use, once a minute in the log: what a report of a crash after a long
//! session needs. Three cheap queries; nothing is walked.

use super::*;

/// Called by the host's sweep (once a second) with the time in milliseconds.
pub(super) fn memory_each_minute(now: u64) {
    static LAST: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let last = LAST.load(Ordering::Relaxed);
    if now < last + 60_000 || LAST.compare_exchange(last, now, Ordering::Relaxed, Ordering::Relaxed).is_err() {
        return;
    }
    let ram_mb = private_resident() >> 20;
    let free_mb = available_physical_ram().map_or(0, |b| b >> 20);
    let [budget, used, _, shared] = host().and_then(|h| h.video_memory()).unwrap_or_default().map(|b| b >> 20);
    tracing::info!(
        "memory: the game {ram_mb} MB RAM, {free_mb} MB RAM free on the PC; video memory {used} of {budget} MB, {shared} MB shared"
    );
}
