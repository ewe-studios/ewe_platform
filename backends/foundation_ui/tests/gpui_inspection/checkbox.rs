//! Check native checkbox observations from desktop accessibility services.

use foundation_ui::gpui::inspection::{CheckboxState, ElementObservation};
use tracing_test::traced_test;

// WHY: A screenshot cannot prove which checkbox state an accessibility service reports.
// WHAT: Decode each native checkbox state and keep old observations valid.
#[test]
#[traced_test]
fn decodes_checkbox_state_and_accepts_observations_without_one() {
    let cases = [
        ("unchecked", CheckboxState::Unchecked),
        ("checked", CheckboxState::Checked),
        ("indeterminate", CheckboxState::Indeterminate),
    ];

    for (wire_state, expected) in cases {
        let json = format!(r#"{{"text":"All files","bounds":null,"state":"{wire_state}"}}"#);
        let observed: ElementObservation =
            serde_json::from_str(&json).expect("Decode checkbox state");
        assert_eq!(observed.state, Some(expected));
    }

    let legacy: ElementObservation =
        serde_json::from_str(r#"{"text":"Product updates","bounds":null}"#)
            .expect("Decode an observation from before checkbox support");
    assert_eq!(legacy.state, None);
}

// WHY: Unknown state names must not appear as a valid native measurement.
// WHAT: Reject a state value that is outside the shared checkbox vocabulary.
#[test]
#[traced_test]
fn rejects_unknown_checkbox_state_values() {
    let error = serde_json::from_str::<ElementObservation>(
        r#"{"text":"All files","bounds":null,"state":"partly-checked"}"#,
    )
    .expect_err("Reject an unknown checkbox state");

    assert!(error.to_string().contains("partly-checked"));
}
