//! Verify `Toggle`, `ToggleSize`, and `ToggleVariant` rendering, icons, state, and direction neutrality.

use foundation_ui::components::{Toggle, ToggleSize, ToggleVariant};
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
fn toggle_default_renders_pressed_and_enabled_attributes() {
    assert_eq!(ToggleSize::default(), ToggleSize::Medium);
    assert_eq!(ToggleVariant::default(), ToggleVariant::Default);

    let toggle = Toggle::new("toggle-preview", "Preview", "toggle_change");

    let pressed = toggle.render(true, true);
    assert_eq!(
        pressed.tag.as_ref().and_then(|tag| tag.name()),
        Some("ToggleButton")
    );
    assert_eq!(attr(&pressed, "id"), Some("toggle-preview"));
    assert_eq!(attr(&pressed, "a11y_label"), Some("Preview"));
    assert_eq!(attr(&pressed, "checked"), Some("true"));
    assert_eq!(attr(&pressed, "enabled"), Some("true"));
    assert_eq!(attr(&pressed, "ewe:on:change"), Some("toggle_change"));
    assert_eq!(attr(&pressed, "class"), None);
    assert_eq!(pressed.children.len(), 0);

    let unpressed = toggle.render(false, true);
    assert_eq!(attr(&unpressed, "checked"), Some("false"));
    assert_eq!(attr(&unpressed, "enabled"), Some("true"));
    assert_eq!(attr(&unpressed, "ewe:on:change"), Some("toggle_change"));
}

#[test]
fn toggle_disabled_omits_change_action_and_action_state() {
    let toggle = Toggle::new("toggle-locked", "Locked", "toggle_change").with_action_state();

    let enabled = toggle.render(false, true);
    assert_eq!(attr(&enabled, "enabled"), Some("true"));
    assert_eq!(attr(&enabled, "ewe:on:change"), Some("toggle_change"));

    let disabled = toggle.render(true, false);
    assert_eq!(attr(&disabled, "checked"), Some("true"));
    assert_eq!(attr(&disabled, "enabled"), Some("false"));
    assert_eq!(attr(&disabled, "ewe:on:change"), None);
}

#[test]
fn toggle_sizes_emit_expected_size_classes() {
    for (size, expected_class) in [
        (ToggleSize::XSmall, "toggle-xsmall"),
        (ToggleSize::Small, "toggle-small"),
        (ToggleSize::Medium, "toggle-medium"),
        (ToggleSize::Large, "toggle-large"),
    ] {
        let html = Toggle::new("sized-toggle", "Size", "toggle_change")
            .with_size(size)
            .render(false, true);

        assert_eq!(attr(&html, "id"), Some("sized-toggle"));
        assert!(has_class(&html, expected_class));
    }
}

#[test]
fn toggle_variants_and_utility_classes_combine_in_order() {
    for (variant, expected_class) in [
        (ToggleVariant::Default, "toggle-default"),
        (ToggleVariant::Ghost, "toggle-ghost"),
        (ToggleVariant::Outline, "toggle-outline"),
    ] {
        let html = Toggle::new("variant-toggle", "Format", "toggle_change")
            .with_size(ToggleSize::Small)
            .with_variant(variant)
            .with_utility_classes("kit-toggle kit-toggle-sm")
            .render(true, true);

        assert_eq!(
            attr(&html, "class"),
            Some(format!("toggle-small {expected_class} kit-toggle kit-toggle-sm").as_str())
        );
    }

    let empty_extra = Toggle::new("empty-extra", "Plain", "toggle_change")
        .with_variant(ToggleVariant::Ghost)
        .with_utility_classes("")
        .render(false, true);
    assert_eq!(attr(&empty_extra, "class"), Some("toggle-ghost"));
}

#[test]
fn toggle_with_text_and_icon_renders_ordered_children_and_icon_sizes() {
    for (size, expected_side) in [
        (ToggleSize::XSmall, "12"),
        (ToggleSize::Small, "14"),
        (ToggleSize::Medium, "16"),
        (ToggleSize::Large, "18"),
    ] {
        let html = Toggle::new("toggle-star", "Favorite", "toggle_change")
            .with_size(size)
            .with_icon("/explorer-media/star.svg")
            .with_icon_classes("kit-icon-primary")
            .with_text("Star")
            .render(false, true);

        assert_eq!(html.children.len(), 2);
        let icon = &html.children[0];
        assert_eq!(attr(icon, "id"), Some("toggle-star-icon"));
        assert_eq!(attr(icon, "width"), Some(expected_side));
        assert_eq!(attr(icon, "height"), Some(expected_side));
        assert!(has_class(icon, "icon-tint"));
        assert!(has_class(icon, "decorative-icon"));
        assert!(has_class(icon, "toggle-icon"));
        assert!(has_class(icon, "kit-icon-primary"));
        assert_eq!(node_text(&html), "Star");
    }

    let custom = Toggle::new("toggle-custom-icon", "Bell", "toggle_change")
        .with_size(ToggleSize::Small)
        .with_icon("/explorer-media/bell.svg")
        .with_icon_size(22)
        .render(true, true);
    assert_eq!(custom.children.len(), 1);
    assert_eq!(attr(&custom.children[0], "width"), Some("22"));
    assert_eq!(attr(&custom.children[0], "height"), Some("22"));
}

#[test]
fn toggle_preserves_direction_neutral_output_inside_ltr_and_rtl_containers() {
    for dir in ["ltr", "rtl"] {
        let toggle = Toggle::new("dir-toggle", "Bold", "toggle_change")
            .with_size(ToggleSize::Medium)
            .with_variant(ToggleVariant::Outline)
            .with_text("Bold")
            .render(true, true);
        let mut container = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("container-{dir}").into()),
                ("dir".into(), dir.into()),
            ],
            false,
        );
        container.children.push(toggle);

        assert_eq!(attr(&container, "dir"), Some(dir));
        assert_eq!(container.children.len(), 1);
        let child = &container.children[0];
        assert_eq!(attr(child, "id"), Some("dir-toggle"));
        assert_eq!(attr(child, "dir"), None);
        assert_eq!(attr(child, "checked"), Some("true"));
        assert_eq!(node_text(child), "Bold");
        assert!(has_class(child, "toggle-medium"));
        assert!(has_class(child, "toggle-outline"));
    }
}
