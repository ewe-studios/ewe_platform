//! Verify `Link` (`Button::as_link`) rendering, target key, disabled state, icons, accessibility,
//! and left-to-right (LTR) / right-to-left (RTL) direction behavior without a platform host.

use foundation_ui::components::Button;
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

#[test]
fn link_as_link_sets_external_link_class_target_value_and_action() {
    let link = Button::new(
        "documentation-link",
        "Open the component documentation",
        "samples:open",
    )
    .with_utility_classes("bubble-link")
    .as_link("https://gpui-kit.com/")
    .render(true);

    assert_eq!(attr(&link, "id"), Some("documentation-link"));
    assert_eq!(
        attr(&link, "a11y_label"),
        Some("Open the component documentation")
    );
    assert_eq!(attr(&link, "enabled"), Some("true"));
    assert!(has_class(&link, "bubble-link"));
    assert!(has_class(&link, "external-link"));
    assert!(!has_class(&link, Button::PASSIVE_CLASS));
    assert_eq!(attr(&link, "value"), Some("https://gpui-kit.com/"));
    assert_eq!(attr(&link, "ewe:on:tap"), Some("samples:open"));
    assert_eq!(node_text(&link), "Open the component documentation");
}

#[test]
fn link_passive_mode_preserves_external_link_and_passive_class_without_action() {
    let link = Button::passive("hover-card-api-link", "API reference")
        .with_utility_classes("hc-api-link")
        .as_link("HoverCard/api-link")
        .render(true);

    assert_eq!(attr(&link, "id"), Some("hover-card-api-link"));
    assert_eq!(attr(&link, "a11y_label"), Some("API reference"));
    assert_eq!(attr(&link, "enabled"), Some("true"));
    assert!(has_class(&link, "hc-api-link"));
    assert!(has_class(&link, "external-link"));
    assert!(has_class(&link, Button::PASSIVE_CLASS));
    assert_eq!(attr(&link, "value"), Some("HoverCard/api-link"));
    assert_eq!(attr(&link, "ewe:on:tap"), None);
    assert_eq!(node_text(&link), "API reference");
}

#[test]
fn link_disabled_state_omits_tap_action_and_keeps_metadata() {
    let link = Button::new("disabled-doc-link", "Documentation", "nav:open")
        .with_utility_classes("bubble-link")
        .as_link("/docs")
        .with_action_state()
        .render(false);

    assert_eq!(attr(&link, "id"), Some("disabled-doc-link"));
    assert_eq!(attr(&link, "a11y_label"), Some("Documentation"));
    assert_eq!(attr(&link, "enabled"), Some("false"));
    assert!(has_class(&link, "bubble-link"));
    assert!(has_class(&link, "external-link"));
    assert_eq!(attr(&link, "value"), Some("/docs"));
    assert_eq!(attr(&link, "ewe:on:tap"), None);
    assert_eq!(node_text(&link), "Documentation");
}

#[test]
fn link_custom_face_and_underline_variant_preserve_accessible_label() {
    let link = Button::new(
        "guide-link",
        "Open the component documentation",
        "samples:open",
    )
    .with_face("Docs")
    .with_utility_classes("button-demo-link")
    .as_link("Bubble/documentation-link")
    .with_action_state()
    .render(true);

    assert_eq!(attr(&link, "id"), Some("guide-link"));
    assert_eq!(
        attr(&link, "a11y_label"),
        Some("Open the component documentation")
    );
    assert_eq!(node_text(&link), "Docs");
    assert!(has_class(&link, "button-demo-link"));
    assert!(has_class(&link, "external-link"));
    assert_eq!(attr(&link, "value"), Some("Bubble/documentation-link"));
    assert_eq!(attr(&link, "ewe:on:tap"), Some("samples:open"));
}

#[test]
fn link_with_external_icon_renders_content_wrapper_and_icon_asset() {
    let trailing = Button::icon_asset(
        "doc-link-external-icon",
        "/explorer-media/external-link.svg",
        14,
        "icon-tint",
    );
    let link = Button::new("doc-link-with-icon", "API reference", "nav:api")
        .with_utility_classes("bubble-link")
        .as_link("https://gpui-kit.com/")
        .render_with_icons(None, None, Some(trailing), "6", "link-face", true);

    assert!(has_class(&link, "button-with-content"));
    let trigger = find_by_id(&link, "doc-link-with-icon").expect("Locate link trigger");
    assert_eq!(attr(trigger, "a11y_label"), Some("API reference"));
    assert_eq!(attr(trigger, "enabled"), Some("true"));
    assert_eq!(attr(trigger, "value"), Some("https://gpui-kit.com/"));
    assert_eq!(attr(trigger, "ewe:on:tap"), Some("nav:api"));
    assert!(has_class(trigger, "external-link"));
    assert!(has_class(trigger, "button-with-content-trigger"));

    let icon = find_by_id(&link, "doc-link-external-icon").expect("Locate trailing icon");
    assert_eq!(
        attr(icon, "source"),
        Some("/explorer-media/external-link.svg")
    );
    assert_eq!(attr(icon, "width"), Some("14"));
    assert_eq!(attr(icon, "height"), Some("14"));
    assert!(has_class(icon, "icon-tint"));
    assert!(node_text(&link).contains("API reference"));
}

#[test]
fn link_inside_ltr_and_rtl_containers_preserves_direction_and_attributes() {
    for (dir, label) in [
        ("ltr", "Open the component documentation"),
        ("rtl", "افتح توثيق المكون"),
    ] {
        let link = Button::new("dir-link", label, "nav:docs")
            .with_utility_classes("bubble-link")
            .as_link("https://gpui-kit.com/")
            .render(true);
        let mut container = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("link-container-{dir}").into()),
                ("dir".into(), dir.into()),
            ],
            false,
        );
        container.children.push(link);

        assert_eq!(attr(&container, "dir"), Some(dir));
        let rendered = find_by_id(&container, "dir-link").expect("Locate directional link");
        assert_eq!(attr(rendered, "a11y_label"), Some(label));
        assert_eq!(attr(rendered, "value"), Some("https://gpui-kit.com/"));
        assert!(has_class(rendered, "external-link"));
        assert_eq!(node_text(rendered), label);
    }
}
