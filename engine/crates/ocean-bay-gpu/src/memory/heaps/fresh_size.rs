// SPDX-License-Identifier: GPL-3.0-or-later
//! Experimental device-copy heap sizing, informed by VODKA v0.7.7's 4 MiB copy
//! slabs (6a4f304a73eb96a7ba3504a956ec93f4d6527614, GPL-3.0-or-later).
//! OceanBay retains its allocation and retirement rules; this does not reuse slots.

pub(super) const DEFAULT: u64 = 16 << 20;

pub(super) fn bytes(card: bool, requested: Option<&str>) -> u64 {
    if card && requested.is_some_and(|v| v.trim() == "4") { 4 << 20 } else { DEFAULT }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_and_invalid_requests_preserve_existing_heap_size() {
        for value in [None, Some("16"), Some("0"), Some("-1"), Some("8192"), Some("invalid")] {
            assert_eq!(bytes(true, value), DEFAULT);
            assert_eq!(bytes(false, value), DEFAULT);
        }
    }

    #[test]
    fn four_mib_applies_only_to_device_copies() {
        assert_eq!(bytes(true, Some(" 4 ")), 4 << 20);
        assert_eq!(bytes(false, Some("4")), DEFAULT);
        assert_eq!(bytes(true, Some("4")) % (64 << 10), 0);
        assert!(bytes(true, Some("4")) >= 1 << 20);
    }
}
