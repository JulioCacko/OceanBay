//! The card's memory other programs hold, and the budget that leaves them it.
//!
//! The system's budget for this process is what it would give the program in
//! front if every other program gave way: on an 8 GB card with 3 to 5 GB held
//! by other programs (an editor, a browser, the desktop itself) it still said
//! 7.2 GB. The title then used 6.2 GB of the card's own memory, the card held
//! more than it has, and frames took 0.6 to 2.2 s on the GPU (7 Dec, the city
//! loop at 1 fps). The system's budget fell to 2.0 GB only after the damage.
//!
//! So the layer counts the card as it is: the adapter's dedicated memory in
//! use by every program (the system's own counter, `GPU Adapter Memory`, the
//! figure the Task Manager shows), less this process's own, is what the
//! others hold (both taken at one moment); the card's size less that is what
//! there is. `crate::cardmem`
//! takes the lower of it and the system's budget, and everything that sizes
//! itself by the budget follows: the title's stream budget
//! (`crate::pager`), the kept textures, what is placed in the PC's memory.
//!
//! A thread of ours asks the counter every 2 s; a frame only loads a number.
//! `OCEAN_BAY_CARD_SHARE=0`: off (the system's budget alone, as before).

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Duration;

use windows_sys::Win32::System::Performance::{
    PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_LARGE, PDH_HCOUNTER, PDH_HQUERY, PDH_MORE_DATA, PdhAddEnglishCounterW,
    PdhCollectQueryData, PdhGetFormattedCounterArrayW, PdhOpenQueryW,
};

/// Bytes of the card's own memory the other programs hold; `u64::MAX`: not
/// known. Both figures it comes from (every program's, and ours) are taken
/// at the same moment by the counter's thread: with ours taken at the look
/// instead, the budget swung by 700 MB while the title loaded (7 Dec).
static OTHERS: AtomicU64 = AtomicU64::new(u64::MAX);

/// How often the counter is asked.
const EVERY: Duration = Duration::from_secs(2);
/// Left free beside what the others hold: they grow while the title runs.
const ROOM: u64 = 256 << 20;

fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| !std::env::var("OCEAN_BAY_CARD_SHARE").is_ok_and(|v| matches!(v.trim(), "0" | "off")))
}

/// The budget on a card of `physical` bytes whose system budget for us is
/// `system`, of which the other programs hold `others`: the system's, or
/// less where the others leave less. Never under a quarter of the card (a
/// title cannot run in nothing; then the others give way, as the system
/// assumes).
pub(crate) fn budget(system: u64, physical: u64, others: u64) -> u64 {
    if physical == 0 || others == u64::MAX {
        return system;
    }
    let free = physical.saturating_sub(others).saturating_sub(ROOM).max(physical / 4);
    system.min(free)
}

/// The system's budget lowered to what the other programs leave
/// ([`budget`]); `own` is this process's use now. Starts the counter's
/// thread at the first call, which asks once before it returns.
pub(crate) fn shared(system: u64, own: u64, physical: u64, luid: (u32, i32)) -> u64 {
    if !on() {
        return system;
    }
    static STARTED: OnceLock<()> = OnceLock::new();
    STARTED.get_or_init(|| {
        let mut counter = Counter::open(luid);
        if let Some(c) = &mut counter {
            sample(c, own, physical);
        }
        let others = OTHERS.load(Relaxed);
        match counter {
            Some(mut c) if others != u64::MAX => {
                tracing::info!(
                    "card memory: other programs hold {} MB of the card's {} MB, this one {} MB; the budget is \
                     {} MB (the system's {} MB), followed every 2 s (OCEAN_BAY_CARD_SHARE=0: the system's alone)",
                    others >> 20,
                    physical >> 20,
                    own >> 20,
                    budget(system, physical, others) >> 20,
                    system >> 20
                );
                let _ = std::thread::Builder::new().name("ocean-bay-card-share".into()).spawn(move || {
                    loop {
                        std::thread::sleep(EVERY);
                        let own = crate::host::host().and_then(|h| h.video_memory()).map_or(0, |[_, used, ..]| used);
                        sample(&mut c, own, physical);
                    }
                });
            }
            _ => tracing::warn!("card memory: the system's counter of the card's memory cannot be read; the system's budget alone holds"),
        }
    });
    let b = budget(system, physical, OTHERS.load(Relaxed));
    said(b, system);
    b
}

/// Says the budget when it moved by 256 MB or more since it was last said.
fn said(budget: u64, system: u64) {
    static LAST: AtomicU64 = AtomicU64::new(0);
    let last = LAST.load(Relaxed);
    if last == 0 {
        LAST.store(budget, Relaxed);
    } else if last.abs_diff(budget) >= (256 << 20) && LAST.compare_exchange(last, budget, Relaxed, Relaxed).is_ok() {
        tracing::info!(
            "card memory: the budget moved from {} MB to {} MB (the system's {} MB; other programs hold {} MB)",
            last >> 20,
            budget >> 20,
            system >> 20,
            OTHERS.load(Relaxed) >> 20
        );
    }
}

/// What the other programs hold, from `total` (every program's use of the
/// card's `physical` bytes), `own` (ours) and what they held `before`
/// (`u64::MAX`: not known). On a card seven eighths full or more the figure
/// only rises: there the system takes the others' memory off the card to make
/// room for ours, so their share falls though their need has not, and a
/// budget that followed it grew until the card overflowed (7 Dec: the others
/// from 1868 MB to 0, the budget from 5892 to 7089 MB, the title's pool raised
/// to 3264 MB, then 500 ms a frame on the GPU and a desktop that did not
/// answer).
fn others_held(before: u64, total: u64, own: u64, physical: u64) -> u64 {
    let now = total.saturating_sub(own);
    if before != u64::MAX && total >= physical / 8 * 7 { now.max(before) } else { now }
}

/// `own`: this process's use now, taken right beside the counter's.
fn sample(c: &mut Counter, own: u64, physical: u64) {
    if let Some(bytes) = c.read() {
        OTHERS.store(others_held(OTHERS.load(Relaxed), bytes, own, physical), Relaxed);
    }
}

/// The system's counter of an adapter's dedicated memory in use.
struct Counter {
    query: PDH_HQUERY,
    counter: PDH_HCOUNTER,
    /// The adapter's instances carry this in their name (`luid_0x.._0x..`).
    luid: String,
    items: Vec<u64>,
}

// SAFETY: the handles are used by one thread at a time (moved into ours).
unsafe impl Send for Counter {}

impl Counter {
    fn open(luid: (u32, i32)) -> Option<Self> {
        let path: Vec<u16> = "\\GPU Adapter Memory(*)\\Dedicated Usage\0".encode_utf16().collect();
        let (mut query, mut counter) = (std::ptr::null_mut(), std::ptr::null_mut());
        // SAFETY: plain calls that fill our handles; the path is terminated.
        unsafe {
            if PdhOpenQueryW(std::ptr::null(), 0, &mut query) != 0 {
                return None;
            }
            if PdhAddEnglishCounterW(query, path.as_ptr(), 0, &mut counter) != 0 {
                return None;
            }
        }
        Some(Self { query, counter, luid: format!("luid_0x{:08x}_0x{:08x}", luid.1, luid.0), items: Vec::new() })
    }

    /// Bytes in use on our adapter now.
    fn read(&mut self) -> Option<u64> {
        // SAFETY: the query and counter are ours; the buffer is as large as
        // the system said it needs, in whole `u64`s so the items are aligned.
        unsafe {
            if PdhCollectQueryData(self.query) != 0 {
                return None;
            }
            let (mut bytes, mut count) = (0u32, 0u32);
            let need = PdhGetFormattedCounterArrayW(self.counter, PDH_FMT_LARGE, &mut bytes, &mut count, std::ptr::null_mut());
            if need != PDH_MORE_DATA {
                return None;
            }
            self.items.resize((bytes as usize).div_ceil(8), 0);
            let items = self.items.as_mut_ptr().cast::<PDH_FMT_COUNTERVALUE_ITEM_W>();
            if PdhGetFormattedCounterArrayW(self.counter, PDH_FMT_LARGE, &mut bytes, &mut count, items) != 0 {
                return None;
            }
            let mut ours = None;
            let mut most = 0u64;
            for i in 0..count as usize {
                let item = &*items.add(i);
                let used = item.FmtValue.Anonymous.largeValue.max(0) as u64;
                most = most.max(used);
                let mut len = 0;
                while *item.szName.add(len) != 0 {
                    len += 1;
                }
                let name = String::from_utf16_lossy(std::slice::from_raw_parts(item.szName, len)).to_ascii_lowercase();
                if name.contains(&self.luid) {
                    ours = Some(ours.unwrap_or(0) + used);
                }
            }
            // No instance of our name (a name form we do not know): the
            // busiest adapter, which the title's is.
            Some(ours.unwrap_or(most))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GB: u64 = 1 << 30;

    #[test]
    fn the_budget_leaves_other_programs_what_they_hold() {
        // An 8 GB card, 3 GB held by others, we hold 1: 8 - 3 - 0.25 = 4.75.
        assert_eq!(budget(7 * GB, 8 * GB, 3 * GB), 8 * GB - 3 * GB - ROOM);
        // Nothing else on the card: the system's budget stands.
        assert_eq!(budget(7 * GB, 8 * GB, 0), 7 * GB);
        // The system's is lower already: it stands.
        assert_eq!(budget(2 * GB, 8 * GB, 3 * GB), 2 * GB);
    }

    #[test]
    fn what_the_others_hold_only_rises_on_a_full_card() {
        // Half full: their share is what the counter says, up or down.
        assert_eq!(others_held(3 * GB, 4 * GB, 2 * GB, 8 * GB), 2 * GB);
        // Seven eighths full: a fall is the system making room for us, not a need gone.
        assert_eq!(others_held(2 * GB, 7 * GB, 6 * GB, 8 * GB), 2 * GB);
        assert_eq!(others_held(GB, 7 * GB, 5 * GB, 8 * GB), 2 * GB);
        // Not known before: the first figure stands.
        assert_eq!(others_held(u64::MAX, 7 * GB, 6 * GB, 8 * GB), GB);
    }

    #[test]
    fn the_budget_is_never_under_a_quarter_of_the_card_nor_moved_without_figures() {
        assert_eq!(budget(7 * GB, 8 * GB, 9 * GB), 2 * GB);
        assert_eq!(budget(7 * GB, 8 * GB, u64::MAX), 7 * GB);
        assert_eq!(budget(7 * GB, 0, 4 * GB), 7 * GB);
    }
}
