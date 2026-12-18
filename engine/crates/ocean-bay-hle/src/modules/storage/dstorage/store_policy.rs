// SPDX-License-Identifier: GPL-3.0-or-later
// The new plain-zlib tier follows Mandy 2.1.0's 8 GiB / 16 KiB defaults.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind { Bcpack, Zlib }

impl Kind {
    pub fn reserve(total: u64) -> u64 { (10 << 30).max(total / 20) }

    pub fn available(self, cap: u64, size: u64, space: Option<(u64, u64)>) -> u64 {
        match space {
            Some((free, total)) => cap.min(size.saturating_add(free.saturating_sub(Self::reserve(total)))).max(size),
            None if self == Self::Zlib => size,
            None => cap,
        }
    }
    pub fn environment(self) -> &'static str {
        match self { Self::Bcpack => "OCEANBAY_DSTORAGE_CACHE_GB", Self::Zlib => "OCEANBAY_ZLIB_CACHE_GB" }
    }

    pub fn capacity(self, value: Option<&str>) -> u64 {
        let default = if self == Self::Zlib { 8 } else { 256 };
        let gib = value.and_then(|v| v.trim().parse::<u64>().ok())
            .filter(|v| *v <= u64::MAX / (1 << 30)).unwrap_or(default);
        let gib = if self == Self::Zlib { gib.min(8) } else { gib };
        gib * (1 << 30)
    }

    pub fn accepts(self, bcpack: bool, zlib: bool, bytes: u32) -> bool {
        match self {
            Self::Bcpack => bcpack,
            Self::Zlib => !bcpack && zlib && bytes >= 16 << 10,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tier_limits_are_separate_and_overflow_cannot_wrap() {
        assert_eq!(Kind::Bcpack.capacity(None), 256 << 30);
        assert_eq!(Kind::Zlib.capacity(None), 8 << 30);
        assert_eq!(Kind::Zlib.capacity(Some("4")), 4 << 30);
        assert_eq!(Kind::Zlib.capacity(Some("999")), 8 << 30);
        assert_eq!(Kind::Zlib.capacity(Some("0")), 0);
        assert_eq!(Kind::Bcpack.capacity(Some("18446744073709551615")), 256 << 30);
    }

    #[test]
    fn only_large_plain_zlib_records_enter_the_new_tier() {
        assert!(Kind::Zlib.accepts(false, true, 16 << 10));
        assert!(!Kind::Zlib.accepts(false, true, (16 << 10) - 1));
        assert!(!Kind::Zlib.accepts(true, true, 1 << 20));
        assert!(!Kind::Zlib.accepts(false, false, 1 << 20));
        assert!(Kind::Bcpack.accepts(true, true, 1));
        assert!(!Kind::Bcpack.accepts(false, true, 1 << 20));
    }

    #[test]
    fn new_tier_does_not_grow_when_free_space_is_unknown_or_below_the_floor() {
        let size = 100;
        assert_eq!(Kind::Zlib.available(8 << 30, size, None), size);
        assert_eq!(Kind::Zlib.available(8 << 30, size, Some((9 << 30, 100 << 30))), size);
        assert_eq!(Kind::Zlib.available(8 << 30, size, Some((11 << 30, 100 << 30))), size + (1 << 30));
        assert_eq!(Kind::reserve(1000 << 30), 50 << 30);
        assert_eq!(Kind::Bcpack.available(256 << 30, size, None), 256 << 30);
    }
}
