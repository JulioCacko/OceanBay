// SPDX-License-Identifier: GPL-3.0-or-later
//! Thanos 6.2 standby headroom, adapted to OceanBay's variable texture heap sizes.
//! Only speculative allocations pass through here. Demand allocations keep their normal gate.

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Mode {
    Off,
    Report,
    Guard,
}

impl Mode {
    pub(super) fn select(setting: Option<&str>, diagnostic: bool) -> Self {
        match setting.map(str::trim) {
            Some("guard") => Self::Guard,
            Some("report") => Self::Report,
            Some("0" | "off") => Self::Off,
            _ if diagnostic => Self::Report,
            _ => Self::Off,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Verdict {
    Allow,
    Vram,
    Commit,
    Unknown,
}

pub(super) struct Local {
    pub used: u64,
    pub growth: u64,
    pub reserve: u64,
    pub target: u64,
}

pub(super) fn evaluate(local: Option<Local>, heap: u64, commit_mib: Option<u64>) -> Verdict {
    const CUSHION: u64 = 384 << 20;
    if commit_mib.is_some_and(|n| n < 2048) {
        return Verdict::Commit;
    }
    let Some(local) = local else {
        return Verdict::Unknown;
    };
    let need = local
        .used
        .saturating_add(local.growth)
        .saturating_add(local.reserve)
        .saturating_add(heap)
        .saturating_add(CUSHION);
    if need >= local.target {
        Verdict::Vram
    } else if commit_mib.is_none() {
        Verdict::Unknown
    } else {
        Verdict::Allow
    }
}

// One counter per request, split by the actual OceanBay gate result. All counters
// are cumulative so a missing memory sample does not lose an interval's events.
#[derive(Default)]
pub(super) struct Counts([AtomicU64; 8]);

impl Counts {
    pub(super) fn apply<H>(&self, mode: Mode, hold: Option<H>, verdict: Verdict) -> Option<H> {
        if mode != Mode::Off {
            let slot = verdict as usize + if hold.is_some() { 0 } else { 4 };
            self.0[slot].fetch_add(1, Relaxed);
        }
        if mode == Mode::Guard && matches!(verdict, Verdict::Vram | Verdict::Commit) {
            // Drop any pending reservation exactly once before the worker retries.
            None
        } else {
            hold
        }
    }

    pub(super) fn snapshot(&self) -> [u64; 8] {
        self.0.each_ref().map(|n| n.load(Relaxed))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn local(target: u64) -> Option<Local> {
        Some(Local {
            used: 4096 << 20,
            growth: 0,
            reserve: 512 << 20,
            target,
        })
    }

    #[test]
    fn strict_local_margin_and_inclusive_commit_floor() {
        let need = (4096 + 512 + 128 + 384) << 20;
        assert_eq!(evaluate(local(need), 128 << 20, Some(2048)), Verdict::Vram);
        assert_eq!(
            evaluate(local(need + 1), 128 << 20, Some(2048)),
            Verdict::Allow
        );
        assert_eq!(
            evaluate(local(need + 1), 128 << 20, Some(2047)),
            Verdict::Commit
        );
        assert_eq!(
            evaluate(local(u64::MAX), u64::MAX, Some(4096)),
            Verdict::Vram
        );
    }

    #[test]
    fn outstanding_growth_can_consume_the_remaining_cushion() {
        let mut sample = local((4096 + 512 + 128 + 384 + 32) << 20).unwrap();
        sample.growth = (32 << 20) - 1;
        assert_eq!(
            evaluate(Some(sample), 128 << 20, Some(2048)),
            Verdict::Allow
        );
        let mut sample = local((4096 + 512 + 128 + 384 + 32) << 20).unwrap();
        sample.growth = 32 << 20;
        assert_eq!(evaluate(Some(sample), 128 << 20, Some(2048)), Verdict::Vram);
    }

    #[test]
    fn missing_data_cannot_hide_a_known_failure() {
        assert_eq!(evaluate(None, 1, Some(2048)), Verdict::Unknown);
        assert_eq!(evaluate(None, 1, Some(1)), Verdict::Commit);
        assert_eq!(evaluate(local(1), 1, None), Verdict::Vram);
        assert_eq!(evaluate(local(u64::MAX), 1, None), Verdict::Unknown);
    }

    #[test]
    fn observation_does_not_change_admission() {
        assert_eq!(Mode::select(None, false), Mode::Off);
        assert_eq!(Mode::select(None, true), Mode::Report);
        assert_eq!(Mode::select(Some("guard"), true), Mode::Guard);
        assert_eq!(Mode::select(Some("0"), true), Mode::Off);
        let counts = Counts::default();
        for verdict in [
            Verdict::Allow,
            Verdict::Vram,
            Verdict::Commit,
            Verdict::Unknown,
        ] {
            assert_eq!(counts.apply(Mode::Report, Some(5), verdict), Some(5));
            assert_eq!(counts.apply::<u64>(Mode::Report, None, verdict), None);
            assert_eq!(counts.apply(Mode::Off, Some(5), verdict), Some(5));
        }
        assert_eq!(counts.snapshot(), [1; 8]);
    }

    #[test]
    fn guard_only_tightens_and_releases_a_rejected_hold() {
        let counts = Counts::default();
        let hold = std::rc::Rc::new(());
        for verdict in [Verdict::Vram, Verdict::Commit] {
            assert!(
                counts
                    .apply(Mode::Guard, Some(hold.clone()), verdict)
                    .is_none()
            );
            assert_eq!(std::rc::Rc::strong_count(&hold), 1);
        }
        assert_eq!(
            counts.apply(Mode::Guard, Some(5), Verdict::Unknown),
            Some(5)
        );
        assert_eq!(counts.apply::<u64>(Mode::Guard, None, Verdict::Allow), None);
        assert_eq!(counts.snapshot(), [0, 1, 1, 1, 1, 0, 0, 0]);
    }
}
