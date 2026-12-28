//! Verify custom Collapsible layouts, bottom trigger placement, tooltips, and disabled state.

use foundation_ui::components::{
    navigation::{Collapsible, CollapsibleTriggerPlacement},
    Button,
};
use foundation_ui_traits::Html;

fn attribute<'a>(node: &'a Html, name: &str) -> Option<&'a str> {
    node.attributes
        .iter()
        .find(|(key, _)| key.name() == Some(name))
        .map(|(_, value)| &**value)
}

fn find_by_id<'a>(node: &'a Html, id: &str) -> Option<&'a Html> {
    if attribute(node, "id") == Some(id) {
        return Some(node);
    }
    node.children
        .iter()
        .find_map(|child| find_by_id(child, id))
}

#[test]
fn collapsible_supports_bottom_trigger_summary_and_tooltip() {
    let disclosure = Collapsible::new(
        "usage-card",
        "usage-panel",
        Button::new("usage-toggle", "Toggle details", "act"),
    )
    .with_container_class("co-wide co-border")
    .with_spacing("12")
    .with_trigger_placement(CollapsibleTriggerPlacement::Bottom)
    .with_trigger_wrapper_class("co-bottom")
    .with_trigger_class("co-action center-face co-circle")
    .with_trigger_tooltip("Toggle details");

    let summary = Html::view_element("Stack", vec![("id".into(), "usage-summary".into())], false);
    let detail = Html::view_element("Text", vec![("id".into(), "usage-detail".into())], false);

    let closed = disclosure.render_custom(
        false,
        true,
        Collapsible::vertical_chevron("usage-icon", false),
        |trigger| trigger,
        Some(summary.clone()),
        vec![detail.clone()],
    );
    assert_eq!(attribute(&closed, "id"), Some("usage-card"));
    assert_eq!(closed.children.len(), 2);
    assert_eq!(attribute(&closed.children[0], "id"), Some("usage-summary"));
    assert_eq!(attribute(&closed.children[1], "class"), Some("co-bottom"));
    assert!(find_by_id(&closed, "usage-detail").is_none());
    assert_eq!(
        attribute(find_by_id(&closed, "usage-toggle").expect("Trigger"), "expanded"),
        Some("false")
    );
    assert_eq!(
        attribute(find_by_id(&closed, "usage-icon").expect("Chevron"), "source"),
        Some("chevron-down")
    );

    let open = disclosure.render_custom(
        true,
        true,
        Collapsible::vertical_chevron("usage-icon", true),
        |trigger| trigger,
        Some(summary),
        vec![detail],
    );
    assert_eq!(open.children.len(), 3);
    assert_eq!(attribute(&open.children[0], "id"), Some("usage-summary"));
    assert_eq!(attribute(&open.children[1], "id"), Some("usage-detail"));
    assert_eq!(attribute(&open.children[2], "class"), Some("co-bottom"));
    assert_eq!(
        attribute(find_by_id(&open, "usage-toggle").expect("Trigger"), "expanded"),
        Some("true")
    );
    assert_eq!(
        attribute(find_by_id(&open, "usage-icon").expect("Chevron"), "source"),
        Some("chevron-up")
    );
}

#[test]
fn collapsible_switches_trigger_classes_and_honors_disabled_state() {
    let disclosure = Collapsible::new(
        "faq-box",
        "faq-panel",
        Button::new("faq-trigger", "Question", "act"),
    )
    .with_trigger_classes("co-expanded", "co-closed")
    .with_disabled(true);

    let face = Collapsible::chevron("faq-arrow", true);
    let content = Html::view_element("Text", vec![("id".into(), "faq-answer".into())], false);
    let open = disclosure.render_with_face(true, true, face, vec![content]);

    let trigger = find_by_id(&open, "faq-trigger").expect("Trigger exists");
    assert_eq!(attribute(trigger, "enabled"), Some("false"));
    assert_eq!(attribute(trigger, "ewe:on:tap"), None);
    assert_eq!(
        attribute(trigger, "class"),
        Some("co-expanded button-with-content-trigger")
    );
    assert_eq!(
        attribute(find_by_id(&open, "faq-arrow").expect("Arrow"), "source"),
        Some("chevron-down")
    );
}

#[test]
fn collapsible_bottom_card_places_trigger_outside_bordered_surface() {
    let disclosure = Collapsible::new(
        "",
        "usage-panel",
        Button::new("usage-toggle", "Toggle details", "act"),
    )
    .with_container_class("co-wide")
    .with_spacing("12")
    .with_trigger_wrapper_class("co-bottom")
    .with_trigger_class("co-action center-face co-circle")
    .with_trigger_tooltip("Toggle details");

    let summary = Html::view_element("Stack", vec![("id".into(), "usage-summary".into())], false);
    let detail = Html::view_element("Text", vec![("id".into(), "usage-detail".into())], false);

    let closed = disclosure.render_bottom_card(
        false,
        true,
        "usage-card",
        "co-wide co-border co-inset",
        Collapsible::vertical_chevron("usage-icon", false),
        summary.clone(),
        vec![detail.clone()],
    );
    assert_eq!(closed.children.len(), 2);
    assert_eq!(attribute(&closed.children[0], "id"), Some("usage-card"));
    assert_eq!(attribute(&closed.children[1], "class"), Some("co-bottom"));
    assert!(find_by_id(&closed, "usage-detail").is_none());

    let open = disclosure.render_bottom_card(
        true,
        true,
        "usage-card",
        "co-wide co-border co-inset",
        Collapsible::vertical_chevron("usage-icon", true),
        summary,
        vec![detail],
    );
    assert_eq!(open.children.len(), 2);
    assert_eq!(open.children[0].children.len(), 2);
    assert!(find_by_id(&open.children[0], "usage-detail").is_some());
    assert_eq!(attribute(&open.children[1], "class"), Some("co-bottom"));
}
