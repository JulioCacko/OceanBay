//! How long the title's threads take to record their lists, per frame
//! (`OCEAN_BAY_LIST_TIMES=1`; a line every 5 s).
//!
//! The title records a frame's lists on its recording threads in parallel.
//! The recording lasts as long as the thread that records longest, however
//! many threads there are: with five, six and eight threads the frame took
//! 54.6, 50.5 and 50.4 ms (7 Dec). The line says which it is: every list's
//! time from its reset to its close, summed per thread, and of a frame the
//! lists, the sum over all threads, the busiest thread's sum and the
//! longest single list with its draws.

use std::cell::Cell;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

/// Threads followed: the title's recording threads and its render thread.
const THREADS: usize = 16;

fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("OCEAN_BAY_LIST_TIMES").is_ok_and(|v| v.trim() == "1"))
}

thread_local! {
    /// This thread's slot (`usize::MAX`: none yet), when its open list was
    /// reset, and the list's draws so far.
    static ME: Cell<(usize, Option<Instant>, u32)> = const { Cell::new((usize::MAX, None, 0)) };
}

static NEXT: AtomicUsize = AtomicUsize::new(0);
/// Nanoseconds of lists closed this frame, per thread slot.
static SPENT: [AtomicU64; THREADS] = [const { AtomicU64::new(0) }; THREADS];
static LISTS: AtomicU64 = AtomicU64::new(0);
/// The frame's longest list: its nanoseconds above bit 20, its draws below.
static LONGEST: AtomicU64 = AtomicU64::new(0);
static FRAME: AtomicU64 = AtomicU64::new(0);

#[derive(Default)]
struct Sums {
    frames: u64,
    lists: u64,
    all_ns: u64,
    busiest_ns: u64,
    longest_ns: u64,
    longest_draws: u64,
    said: Option<Instant>,
}

static SUMS: Mutex<Sums> = Mutex::new(Sums { frames: 0, lists: 0, all_ns: 0, busiest_ns: 0, longest_ns: 0, longest_draws: 0, said: None });

/// A list was reset on this thread: its recording begins.
pub(crate) fn reset() {
    if on() {
        ME.with(|me| me.set((me.get().0, Some(Instant::now()), 0)));
    }
}

/// A draw or dispatch was recorded on this thread.
pub(crate) fn draw() {
    if on() {
        ME.with(|me| {
            let (slot, began, draws) = me.get();
            me.set((slot, began, draws + 1));
        });
    }
}

/// The list this thread records was closed.
pub(crate) fn close() {
    if !on() {
        return;
    }
    let (slot, began, draws) = ME.with(Cell::get);
    let Some(began) = began else { return };
    let slot = if slot == usize::MAX { NEXT.fetch_add(1, Relaxed) } else { slot };
    ME.with(|me| me.set((slot, None, 0)));
    let ns = began.elapsed().as_nanos() as u64;
    let frame = crate::frame::current();
    if FRAME.swap(frame, Relaxed) != frame {
        fold();
    }
    if let Some(spent) = SPENT.get(slot) {
        spent.fetch_add(ns, Relaxed);
    }
    LISTS.fetch_add(1, Relaxed);
    LONGEST.fetch_max(ns << 20 | u64::from(draws.min(0xF_FFFF)), Relaxed);
}

/// The frame before is over: its figures into the sums, the line when due.
fn fold() {
    let spent: Vec<u64> = SPENT.iter().map(|s| s.swap(0, Relaxed)).collect();
    let (lists, longest) = (LISTS.swap(0, Relaxed), LONGEST.swap(0, Relaxed));
    let mut s = SUMS.lock().unwrap_or_else(|e| e.into_inner());
    s.frames += 1;
    s.lists += lists;
    s.all_ns += spent.iter().sum::<u64>();
    s.busiest_ns += spent.iter().copied().max().unwrap_or(0);
    s.longest_ns += longest >> 20;
    s.longest_draws += longest & 0xF_FFFF;
    let said = *s.said.get_or_insert_with(Instant::now);
    if said.elapsed().as_secs() >= 5 && s.frames > 0 {
        let (f, ms) = (s.frames as f64, |ns: u64| ns as f64 / 1e6 / s.frames as f64);
        tracing::info!(
            "list times (OCEAN_BAY_LIST_TIMES), per frame over {} frames: {:.0} lists recorded in {:.1} ms over all \
             threads; the busiest thread {:.1} ms; the longest list {:.1} ms with {:.0} draws",
            s.frames,
            s.lists as f64 / f,
            ms(s.all_ns),
            ms(s.busiest_ns),
            ms(s.longest_ns),
            s.longest_draws as f64 / f
        );
        *s = Sums { said: Some(Instant::now()), ..Sums::default() };
    }
}
