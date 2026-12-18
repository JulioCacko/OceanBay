//! Falling-rain input synchronization, following VODKA's GPL-3.0-or-later Rain Fix
//! (18b1fcf3b8c035ccab46975557cbe4fde0d71f6b), credited to kGierek and Enlil,
//! based on KetcappDev's MIT Rain Fix. Never write the measured rain output.

#[derive(Default)]
pub struct RainFx { owned: Option<(u32, u32)> }

impl RainFx {
    pub fn update(&mut self, current: u32, desired: Option<f32>, mut swap: impl FnMut(u32, u32) -> bool) {
        if self.owned.is_some_and(|(_, mine)| current != mine) { self.owned = None; }
        let desired = desired.filter(|v| v.is_finite() && *v > 0.0).map(|v| v.min(1.0).to_bits());
        let Some(mine) = desired else {
            if let Some((original, last)) = self.owned.take() { swap(last, original); }
            return;
        };
        let original = match self.owned {
            Some((original, _)) => original,
            None if f32::from_bits(current).is_finite() && f32::from_bits(current) < 0.0 => current,
            None => return,
        };
        if current == mine || swap(current, mine) { self.owned = Some((original, mine)); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    fn step(state: &mut RainFx, value: &Cell<u32>, desired: Option<f32>) {
        state.update(value.get(), desired, |old, new| {
            if value.get() != old { return false; }
            value.set(new); true
        });
    }

    #[test]
    fn rain_is_driven_and_restored_for_dry_weather_or_missions() {
        let value = Cell::new((-1.0f32).to_bits());
        let mut state = RainFx::default();
        step(&mut state, &value, Some(0.75));
        assert_eq!(f32::from_bits(value.get()), 0.75);
        step(&mut state, &value, Some(2.0));
        assert_eq!(f32::from_bits(value.get()), 1.0);
        step(&mut state, &value, None);
        assert_eq!(f32::from_bits(value.get()), -1.0);
        step(&mut state, &value, Some(0.5));
        step(&mut state, &value, Some(0.0));
        assert_eq!(f32::from_bits(value.get()), -1.0);
    }

    #[test]
    fn external_writers_and_nonfinite_values_are_preserved() {
        for external in [0.0f32, 0.25, f32::NAN, f32::INFINITY] {
            let value = Cell::new((-1.0f32).to_bits());
            let mut state = RainFx::default();
            step(&mut state, &value, Some(0.75));
            value.set(external.to_bits());
            step(&mut state, &value, Some(0.5));
            step(&mut state, &value, None);
            assert_eq!(value.get(), external.to_bits());
        }
    }

    #[test]
    fn failed_compare_exchange_never_claims_ownership() {
        let mut state = RainFx::default();
        state.update((-1.0f32).to_bits(), Some(0.5), |_, _| false);
        assert!(state.owned.is_none());
    }
}
