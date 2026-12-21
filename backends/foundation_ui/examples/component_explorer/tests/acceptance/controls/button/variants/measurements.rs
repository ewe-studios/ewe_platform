//! Require exact point positions for the approved layout.
pub(super) fn same_position(actual: f32, expected: f32) {
    assert_eq!(
        actual.to_bits(),
        expected.to_bits(),
        "Expected {expected} points, measured {actual}"
    );
}
