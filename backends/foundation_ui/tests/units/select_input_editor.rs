//! Unit tests for `Select`, `TextInput`, and `Editor` completion APIs.

use std::num::NonZeroU32;

use foundation_ui::components::{
    editor::{
        completion_binding_classes, completion_match_classes, completion_query,
        decoration_mark_class, filter_completions, folded_line_class, CompletionMatchMode,
        CompletionState,
    },
    pickers::{
        Select, SelectActions, SelectClearButton, SelectDismissButton, SelectGroup, SelectOption,
        SelectSize, SelectState,
    },
    TextInput, TextInputSize,
};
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

fn text_content(node: &Html) -> Option<&str> {
    node.children
        .iter()
        .find_map(|child| child.text.as_deref())
}

#[test]
fn select_renders_groups_search_clear_prefix_sizing_and_empty_state() {
    let grouped = Select::new(
        "select-country",
        "Please select",
        SelectActions::single("host:select"),
        Vec::new(),
    )
    .with_group(SelectGroup::new(
        "group-J",
        "J",
        vec![SelectOption::new("jp", "Japan").with_trigger_label("Japan (JP)")],
    ))
    .with_searchable(true)
    .with_size(SelectSize::Large)
    .with_trigger_width(280)
    .with_clear_trigger_width(248)
    .with_label_width(234)
    .with_menu_width(280)
    .with_results_panel(NonZeroU32::new(240).expect("Positive height"))
    .with_plain_trigger_when_selected(true)
    .with_clear_button(SelectClearButton::new(
        "select-clear-country",
        "Clear",
        "/explorer-media/close.svg",
    ))
    .with_dismiss_button(SelectDismissButton::new(
        "select-dismiss",
        "Close",
        "select-dismiss",
    ));

    let mut state = SelectState::with_selected("JP");
    let closed = grouped.render(&state, true);
    let trigger = find_by_id(&closed, "select-country-trigger").expect("Trigger rendered");
    assert_eq!(attr(trigger, "width"), Some("248"));
    assert_eq!(attr(trigger, "height"), Some("44"));
    assert_eq!(text_content(trigger), Some("Japan (JP)"));
    assert!(find_by_id(&closed, "select-clear-country").is_some());

    state.open();
    state.set_query("jap");
    let open = grouped.render(&state, true);
    assert!(find_by_id(&open, "select-country-query").is_some());
    assert_eq!(
        text_content(find_by_id(&open, "select-country-group-J-heading").expect("Heading")),
        Some("J")
    );
    assert_eq!(
        attr(
            find_by_id(&open, "select-country-jp").expect("Country radio"),
            "checked"
        ),
        Some("true")
    );
    assert!(find_by_id(&open, "select-dismiss").is_some());

    state.set_query("zzz");
    let empty = grouped.render(&state, true);
    assert_eq!(
        text_content(find_by_id(&empty, "select-country-empty").expect("Empty text")),
        Some("No Data")
    );

    state.clear();
    assert_eq!(state.selected(), None);
    assert!(!state.is_open());

    let prefixed = Select::new(
        "select-ui",
        "Please select",
        SelectActions::single("host:select"),
        vec![SelectOption::new("gpui", "GPUI")],
    )
    .with_title_prefix("UI: ")
    .with_max_title_chars(12)
    .with_option_width(400);
    let mut ui_state = SelectState::with_selected("gpui");
    ui_state.open();
    let ui_tree = prefixed.render(&ui_state, true);
    assert!(find_by_id(&ui_tree, "select-ui-query").is_none());
    assert_eq!(
        text_content(find_by_id(&ui_tree, "select-ui-trigger").expect("Trigger")),
        Some("UI: GPUI")
    );
    assert_eq!(
        attr(
            find_by_id(&ui_tree, "select-ui-gpui").expect("Option"),
            "width"
        ),
        Some("400")
    );
}

#[test]
fn text_input_supports_sizes_utility_classes_and_atomic_token_ranges() {
    let text = "Ask @Alice to review [Image 1]";
    let resolved =
        TextInput::resolve_atomic_ranges(text, &[("[Image 1]", "image:1"), ("@Alice", "person:alice")]);
    assert_eq!(
        resolved,
        vec![("person:alice", 4..10), ("image:1", 21..30)]
    );

    let overlapping = TextInput::resolve_atomic_ranges(
        "abcdef",
        &[("abcd", 1), ("bcde", 2), ("ef", 3), ("", 4)],
    );
    assert_eq!(overlapping, vec![(1, 0..4), (3, 4..6)]);

    let node = TextInput::new("tokens", "Tokens")
        .with_size(TextInputSize::Large)
        .with_utility_classes("custom-field")
        .with_atomic_ranges(resolved.iter().map(|(_, range)| range.clone()))
        .render(text);
    let classes = attr(&node, "class").expect("Classes present");
    assert!(classes.contains("custom-field"));
    assert!(classes.contains(TextInputSize::Large.class()));
    assert_eq!(
        TextInput::atomic_ranges(classes, text).collect::<Vec<_>>(),
        vec![4..10, 21..30]
    );
}

#[test]
fn editor_completion_matching_navigation_and_class_helpers_work() {
    assert_eq!(completion_query("let value = fi_2"), "fi_2");
    assert_eq!(completion_query("prefix "), "");

    let candidates = ["flag", "profile", "file_loader", "dialog_log"];
    let prefix = filter_completions(&candidates, "FL", CompletionMatchMode::Prefix);
    assert_eq!(prefix.len(), 1);
    assert_eq!(prefix[0].word, "flag");
    assert_eq!(prefix[0].match_classes(), "editor-match-0-2");

    let chars = filter_completions(&candidates, "fl", CompletionMatchMode::Characters);
    assert_eq!(
        chars.iter().map(|item| item.word).collect::<Vec<_>>(),
        vec!["flag", "profile", "file_loader"]
    );
    assert_eq!(
        completion_match_classes(&[0..1, 3..4]),
        "editor-match-0-1 editor-match-3-4"
    );

    let mut state = CompletionState::new();
    state.set_mode(CompletionMatchMode::Contains);
    let mut buffer = String::from("use log");
    let count = state.suggestions(&buffer, &candidates, true).len();
    assert_eq!(count, 1);
    assert!(state.move_down(2));
    assert_eq!(state.highlighted(), 1);
    assert!(state.move_up(2));
    assert_eq!(state.highlighted(), 0);
    assert!(!state.move_down(0));

    assert!(state.accept(&mut buffer, &candidates, "dialog_log", true));
    assert_eq!(buffer, "use dialog_log");
    assert!(state.is_dismissed());
    assert_eq!(state.suggestions(&buffer, &candidates, true), Vec::new());

    state.reset_on_edit();
    assert!(!state.is_dismissed());
    assert_eq!(folded_line_class(8), "editor-folded-line-8");
    assert_eq!(
        decoration_mark_class("color", &(2..7)).as_deref(),
        Some("editor-mark-color-2-7")
    );
    assert_eq!(decoration_mark_class("color", &(2..2)), None);
    assert_eq!(
        completion_binding_classes("up", "down", "accept", "dismiss"),
        "input-up-up input-down-down editor-accept-accept editor-dismiss-dismiss"
    );
}
