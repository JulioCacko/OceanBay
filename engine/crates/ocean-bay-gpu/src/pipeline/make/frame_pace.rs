// SPDX-License-Identifier: GPL-3.0-or-later
// Adapted from XEL 7887e8800818c1918ed29c65a0833c03eaa55628,
// crates/xel/src/hle/d3d12x/frame_pace.rs. Original attribution remains in NOTICE.
//! Pause speculative pipeline builds while real title frames are slow.
//! Urgent pipelines bypass this gate. No driver background-processing API is called.
//! Opt in with OCEANBAY_PSO_AHEAD_MIN_FPS=25; default 0 pending hardware benchmarks.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

const WINDOW: Duration = Duration::from_secs(1);
const RESUME: Duration = Duration::from_secs(3);

fn parse_min(value: Option<&str>) -> f64 {
    value
        .and_then(|v| v.trim().parse::<f64>().ok())
        .filter(|v| v.is_finite())
        .unwrap_or(0.0)
        .max(0.0)
}

fn min_fps() -> f64 {
    static MIN: OnceLock<f64> = OnceLock::new();
    *MIN.get_or_init(|| parse_min(std::env::var("OCEANBAY_PSO_AHEAD_MIN_FPS").ok().as_deref()))
}

pub(super) fn enabled() -> bool {
    min_fps() > 0.0
}

/// A change of `Pace::slow`.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Change {
    None,
    /// the frames went under the line at this rate
    Slowed(f64),
    /// they were over it for `RESUME`, the last second at this rate
    Recovered(f64),
}

/// The frame rate over the last window, and whether the title counts as slow.
#[derive(Debug)]
struct Pace {
    /// when the window started and the frames shown by then
    at: Option<(Instant, u64)>,
    slow: bool,
    /// the start of the run of fast windows while `slow`
    fast_since: Option<Instant>,
}

impl Pace {
    const fn new() -> Self {
        Self {
            at: None,
            slow: false,
            fast_since: None,
        }
    }

    /// `presents` frames shown by `now`. Before the first frame (startup, the preparation) and
    /// with `min_fps` 0 the title is never slow.
    fn sample(&mut self, now: Instant, presents: u64, min_fps: f64) -> Change {
        if min_fps <= 0.0 || presents == 0 {
            return Change::None;
        }
        let Some((at, seen)) = self.at else {
            self.at = Some((now, presents));
            return Change::None;
        };
        let elapsed = now.saturating_duration_since(at);
        if elapsed < WINDOW {
            return Change::None;
        }
        let fps = presents.saturating_sub(seen) as f64 / elapsed.as_secs_f64();
        self.at = Some((now, presents));
        if fps < min_fps {
            self.fast_since = None;
            if !self.slow {
                self.slow = true;
                return Change::Slowed(fps);
            }
        } else if self.slow {
            // (the window that just ended was fast from its start)
            let since = *self.fast_since.get_or_insert(at);
            if now.saturating_duration_since(since) >= RESUME {
                self.slow = false;
                self.fast_since = None;
                return Change::Recovered(fps);
            }
        }
        Change::None
    }
}

static PACE: Mutex<Pace> = Mutex::new(Pace::new());
static SLOW: AtomicBool = AtomicBool::new(false);
static FRAMES: AtomicU64 = AtomicU64::new(0);

fn poll(min: f64) {
    let Ok(mut pace) = PACE.try_lock() else {
        return;
    };
    pace.sample(Instant::now(), FRAMES.load(Ordering::Relaxed), min);
    SLOW.store(pace.slow, Ordering::Relaxed);
}

/// Called only for rendered title frames, never interpolated frames.
pub(crate) fn presented() {
    let min = min_fps();
    if min <= 0.0 {
        return;
    }
    FRAMES.fetch_add(1, Ordering::Relaxed);
    poll(min);
}

/// Worker polling also detects windows with no new frames after gameplay starts.
pub(super) fn ahead_allowed() -> bool {
    let min = min_fps();
    if min <= 0.0 {
        return true;
    }
    poll(min);
    !SLOW.load(Ordering::Relaxed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn configuration_requires_a_finite_positive_opt_in() {
        for value in [
            None,
            Some(""),
            Some("NaN"),
            Some("inf"),
            Some("-1"),
            Some("0"),
        ] {
            assert_eq!(parse_min(value), 0.0);
        }
        assert_eq!(parse_min(Some(" 25 ")), 25.0);
    }

    #[test]
    fn startup_and_subsecond_samples_do_not_pause() {
        let mut pace = Pace::new();
        let now = Instant::now();
        assert_eq!(pace.sample(now, 0, 25.0), Change::None);
        assert_eq!(
            pace.sample(now + Duration::from_secs(20), 0, 25.0),
            Change::None
        );
        assert!(!pace.slow);
        pace.sample(now, 1, 25.0);
        pace.sample(now + Duration::from_millis(999), 1, 25.0);
        assert!(!pace.slow);
    }

    #[test]
    fn slow_frames_pause_and_three_fast_seconds_resume() {
        let mut pace = Pace::new();
        let now = Instant::now();
        pace.sample(now, 1, 25.0);
        assert_eq!(pace.sample(now + WINDOW, 21, 25.0), Change::Slowed(20.0));
        for seconds in 2..=3 {
            pace.sample(
                now + WINDOW * seconds,
                21 + 30 * u64::from(seconds - 1),
                25.0,
            );
            assert!(pace.slow);
        }
        assert_eq!(
            pace.sample(now + WINDOW * 4, 111, 25.0),
            Change::Recovered(30.0)
        );
        assert!(!pace.slow);
    }

    #[test]
    fn stalled_frames_pause_and_break_recovery_streak() {
        let mut pace = Pace::new();
        let now = Instant::now();
        pace.sample(now, 1, 25.0);
        assert_eq!(pace.sample(now + WINDOW, 1, 25.0), Change::Slowed(0.0));
        pace.sample(now + WINDOW * 2, 31, 25.0);
        pace.sample(now + WINDOW * 3, 31, 25.0);
        for seconds in 4..=5 {
            pace.sample(
                now + WINDOW * seconds,
                31 + 30 * u64::from(seconds - 3),
                25.0,
            );
            assert!(pace.slow);
        }
        assert_eq!(
            pace.sample(now + WINDOW * 6, 121, 25.0),
            Change::Recovered(30.0)
        );
    }

    #[test]
    fn disabled_gate_does_not_track_or_pause() {
        let mut pace = Pace::new();
        let now = Instant::now();
        pace.sample(now, 1, 0.0);
        pace.sample(now + WINDOW * 100, 1, 0.0);
        assert!(!pace.slow);
        assert!(pace.at.is_none());
    }
}
