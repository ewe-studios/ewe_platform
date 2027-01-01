//! Verify `Separator` orientation, dashed styles, labels, web ARIA semantics, and direction neutrality.

use foundation_ui::components::navigation::{Separator, SeparatorAxis};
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
fn separator_horizontal_and_vertical_variants_emit_axis_and_line_style_classes() {
    for (axis, dashed, expected_axis, expected_dir_class, expected_style_class) in [
        (
            SeparatorAxis::Horizontal,
            false,
            "horizontal",
            "separator-horizontal",
            "separator-solid",
        ),
        (
            SeparatorAxis::Horizontal,
            true,
            "horizontal",
            "separator-horizontal",
            "separator-dashed",
        ),
        (
            SeparatorAxis::Vertical,
            false,
            "vertical",
            "separator-vertical",
            "separator-solid",
        ),
        (
            SeparatorAxis::Vertical,
            true,
            "vertical",
            "separator-vertical",
            "separator-dashed",
        ),
    ] {
        let html = Separator::new("rule-id", axis, dashed).render(None);

        assert_eq!(attr(&html, "id"), Some("rule-id"));
        assert_eq!(attr(&html, "axis"), Some(expected_axis));
        assert!(has_class(&html, "separator"));
        assert!(has_class(&html, expected_dir_class));
        assert!(has_class(&html, expected_style_class));
        assert_eq!(html.children.len(), 0);
        assert_eq!(attr(&html, "ewe:on:tap"), None);
    }
}

#[test]
fn separator_label_utility_classes_and_custom_label_identifier_apply_cleanly() {
    let default_labeled = Separator::new("sep-h-label", SeparatorAxis::Horizontal, false)
        .with_utility_classes("kit-separator-rule")
        .with_label_classes("kit-separator-label")
        .render(Some("With Label".into()));

    assert_eq!(attr(&default_labeled, "id"), Some("sep-h-label"));
    assert!(has_class(&default_labeled, "separator"));
    assert!(has_class(&default_labeled, "separator-horizontal"));
    assert!(has_class(&default_labeled, "separator-solid"));
    assert!(has_class(&default_labeled, "kit-separator-rule"));
    assert_eq!(default_labeled.children.len(), 1);

    let label = &default_labeled.children[0];
    assert_eq!(attr(label, "id"), Some("sep-h-label-label"));
    assert!(has_class(label, "separator-label"));
    assert!(has_class(label, "kit-separator-label"));
    assert_eq!(node_text(label), "With Label");
    assert_eq!(attr(label, "ewe:on:tap"), None);

    let custom_labeled = Separator::new("sep-v-dashed", SeparatorAxis::Vertical, true)
        .with_utility_classes("kit-separator-vertical")
        .with_label_name("custom-divider-caption")
        .with_label_classes("")
        .render(Some("Dashed".into()));

    assert_eq!(attr(&custom_labeled, "axis"), Some("vertical"));
    assert!(has_class(&custom_labeled, "separator-dashed"));
    assert!(has_class(&custom_labeled, "kit-separator-vertical"));
    assert_eq!(custom_labeled.children.len(), 1);
    let custom_label = &custom_labeled.children[0];
    assert_eq!(attr(custom_label, "id"), Some("custom-divider-caption"));
    assert_eq!(attr(custom_label, "class"), Some("separator-label"));
    assert_eq!(node_text(custom_label), "Dashed");
}

#[test]
fn separator_preserves_direction_neutral_markup_inside_ltr_and_rtl_containers() {
    for dir in ["ltr", "rtl"] {
        let rule = Separator::new("dir-separator", SeparatorAxis::Horizontal, true)
            .with_utility_classes("kit-separator-rule")
            .with_label_classes("kit-separator-label")
            .render(Some("Section".into()));
        let mut container = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("container-{dir}").into()),
                ("dir".into(), dir.into()),
            ],
            false,
        );
        container.children.push(rule);

        assert_eq!(attr(&container, "dir"), Some(dir));
        assert_eq!(container.children.len(), 1);
        let child = &container.children[0];
        assert_eq!(attr(child, "id"), Some("dir-separator"));
        assert_eq!(attr(child, "dir"), None);
        assert_eq!(attr(child, "axis"), Some("horizontal"));
        assert!(has_class(child, "separator-dashed"));
        assert_eq!(child.children.len(), 1);
        assert_eq!(node_text(&child.children[0]), "Section");
    }
}

#[cfg(feature = "web")]
#[test]
fn web_separator_emits_role_orientation_and_decorative_aria_hidden() {
    use foundation_ui::web::separator::{separator, Orientation, SeparatorConfig};

    let decorative = separator(SeparatorConfig::default());
    assert_eq!(attr(&decorative, "role"), Some("separator"));
    assert_eq!(attr(&decorative, "aria-orientation"), Some("horizontal"));
    assert_eq!(attr(&decorative, "data-orientation"), Some("horizontal"));
    assert_eq!(attr(&decorative, "aria-hidden"), Some("true"));
    assert_eq!(attr(&decorative, "class"), Some("separator"));

    let semantic_vertical = separator(SeparatorConfig {
        orientation: Orientation::Vertical,
        class: Some("custom-divider".into()),
        decorative: false,
    });
    assert_eq!(attr(&semantic_vertical, "role"), Some("separator"));
    assert_eq!(
        attr(&semantic_vertical, "aria-orientation"),
        Some("vertical")
    );
    assert_eq!(
        attr(&semantic_vertical, "data-orientation"),
        Some("vertical")
    );
    assert_eq!(attr(&semantic_vertical, "aria-hidden"), None);
    assert_eq!(attr(&semantic_vertical, "class"), Some("custom-divider"));
}
