//! Test draft clearing and correction through the desktop controls.

use foundation_core::valtron::valtron_test;

use super::{explorer, type_into};

// Clearing the message must leave the submitted text and the phone number intact.
#[valtron_test]
async fn escape_and_clear_action_only_empty_the_current_draft() {
    for server in [false, true] {
        let mut app = explorer(server).await;
        assert!(app.enter_named("catalog-components"));
        assert!(app.enter_named("Input"));
        type_into(&mut app, "input-phone", "4155550198");
        type_into(&mut app, "input-draft", "saved");
        assert_eq!(app.draft_value("input-draft").as_deref(), Some("saved"));
        for method in ["escape", "keyboard", "pointer"] {
            assert!(app.focus_named("input-draft"));
            app.press_key("x");
            assert!(app
                .draft_value("input-draft")
                .is_some_and(|value| value.contains('x')));
            match method {
                "escape" => app.press_key("escape"),
                "keyboard" => assert!(app.enter_named("input-clear")),
                _ => {
                    let point = app
                        .named_bounds("input-clear")
                        .expect("Clear draft button")
                        .center();
                    app.pointer_press(point);
                    app.pointer_release(point);
                }
            }
            app.redraw();
            assert_eq!(app.draft_value("input-draft").as_deref(), Some(""));
            assert_eq!(app.focused_name().as_deref(), Some("input-draft"));
            assert_eq!(
                app.named_text("input-status").as_deref(),
                Some("Last submitted text: saved")
            );
            assert_eq!(
                app.named_text("input-submission-count").as_deref(),
                Some("Submissions: 1")
            );
            assert_eq!(
                app.named_text("input-phone-raw").as_deref(),
                Some("4155550198")
            );
            assert_eq!(
                app.named_text("input-phone-formatted").as_deref(),
                Some("(415)-555-0198")
            );
        }
        assert!(app.enter_named("panel-back"));
        assert_eq!(app.draft_value("gallery-input-draft").as_deref(), Some(""));
        assert!(app.focus_named("gallery-input-draft"));
        app.press_key("x");
        assert_eq!(app.draft_value("gallery-input-draft").as_deref(), Some("x"));
        app.press_key("escape");
        assert!(app.enter_named("Input"));
        assert_eq!(app.draft_value("input-draft").as_deref(), Some(""));
        assert!(app.focus_named("input-phone"));
        app.press_key("escape");
        assert_eq!(
            app.named_text("input-phone-raw").as_deref(),
            Some("4155550198")
        );
        assert!(app.enter_named("input-reset"));
        assert_eq!(
            app.named_text("input-submission-count").as_deref(),
            Some("Submissions: 0")
        );
        assert_eq!(app.draft_value("input-phone").as_deref(), Some(""));
    }
}

// A normal input must preserve its draft when another field changes or fails validation.
#[valtron_test]
async fn correction_preserves_typed_name_and_submits_once() {
    for server in [false, true] {
        let mut app = explorer(server).await;
        assert!(app.enter_named("catalog-stories"));
        assert!(app.enter_named("quantity-correction"));
        assert!(app.focus_named("customer-name"));
        for key in ["a", "d", "a", "escape"] {
            app.press_key(key);
        }
        assert_eq!(app.draft_value("customer-name").as_deref(), Some("ada"));
        type_into(&mut app, "order-quantity", "2001");
        assert_eq!(app.draft_value("customer-name").as_deref(), Some("ada"));
        assert_eq!(app.draft_value("order-quantity").as_deref(), Some("2001"));
        assert_eq!(
            app.named_text("quantity-feedback").as_deref(),
            Some("Quantity must be between 1 and 2000.")
        );
        assert_eq!(
            app.named_text("accepted-order-count").as_deref(),
            Some("Accepted orders: 0")
        );
        app.press_key("backspace");
        app.press_key("enter");
        assert_eq!(
            app.named_text("order-receipt").as_deref(),
            Some("Order quantity: 200")
        );
        assert_eq!(
            app.named_text("accepted-order-count").as_deref(),
            Some("Accepted orders: 1")
        );
        assert_eq!(app.draft_value("customer-name").as_deref(), Some("ada"));
        assert_eq!(
            app.named_text("quantity-feedback").as_deref(),
            Some("Enter a quantity from 1 to 2000.")
        );
    }
}

// The phone formatter must ignore invalid input and follow edits without losing digits.
#[valtron_test]
async fn phone_edits_preserve_raw_digits_and_update_the_readout() {
    for server in [false, true] {
        let mut app = explorer(server).await;
        assert!(app.enter_named("catalog-components"));
        assert!(app.enter_named("Input"));
        type_into(&mut app, "input-phone", "415x55501989");
        assert_eq!(
            app.draft_value("input-phone").as_deref(),
            Some("4155550198")
        );
        app.press_key("backspace");
        assert_eq!(
            app.named_text("input-phone-raw").as_deref(),
            Some("415555019")
        );
        assert_eq!(
            app.named_text("input-phone-formatted").as_deref(),
            Some("(415)-555-019")
        );
        app.press_key("2");
        assert_eq!(
            app.named_text("input-phone-formatted").as_deref(),
            Some("(415)-555-0192")
        );
        assert_eq!(
            app.named_text("input-submission-count").as_deref(),
            Some("Submissions: 0")
        );
    }
}

// Both masks retain the raw value and reject edits that exceed the configured pattern.
#[valtron_test]
async fn formatted_fields_keep_independent_values_and_reject_invalid_edits() {
    for server in [false, true] {
        let mut app = explorer(server).await;
        assert!(app.enter_named("catalog-components"));
        assert!(app.enter_named("Input"));
        type_into(&mut app, "input-currency", "12345.6789");
        assert_eq!(
            app.draft_value("input-currency").as_deref(),
            Some("12345.678")
        );
        assert_eq!(
            app.named_text("input-currency-formatted").as_deref(),
            Some("12,345.678")
        );
        type_into(&mut app, "input-pattern", "1abc2z3defx");
        assert_eq!(
            app.named_text("input-pattern-raw").as_deref(),
            Some("abc2z3def")
        );
        assert_eq!(
            app.named_text("input-pattern-formatted").as_deref(),
            Some("abc-2z3-def")
        );
        app.press_key("backspace");
        app.press_key("9");
        assert_eq!(
            app.named_text("input-pattern-raw").as_deref(),
            Some("abc2z3de")
        );
        type_into(&mut app, "input-validation", "12x.5");
        assert_eq!(app.draft_value("input-validation").as_deref(), Some("12.5"));
        assert_eq!(
            app.named_text("input-currency-formatted").as_deref(),
            Some("12,345.678")
        );
        assert!(app.enter_named("input-reset"));
        for id in ["input-currency", "input-pattern", "input-validation"] {
            assert_eq!(app.draft_value(id).as_deref(), Some(""), "{id}");
        }
    }
}

// Disabled fields reject focus. Read-only fields keep focus and reject edits.
// Only the explicit reveal action exposes a password in the accessible tree.
#[valtron_test]
async fn locked_fields_ignore_edits_and_password_reveal_preserves_the_draft() {
    for server in [false, true] {
        let mut app = explorer(server).await;
        assert!(app.enter_named("catalog-components"));
        assert!(app.enter_named("Input"));
        let disabled = app.draft_value("input-disabled").expect("Disabled example");
        assert!(!disabled.is_empty());
        assert!(!app.focus_named("input-disabled"));
        assert_eq!(app.draft_value("input-disabled"), Some(disabled));
        let locked = app
            .draft_value("input-readonly")
            .expect("Read-only example");
        assert!(!locked.is_empty());
        assert!(app.focus_named("input-readonly"));
        for key in ["x", "backspace", "escape"] {
            app.press_key(key);
            assert_eq!(
                app.draft_value("input-readonly").as_deref(),
                Some(locked.as_str())
            );
        }
        type_into(&mut app, "input-password", "sample42");
        assert_eq!(
            app.draft_value("input-password").as_deref(),
            Some("sample42")
        );
        assert!(!app
            .current_accessibility_tree()
            .unwrap()
            .contains("sample42"));
        for exposed in [true, false] {
            assert!(app.enter_named("input-password-reveal"));
            assert_eq!(
                app.current_accessibility_tree()
                    .unwrap()
                    .contains("sample42"),
                exposed
            );
            assert_eq!(
                app.draft_value("input-password").as_deref(),
                Some("sample42")
            );
        }
        assert!(app.enter_named("input-reset"));
        assert_eq!(app.draft_value("input-password").as_deref(), Some(""));
    }
}

// The readout follows focus, including unsent text. It must never disclose a masked value.
#[valtron_test]
async fn focused_value_tracks_the_selected_field_and_hides_masked_text() {
    for server in [false, true] {
        let mut app = explorer(server).await;
        assert!(app.enter_named("catalog-components"));
        assert!(app.enter_named("Input"));
        assert!(app.focus_named("input-draft"));
        app.press_key("x");
        assert_eq!(app.named_text("input-focused-value").as_deref(), Some("x"));
        let tree: serde_json::Value =
            serde_json::from_str(&app.current_accessibility_tree().unwrap()).unwrap();
        assert!(
            tree["nodes"]
                .as_object()
                .unwrap()
                .values()
                .any(|node| node["aria"]["role"] == "Label" && node["aria"]["value"] == "x"),
            "Paint and announce the live draft as a separate label"
        );
        assert!(app.focus_named("input-phone"));
        app.press_key("4");
        assert_eq!(app.named_text("input-focused-value").as_deref(), Some("4"));
        assert!(app.focus_named("input-draft"));
        assert_eq!(app.named_text("input-focused-value").as_deref(), Some("x"));
        type_into(&mut app, "input-password", "secret");
        assert_eq!(
            app.named_text("input-focused-value").as_deref(),
            Some("No public value")
        );
        assert!(app.focus_named("input-reset"));
        assert_eq!(
            app.named_text("input-focused-value").as_deref(),
            Some("No public value")
        );
    }
}

// The example text has its own clear button. A new email and the message draft stay independent.
#[valtron_test]
async fn default_fields_keep_separate_drafts_and_announce_the_email_role() {
    for server in [false, true] {
        let mut app = explorer(server).await;
        assert!(app.enter_named("catalog-components"));
        assert!(app.enter_named("Input"));
        let initial = app.draft_value("input-example").expect("Prefilled text");
        assert!(initial.contains("世界"));
        let tree: serde_json::Value =
            serde_json::from_str(&app.current_accessibility_tree().unwrap()).unwrap();
        assert!(tree["nodes"].as_object().unwrap().values().any(|node| {
            node["aria"]["label"] == "Email" && node["aria"]["role"] == "EmailInput"
        }));
        assert!(app.focus_named("input-email"));
        for key in ["a", "@", "b", ".", "c"] {
            app.press_key(key);
        }
        assert!(app.enter_named("input-example-clear"));
        assert_eq!(app.draft_value("input-example").as_deref(), Some(""));
        assert_eq!(app.focused_name().as_deref(), Some("input-example"));
        assert_eq!(app.draft_value("input-email").as_deref(), Some("a@b.c"));
        assert_eq!(app.draft_value("input-draft").as_deref(), Some(""));
        assert!(app.enter_named("input-reset"));
        assert_eq!(app.draft_value("input-example"), Some(initial));
        assert_eq!(app.draft_value("input-email").as_deref(), Some(""));
    }
}

// An appearance change must not remove editing or affect an adjacent sample.
#[valtron_test]
async fn appearance_examples_are_editable_and_reset_independently_of_the_order() {
    for server in [false, true] {
        let mut app = explorer(server).await;
        assert!(app.enter_named("catalog-components"));
        assert!(app.enter_named("Input"));
        let mut original = Vec::new();
        for id in ["input-center", "input-right", "input-custom", "input-color"] {
            let prior = app.draft_value(id).expect("Appearance sample");
            assert!(app.focus_named(id));
            app.press_key("x");
            assert_eq!(app.draft_value(id), Some(format!("{prior}x")), "{id}");
            original.push((id, prior));
        }
        for (id, value) in &original {
            assert_eq!(app.draft_value(id), Some(format!("{value}x")), "{id}");
        }
        assert!(app.enter_named("input-reset"));
        for (id, value) in original {
            assert_eq!(app.draft_value(id), Some(value), "{id}");
        }
    }
}
