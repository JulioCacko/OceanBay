// SPDX-License-Identifier: GPL-3.0-or-later
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// Sample interval statistics without resetting the activity counter observed by the overlay.
pub(super) fn rate(total: &AtomicU64, previous: &AtomicU64, frames: f64) -> f64 {
    let now = total.load(Relaxed);
    now.wrapping_sub(previous.swap(now, Relaxed)) as f64 / frames
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_reports_preserve_activity_for_overlay_observers() {
        let total = AtomicU64::new(2);
        let previous = AtomicU64::new(0);
        assert_eq!(rate(&total, &previous, 2.0), 1.0);
        assert_eq!(total.load(Relaxed), 2);
        total.fetch_add(2, Relaxed);
        assert_eq!(rate(&total, &previous, 2.0), 1.0);
        assert_eq!(total.load(Relaxed), 4);
        assert_eq!(rate(&total, &previous, 2.0), 0.0);
        assert_eq!(total.load(Relaxed), 4);
    }

    #[test]
    fn independent_readers_do_not_consume_each_others_samples() {
        let total = AtomicU64::new(10);
        let report = AtomicU64::new(0);
        let overlay = AtomicU64::new(0);
        assert_eq!(rate(&total, &report, 10.0), 1.0);
        assert_eq!(rate(&total, &overlay, 10.0), 1.0);
    }
}
