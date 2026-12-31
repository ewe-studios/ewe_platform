//! Verify `Empty` simple and rich rendering, slot composition, classes, and `icon_tile`.

use foundation_ui::components::collections::Empty;
use foundation_ui_traits::Html;

fn attr<'a>(node: &'a Html, key: &str) -> Option<&'a str> {
    node.attributes
        .iter()
        .find(|(name, _)| name.name() == Some(key))
        .map(|(_, value)| value.as_ref())
}

fn find_by_id<'a>(node: &'a Html, id: &str) -> Option<&'a Html> {
    if attr(node, "id") == Some(id) {
        return Some(node);
    }
    node.children.iter().find_map(|child| find_by_id(child, id))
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

fn text_of(node: &Html) -> String {
    let mut out = String::new();
    collect_text(node, &mut out);
    out
}

#[test]
fn empty_simple_mode_renders_message_and_optional_action() {
    let plain = Empty::new("simple-empty", "No saved files").render();
    assert_eq!(attr(&plain, "id"), Some("simple-empty"));
    assert_eq!(attr(&plain, "a11y_label"), Some("No saved files"));
    assert_eq!(attr(&plain, "class"), None);
    assert_eq!(plain.children.len(), 1);
    assert_eq!(text_of(&plain.children[0]), "No saved files");
    assert!(find_by_id(&plain, "simple-empty-header").is_none());

    let with_action = Empty::new("simple-with-action", "No projects")
        .with_action("create-btn", "Create project", "create_action")
        .with_action_state()
        .render();
    assert_eq!(with_action.children.len(), 2);
    let button = find_by_id(&with_action, "create-btn").expect("Action button rendered");
    assert_eq!(attr(button, "ewe:on:tap"), Some("create_action"));
    assert!(has_class(button, "center-face"));
    assert_eq!(button.parts.len(), 1);
}

#[test]
fn empty_rich_mode_renders_all_slots_with_default_classes_and_center_alignment() {
    let media = Empty::icon_tile(
        "empty-tile",
        "empty-icon",
        "/explorer-media/folder.svg",
        "Folder",
        "kit-empty-icon-tile",
        "icon-tint kit-empty-tile-glyph",
    );
    let extra = Html::view_element(
        "Text",
        vec![("id".into(), "empty-extra-note".into())],
        false,
    );
    let item_a = Html::view_element("Text", vec![("id".into(), "item-a".into())], false);
    let item_b = Html::view_element("Text", vec![("id".into(), "item-b".into())], false);

    let html = Empty::new("rich-empty", "No projects yet")
        .with_media(media)
        .with_description("Create your first project to get started.")
        .with_content(item_a)
        .with_content_items([item_b])
        .with_action("rich-action", "Create", "create_project")
        .with_extra(extra)
        .render();

    assert_eq!(attr(&html, "id"), Some("rich-empty"));
    assert_eq!(attr(&html, "align"), Some("center"));
    assert!(has_class(&html, "kit-empty"));
    assert!(!has_class(&html, "kit-empty-dashed"));
    assert!(!has_class(&html, "kit-empty-leading"));

    let header = find_by_id(&html, "rich-empty-header").expect("Header slot");
    assert_eq!(attr(header, "align"), Some("center"));
    assert!(has_class(header, "kit-empty-header"));
    assert_eq!(header.children.len(), 3);

    let icon_tile = find_by_id(header, "empty-tile").expect("Icon tile in header");
    assert_eq!(attr(icon_tile, "align"), Some("center"));
    assert!(has_class(icon_tile, "kit-empty-icon-tile"));
    let icon = find_by_id(icon_tile, "empty-icon").expect("Icon inside tile");
    assert_eq!(attr(icon, "source"), Some("/explorer-media/folder.svg"));
    assert_eq!(attr(icon, "width"), Some("16"));
    assert_eq!(attr(icon, "height"), Some("16"));
    assert!(has_class(icon, "kit-empty-tile-glyph"));

    let title = find_by_id(header, "rich-empty-title").expect("Title node");
    assert_eq!(text_of(title), "No projects yet");
    assert!(has_class(title, "kit-empty-title"));

    let desc = find_by_id(header, "rich-empty-description").expect("Description node");
    assert_eq!(text_of(desc), "Create your first project to get started.");
    assert!(has_class(desc, "kit-empty-description"));

    let content = find_by_id(&html, "rich-empty-content").expect("Content slot");
    assert_eq!(attr(content, "align"), Some("center"));
    assert!(has_class(content, "kit-empty-content"));
    assert_eq!(content.children.len(), 3);
    assert!(find_by_id(content, "item-a").is_some());
    assert!(find_by_id(content, "item-b").is_some());
    assert!(find_by_id(content, "rich-action").is_some());

    let extra_slot = find_by_id(&html, "rich-empty-extra").expect("Extra slot");
    assert_eq!(attr(extra_slot, "align"), Some("center"));
    assert!(has_class(extra_slot, "kit-empty-extra"));
    assert!(find_by_id(extra_slot, "empty-extra-note").is_some());
}

#[test]
fn empty_rich_mode_supports_dashed_leading_and_custom_slot_classes() {
    let html = Empty::new("constrained-empty", "No shared files")
        .with_description("Add files to share them with your team.")
        .with_dashed_border(true)
        .with_leading_aligned(true)
        .with_utility_classes("custom-root")
        .with_header_classes("custom-header")
        .with_title_classes("custom-title")
        .with_description_classes("custom-desc")
        .with_content_classes("custom-content")
        .with_extra_classes("custom-extra")
        .with_content(Html::view_element(
            "Text",
            vec![("id".into(), "constrained-body".into())],
            false,
        ))
        .with_extra(Html::view_element(
            "Text",
            vec![("id".into(), "constrained-extra".into())],
            false,
        ))
        .render();

    assert_eq!(attr(&html, "align"), Some("start"));
    assert!(has_class(&html, "kit-empty"));
    assert!(has_class(&html, "kit-empty-dashed"));
    assert!(has_class(&html, "kit-empty-leading"));
    assert!(has_class(&html, "custom-root"));

    let header = find_by_id(&html, "constrained-empty-header").expect("Header slot");
    assert_eq!(attr(header, "align"), Some("start"));
    assert!(has_class(header, "custom-header"));

    let title = find_by_id(&html, "constrained-empty-title").expect("Title node");
    assert!(has_class(title, "custom-title"));

    let desc = find_by_id(&html, "constrained-empty-description").expect("Description node");
    assert!(has_class(desc, "custom-desc"));

    let content = find_by_id(&html, "constrained-empty-content").expect("Content slot");
    assert_eq!(attr(content, "align"), Some("start"));
    assert!(has_class(content, "custom-content"));

    let extra = find_by_id(&html, "constrained-empty-extra").expect("Extra slot");
    assert_eq!(attr(extra, "align"), Some("start"));
    assert!(has_class(extra, "custom-extra"));
}

#[test]
fn empty_rich_mode_omits_optional_slots_and_handles_flag_resets() {
    let minimal = Empty::new("minimal-empty", "No recent activity")
        .with_description("New activity will appear here.")
        .with_dashed_border(false)
        .with_leading_aligned(true)
        .with_leading_aligned(false)
        .with_utility_classes("")
        .render();

    assert_eq!(attr(&minimal, "align"), Some("center"));
    assert!(has_class(&minimal, "kit-empty"));
    assert!(!has_class(&minimal, "kit-empty-dashed"));
    assert!(!has_class(&minimal, "kit-empty-leading"));
    assert!(find_by_id(&minimal, "minimal-empty-header").is_some());
    assert!(find_by_id(&minimal, "minimal-empty-title").is_some());
    assert!(find_by_id(&minimal, "minimal-empty-description").is_some());
    assert!(find_by_id(&minimal, "minimal-empty-content").is_none());
    assert!(find_by_id(&minimal, "minimal-empty-extra").is_none());
}
