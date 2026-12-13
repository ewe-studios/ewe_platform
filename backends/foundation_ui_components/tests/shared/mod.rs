//! Verify the shared component rules without a host.

use foundation_ui_components::shared::ui_base::{range_percent, toggle_selection, CheckState};
use tracing_test::traced_test;

#[test]
#[traced_test]
fn activation_selects_clear_and_mixed_items_and_clears_selected_items() {
    assert_eq!(CheckState::Unchecked.activate(), CheckState::Checked);
    assert_eq!(CheckState::Indeterminate.activate(), CheckState::Checked);
    assert_eq!(CheckState::Checked.activate(), CheckState::Unchecked);
}

#[test]
#[traced_test]
fn parent_state_uses_all_group_keys() {
    let all = ["music", "sound"];
    assert_eq!(CheckState::for_group(&[], &all), CheckState::Unchecked);
    assert_eq!(
        CheckState::for_group(&["music"], &all),
        CheckState::Indeterminate
    );
    assert_eq!(
        CheckState::for_group(&["sound", "removed", "music"], &all),
        CheckState::Checked
    );
}

#[test]
#[traced_test]
fn toggle_group_replaces_or_adds_a_key_and_clears_a_selected_key() {
    let mut selected = vec![String::from("left")];
    toggle_selection(&mut selected, "right", false);
    assert_eq!(selected, ["right"]);

    toggle_selection(&mut selected, "center", true);
    assert_eq!(selected, ["right", "center"]);

    toggle_selection(&mut selected, "right", true);
    assert_eq!(selected, ["center"]);

    toggle_selection(&mut selected, "center", false);
    assert_eq!(selected, Vec::<String>::new());
}

#[test]
#[traced_test]
fn range_percent_scales_interior_values_and_limits_edges() {
    let cases = [
        (5.0, 10.0, 30.0, 0.0),
        (10.0, 10.0, 30.0, 0.0),
        (15.0, 10.0, 30.0, 25.0),
        (30.0, 10.0, 30.0, 100.0),
        (35.0, 10.0, 30.0, 100.0),
        (15.0, 10.0, 10.0, 0.0),
        (15.0, 30.0, 10.0, 0.0),
    ];
    for (value, min, max, expected) in cases {
        let percent = range_percent(value, min, max);
        assert!((percent - expected).abs() < f64::EPSILON);
    }
}
