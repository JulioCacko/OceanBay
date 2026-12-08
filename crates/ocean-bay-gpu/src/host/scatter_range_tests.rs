use super::{MAX_SCATTER_ENTRIES, checked_scatter_range};

#[test]
fn scatter_range_accepts_in_bounds_and_rejects_32bit_byte_overflow() {
    assert_eq!(checked_scatter_range(0, 0), Some((0, 0)));
    assert_eq!(checked_scatter_range(10, 74), Some((10, 64)));
    assert_eq!(
        checked_scatter_range(MAX_SCATTER_ENTRIES - 1, MAX_SCATTER_ENTRIES),
        Some(((MAX_SCATTER_ENTRIES - 1) as u32, 1))
    );
    // Past 32-bit `idx * 16` addressable limit -> must fall back to CopyBufferRegion.
    assert_eq!(checked_scatter_range(0, MAX_SCATTER_ENTRIES + 1), None);
    assert_eq!(checked_scatter_range(MAX_SCATTER_ENTRIES, MAX_SCATTER_ENTRIES + 1), None);
    // Inverted range -> rejected.
    assert_eq!(checked_scatter_range(5, 4), None);
}
