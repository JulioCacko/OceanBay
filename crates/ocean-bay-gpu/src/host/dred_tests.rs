#[test]
fn device_removed_data_follows_the_switch_then_the_mark() {
    use super::dred_wanted;
    assert!(dred_wanted(Some(true), false));
    assert!(!dred_wanted(Some(false), true));
    assert!(dred_wanted(None, true));
    assert!(!dred_wanted(None, false));
}
