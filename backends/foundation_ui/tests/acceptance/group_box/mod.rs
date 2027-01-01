//! Verify `GroupBox` and `GroupBoxVariant` rendering, structure, IDs, classes, and direction neutrality.

use foundation_ui::components::navigation::{GroupBox, GroupBoxVariant};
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

fn sample_item(id: &'static str, text: &'static str) -> Html {
    let mut item = Html::view_element("Text", vec![("id".into(), id.into())], false);
    item.text = Some(text.into());
    item
}

#[test]
fn group_box_default_unstructured_renders_flat_stack_with_title_and_footer() {
    assert_eq!(GroupBoxVariant::default(), GroupBoxVariant::Default);

    let footer = sample_item("box-footer", "Footer details");
    let rendered = GroupBox::new("group-box-basic", Some("Email notifications".into())).render(
        vec![
            sample_item("item-one", "All activity"),
            sample_item("item-two", "Product updates"),
        ],
        Some(footer),
    );

    assert_eq!(
        rendered.tag.as_ref().and_then(|tag| tag.name()),
        Some("Stack")
    );
    assert_eq!(attr(&rendered, "id"), Some("group-box-basic"));
    assert_eq!(attr(&rendered, "class"), Some("group-box"));
    assert_eq!(attr(&rendered, "a11y_label"), Some("Email notifications"));
    assert_eq!(rendered.children.len(), 4);

    assert_eq!(
        rendered.children[0].tag.as_ref().and_then(|tag| tag.name()),
        Some("Text")
    );
    assert_eq!(node_text(&rendered.children[0]), "Email notifications");
    assert_eq!(attr(&rendered.children[1], "id"), Some("item-one"));
    assert_eq!(attr(&rendered.children[2], "id"), Some("item-two"));
    assert_eq!(attr(&rendered.children[3], "id"), Some("box-footer"));
}

#[test]
fn group_box_without_title_omits_title_node_and_a11y_label() {
    let rendered = GroupBox::new("group-box-untitled", None)
        .with_variant(GroupBoxVariant::Outlined)
        .with_content_id("group-box-untitled-content")
        .render(vec![sample_item("only-child", "Private profile")], None);

    assert_eq!(attr(&rendered, "id"), Some("group-box-untitled"));
    assert_eq!(attr(&rendered, "a11y_label"), None);
    assert_eq!(rendered.children.len(), 1);

    let body = &rendered.children[0];
    assert_eq!(body.tag.as_ref().and_then(|tag| tag.name()), Some("Stack"));
    assert_eq!(attr(body, "id"), Some("group-box-untitled-content"));
    assert_eq!(attr(body, "class"), Some("group-box-outlined"));
    assert_eq!(body.children.len(), 1);
    assert_eq!(attr(&body.children[0], "id"), Some("only-child"));
}

#[test]
fn group_box_variants_emit_structured_content_container_and_footer_order() {
    for (variant, expected_class) in [
        (GroupBoxVariant::Default, "group-box-default"),
        (GroupBoxVariant::Filled, "group-box-filled"),
        (GroupBoxVariant::Outlined, "group-box-outlined"),
    ] {
        let footer = sample_item("variant-footer", "Footnote");
        let rendered = GroupBox::new("variant-box", Some("Settings".into()))
            .with_variant(variant)
            .with_content_id("variant-content")
            .with_content_classes("kit-gb-content")
            .render(vec![sample_item("variant-item", "Option")], Some(footer));

        assert_eq!(rendered.children.len(), 3);
        assert_eq!(node_text(&rendered.children[0]), "Settings");

        let body = &rendered.children[1];
        assert_eq!(body.tag.as_ref().and_then(|tag| tag.name()), Some("Stack"));
        assert_eq!(attr(body, "id"), Some("variant-content"));
        assert_eq!(
            attr(body, "class"),
            Some(format!("{expected_class} kit-gb-content").as_str())
        );
        assert_eq!(body.children.len(), 1);
        assert_eq!(attr(&body.children[0], "id"), Some("variant-item"));

        assert_eq!(attr(&rendered.children[2], "id"), Some("variant-footer"));
    }

    let empty_extra = GroupBox::new("empty-extra-box", None)
        .with_variant(GroupBoxVariant::Filled)
        .with_content_classes("")
        .render(vec![sample_item("child-a", "A")], None);
    assert_eq!(empty_extra.children.len(), 1);
    assert_eq!(
        attr(&empty_extra.children[0], "class"),
        Some("group-box-filled")
    );
}

#[test]
fn group_box_custom_style_title_and_content_metadata_attach_cleanly() {
    let rendered = GroupBox::new("group-box-custom", Some("Custom style".into()))
        .with_variant(GroupBoxVariant::Outlined)
        .with_style("group-box kit-gb-custom-outer")
        .with_title_id("group-box-custom-title")
        .with_title_classes("kit-gb-custom-title")
        .with_content_id("group-box-custom-content")
        .with_content_classes("kit-gb-custom-content")
        .render(vec![sample_item("custom-body", "Body text")], None);

    assert_eq!(attr(&rendered, "id"), Some("group-box-custom"));
    assert_eq!(
        attr(&rendered, "class"),
        Some("group-box kit-gb-custom-outer")
    );
    assert_eq!(attr(&rendered, "a11y_label"), Some("Custom style"));
    assert_eq!(rendered.children.len(), 2);

    let title = &rendered.children[0];
    assert_eq!(attr(title, "id"), Some("group-box-custom-title"));
    assert_eq!(attr(title, "class"), Some("kit-gb-custom-title"));
    assert_eq!(node_text(title), "Custom style");

    let content = &rendered.children[1];
    assert_eq!(attr(content, "id"), Some("group-box-custom-content"));
    assert!(has_class(content, "group-box-outlined"));
    assert!(has_class(content, "kit-gb-custom-content"));
    assert_eq!(content.children.len(), 1);
    assert_eq!(node_text(&content.children[0]), "Body text");
}

#[test]
fn group_box_preserves_direction_neutral_output_inside_ltr_and_rtl_containers() {
    for dir in ["ltr", "rtl"] {
        let group_box = GroupBox::new("dir-group-box", Some("Appearance".into()))
            .with_variant(GroupBoxVariant::Filled)
            .with_title_id("dir-group-box-title")
            .with_content_id("dir-group-box-content")
            .render(vec![sample_item("dir-option", "System")], None);

        let mut container = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("container-{dir}").into()),
                ("dir".into(), dir.into()),
            ],
            false,
        );
        container.children.push(group_box);

        assert_eq!(attr(&container, "dir"), Some(dir));
        assert_eq!(container.children.len(), 1);
        let child = &container.children[0];
        assert_eq!(attr(child, "id"), Some("dir-group-box"));
        assert_eq!(attr(child, "dir"), None);
        assert_eq!(attr(&child.children[0], "id"), Some("dir-group-box-title"));
        assert_eq!(attr(&child.children[0], "dir"), None);
        assert_eq!(
            attr(&child.children[1], "id"),
            Some("dir-group-box-content")
        );
        assert_eq!(attr(&child.children[1], "dir"), None);
        assert!(has_class(&child.children[1], "group-box-filled"));
    }
}
