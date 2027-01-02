//! Verify `CommandPalette` filtering, navigation, shortcuts, async search, modal rendering, and direction neutrality.

use foundation_ui::components::pickers::{
    CommandEventResult, CommandGroup, CommandIcons, CommandItem, CommandPalette, CommandQuote,
    CommandScroll, CommandState,
};
use foundation_ui_traits::{Html, HtmlText};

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

fn text_content(node: &Html) -> String {
    let mut out = String::new();
    if let Some(text) = &node.text {
        out.push_str(text.as_ref());
    }
    for child in &node.children {
        out.push_str(&text_content(child));
    }
    out
}

fn sample_palette() -> CommandPalette {
    CommandPalette::new(
        "cmd-sample",
        "command_action",
        vec![
            CommandItem::new("Calendar")
                .with_icon("/explorer-media/calendar.svg")
                .with_group(0),
            CommandItem::new("Search Emoji")
                .with_icon("/explorer-media/search.svg")
                .with_aliases(["smile", "icon"])
                .with_checked(true)
                .with_group(0),
            CommandItem::new("Calculator")
                .with_icon("/explorer-media/frame.svg")
                .with_enabled(false)
                .with_group(0),
            CommandItem::new("Profile")
                .with_icon("/explorer-media/user.svg")
                .with_shortcut("p")
                .with_group(1),
            CommandItem::new("Settings")
                .with_icon("/explorer-media/settings.svg")
                .with_shortcut("s")
                .with_group(1),
        ],
    )
    .with_groups(vec![
        CommandGroup::new("Suggestions"),
        CommandGroup::new("Settings"),
    ])
    .with_icons(CommandIcons::from_root("/assets"))
}

#[test]
fn command_palette_renders_search_groups_icons_checks_and_shortcuts() {
    let palette = sample_palette();
    let state = CommandState::new();
    let tree = palette.render_palette(&state, false, true);

    assert_eq!(attr(&tree, "id"), Some("cmd-sample-palette"));
    assert!(has_class(&tree, "command-palette"));

    let query = find_by_id(&tree, "cmd-sample-query").expect("search input");
    assert!(has_class(query, "command-query"));
    assert!(has_class(query, "focus-on-update"));

    let g0 = find_by_id(&tree, "cmd-sample-group-0").expect("Suggestions heading");
    assert_eq!(text_content(g0), "Suggestions");
    let g1 = find_by_id(&tree, "cmd-sample-group-1").expect("Settings heading");
    assert_eq!(text_content(g1), "Settings");
    assert!(find_by_id(&tree, "cmd-sample-group-sep-1").is_some());

    let row0 = find_by_id(&tree, "cmd-sample-row-0").expect("Calendar row");
    assert!(has_class(row0, "kit-combo-highlight"));
    assert!(find_by_id(&tree, "cmd-sample-row-1-check").is_some());

    let disabled_row = find_by_id(&tree, "cmd-sample-row-2").expect("Calculator row");
    assert_eq!(attr(disabled_row, "enabled"), Some("false"));
    let disabled_label = find_by_id(&tree, "cmd-sample-row-2-label").expect("Calculator label");
    assert!(has_class(disabled_label, "kit-combo-muted"));

    let profile_hint = find_by_id(&tree, "cmd-sample-row-3-hint").expect("Profile shortcut hint");
    assert!(text_content(profile_hint).contains('P'));
}

#[test]
fn command_palette_filters_by_label_and_alias_and_skips_disabled_rows() {
    let palette = sample_palette();
    let mut state = CommandState::new();

    assert_eq!(palette.matching_indices(&state), vec![0, 1, 2, 3, 4]);
    assert_eq!(state.cursor(), 0);

    // Move down: 0 -> 1 -> 3 (skips disabled index 2) -> 4 -> wraps to 0.
    assert_eq!(
        palette.apply(&mut state, "down", ""),
        CommandEventResult::Updated
    );
    assert_eq!(state.cursor(), 1);
    assert_eq!(
        palette.apply(&mut state, "down", ""),
        CommandEventResult::Updated
    );
    assert_eq!(state.cursor(), 3);
    assert_eq!(
        palette.apply(&mut state, "up", ""),
        CommandEventResult::Updated
    );
    assert_eq!(state.cursor(), 1);

    // Alias filtering matches Search Emoji via "smile".
    assert_eq!(
        palette.apply(&mut state, "query", "SMILE"),
        CommandEventResult::Updated
    );
    assert_eq!(palette.matching_indices(&state), vec![1]);
    assert_eq!(state.cursor(), 1);

    // Confirming active row succeeds; disabled row does not confirm.
    assert_eq!(
        palette.apply(&mut state, "confirm", ""),
        CommandEventResult::Confirmed(1)
    );
    assert_eq!(
        palette.apply(&mut state, "row-2", ""),
        CommandEventResult::Updated
    );
    assert_eq!(
        palette.apply(&mut state, "unknown", ""),
        CommandEventResult::Ignored
    );
}

#[test]
fn command_palette_empty_state_and_modal_hints_render() {
    let palette = sample_palette()
        .with_dialog_header("Commands")
        .with_modal_title("Commands")
        .with_hints(true)
        .with_dismissible(true)
        .with_empty_icon(true)
        .with_empty_label("Nothing matched.");

    let mut state = CommandState::new();
    let _ = palette.apply(&mut state, "query", "zzzzzz");
    assert_eq!(palette.matching_indices(&state), Vec::<usize>::new());

    let modal = palette.render_modal(&state, true);
    assert_eq!(attr(&modal, "id"), Some("cmd-sample-modal"));
    assert!(has_class(&modal, "command-dialog"));
    assert!(has_class(&modal, "sheet-overlay-closable"));

    let count = find_by_id(&modal, "cmd-sample-count").expect("match count");
    assert_eq!(text_content(count), "0 matches");
    let empty = find_by_id(&modal, "cmd-sample-empty").expect("empty text");
    assert_eq!(text_content(empty), "Nothing matched.");
    assert!(find_by_id(&modal, "cmd-sample-empty-icon").is_some());
    assert!(find_by_id(&modal, "cmd-sample-hints").is_some());

    assert_eq!(
        palette.apply(&mut state, "dismiss", ""),
        CommandEventResult::Dismissed
    );

    let trigger = palette.render_trigger("Open Menu", "command-open", true);
    assert_eq!(attr(&trigger, "id"), Some("cmd-sample-trigger"));
    assert!(has_class(&trigger, "command-open"));
    assert!(has_class(&trigger, "focus-on-update"));
}

#[test]
fn command_palette_async_quote_search_and_detail_layouts() {
    let stocks = CommandPalette::new(
        "cmd-stock",
        "stock_action",
        vec![
            CommandItem::new("AAPL.US")
                .with_group(0)
                .with_quote(CommandQuote::new(
                    "AAPL.US",
                    "Apple Inc.",
                    "228.52",
                    "+1.24%",
                )),
            CommandItem::new("NVDA.US")
                .with_group(0)
                .with_quote(CommandQuote::new(
                    "NVDA.US",
                    "NVIDIA Corporation",
                    "134.81",
                    "-0.62%",
                )),
            CommandItem::new("Expanded row")
                .with_detail(Some(HtmlText::from("Secondary detail")))
                .with_row_class("command-expanded"),
        ],
    )
    .with_groups(vec![CommandGroup::new("Popular")])
    .with_groups_when_querying(false)
    .with_empty_query_limit(Some(2))
    .with_async_search(true)
    .with_pending_delay_ms(250)
    .with_scroll(CommandScroll::new("command-scroll").with_id("cmd-stock-list"));

    let mut state = CommandState::new();
    assert_eq!(stocks.matching_indices(&state), vec![0, 1]);

    // Typing enters pending state with spinner and delay trigger.
    assert_eq!(
        stocks.apply(&mut state, "query", "nvidia"),
        CommandEventResult::Updated
    );
    assert!(state.is_pending());
    assert_eq!(stocks.matching_indices(&state), Vec::<usize>::new());
    let pending_tree = stocks.render_palette(&state, true, true);
    assert!(find_by_id(&pending_tree, "cmd-stock-loading").is_some());
    assert!(find_by_id(&pending_tree, "cmd-stock-delay").is_some());

    // Resolving pending state reveals matching quote row without group heading.
    assert_eq!(
        stocks.apply(&mut state, "resolve", ""),
        CommandEventResult::Updated
    );
    assert!(!state.is_pending());
    assert_eq!(stocks.matching_indices(&state), vec![1]);
    let resolved_tree = stocks.render_palette(&state, true, true);
    assert!(find_by_id(&resolved_tree, "cmd-stock-group-0").is_none());
    let symbol = find_by_id(&resolved_tree, "cmd-stock-row-1-symbol").expect("symbol");
    assert_eq!(text_content(symbol), "NVDA.US");
    let change = find_by_id(&resolved_tree, "cmd-stock-row-1-change").expect("change");
    assert!(has_class(change, "command-loss"));
    assert!(find_by_id(&resolved_tree, "cmd-stock-list").is_some());

    // Detail layout renders primary label, detail text, and custom row class.
    let _ = stocks.apply(&mut state, "query", "expanded");
    let _ = stocks.apply(&mut state, "resolve", "");
    let detail_tree = stocks.render_palette(&state, false, false);
    let detail_row = find_by_id(&detail_tree, "cmd-stock-row-2").expect("detail row");
    assert!(has_class(detail_row, "command-expanded"));
    let detail_text = find_by_id(&detail_tree, "cmd-stock-row-2-detail").expect("detail text");
    assert_eq!(text_content(detail_text), "Secondary detail");
}

#[test]
fn command_palette_preserves_direction_neutral_element_inside_ltr_and_rtl_containers() {
    let palette = CommandPalette::new(
        "cmd-quick",
        "quick_action",
        vec![CommandItem::new("New File"), CommandItem::new("Duplicate")],
    )
    .with_search(false);
    let state = CommandState::new();

    for dir in ["ltr", "rtl"] {
        let rendered = palette.render_palette(&state, false, false);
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
        let root = find_by_id(&container, "cmd-quick-palette").expect("command palette");
        assert_eq!(attr(root, "dir"), None);
        assert!(find_by_id(root, "cmd-quick-query").is_none());
    }
}
