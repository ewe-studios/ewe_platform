//! Check named form controls without a window or a browser.

use std::num::NonZeroU64;

use foundation_ui::{
    components::{NumberInput, NumberInputRange, TextInput},
    shared::whole_number::{WholeNumberError, WholeNumberFormat},
};
use foundation_ui_traits::Html;

fn attr<'a>(node: &'a Html, name: &str) -> Option<&'a str> {
    node.attributes
        .iter()
        .find(|(key, _)| key.name() == Some(name))
        .map(|(_, value)| value.as_ref())
}

#[test]
fn number_input_preserves_rejected_drafts_and_steps_within_range() {
    let format = WholeNumberFormat::new(&[','], '0');
    let input = NumberInput::new(
        TextInput::new("quantity", "Quantity").with_submit("host:submit_quantity"),
        NumberInputRange::new(1..=12, NonZeroU64::new(2).unwrap(), format),
        "host:step_quantity",
    );
    assert_eq!(input.parse("10"), Ok(10));
    assert_eq!(input.parse("13"), Err(WholeNumberError::OutOfRange));
    assert_eq!(input.parse("10 kg"), Err(WholeNumberError::InvalidFormat));

    let invalid = input.render("10 kg");
    let [decrease, field, increase] = invalid.children.as_slice() else {
        panic!("Expected the two step actions and the quantity field");
    };
    assert_eq!(attr(field, "value"), Some("10 kg"));
    assert_eq!(attr(field, "a11y_label"), Some("Quantity"));
    assert_eq!(attr(decrease, "enabled"), Some("false"));
    assert_eq!(attr(increase, "enabled"), Some("false"));

    let limit = input.render("12");
    let [decrease, field, increase] = limit.children.as_slice() else {
        panic!("Expected the two step actions and the quantity field");
    };
    assert_eq!(attr(field, "id"), Some("quantity"));
    assert_eq!(attr(decrease, "id"), Some("quantity-decrease"));
    assert_eq!(attr(decrease, "value"), Some("10"));
    assert_eq!(attr(decrease, "ewe:on:tap"), Some("host:step_quantity"));
    assert_eq!(attr(increase, "id"), Some("quantity-increase"));
    assert_eq!(attr(increase, "enabled"), Some("false"));
    assert_eq!(attr(increase, "ewe:on:tap"), None);
}

#[cfg(all(
    feature = "gpui",
    any(target_os = "linux", target_os = "macos", target_os = "windows")
))]
#[test]
fn keyboard_hint_keeps_literal_keys_and_uses_host_modifiers() {
    use foundation_ui::gpui::Kbd;
    use gpui::OperatingSystem;

    let render = |chord, os| Kbd::parse("zoom-key", chord, os).unwrap().render();
    let mac = render("secondary-+", OperatingSystem::Mac);
    let linux = render("secondary--", OperatingSystem::Linux);
    let escape = render("escape", OperatingSystem::Mac);
    assert_eq!(attr(&mac, "id"), Some("zoom-key"));
    assert_eq!(mac.children[0].text.as_deref(), Some("⌘+"));
    assert_eq!(linux.children[0].text.as_deref(), Some("ctrl--"));
    assert_eq!(escape.children[0].text.as_deref(), Some("⎋"));
    assert!(Kbd::parse("invalid", "ctrl-", OperatingSystem::Linux).is_err());
}

#[test]
fn input_group_keeps_the_editor_and_addon_actions_distinct() {
    use foundation_ui::components::{Button, InputGroup};

    let form = InputGroup::new(
        "search-group",
        TextInput::new("query", "Query").with_submit("host:search"),
    )
    .with_addon(Button::new("clear-query", "Clear", "host:clear_query"));
    let enabled = form.render("draft", true);
    let [field, addon] = enabled.children.as_slice() else {
        panic!("Expected a field and one addon")
    };
    assert_eq!(attr(field, "id"), Some("query"));
    assert_eq!(attr(field, "ewe:on:submit"), Some("host:search"));
    assert_eq!(attr(addon, "id"), Some("clear-query"));
    assert_eq!(attr(addon, "ewe:on:tap"), Some("host:clear_query"));
    let disabled = form.render("draft", false);
    let [field, addon] = disabled.children.as_slice() else {
        panic!("Keep both disabled controls")
    };
    assert_eq!(attr(field, "value"), Some("draft"));
    assert_eq!(attr(field, "enabled"), Some("false"));
    assert_eq!(attr(field, "ewe:on:submit"), None);
    assert_eq!(attr(addon, "enabled"), Some("false"));
    assert_eq!(attr(addon, "ewe:on:tap"), None);
}
