//! WHY: Each host needs one named checkbox control with the same checked state.
//! WHAT: The public component renders its name, label, and unchecked state.

use foundation_ui::{components::Checkbox, shared::ui_base::CheckState};
use foundation_ui_traits::Html;
use tracing_test::traced_test;

fn attribute<'a>(view: &'a Html, name: &str) -> Option<&'a str> {
    view.attributes
        .iter()
        .find(|(key, _)| key.name() == Some(name))
        .map(|(_, value)| value.as_ref())
}

#[test]
#[traced_test]
fn checkbox_renders_named_unchecked_control() {
    let checkbox = Checkbox::new("updates", "Product updates", "host:updates");

    let view = checkbox.render(CheckState::Unchecked, true);

    assert_eq!(
        view.tag.as_ref().and_then(|tag| tag.name()),
        Some("Checkbox")
    );
    assert_eq!(attribute(&view, "id"), Some("updates"));
    assert_eq!(attribute(&view, "a11y_label"), Some("Product updates"));
    assert_eq!(attribute(&view, "checked"), Some("false"));
    assert_eq!(attribute(&view, "indeterminate"), Some("false"));
    assert_eq!(attribute(&view, "ewe:on:change"), Some("host:updates"));
}

#[test]
#[traced_test]
fn checkbox_renders_mixed_state_without_a_locked_action() {
    let checkbox = Checkbox::new("all-files", "All files", "host:select_all");

    let view = checkbox.render(CheckState::Indeterminate, false);

    assert_eq!(attribute(&view, "checked"), Some("false"));
    assert_eq!(attribute(&view, "indeterminate"), Some("true"));
    assert_eq!(attribute(&view, "enabled"), Some("false"));
    assert_eq!(attribute(&view, "ewe:on:change"), None);
}
