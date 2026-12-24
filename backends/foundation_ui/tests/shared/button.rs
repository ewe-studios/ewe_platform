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

#[test]
fn passive_button_content_keeps_the_label_without_a_server_action() {
    let button = Button::passive("details", "Details")
        .with_utility_classes("neutral")
        .with_selected(true)
        .with_action_state();

    let layout = button.render_with_content(Html::text("i"), true);
    let [trigger, face] = layout.children.as_slice() else {
        panic!("Expected a trigger and a face");
    };
    assert_eq!(attribute(trigger, "id"), Some("details"));
    assert_eq!(attribute(trigger, "a11y_label"), Some("Details"));
    assert_eq!(attribute(trigger, "enabled"), Some("true"));
    assert_eq!(attribute(trigger, "checked"), Some("true"));
    assert_eq!(attribute(trigger, "ewe:on:tap"), None);
    assert_eq!(trigger.parts.len(), 0);
    assert_eq!(face.text.as_ref().map(AsRef::as_ref), Some("i"));
}

#[test]
fn disabled_passive_button_has_no_activation_or_state() {
    let button = Button::passive("details", "Details").with_action_state();

    let view = button.render(false);
    assert_eq!(attribute(&view, "enabled"), Some("false"));
    assert_eq!(attribute(&view, "ewe:on:tap"), None);
    assert_eq!(view.parts.len(), 0);
}

#[test]
fn a_pending_save_offers_no_second_action_until_the_application_completes_it() {
    let save = Button::new("save", "Save", "host:save").with_action_state();
    let mut accepted = Vec::new();
    for pending in [false, true] {
        let view = save.render(!pending);
        if let Some(action) = attribute(&view, "ewe:on:tap") {
            accepted.push(action.to_owned());
        }
        if pending {
            assert_eq!(attribute(&view, "enabled"), Some("false"));
            assert_eq!(view.parts.len(), 0);
        }
        assert_eq!(accepted, ["host:save"]);
    }
    let ready = save.render(true);
    assert_eq!(attribute(&ready, "ewe:on:tap"), Some("host:save"));
}
