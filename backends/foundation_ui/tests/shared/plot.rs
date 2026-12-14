use foundation_ui::shared::plot::LinearScale;

// WHY: Plot axes can read from a greater endpoint to a smaller endpoint.
// WHAT: The scale preserves axis order and rejects invalid domains and samples.
#[test]
fn plot_scale_maps_reversed_endpoints_and_rejects_invalid_geometry() {
    let reverse = LinearScale::new(10.0, 0.0).expect("Use a descending domain");
    assert_eq!(reverse.fraction(10.0), Some(0.0));
    assert_eq!(reverse.fraction(6.25), Some(0.375));
    assert_eq!(reverse.fraction(0.0), Some(1.0));
    assert_eq!(reverse.fraction(f64::NAN), None);
    assert!(LinearScale::new(2.0, 2.0).is_none());
    assert!(LinearScale::new(0.0, f64::INFINITY).is_none());
}
