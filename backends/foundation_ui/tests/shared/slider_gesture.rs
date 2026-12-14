use std::num::NonZeroU32;

use foundation_ui::shared::slider::{SliderDrag, SliderKey, SliderRange, SliderSelection};

fn scale() -> SliderRange {
    SliderRange::new(0, 100, NonZeroU32::new(5).unwrap()).unwrap()
}

#[test]
fn slider_drag_previews_every_step_and_commits_on_release_once() {
    let mut drag = SliderDrag::begin(scale(), 30, 0.21);
    assert_eq!(drag.preview(), Some(20));
    assert_eq!(drag.move_to(0.67), Some(65));
    assert_eq!(drag.move_to(1.3), Some(100));
    assert_eq!(drag.release(0.83), Some(85));
    assert_eq!(drag.preview(), None);
    assert_eq!(drag.release(0.9), None);
    assert_eq!(drag.move_to(0.2), None);

    let mut cancelled = SliderDrag::begin(scale(), 30, 0.5);
    cancelled.cancel();
    assert_eq!(cancelled.release(0.9), None);

    let mut unchanged = SliderDrag::begin(scale(), 30, 0.3);
    assert_eq!(unchanged.release(0.31), None);
}

#[test]
fn slider_keyboard_respects_the_current_thumb_bounds() {
    let range = SliderRange::new(20, 70, NonZeroU32::new(5).unwrap()).unwrap();
    assert_eq!(range.key_value(50, SliderKey::Increase), Some(55));
    assert_eq!(range.key_value(50, SliderKey::Decrease), Some(45));
    assert_eq!(range.key_value(50, SliderKey::Home), Some(20));
    assert_eq!(range.key_value(50, SliderKey::End), Some(70));
    assert_eq!(range.key_value(70, SliderKey::Increase), None);
    assert_eq!(range.key_value(20, SliderKey::Home), None);

    let uneven = SliderRange::new(0, 10, NonZeroU32::new(3).unwrap()).unwrap();
    assert_eq!(uneven.advance(10, false), 9);
    assert_eq!(uneven.key_value(10, SliderKey::Decrease), Some(9));
    assert_eq!(uneven.key_value(9, SliderKey::Increase), Some(10));
    let fixed = SliderRange::including_fixed(10, 10, NonZeroU32::new(3).unwrap()).unwrap();
    assert_eq!(fixed.key_value(10, SliderKey::Decrease), None);
}

#[test]
fn slider_range_preserves_independent_endpoints_when_a_thumb_meets_the_other() {
    let selection = SliderSelection::new(scale(), 20, 65).unwrap();
    let selection = selection.with_lower(scale(), 92);
    assert_eq!((selection.lower(), selection.upper()), (65, 65));
    let selection = selection.with_upper(scale(), 10);
    assert_eq!((selection.lower(), selection.upper()), (65, 65));
    let selection = selection.with_upper(scale(), 93);
    assert_eq!((selection.lower(), selection.upper()), (65, 95));
    assert!(SliderSelection::new(scale(), 90, 25).is_none());
}

#[test]
fn logarithmic_slider_maps_and_reverses_the_track_without_changing_keyboard_steps() {
    use foundation_ui::shared::slider::SliderScale;
    let range = SliderRange::new(1, 1000, NonZeroU32::new(1).unwrap()).unwrap();
    assert_eq!(SliderScale::Logarithmic.at_fraction(range, 1.0 / 3.0), 10);
    assert_eq!(SliderScale::Logarithmic.at_fraction(range, 2.0 / 3.0), 100);
    assert!((SliderScale::Logarithmic.position(range, 10) - 1.0 / 3.0).abs() < 0.0001);
    assert_eq!(
        SliderScale::ReversedLogarithmic.at_fraction(range, 0.0),
        1000
    );
    assert_eq!(SliderScale::ReversedLogarithmic.at_fraction(range, 1.0), 1);
    assert_eq!(SliderScale::Logarithmic.at_fraction(range, f64::NAN), 1);
    assert_eq!(range.key_value(10, SliderKey::Increase), Some(11));
    assert!(!SliderScale::Logarithmic.is_valid(scale()));
}

#[test]
fn range_slider_picks_the_nearest_thumb_on_one_track() {
    use foundation_ui::shared::slider::{SliderScale, SliderThumb};
    let selection = SliderSelection::new(scale(), 20, 80).unwrap();
    assert_eq!(
        selection.nearest_thumb(scale(), SliderScale::Linear, 0.3),
        SliderThumb::Lower
    );
    assert_eq!(
        selection.nearest_thumb(scale(), SliderScale::Linear, 0.7),
        SliderThumb::Upper
    );
    assert_eq!(
        selection.nearest_thumb(scale(), SliderScale::Reversed, 0.3),
        SliderThumb::Upper
    );
    let coincident = SliderSelection::new(scale(), 50, 50).unwrap();
    assert_eq!(
        coincident.nearest_thumb(scale(), SliderScale::Linear, 0.45),
        SliderThumb::Lower
    );
    assert_eq!(
        coincident.nearest_thumb(scale(), SliderScale::Linear, 0.55),
        SliderThumb::Upper
    );
}
