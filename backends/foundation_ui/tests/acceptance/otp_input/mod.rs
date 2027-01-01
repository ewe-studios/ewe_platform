//! Verify `OtpInput` contracts, grouping, keystroke filtering, masking, sizing, and rendering.

use std::num::NonZeroUsize;

use foundation_ui::components::fields::{OtpInput, OtpInputSize};
use foundation_ui_traits::{Html, HtmlTag, Part};

fn attr<'a>(node: &'a Html, key: &str) -> Option<&'a str> {
    node.attributes
        .iter()
        .find(|(name, _)| name.name() == Some(key))
        .map(|(_, value)| value.as_ref())
}

fn find_by_id<'a>(node: &'a Html, id: &str) -> Option<&'a Html> {
    if attr(node, "id") == Some(id) {
        return Some(node);
    }
    node.children.iter().find_map(|child| find_by_id(child, id))
}

fn has_class(node: &Html, expected: &str) -> bool {
    node.attributes
        .iter()
        .filter(|(name, _)| name.name() == Some("class"))
        .any(|(_, classes)| classes.split_whitespace().any(|c| c == expected))
}

fn child_text(node: &Html) -> Option<&str> {
    node.children
        .iter()
        .find_map(|child| child.text.as_deref())
        .or(node.text.as_deref())
}

fn six() -> NonZeroUsize {
    NonZeroUsize::new(6).expect("nonzero")
}

fn four() -> NonZeroUsize {
    NonZeroUsize::new(4).expect("nonzero")
}

#[test]
fn otp_input_size_presets_expose_keys_labels_classes_and_dimensions() {
    let expected = [
        (
            OtpInputSize::XSmall,
            "xsmall",
            "XSmall",
            24,
            "kit-otp-size-xsmall",
        ),
        (
            OtpInputSize::Small,
            "small",
            "Small",
            24,
            "kit-otp-size-small",
        ),
        (
            OtpInputSize::Medium,
            "medium",
            "Medium",
            32,
            "kit-otp-size-medium",
        ),
        (
            OtpInputSize::Large,
            "large",
            "Large",
            44,
            "kit-otp-size-large",
        ),
    ];
    assert_eq!(OtpInputSize::ALL.len(), 4);
    assert_eq!(OtpInputSize::default(), OtpInputSize::Medium);
    for (size, key, label, side, class) in expected {
        assert_eq!(size.key(), key);
        assert_eq!(size.label(), label);
        assert_eq!(size.cell_side(), side);
        assert_eq!(size.class(), class);
    }
}

#[test]
fn otp_input_accepts_digits_normalizes_full_width_and_emits_on_completion() {
    let mut otp = OtpInput::new("otp-code", "Verification code", six(), "host:otp");
    assert_eq!(otp.value(), "");
    assert_eq!(otp.entered(), 0);

    assert_eq!(otp.input("012"), None);
    assert_eq!(otp.value(), "012");
    assert_eq!(otp.entered(), 3);

    assert_eq!(otp.input("345"), Some(String::from("012345")));
    assert_eq!(otp.value(), "012345");
    assert_eq!(otp.entered(), 6);

    // The field rejects extra digits past the configured length.
    assert_eq!(otp.input("9"), None);
    assert_eq!(otp.value(), "012345");

    // Backspace removes the trailing digit.
    assert!(otp.backspace());
    assert_eq!(otp.value(), "01234");
    assert_eq!(otp.entered(), 5);

    // Setting value normalizes full-width digits and ignores non-digits.
    otp.set_value("０a１b２３４５６");
    assert_eq!(otp.value(), "012345");
    assert_eq!(otp.entered(), 6);
}

#[test]
fn otp_input_accept_keystroke_allows_single_digits_and_backspace_and_rejects_bursts() {
    let mut otp = OtpInput::new("otp-key", "Code", four(), "host:otp");

    // Reject paste bursts of multiple digits.
    assert_eq!(otp.accept_keystroke("1234"), None);
    assert_eq!(otp.value(), "");

    // Reject non-digit characters.
    assert_eq!(otp.accept_keystroke("x"), None);
    assert_eq!(otp.value(), "");

    // Accept one American Standard Code for Information Interchange (ASCII) or full-width digit at a time.
    assert_eq!(otp.accept_keystroke("0"), Some(None));
    assert_eq!(otp.accept_keystroke("0１"), Some(None));
    assert_eq!(otp.accept_keystroke("012"), Some(None));
    assert_eq!(
        otp.accept_keystroke("0123"),
        Some(Some(String::from("0123")))
    );
    assert_eq!(otp.value(), "0123");

    // Backspace shrinks by one digit.
    assert_eq!(otp.accept_keystroke("012"), Some(None));
    assert_eq!(otp.value(), "012");

    // Disabled field ignores keystrokes, input, and backspace.
    otp.set_enabled(false);
    assert_eq!(otp.accept_keystroke("0124"), None);
    assert_eq!(otp.input("4"), None);
    assert!(!otp.backspace());
    assert_eq!(otp.value(), "012");
}

#[test]
fn otp_input_render_masks_single_field_value() {
    let otp =
        OtpInput::new("otp-single-field", "Security code", six(), "host:otp").with_value("0123");
    let view = otp.render();

    assert_eq!(attr(&view, "id"), Some("otp-single-field"));
    assert_eq!(attr(&view, "value"), Some("••••"));
    assert!(has_class(&view, "masked-input"));
    assert!(has_class(&view, "otp-length-6"));
}

#[test]
fn otp_input_render_cells_supports_groups_masking_focus_caret_and_action_state() {
    let otp = OtpInput::new("otp-code", "Default code", six(), "host:otp")
        .with_groups([2, 2, 2])
        .with_size(OtpInputSize::Large)
        .with_action_state()
        .with_value("01");
    let view = otp.render_cells(true, true);

    assert_eq!(view.tag, Some(HtmlTag::from_name("Stack")));
    assert_eq!(attr(&view, "id"), Some("otp-code-wrapper"));
    assert!(has_class(&view, "otp-input"));

    let hidden = find_by_id(&view, "otp-code").expect("Hidden text input");
    assert!(has_class(hidden, "otp-hidden-input"));
    assert!(has_class(hidden, "focus-on-update"));
    assert_eq!(attr(hidden, "ewe:on:change"), Some("host:otp"));
    assert_eq!(hidden.parts, [Part::state_marker(0)]);

    for group_idx in 0..3 {
        let group_id = format!("otp-code-group-{group_idx}");
        let group = find_by_id(&view, &group_id).expect("OTP group");
        assert_eq!(group.children.len(), 2);
    }

    // Entered cells show mask icons with large mask size (16px).
    let group0 = find_by_id(&view, "otp-code-group-0").expect("First OTP group");
    for idx in 1..=2 {
        let cell_wrapper = &group0.children[idx - 1];
        assert_eq!(attr(cell_wrapper, "width"), Some("44"));
        assert_eq!(attr(cell_wrapper, "height"), Some("44"));
        let cell =
            find_by_id(cell_wrapper, &format!("otp-code-cell-{idx}")).expect("Populated cell");
        assert!(has_class(cell, "kit-otp-size-large"));
        assert_eq!(cell.parts, [Part::state_marker(0)]);
        let mask =
            find_by_id(cell_wrapper, &format!("otp-code-cell-{idx}-mask")).expect("Mask icon");
        assert_eq!(attr(mask, "source"), Some("/explorer-media/asterisk.svg"));
        assert_eq!(attr(mask, "width"), Some("16"));
        assert_eq!(attr(mask, "height"), Some("16"));
    }

    // Cell 3 is the active cell and renders a caret.
    let group1 = find_by_id(&view, "otp-code-group-1").expect("Second OTP group");
    let active_cell = find_by_id(group1, "otp-code-cell-3").expect("Active cell");
    assert!(has_class(active_cell, "otp-input-cell-active"));
    assert!(find_by_id(group1, "otp-code-cell-3-caret").is_some());
}

#[test]
fn otp_input_render_cells_unmasked_custom_size_and_disabled() {
    let mut custom = OtpInput::new("otp-custom", "Custom code", four(), "host:otp")
        .with_groups([4])
        .with_custom_cell_side(55)
        .with_masked(false)
        .with_value("6543");
    let view = custom.render_cells(false, false);

    let group0 = find_by_id(&view, "otp-custom-group-0").expect("Custom OTP group");
    for (idx, expected_digit) in [(1, "6"), (2, "5"), (3, "4"), (4, "3")] {
        let cell_wrapper = &group0.children[idx - 1];
        assert_eq!(attr(cell_wrapper, "width"), Some("55"));
        assert_eq!(attr(cell_wrapper, "height"), Some("55"));
        let cell =
            find_by_id(cell_wrapper, &format!("otp-custom-cell-{idx}")).expect("Custom cell");
        assert!(has_class(cell, "kit-otp-custom-55"));
        let digit =
            find_by_id(cell_wrapper, &format!("otp-custom-cell-{idx}-digit")).expect("Digit node");
        assert_eq!(child_text(digit), Some(expected_digit));
    }

    // Switching to disabled omits the hidden input and marks cells disabled.
    custom.set_enabled(false);
    custom.set_masked(true);
    let disabled_view = custom.render_cells(true, true);
    assert!(find_by_id(&disabled_view, "otp-custom").is_none());
    let disabled_cell = find_by_id(&disabled_view, "otp-custom-cell-1").expect("Disabled cell");
    assert_eq!(disabled_cell.tag, Some(HtmlTag::from_name("Stack")));
    assert_eq!(attr(disabled_cell, "enabled"), Some("false"));
    assert!(has_class(disabled_cell, "otp-input-cell-disabled"));
    assert!(find_by_id(disabled_cell, "otp-custom-cell-1-mask").is_some());
}
