//! WHY: Every host needs a named Button with consistent activation behavior.
//! WHAT: The public component preserves its accessible label and enabled state.

use foundation_ui::components::Button;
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
fn button_renders_named_enabled_activation() {
    let button = Button::new("save", "Save changes", "host:save")
        .with_utility_classes("bg-primary text-primary")
        .with_selected(true);

    let view = button.render(true);

    assert_eq!(view.tag.as_ref().and_then(|tag| tag.name()), Some("Button"));
    assert_eq!(attribute(&view, "id"), Some("save"));
    assert_eq!(attribute(&view, "a11y_label"), Some("Save changes"));
    assert_eq!(attribute(&view, "enabled"), Some("true"));
    assert_eq!(attribute(&view, "ewe:on:tap"), Some("host:save"));
    assert_eq!(attribute(&view, "class"), Some("bg-primary text-primary"));
    assert_eq!(attribute(&view, "checked"), Some("true"));
    assert_eq!(view.children.len(), 1);
}

#[test]
#[traced_test]
fn button_disables_activation_when_locked() {
    let button = Button::new("cancel", "Cancel", "host:cancel");

    let view = button.render(false);

    assert_eq!(attribute(&view, "enabled"), Some("false"));
    assert_eq!(attribute(&view, "ewe:on:tap"), None);
}
