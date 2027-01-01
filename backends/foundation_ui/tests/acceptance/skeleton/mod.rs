//! Verify `Skeleton` and `SkeletonVariant` placeholder shapes, sizing, pulse, accessibility, and loaded content.

use foundation_ui::components::overlays::{Skeleton, SkeletonVariant};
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
fn skeleton_unconfigured_placeholder_renders_status_slot() {
    let placeholder = Skeleton::new("profile-slot", "Loading profile").render(None);

    assert_eq!(attr(&placeholder, "id"), Some("profile-slot"));
    assert_eq!(attr(&placeholder, "a11y_label"), Some("Loading profile"));
    assert!(has_class(&placeholder, "skeleton"));
    assert_eq!(node_text(&placeholder), "Loading profile");
    assert_eq!(attr(&placeholder, "ewe:on:tap"), None);
}

#[test]
fn skeleton_variants_emit_shape_classes_and_default_pulse() {
    assert_eq!(SkeletonVariant::default(), SkeletonVariant::Rect);

    for (variant, expected_class) in [
        (SkeletonVariant::Rect, "skeleton-rect"),
        (SkeletonVariant::Circle, "skeleton-circle"),
        (SkeletonVariant::Text, "skeleton-text"),
    ] {
        let html = Skeleton::new("shape-slot", "Loading content")
            .with_variant(variant)
            .render(None);

        assert_eq!(attr(&html, "id"), Some("shape-slot"));
        assert!(has_class(&html, "skeleton"));
        assert!(has_class(&html, expected_class));
        assert!(has_class(&html, "skeleton-pulse"));
        assert_eq!(attr(&html, "a11y_label"), Some("Loading content"));
        assert_eq!(attr(&html, "ewe:on:tap"), None);
    }
}

#[test]
fn skeleton_sizes_pulse_toggle_and_utility_classes_apply_cleanly() {
    let avatar = Skeleton::new("avatar-placeholder", "")
        .with_variant(SkeletonVariant::Circle)
        .with_size("48", "48")
        .with_pulse(false)
        .with_utility_classes("kit-skeleton-circle static-preview")
        .render(None);

    assert_eq!(attr(&avatar, "id"), Some("avatar-placeholder"));
    assert_eq!(attr(&avatar, "width"), Some("48"));
    assert_eq!(attr(&avatar, "height"), Some("48"));
    assert_eq!(attr(&avatar, "a11y_label"), None);
    assert!(has_class(&avatar, "skeleton"));
    assert!(has_class(&avatar, "skeleton-circle"));
    assert!(!has_class(&avatar, "skeleton-pulse"));
    assert!(has_class(&avatar, "kit-skeleton-circle"));
    assert!(has_class(&avatar, "static-preview"));

    let bar = Skeleton::new("bar-placeholder", "Loading line")
        .with_width("200")
        .with_height("16")
        .with_utility_classes("")
        .render(None);

    assert_eq!(attr(&bar, "width"), Some("200"));
    assert_eq!(attr(&bar, "height"), Some("16"));
    assert_eq!(attr(&bar, "a11y_label"), Some("Loading line"));
    assert_eq!(
        attr(&bar, "class"),
        Some("skeleton skeleton-rect skeleton-pulse")
    );
}

#[test]
fn skeleton_loaded_content_reuses_slot_identifier_without_placeholder_classes() {
    let ready_child = Html::view_element("Text", vec![("id".into(), "loaded-title".into())], false);
    let loaded = Skeleton::new("card-slot", "Loading card")
        .with_variant(SkeletonVariant::Rect)
        .with_size("200", "180")
        .render(Some(ready_child));

    assert_eq!(attr(&loaded, "id"), Some("card-slot"));
    assert!(!has_class(&loaded, "skeleton"));
    assert!(!has_class(&loaded, "skeleton-pulse"));
    assert_eq!(loaded.children.len(), 1);
    assert_eq!(attr(&loaded.children[0], "id"), Some("loaded-title"));
}

#[test]
fn skeleton_preserves_direction_neutral_slot_inside_ltr_and_rtl_containers() {
    for dir in ["ltr", "rtl"] {
        let placeholder = Skeleton::new("dir-slot", "Loading item")
            .with_variant(SkeletonVariant::Text)
            .with_height("16")
            .render(None);
        let mut container = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("container-{dir}").into()),
                ("dir".into(), dir.into()),
            ],
            false,
        );
        container.children.push(placeholder);

        assert_eq!(attr(&container, "dir"), Some(dir));
        assert_eq!(container.children.len(), 1);
        let child = &container.children[0];
        assert_eq!(attr(child, "id"), Some("dir-slot"));
        assert_eq!(attr(child, "dir"), None);
        assert!(has_class(child, "skeleton-text"));
        assert!(has_class(child, "skeleton-pulse"));
    }
}
