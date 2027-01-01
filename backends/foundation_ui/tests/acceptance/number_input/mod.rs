//! Verify `NumberInput` and `NumberInputRange` parsing, step bounds, frames, sizes, suffixes, and directionality.

use std::num::NonZeroU64;

use foundation_ui::{
    components::{Button, NumberInput, NumberInputRange, TextInput, TextInputSize},
    shared::whole_number::{WholeNumberError, WholeNumberFormat},
};
use foundation_ui_traits::Html;

fn attr<'a>(node: &'a Html, key: &str) -> Option<&'a str> {
    node.attributes
        .iter()
        .find(|(name, _)| name.name() == Some(key))
        .map(|(_, value)| value.as_ref())
}

fn has_class(node: &Html, expected: &str) -> bool {
    attr(node, "class").is_some_and(|classes| classes.split_whitespace().any(|c| c == expected))
}

fn find_by_id<'a>(node: &'a Html, id: &str) -> Option<&'a Html> {
    if attr(node, "id") == Some(id) {
        return Some(node);
    }
    for child in &node.children {
        if let Some(found) = find_by_id(child, id) {
            return Some(found);
        }
    }
    None
}

#[test]
fn number_input_parse_enforces_range_and_format() {
    let range = NumberInputRange::new(
        1..=10,
        NonZeroU64::new(2).expect("non-zero step"),
        WholeNumberFormat::new(&[','], '0'),
    );
    let input = NumberInput::new(TextInput::new("qty", "Quantity"), range, "step_qty");

    assert_eq!(input.parse("1"), Ok(1));
    assert_eq!(input.parse("10"), Ok(10));
    assert!(matches!(
        input.parse("0"),
        Err(WholeNumberError::OutOfRange)
    ));
    assert!(matches!(
        input.parse("11"),
        Err(WholeNumberError::OutOfRange)
    ));
    assert!(input.parse("abc").is_err());
    assert!(input.parse("").is_err());
}

#[test]
fn number_input_render_bounds_step_buttons_at_extremes_and_invalid_drafts() {
    let range = NumberInputRange::new(
        0..=10,
        NonZeroU64::new(3).expect("non-zero step"),
        WholeNumberFormat::new(&[','], '0'),
    );
    let input = NumberInput::new(TextInput::new("count", "Count"), range, "step_count");

    let mid = input.render("5");
    assert_eq!(attr(&mid, "axis"), Some("horizontal"));
    let dec_center = find_by_id(&mid, "count-decrease").expect("decrease button");
    let inc_center = find_by_id(&mid, "count-increase").expect("increase button");
    assert_eq!(attr(dec_center, "enabled"), Some("true"));
    assert_eq!(attr(dec_center, "value"), Some("2"));
    assert_eq!(attr(inc_center, "enabled"), Some("true"));
    assert_eq!(attr(inc_center, "value"), Some("8"));

    let min = input.render("0");
    let dec_floor = find_by_id(&min, "count-decrease").expect("min decrease");
    let inc_floor = find_by_id(&min, "count-increase").expect("min increase");
    assert_eq!(attr(dec_floor, "enabled"), Some("false"));
    assert_eq!(attr(inc_floor, "enabled"), Some("true"));
    assert_eq!(attr(inc_floor, "value"), Some("3"));

    let max = input.render("10");
    let dec_ceil = find_by_id(&max, "count-decrease").expect("max decrease");
    let inc_ceil = find_by_id(&max, "count-increase").expect("max increase");
    assert_eq!(attr(dec_ceil, "enabled"), Some("true"));
    assert_eq!(attr(dec_ceil, "value"), Some("7"));
    assert_eq!(attr(inc_ceil, "enabled"), Some("false"));

    let invalid = input.render("99");
    let dec_inv = find_by_id(&invalid, "count-decrease").expect("invalid decrease");
    let inc_inv = find_by_id(&invalid, "count-increase").expect("invalid increase");
    assert_eq!(attr(dec_inv, "enabled"), Some("false"));
    assert_eq!(attr(inc_inv, "enabled"), Some("false"));
}

#[test]
fn number_input_render_frame_supports_sizes_appearance_icons_and_action_state() {
    for (size, frame_class, btn_class, icon_px) in [
        (
            TextInputSize::XSmall,
            "number-input-xsmall",
            "number-input-btn-compact",
            "12",
        ),
        (
            TextInputSize::Small,
            "number-input-small",
            "number-input-btn-compact",
            "14",
        ),
        (
            TextInputSize::Medium,
            "number-input-medium",
            "number-input-btn-regular",
            "16",
        ),
        (
            TextInputSize::Large,
            "number-input-large",
            "number-input-btn-regular",
            "16",
        ),
    ] {
        let range = NumberInputRange::new(
            0..=20,
            NonZeroU64::new(1).expect("non-zero step"),
            WholeNumberFormat::new(&[','], '0'),
        );
        let html = NumberInput::new(TextInput::new("sized", "Sized"), range, "step_sized")
            .with_size(size)
            .with_appearance(false)
            .with_action_state()
            .with_utility_classes("custom-num")
            .with_step_icons("/explorer-media/minus.svg", "/explorer-media/plus.svg")
            .render_frame("5");

        assert_eq!(attr(&html, "id"), Some("sized-frame"));
        assert_eq!(attr(&html, "axis"), Some("horizontal"));
        assert!(has_class(&html, "number-input"));
        assert!(!has_class(&html, "number-input-frame"));
        assert!(has_class(&html, frame_class));
        assert!(has_class(&html, "number-input-frameless"));
        assert!(has_class(&html, "custom-num"));

        let dec = find_by_id(&html, "sized-decrease").expect("decrease button");
        let inc = find_by_id(&html, "sized-increase").expect("increase button");
        assert!(has_class(dec, "number-input-decrease"));
        assert!(has_class(dec, btn_class));
        assert!(has_class(inc, "number-input-increase"));
        assert!(has_class(inc, btn_class));
        assert_eq!(dec.parts.len(), 1);
        assert_eq!(inc.parts.len(), 1);

        let dec_icon = find_by_id(&html, "sized-decrease-icon").expect("decrease icon");
        let inc_icon = find_by_id(&html, "sized-increase-icon").expect("increase icon");
        assert_eq!(attr(dec_icon, "source"), Some("/explorer-media/minus.svg"));
        assert_eq!(attr(inc_icon, "source"), Some("/explorer-media/plus.svg"));
        assert_eq!(attr(dec_icon, "width"), Some(icon_px));
        assert_eq!(attr(inc_icon, "height"), Some(icon_px));

        let field = find_by_id(&html, "sized").expect("inner text field");
        assert!(has_class(field, "number-input-control"));
        assert_eq!(field.parts.len(), 1);
    }
}

#[test]
fn number_input_managed_supports_disabled_state_and_suffixes() {
    let suffix_btn = Button::new("info-btn", "Info", "open_info").with_value("info");
    let suffix_el =
        Html::view_element("Button", vec![("id".into(), "custom-suffix".into())], false);

    let with_btn = NumberInput::managed(TextInput::new("price", "Price"), "step_price")
        .with_suffix(suffix_btn)
        .render_steps("12.50", Some("12.00".into()), Some("13.00".into()), true);
    assert!(find_by_id(&with_btn, "info-btn").is_some());

    let framed = NumberInput::managed(TextInput::new("rate", "Rate"), "step_rate")
        .with_suffix_element(suffix_el)
        .render_steps_frame("0.0", None, Some("0.5".into()), true);
    assert!(find_by_id(&framed, "custom-suffix").is_some());
    let dec = find_by_id(&framed, "rate-decrease").expect("disabled decrease");
    let inc = find_by_id(&framed, "rate-increase").expect("enabled increase");
    assert_eq!(attr(dec, "enabled"), Some("false"));
    assert!(has_class(dec, "number-input-btn-disabled"));
    assert_eq!(attr(inc, "enabled"), Some("true"));
    assert_eq!(attr(inc, "value"), Some("0.5"));

    let disabled = NumberInput::managed(TextInput::new("locked", "Locked"), "step_locked")
        .render_steps_frame("100", Some("99".into()), Some("101".into()), false);
    assert!(has_class(&disabled, "number-input-disabled"));
    let locked_field = find_by_id(&disabled, "locked").expect("locked field");
    let locked_dec = find_by_id(&disabled, "locked-decrease").expect("locked decrease");
    let locked_inc = find_by_id(&disabled, "locked-increase").expect("locked increase");
    assert_eq!(attr(locked_field, "enabled"), Some("false"));
    assert_eq!(attr(locked_dec, "enabled"), Some("false"));
    assert_eq!(attr(locked_inc, "enabled"), Some("false"));
}

#[test]
fn number_input_preserves_direction_neutral_element_inside_ltr_and_rtl_containers() {
    for dir in ["ltr", "rtl"] {
        let rendered = NumberInput::managed(TextInput::new("dir-num", "Amount"), "step_dir")
            .render_steps_frame("5", Some("4".into()), Some("6".into()), true);
        let mut container = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("container-{dir}").into()),
                ("dir".into(), dir.into()),
            ],
            false,
        );
        container.children.push(rendered);

        assert_eq!(attr(&container, "dir"), Some(dir));
        let frame = find_by_id(&container, "dir-num-frame").expect("framed number input");
        assert_eq!(attr(frame, "dir"), None);
    }
}
