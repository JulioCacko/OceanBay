use super::initialized;
use std::sync::OnceLock;

#[test]
fn optional_lookup_does_not_initialize_the_cell() {
    let cell = OnceLock::<Option<u8>>::new();
    assert_eq!(initialized(&cell), None);
    assert!(cell.get().is_none());
    cell.set(Some(7)).expect("set test host");
    assert_eq!(initialized(&cell), Some(&7));
}
