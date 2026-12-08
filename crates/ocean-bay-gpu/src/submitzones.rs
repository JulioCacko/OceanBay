//! The submit path's zones in the profiler (builds that are its client,
//! `ocean_bay_tracy::ON`; nothing otherwise): the title's queue calls and
//! present, the frame event wait, the layer's places around a submission
//! ([`enter`]), the stages of a submission one after another inside it
//! ([`submission`], [`to`]), and the waits and host calls inside those
//! ([`within`], [`host`]).
//!
//! A place entered is a zone until its guard goes; a stage is a zone from
//! its [`to`] until the next one or the end of the place it is in. A place
//! entered inside a stage is a zone inside the stage's, its own stages end
//! with it, and the stage goes on after it: zones end in the order they
//! began.
//! A reader of the trace finds the frames by "the title's present".

use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Instant;
use ocean_bay_tracy::Zone;

/// A place or stage that has a zone.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Place {
    // `Host::submit`, stage by stage.
    /// Waiting for the submission lock.
    Lock,
    /// `plan_card_order`.
    Plan,
    /// `late_blocked` and the settle or wait it asks for.
    Blocked,
    /// The sweep, with the settle made for it.
    Sweep,
    /// `make_waiting`, `shadow::preparing`.
    Begin,
    /// The one write-watch asking, its rechecks and the settles they ask for.
    AskOnce,
    /// `run_deferred` of each list (with its planned fills' wait).
    Steps,
    /// `prelude` of each list.
    Preludes,
    /// `Batch::flush`.
    Flush,
    /// `ask_once_end`, `take_snapshots`, the settle for card results.
    Snapshots,
    PiecesSend,
    TextureSend,
    SmallSend,
    CardBefore,
    /// The host's `ExecuteCommandLists` of the lists, its `Signal`, the
    /// card clock's signal.
    Execute,
    /// After the send: the ranges the flight declares, until the return.
    After,
    /// A submission that is waited for: from its execute to the return.
    Sync,
    // Outside `Host::submit`.
    /// The title's `ExecuteCommandLists`, outside what is below.
    Queue,
    /// `execute_late` around its submission: joining the line of flights.
    Join,
    /// `execute_late` after the join: the settle or wait it asks for
    /// (fewer than 256 lists in the air; bottom-of-pipe writes).
    Most,
    /// `land`: landed flights' lists reset and kept.
    Land,
    /// `queue::release_held`, outside the submissions it makes.
    Release,
    /// The title's present, outside the above.
    Present,
    /// The title's queue `Signal`.
    Signal,
    /// The title's queue `Wait`.
    Wait,
    /// The frame event wait (`frame::wait`, sleeping to the tick).
    FrameWait,
    // GIMZZY V4 (`OCEAN_BAY_SUBMIT_PHASES`, `crate::submitphases`; its names
    // follow this order).
    /// `Host::submit`: the heap feed's send (`crate::heapfeed::send`).
    FeedSend,
    /// `Host::submit`: tile mappings (`crate::sparse::send`).
    SparseSend,
    /// `crate::list::detach`.
    Detach,
}

const _: () = assert!(Place::Detach as usize + 1 == crate::submitphases::PLACES);

/// A wait or host call inside a place ([`within`]).
#[derive(Clone, Copy, Debug)]
pub(crate) enum Kind {
    /// Waiting for flights to land, or for the card.
    Landings,
    /// Waiting for the submission lock outside a submission.
    Lock,
    /// A host call of the layer's own: list resets and closes,
    /// `ExecuteCommandLists`, `UpdateTileMappings`, signals.
    Host,
}

thread_local! {
    /// The zone of the stage this thread is in.
    static STAGE: RefCell<Option<Zone>> = const { RefCell::new(None) };
    /// The stage this thread is in and since when (`OCEAN_BAY_CARD_TIMES`).
    static TIMED: Cell<Option<(usize, Instant)>> = const { Cell::new(None) };
}

/// Places and kinds counted: more than [`Place`] has, with [`Kind`]'s after.
const COUNTED: usize = 32;
const KINDS: usize = 29;
const _: () = assert!((Place::Detach as usize) < KINDS && KINDS + 3 <= COUNTED);
/// Nanoseconds and entries by place (its own time, without the places
/// entered inside it) and by kind (inside its place's), since the last
/// [`report`] (`OCEAN_BAY_CARD_TIMES`).
static SPENT: [[AtomicU64; 2]; COUNTED] = [const { [const { AtomicU64::new(0) }; 2] }; COUNTED];

/// The stage this thread was in ends now; `next` begins. The one ended.
fn timed(next: Option<usize>) -> Option<usize> {
    let now = Instant::now();
    let was = TIMED.with(|t| t.replace(next.map(|at| (at, now))));
    if let Some(at) = next {
        SPENT[at][1].fetch_add(1, Relaxed);
    }
    was.map(|(at, since)| {
        SPENT[at][0].fetch_add((now - since).as_nanos() as u64, Relaxed);
        at
    })
}

/// A line of the submit path's time by stage, per frame, since the last.
pub(crate) fn report(frames: f64) {
    const PLACES: [Place; 29] = {
        use Place::*;
        [
            Lock, Plan, Blocked, Sweep, Begin, AskOnce, Steps, Preludes, Flush, Snapshots, PiecesSend, TextureSend, SmallSend,
            CardBefore, Execute, After, Sync, Queue, Join, Most, Land, Release, Present, Signal, Wait, FrameWait,
            FeedSend, SparseSend, Detach,
        ]
    };
    const KIND: [Kind; 3] = [Kind::Landings, Kind::Lock, Kind::Host];
    let line = |at: usize, name: String| {
        let [ns, n] = SPENT[at].each_ref().map(|c| c.swap(0, Relaxed));
        (ns > 0).then(|| (ns, format!("{name} {:.2} ({:.1})", ns as f64 / 1e6 / frames, n as f64 / frames)))
    };
    let mut places: Vec<(u64, String)> = PLACES.iter().filter_map(|p| line(*p as usize, format!("{p:?}"))).collect();
    places.sort_by(|a, b| b.0.cmp(&a.0));
    let kinds: Vec<String> = KIND.iter().filter_map(|k| line(KINDS + *k as usize, format!("{k:?}"))).map(|l| l.1).collect();
    if !places.is_empty() {
        tracing::info!(
            "the submit path by stage (OCEAN_BAY_CARD_TIMES), per frame over {frames:.0} frames, as ms of its own (entries a frame): {}; \
             inside those, by kind: {}",
            places.into_iter().map(|l| l.1).collect::<Vec<_>>().join("; "),
            kinds.join("; "),
        );
    }
}

fn of(place: Place) -> Zone {
    use ocean_bay_tracy::location as at;
    if !ocean_bay_tracy::connected() {
        return Zone::off();
    }
    Zone::at(match place {
        Place::Lock => at!("submit: the submission lock"),
        Place::Plan => at!("submit: plan_card_order"),
        Place::Blocked => at!("submit: late_blocked"),
        Place::Sweep => at!("submit: sweep"),
        Place::Begin => at!("submit: make_waiting"),
        Place::AskOnce => at!("submit: the write-watch asking"),
        Place::Steps => at!("submit: steps (copies, refreshes, fills)"),
        Place::Preludes => at!("submit: preludes"),
        Place::Flush => at!("submit: flushes"),
        Place::Snapshots => at!("submit: snapshots"),
        Place::PiecesSend => at!("submit: pieces_send"),
        Place::TextureSend => at!("submit: texture_send"),
        Place::SmallSend => at!("submit: small_send"),
        Place::CardBefore => at!("submit: card_before"),
        Place::Execute => at!("submit: execute and signal"),
        Place::After => at!("submit: after the send"),
        Place::Sync => at!("submit: waited-for submission"),
        Place::Queue => at!("the title's ExecuteCommandLists"),
        Place::Join => at!("execute_late: join the line"),
        Place::Most => at!("execute_late: the wait under 256 lists"),
        Place::Land => at!("land: lists reset"),
        Place::Release => at!("release_held"),
        Place::Present => at!("the title's present"),
        Place::Signal => at!("the title's queue Signal"),
        Place::Wait => at!("the title's queue Wait"),
        Place::FrameWait => at!("frame event wait"),
        Place::FeedSend => at!("submit: heapfeed send"),
        Place::SparseSend => at!("submit: sparse send"),
        Place::Detach => at!("list detach"),
    })
}

/// A place's zone and the stage it interrupts, until the guard goes.
#[must_use]
pub(crate) struct Opened {
    zone: Option<Zone>,
    outer: Option<Zone>,
    /// Timed (`OCEAN_BAY_CARD_TIMES`), and the stage it interrupts.
    timed: Option<Option<usize>>,
    /// `OCEAN_BAY_SUBMIT_PHASES` (`crate::submitphases`): the place to go back to.
    phase: crate::submitphases::Mark,
}

/// In `place` until the guard goes.
pub(crate) fn enter(place: Place) -> Opened {
    let phase = crate::submitphases::enter(place as u8, false);
    let timed = crate::cardzones::times().then(|| timed(Some(place as usize)));
    if !ocean_bay_tracy::ON {
        return Opened { zone: None, outer: None, timed, phase };
    }
    let zone = of(place);
    let outer = STAGE.with(|s| s.take());
    Opened { zone: Some(zone), outer, timed, phase }
}

/// `Host::submit` until the guard goes: its first stage is the lock.
pub(crate) fn submission() -> Opened {
    let phase = crate::submitphases::enter(Place::Lock as u8, true);
    let timed = crate::cardzones::times().then(|| timed(Some(Place::Lock as usize)));
    if !ocean_bay_tracy::ON {
        return Opened { zone: None, outer: None, timed, phase };
    }
    let zone = ocean_bay_tracy::zone!("submission");
    let outer = STAGE.with(|s| s.replace(Some(of(Place::Lock))));
    Opened { zone: Some(zone), outer, timed, phase }
}

impl Drop for Opened {
    fn drop(&mut self) {
        crate::submitphases::leave(self.phase);
        if let Some(outer) = self.timed {
            timed(outer);
        }
        if !ocean_bay_tracy::ON {
            return;
        }
        // Its last stage, then itself, then the stage it interrupted
        // goes on: zones end in the order they began.
        drop(STAGE.with(|s| s.take()));
        drop(self.zone.take());
        let outer = self.outer.take();
        STAGE.with(|s| *s.borrow_mut() = outer);
    }
}

/// The next stage of a submission (or the next part of a place).
pub(crate) fn to(place: Place) {
    crate::submitphases::to(place as u8);
    if crate::cardzones::times() {
        timed(Some(place as usize));
    }
    if !ocean_bay_tracy::ON {
        return;
    }
    drop(STAGE.with(|s| s.take()));
    let next = of(place);
    STAGE.with(|s| *s.borrow_mut() = Some(next));
}

/// A wait or host call, a zone until it goes.
pub(crate) fn within(kind: Kind) -> Within {
    use ocean_bay_tracy::location as at;
    let since = crate::cardzones::times().then(|| (KINDS + kind as usize, Instant::now()));
    if !ocean_bay_tracy::connected() {
        return Within { _zone: Zone::off(), since };
    }
    let zone = Zone::at(match kind {
        Kind::Landings => at!("wait: landings or the card"),
        Kind::Lock => at!("wait: the submission lock"),
        Kind::Host => at!("host call"),
    });
    Within { _zone: zone, since }
}

/// A wait or host call until it goes ([`within`]).
#[must_use]
pub(crate) struct Within {
    _zone: Zone,
    since: Option<(usize, Instant)>,
}

impl Drop for Within {
    fn drop(&mut self) {
        if let Some((at, since)) = self.since {
            SPENT[at][0].fetch_add(since.elapsed().as_nanos() as u64, Relaxed);
            SPENT[at][1].fetch_add(1, Relaxed);
        }
    }
}

/// `f`, a host call of the layer's own ([`Kind::Host`]).
pub(crate) fn host<R>(f: impl FnOnce() -> R) -> R {
    let _host = within(Kind::Host);
    f()
}
