//! Verify `InputGroup` composition, frames, sizes, addons, disabled, invalid, and directionality.

use foundation_ui::{
    components::{Button, InputGroup, TextInput, TextInputSize, Textarea},
    shared::{input_format::CLEAR_FIELD, phone_mask::SELECT_ALL_INPUT_CLASS},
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
    for child in &node.children {
        if let Some(found) = find_by_id(child, id) {
            return Some(found);
        }
    }
    None
}

#[test]
fn input_group_render_places_addons_clear_and_select_all_in_horizontal_row() {
    let field = TextInput::new("search-field", "Search").with_placeholder("Query...");
    let clear = Button::new("clear-btn", "Clear", "clear_action");
    let submit = Button::new("go-btn", "Go", "go_action");

    let html = InputGroup::new("search-group", field)
        .with_inline_start(InputGroup::addon_text("prefix-addon", "$"))
        .with_select_all("select-all-btn", "Select all")
        .with_clear_action(clear)
        .with_addon(submit)
        .with_inline_end(InputGroup::addon_text("suffix-addon", "USD"))
        .render("42.00", true);

    assert_eq!(attr(&html, "id"), Some("search-group"));
    assert_eq!(attr(&html, "axis"), Some("horizontal"));
    assert_eq!(html.children.len(), 6);

    let prefix = find_by_id(&html, "prefix-addon").expect("prefix addon");
    assert!(has_class(prefix, "input-group-addon-text"));

    let input = find_by_id(&html, "search-field").expect("inner text input");
    assert_eq!(attr(input, "value"), Some("42.00"));
    assert_ne!(attr(input, "enabled"), Some("false"));

    let select_all = find_by_id(&html, "select-all-btn").expect("select-all button");
    assert_eq!(attr(select_all, "value"), Some("search-field"));
    assert!(has_class(select_all, SELECT_ALL_INPUT_CLASS));
    assert!(has_class(select_all, "input-group-button"));

    let clear_btn = find_by_id(&html, "clear-btn").expect("clear button");
    assert_eq!(attr(clear_btn, "value"), Some("search-field"));
    assert!(has_class(clear_btn, CLEAR_FIELD));

    assert!(find_by_id(&html, "go-btn").is_some());
    assert!(find_by_id(&html, "suffix-addon").is_some());
}

#[test]
fn input_group_render_frame_applies_sizes_invalid_disabled_and_utility_classes() {
    for (size, expected_class) in [
        (TextInputSize::XSmall, "input-group-xsmall"),
        (TextInputSize::Small, "input-group-small"),
        (TextInputSize::Medium, "input-group-medium"),
        (TextInputSize::Large, "input-group-large"),
    ] {
        let field = TextInput::new("sized-input", "Sized");
        let html = InputGroup::new("sized-group", field)
            .with_size(size)
            .with_invalid(true)
            .with_utility_classes("custom-group-class")
            .render_frame("draft", false);

        assert_eq!(attr(&html, "id"), Some("sized-group"));
        assert!(has_class(&html, "input-group"));
        assert!(has_class(&html, expected_class));
        assert!(has_class(&html, "input-group-invalid"));
        assert!(has_class(&html, "input-group-disabled"));
        assert!(has_class(&html, "custom-group-class"));

        let row = &html.children[0];
        assert_eq!(attr(row, "axis"), Some("horizontal"));
        assert!(has_class(row, "input-group-row"));
        assert!(has_class(row, expected_class));

        let inner = find_by_id(&html, "sized-input").expect("inner input");
        assert!(has_class(inner, "input-group-control"));
        assert_eq!(attr(inner, "enabled"), Some("false"));
        if matches!(size, TextInputSize::XSmall) {
            assert!(has_class(inner, "input-group-xsmall"));
        }
    }
}

#[test]
fn input_group_render_frame_places_block_start_and_block_end_around_row() {
    let field = TextInput::new("amount-input", "Amount");
    let header = Html::view_element("Text", vec![("id".into(), "amount-header".into())], false);
    let footer = Html::view_element("Text", vec![("id".into(), "amount-footer".into())], false);

    let frame = InputGroup::new("amount-group", field)
        .with_block_start(header)
        .with_block_end(footer)
        .with_utility_classes("")
        .render_frame("10.00", true);

    assert!(has_class(&frame, "input-group"));
    assert!(has_class(&frame, "input-group-has-blocks"));
    assert_eq!(frame.children.len(), 3);

    assert_eq!(attr(&frame.children[0], "id"), Some("amount-header"));
    assert!(has_class(&frame.children[0], "input-group-block-start"));

    assert!(has_class(&frame.children[1], "input-group-row"));
    assert!(find_by_id(&frame.children[1], "amount-input").is_some());

    assert_eq!(attr(&frame.children[2], "id"), Some("amount-footer"));
    assert!(has_class(&frame.children[2], "input-group-block-end"));
}

#[test]
fn input_group_textarea_renders_multiline_row_and_icon_addon() {
    let editor = Textarea::new("notes-editor", "Notes").with_rows(4);
    let icon = InputGroup::addon_icon("notes-icon", "File", "/explorer-media/file.svg", 16);

    let frame = InputGroup::textarea("notes-group", editor)
        .with_block_start(icon)
        .with_block_end(InputGroup::addon_text("notes-count", "120 left"))
        .render_frame("Hello", true);

    assert!(has_class(&frame, "input-group"));
    assert!(has_class(&frame, "input-group-has-blocks"));

    let icon_node = find_by_id(&frame, "notes-icon").expect("icon addon");
    assert!(has_class(icon_node, "input-group-addon-icon"));
    assert_eq!(attr(icon_node, "source"), Some("/explorer-media/file.svg"));
    assert_eq!(attr(icon_node, "width"), Some("16"));
    assert_eq!(attr(icon_node, "height"), Some("16"));

    let row = &frame.children[1];
    assert!(has_class(row, "input-group-row"));
    assert!(has_class(row, "input-group-row-multiline"));

    let textarea = find_by_id(row, "notes-editor").expect("inner textarea");
    assert!(has_class(textarea, "input-group-control"));
    assert_eq!(attr(textarea, "value"), Some("Hello"));
    assert_ne!(attr(textarea, "enabled"), Some("false"));
}

#[test]
fn input_group_preserves_direction_neutral_frame_inside_ltr_and_rtl_containers() {
    for dir in ["ltr", "rtl"] {
        let rendered = InputGroup::new("dir-group", TextInput::new("dir-field", "Search"))
            .with_size(TextInputSize::Medium)
            .with_inline_start(InputGroup::addon_text("dir-prefix", "https://"))
            .render_frame("example.com", true);
        let mut container = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("container-{dir}").into()),
                ("dir".into(), dir.into()),
            ],
            false,
        );
        container.children.push(rendered);

        assert_eq!(attr(&container, "dir"), Some(dir));
        let frame = find_by_id(&container, "dir-group").expect("framed input group");
        assert_eq!(attr(frame, "dir"), None);
    }
}
