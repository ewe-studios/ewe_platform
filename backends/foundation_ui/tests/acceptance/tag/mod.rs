//! Verify `Tag`, `TagVariant`, `TagStyle`, `TagShape`, and `TagSize` rendering, classes, and direction neutrality.

use foundation_ui::components::visuals::{Tag, TagShape, TagSize, TagStyle, TagVariant};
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
fn tag_default_renders_filled_rounded_non_interactive_text() {
    assert_eq!(TagVariant::default(), TagVariant::Primary);
    assert_eq!(TagStyle::default(), TagStyle::Filled);
    assert_eq!(TagShape::default(), TagShape::Rounded);
    assert_eq!(TagSize::default(), TagSize::Medium);

    let html = Tag::new("status-tag", "Active", TagVariant::default()).render();

    assert_eq!(attr(&html, "id"), Some("status-tag"));
    assert_eq!(node_text(&html), "Active");
    assert_eq!(
        attr(&html, "class"),
        Some("tag tag-primary tag-filled tag-rounded")
    );
    assert_eq!(attr(&html, "ewe:on:tap"), None);
}

#[test]
fn tag_variants_emit_semantic_status_classes() {
    for (variant, expected_class) in [
        (TagVariant::Primary, "tag-primary"),
        (TagVariant::Secondary, "tag-secondary"),
        (TagVariant::Success, "tag-success"),
        (TagVariant::Warning, "tag-warning"),
        (TagVariant::Danger, "tag-danger"),
        (TagVariant::Info, "tag-info"),
    ] {
        let html = Tag::new("variant-tag", "Status", variant).render();

        assert_eq!(attr(&html, "id"), Some("variant-tag"));
        assert_eq!(node_text(&html), "Status");
        assert!(has_class(&html, "tag"));
        assert!(has_class(&html, expected_class));
        assert!(has_class(&html, "tag-filled"));
        assert!(has_class(&html, "tag-rounded"));
        assert_eq!(attr(&html, "ewe:on:tap"), None);
    }
}

#[test]
fn tag_appearance_combines_fill_style_and_corner_shape() {
    for (style, style_class) in [
        (TagStyle::Filled, "tag-filled"),
        (TagStyle::Outline, "tag-outline"),
    ] {
        for (shape, shape_class) in [
            (TagShape::Rounded, "tag-rounded"),
            (TagShape::Square, "tag-square"),
        ] {
            let html = Tag::new("appearance-tag", "Label", TagVariant::Danger)
                .with_appearance(style, shape)
                .render();

            assert!(has_class(&html, "tag"));
            assert!(has_class(&html, "tag-danger"));
            assert!(has_class(&html, style_class));
            assert!(has_class(&html, shape_class));
        }
    }
}

#[test]
fn tag_sizes_and_utility_classes_append_in_order() {
    for (size, size_class) in [
        (TagSize::XSmall, "tag-xsmall"),
        (TagSize::Small, "tag-small"),
        (TagSize::Medium, "tag-medium"),
        (TagSize::Large, "tag-large"),
    ] {
        let html = Tag::new("sized-tag", "Release", TagVariant::Info)
            .with_appearance(TagStyle::Outline, TagShape::Square)
            .with_size(size)
            .with_utility_classes("kit-tag-chip custom-chip")
            .render();

        assert_eq!(attr(&html, "id"), Some("sized-tag"));
        assert_eq!(node_text(&html), "Release");
        assert_eq!(
            attr(&html, "class"),
            Some(
                format!(
                    "tag tag-info tag-outline tag-square {size_class} kit-tag-chip custom-chip"
                )
                .as_str()
            )
        );
    }
}

#[test]
fn tag_preserves_direction_neutral_output_inside_ltr_and_rtl_containers() {
    for dir in ["ltr", "rtl"] {
        let tag = Tag::new("dir-tag", "Category", TagVariant::Success)
            .with_size(TagSize::Small)
            .render();
        let mut container = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("container-{dir}").into()),
                ("dir".into(), dir.into()),
            ],
            false,
        );
        container.children.push(tag);

        assert_eq!(attr(&container, "dir"), Some(dir));
        assert_eq!(container.children.len(), 1);
        let child = &container.children[0];
        assert_eq!(attr(child, "id"), Some("dir-tag"));
        assert_eq!(attr(child, "dir"), None);
        assert_eq!(node_text(child), "Category");
        assert!(has_class(child, "tag-success"));
        assert!(has_class(child, "tag-small"));
    }
}
