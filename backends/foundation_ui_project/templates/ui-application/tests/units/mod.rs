#[test]
fn starts_with_one_increment() {
    assert_eq!(app_identity::increment(0), 1);
}

#[test]
fn stops_at_the_upper_boundary() {
    assert_eq!(app_identity::increment(u32::MAX), u32::MAX);
}
