/// Packed pre-[`STARTED`] registration and idle retire-gate state:
/// - bits `0..40` (`& REG_TOKEN_MASK`): monotonic submit registration token issued atomically
///   with the active pre-[`STARTED`] submitter count increment on [`enter_submit_guard`] entry;
/// - bits `40..52` (`& REG_COUNT_MASK`, `>> REG_SHIFT`): count of [`Host::submit`] /
///   [`Host::execute_own`] calls currently between [`enter_submit_guard`] entry and post-stamp
///   completion;
/// - bits `52..64` (`& RETIRE_GATE_MASK`, `>> RETIRE_GATE_SHIFT`): re-entrant idle retire-gate
///   depth held across inline `drop(object)` in [`retire`] and [`retire_release`] (re-entrant so
///   completion drops such as `rt::Remake::drop` that recursively call [`retire`] stay lock-free
///   without self-deadlocking while keeping new submitters blocked until the outermost idle drop
///   finishes).
static REGISTERING: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
const REG_SHIFT: u32 = 40;
const REG_ONE: u64 = 1u64 << REG_SHIFT;
const REG_TOKEN_MASK: u64 = (1u64 << REG_SHIFT) - 1;
const REG_COUNT_MAX: u64 = (1u64 << 12) - 1;
const REG_COUNT_MASK: u64 = REG_COUNT_MAX << REG_SHIFT;
const RETIRE_GATE_SHIFT: u32 = 52;
const RETIRE_GATE_ONE: u64 = 1u64 << RETIRE_GATE_SHIFT;
const RETIRE_GATE_MAX: u64 = (1u64 << 12) - 1;
const RETIRE_GATE_MASK: u64 = RETIRE_GATE_MAX << RETIRE_GATE_SHIFT;
const _: () = {
    assert!((REG_TOKEN_MASK & REG_COUNT_MASK) == 0);
    assert!((REG_TOKEN_MASK & RETIRE_GATE_MASK) == 0);
    assert!((REG_COUNT_MASK & RETIRE_GATE_MASK) == 0);
    assert!((REG_TOKEN_MASK | REG_COUNT_MASK | RETIRE_GATE_MASK) == u64::MAX);
};

#[inline]
const fn reg_count(raw: u64) -> u64 {
    (raw & REG_COUNT_MASK) >> REG_SHIFT
}

#[inline]
const fn retire_gate_count(raw: u64) -> u64 {
    (raw & RETIRE_GATE_MASK) >> RETIRE_GATE_SHIFT
}

#[cfg(test)]
#[inline]
fn registering_count() -> usize {
    reg_count(REGISTERING.load(Ordering::SeqCst)) as usize
}

#[cfg(test)]
#[inline]
fn retire_gate_depth() -> usize {
    retire_gate_count(REGISTERING.load(Ordering::SeqCst)) as usize
}

/// Panic-safe RAII guard holding one unit of [`RETIRE_GATE_ONE`] in [`REGISTERING`]
/// until the inline idle `drop(object)` has finished.
struct IdleRetireGateGuard;

impl Drop for IdleRetireGateGuard {
    fn drop(&mut self) {
        REGISTERING.fetch_sub(RETIRE_GATE_ONE, Ordering::SeqCst);
    }
}

/// Lock-free idle retire gate acquisition.
///
/// Soundness under the `SeqCst` total order:
/// - `compare_exchange` increments `retire_gate_count` only when `reg_count == 0` (and below
///   [`RETIRE_GATE_MAX`]).
/// - Any submitter that exited `reg_count` earlier released [`DisarmRegisteringOnDrop`] strictly
///   after advancing [`STARTED`] in [`ActiveGuard::advance_started`] (or aborted in
///   [`ActiveGuard::drop`] under [`SUBMIT_WINDOW`] without submitting), so its [`STARTED`] update
///   is visible to the post-CAS `STARTED <= FINISHED` check.
/// - While `retire_gate_count > 0`, no new submitter can pass [`enter_submit_guard`]'s gate CAS,
///   so [`STARTED`] cannot advance and no new submission can begin using host resources until
///   [`IdleRetireGateGuard`] drops strictly after `drop(object)` completes.
#[inline]
fn try_enter_idle_retire_gate() -> Option<IdleRetireGateGuard> {
    if STARTED.load(Ordering::SeqCst) > FINISHED.load(Ordering::SeqCst) {
        return None;
    }
    let guard = loop {
        let cur = REGISTERING.load(Ordering::SeqCst);
        if reg_count(cur) != 0 || retire_gate_count(cur) >= RETIRE_GATE_MAX {
            return None;
        }
        #[cfg(test)]
        run_retire_after_zero_reg_hook();
        if REGISTERING
            .compare_exchange(cur, cur + RETIRE_GATE_ONE, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
        {
            break IdleRetireGateGuard;
        }
        std::hint::spin_loop();
    };
    if STARTED.load(Ordering::SeqCst) <= FINISHED.load(Ordering::SeqCst) {
        Some(guard)
    } else {
        drop(guard);
        None
    }
}

struct SubmitWindow {
    active: Vec<u64>,
    retired_contiguous: u64,
    retired_out_of_order: Vec<u64>,
    pending_retired: Vec<(u64, Retired)>,
    pending_release: Vec<ReleaseEntry>,
}

impl SubmitWindow {
    const fn new() -> Self {
        Self {
            active: Vec::new(),
            retired_contiguous: 0,
            retired_out_of_order: Vec::new(),
            pending_retired: Vec::new(),
            pending_release: Vec::new(),
        }
    }

    fn complete_token(&mut self, token: u64) {
        if let Some(pos) = self.active.iter().position(|&t| t == token) {
            self.active.swap_remove(pos);
        }
        if token == self.retired_contiguous + 1 {
            self.retired_contiguous = token;
            while let Some(pos) = self
                .retired_out_of_order
                .iter()
                .position(|&t| t == self.retired_contiguous + 1)
            {
                self.retired_out_of_order.swap_remove(pos);
                self.retired_contiguous += 1;
            }
        } else if token > self.retired_contiguous + 1 {
            self.retired_out_of_order.push(token);
        }
    }

    fn drain_ready(&mut self) -> (Vec<Retired>, Vec<ReleaseEntry>) {
        let settled = self.retired_contiguous;
        let ready_retired = if self.pending_retired.is_empty() {
            Vec::new()
        } else {
            let (ready, keep): (Vec<_>, Vec<_>) = std::mem::take(&mut self.pending_retired)
                .into_iter()
                .partition(|(need, _)| *need <= settled);
            self.pending_retired = keep;
            ready.into_iter().map(|(_, obj)| obj).collect()
        };
        let ready_release = if self.pending_release.is_empty() {
            Vec::new()
        } else {
            let (ready, keep): (Vec<_>, Vec<_>) = std::mem::take(&mut self.pending_release)
                .into_iter()
                .partition(|(need, ..)| *need <= settled);
            self.pending_release = keep;
            ready
        };
        (ready_retired, ready_release)
    }
}

static SUBMIT_WINDOW: Mutex<SubmitWindow> = Mutex::new(SubmitWindow::new());

struct DisarmRegisteringOnDrop;

impl Drop for DisarmRegisteringOnDrop {
    fn drop(&mut self) {
        REGISTERING.fetch_sub(REG_ONE, Ordering::SeqCst);
    }
}

struct ActiveGuard {
    token: Option<u64>,
}

impl ActiveGuard {
    fn advance_started(mut self) -> u64 {
        let token = self.token.take().expect("active submit guard already consumed");
        let _disarm = DisarmRegisteringOnDrop;
        let (number, ready_retired, ready_release) = {
            let mut win = SUBMIT_WINDOW.lock().unwrap_or_else(|e| e.into_inner());
            let number = STARTED.fetch_add(1, Ordering::SeqCst) + 1;
            win.complete_token(token);
            let (ready_retired, ready_release) = win.drain_ready();
            (number, ready_retired, ready_release)
        };
        stamp_ready_retirements(number, ready_retired, ready_release);
        number
    }
}

impl Drop for ActiveGuard {
    fn drop(&mut self) {
        let Some(token) = self.token.take() else {
            return;
        };
        let _disarm = DisarmRegisteringOnDrop;
        let (stamp, ready_retired, ready_release) = {
            let mut win = SUBMIT_WINDOW.lock().unwrap_or_else(|e| e.into_inner());
            win.complete_token(token);
            let stamp = STARTED.load(Ordering::SeqCst);
            let (ready_retired, ready_release) = win.drain_ready();
            (stamp, ready_retired, ready_release)
        };
        if ready_retired.is_empty() && ready_release.is_empty() {
            return;
        }
        if stamp <= FINISHED.load(Ordering::SeqCst) {
            drop((ready_retired, ready_release));
        } else {
            stamp_ready_retirements(stamp, ready_retired, ready_release);
        }
    }
}

#[cfg(test)]
#[derive(Clone, Copy, PartialEq, Eq)]
enum GuardHookStage {
    BlockedOnRetireGate,
    BeforeLock,
    AfterLock,
    AfterActivePush,
}

#[cfg(test)]
thread_local! {
    static ENTER_SUBMIT_GUARD_HOOK: std::cell::Cell<Option<(GuardHookStage, Box<dyn FnOnce()>)>> =
        const { std::cell::Cell::new(None) };
    static RETIRE_ENTRY_HOOK: std::cell::Cell<Option<Box<dyn FnOnce()>>> =
        const { std::cell::Cell::new(None) };
    static RETIRE_AFTER_ZERO_REG_HOOK: std::cell::Cell<Option<Box<dyn FnOnce()>>> =
        const { std::cell::Cell::new(None) };
}

#[cfg(test)]
fn run_enter_submit_guard_hook(stage: GuardHookStage) {
    ENTER_SUBMIT_GUARD_HOOK.with(|slot| {
        if let Some((wanted, hook)) = slot.take() {
            if wanted == stage {
                hook();
            } else {
                slot.set(Some((wanted, hook)));
            }
        }
    });
}

#[cfg(test)]
fn run_retire_entry_hook() {
    if let Some(hook) = RETIRE_ENTRY_HOOK.with(|slot| slot.take()) {
        hook();
    }
}

#[cfg(test)]
fn run_retire_after_zero_reg_hook() {
    if let Some(hook) = RETIRE_AFTER_ZERO_REG_HOOK.with(|slot| slot.take()) {
        hook();
    }
}

fn enter_submit_guard() -> ActiveGuard {
    let mut spins = 0u32;
    let token = loop {
        let cur = REGISTERING.load(Ordering::SeqCst);
        if retire_gate_count(cur) != 0 || reg_count(cur) >= REG_COUNT_MAX {
            #[cfg(test)]
            if retire_gate_count(cur) != 0 {
                run_enter_submit_guard_hook(GuardHookStage::BlockedOnRetireGate);
            }
            if spins < 64 {
                spins += 1;
                std::hint::spin_loop();
            } else {
                std::thread::yield_now();
            }
            continue;
        }
        assert!((cur & REG_TOKEN_MASK) < REG_TOKEN_MASK, "REGISTERING token overflow");
        if REGISTERING
            .compare_exchange(cur, cur + REG_ONE + 1, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
        {
            break (cur & REG_TOKEN_MASK) + 1;
        }
        std::hint::spin_loop();
    };
    let guard = ActiveGuard { token: Some(token) };
    #[cfg(test)]
    run_enter_submit_guard_hook(GuardHookStage::BeforeLock);
    let mut win = SUBMIT_WINDOW.lock().unwrap_or_else(|e| e.into_inner());
    #[cfg(test)]
    run_enter_submit_guard_hook(GuardHookStage::AfterLock);
    win.active.push(token);
    #[cfg(test)]
    run_enter_submit_guard_hook(GuardHookStage::AfterActivePush);
    drop(win);
    guard
}

fn stamp_ready_retirements(
    stamp: u64,
    ready_retired: Vec<Retired>,
    ready_release: Vec<ReleaseEntry>,
) {
    if !ready_retired.is_empty() {
        let drop_now = {
            let mut retired = RETIRED.lock().unwrap_or_else(|e| e.into_inner());
            if stamp <= FINISHED.load(Ordering::SeqCst) {
                ready_retired
            } else {
                let count = ready_retired.len();
                retired.extend(ready_retired.into_iter().map(|obj| (stamp, obj)));
                RETIRED_QUEUED.fetch_add(count, Ordering::SeqCst);
                Vec::new()
            }
        };
        drop(drop_now);
    }
    if !ready_release.is_empty() {
        let drop_now = {
            let mut retired = RETIRED_RELEASE.lock().unwrap_or_else(|e| e.into_inner());
            if stamp <= FINISHED.load(Ordering::SeqCst) {
                ready_release
            } else {
                let count = ready_release.len();
                retired.extend(ready_release.into_iter().map(|(_, bytes, obj)| (stamp, bytes, obj)));
                RETIRED_QUEUED.fetch_add(count, Ordering::SeqCst);
                Vec::new()
            }
        };
        drop(drop_now);
    }
}
