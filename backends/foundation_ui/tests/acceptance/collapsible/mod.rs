//! Verify `Collapsible` and `CollapsibleTriggerPlacement` rendering, state, icons, and direction neutrality.

use foundation_ui::components::{
    navigation::{Collapsible, CollapsibleTriggerPlacement},
    Button,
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
    node.children.iter().find_map(|child| find_by_id(child, id))
}

fn collect_text(node: &Html, out: &mut String) {
    if let Some(text) = &node.text {
        out.push_str(text.as_ref());
    }
    for child in &node.children {
        collect_text(child, out);
    }
}

fn node_text(node: &Html) -> String {
    let mut out = String::new();
    collect_text(node, &mut out);
    out
}

fn sample_content(id: &'static str, text: &'static str) -> Html {
    let mut node = Html::view_element("Text", vec![("id".into(), id.into())], false);
    node.children.push(Html {
        text: Some(text.into()),
        ..Html::new()
    });
    node
}

#[test]
fn collapsible_default_render_toggles_panel_presence_and_selected_state() {
    assert_eq!(
        CollapsibleTriggerPlacement::default(),
        CollapsibleTriggerPlacement::Top
    );

    let disclosure = Collapsible::new(
        "details-root",
        "details-panel",
        Button::new("details-trigger", "Details", "toggle_details"),
    );

    let closed = disclosure.render(false, true, sample_content("details-body", "Hidden text"));
    assert_eq!(attr(&closed, "id"), Some("details-root"));
    assert!(has_class(&closed, "collapsible"));
    assert_eq!(closed.children.len(), 1);
    let closed_trigger = find_by_id(&closed, "details-trigger").expect("Closed trigger");
    assert_eq!(attr(closed_trigger, "checked"), Some("false"));
    assert_eq!(attr(closed_trigger, "enabled"), Some("true"));
    assert!(attr(closed_trigger, "ewe:on:tap").is_some());
    assert!(find_by_id(&closed, "details-panel").is_none());
    assert!(find_by_id(&closed, "details-body").is_none());

    let open = disclosure.render(true, true, sample_content("details-body", "Visible text"));
    assert_eq!(open.children.len(), 2);
    let open_trigger = find_by_id(&open, "details-trigger").expect("Open trigger");
    assert_eq!(attr(open_trigger, "checked"), Some("true"));
    let panel = find_by_id(&open, "details-panel").expect("Open panel");
    assert!(has_class(panel, "collapsible-content"));
    assert!(has_class(panel, "accordion-open"));
    assert_eq!(attr(panel, "hidden"), Some("false"));
    let body = find_by_id(panel, "details-body").expect("Open body");
    assert_eq!(node_text(body), "Visible text");
}

#[test]
fn collapsible_retained_content_keeps_closed_panel_hidden_in_tree() {
    let disclosure = Collapsible::new(
        "retained-root",
        "retained-panel",
        Button::new("retained-trigger", "More", "toggle_retained"),
    )
    .with_retained_content(true);

    let closed = disclosure.render(false, true, sample_content("retained-body", "Preserved"));
    assert_eq!(closed.children.len(), 2);
    let panel = find_by_id(&closed, "retained-panel").expect("Retained closed panel");
    assert!(has_class(panel, "collapsible-content"));
    assert!(has_class(panel, "accordion-closed"));
    assert_eq!(attr(panel, "hidden"), Some("true"));
    assert_eq!(
        node_text(find_by_id(panel, "retained-body").expect("Retained body")),
        "Preserved"
    );

    let custom_closed = disclosure.render_with_face(
        false,
        true,
        Collapsible::chevron("retained-icon", false),
        vec![sample_content("retained-custom-body", "Kept")],
    );
    let custom_panel =
        find_by_id(&custom_closed, "retained-panel").expect("Retained custom closed panel");
    assert_eq!(attr(custom_panel, "hidden"), Some("true"));
    assert!(find_by_id(custom_panel, "retained-custom-body").is_some());
}

#[test]
fn collapsible_disabled_state_blocks_interaction_across_render_modes() {
    let disclosure = Collapsible::new(
        "locked-root",
        "locked-panel",
        Button::new("locked-trigger", "Locked", "toggle_locked"),
    )
    .with_disabled(true)
    .with_trigger_classes("co-expanded", "co-closed");

    let standard = disclosure.render(false, true, sample_content("locked-body", "Secret"));
    let standard_trigger = find_by_id(&standard, "locked-trigger").expect("Standard trigger");
    assert_eq!(attr(standard_trigger, "enabled"), Some("false"));
    assert_eq!(attr(standard_trigger, "ewe:on:tap"), None);

    let custom = disclosure.render_with_face(
        true,
        true,
        Collapsible::chevron("locked-arrow", true),
        vec![sample_content("locked-body", "Secret")],
    );
    let custom_trigger = find_by_id(&custom, "locked-trigger").expect("Custom trigger");
    assert_eq!(attr(custom_trigger, "enabled"), Some("false"));
    assert_eq!(attr(custom_trigger, "ewe:on:tap"), None);
    assert_eq!(attr(custom_trigger, "expanded"), Some("true"));
    assert!(has_class(custom_trigger, "co-expanded"));
}

#[test]
fn collapsible_chevrons_emit_expected_icons_and_dimensions() {
    let closed_h = Collapsible::chevron("arrow-closed", false);
    assert_eq!(attr(&closed_h, "id"), Some("arrow-closed"));
    assert_eq!(attr(&closed_h, "source"), Some("chevron-right"));
    assert_eq!(attr(&closed_h, "width"), Some("12"));
    assert_eq!(attr(&closed_h, "height"), Some("12"));

    let open_h = Collapsible::chevron("arrow-open", true);
    assert_eq!(attr(&open_h, "source"), Some("chevron-down"));

    let closed_v = Collapsible::vertical_chevron("varrow-closed", false);
    assert_eq!(attr(&closed_v, "source"), Some("chevron-down"));
    assert_eq!(attr(&closed_v, "width"), Some("12"));
    assert_eq!(attr(&closed_v, "height"), Some("12"));

    let open_v = Collapsible::vertical_chevron("varrow-open", true);
    assert_eq!(attr(&open_v, "source"), Some("chevron-up"));
}

#[test]
fn collapsible_custom_trigger_placement_tooltip_and_bottom_card_layout() {
    let disclosure = Collapsible::new(
        "usage-root",
        "usage-panel",
        Button::new("usage-toggle", "Toggle details", "toggle_usage"),
    )
    .with_container_class("co-wide")
    .with_spacing("12")
    .with_trigger_placement(CollapsibleTriggerPlacement::Bottom)
    .with_trigger_wrapper_class("co-bottom")
    .with_trigger_class("co-action co-circle")
    .with_trigger_tooltip("Toggle details");

    let summary = Html::view_element("Stack", vec![("id".into(), "usage-summary".into())], false);
    let detail = sample_content("usage-detail", "Requests $210.84");

    let open_custom = disclosure.render_custom(
        true,
        true,
        Collapsible::vertical_chevron("usage-icon", true),
        |trigger| trigger,
        Some(summary.clone()),
        vec![detail.clone()],
    );
    assert_eq!(attr(&open_custom, "id"), Some("usage-root"));
    assert_eq!(attr(&open_custom, "spacing"), Some("12"));
    assert_eq!(open_custom.children.len(), 3);
    assert_eq!(attr(&open_custom.children[0], "id"), Some("usage-summary"));
    assert_eq!(attr(&open_custom.children[1], "id"), Some("usage-detail"));
    assert_eq!(attr(&open_custom.children[2], "class"), Some("co-bottom"));
    assert!(find_by_id(&open_custom, "usage-toggle-tooltip").is_some());

    let closed_card = disclosure.render_bottom_card(
        false,
        true,
        "usage-card",
        "co-wide co-border co-inset",
        Collapsible::vertical_chevron("usage-card-icon", false),
        summary.clone(),
        vec![detail.clone()],
    );
    assert_eq!(closed_card.children.len(), 2);
    assert_eq!(attr(&closed_card.children[0], "id"), Some("usage-card"));
    assert_eq!(closed_card.children[0].children.len(), 1);
    assert!(find_by_id(&closed_card, "usage-detail").is_none());
    assert_eq!(attr(&closed_card.children[1], "class"), Some("co-bottom"));

    let open_card = disclosure.render_bottom_card(
        true,
        true,
        "usage-card",
        "co-wide co-border co-inset",
        Collapsible::vertical_chevron("usage-card-icon", true),
        summary,
        vec![detail],
    );
    assert_eq!(open_card.children.len(), 2);
    assert_eq!(open_card.children[0].children.len(), 2);
    assert!(find_by_id(&open_card.children[0], "usage-detail").is_some());
}

#[test]
fn collapsible_preserves_direction_neutral_output_inside_ltr_and_rtl_containers() {
    for dir in ["ltr", "rtl"] {
        let disclosure = Collapsible::new(
            "dir-collapsible",
            "dir-panel",
            Button::new("dir-trigger", "Toggle", "toggle_dir"),
        )
        .render(true, true, sample_content("dir-body", "Body"));

        let mut container = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("container-{dir}").into()),
                ("dir".into(), dir.into()),
            ],
            false,
        );
        container.children.push(disclosure);

        assert_eq!(attr(&container, "dir"), Some(dir));
        let child = &container.children[0];
        assert_eq!(attr(child, "id"), Some("dir-collapsible"));
        assert_eq!(attr(child, "dir"), None);
        assert!(find_by_id(child, "dir-trigger").is_some());
        assert!(find_by_id(child, "dir-body").is_some());
    }
}
