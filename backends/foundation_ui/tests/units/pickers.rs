//! Unit tests for `Combobox` and `CommandPalette` state and rendering APIs.

use foundation_ui::components::pickers::{
    Combobox, ComboboxFooterAction, ComboboxGroup, ComboboxOption, ComboboxSelectionMode,
    ComboboxState, ComboboxTriggerMode, CommandEventResult, CommandGroup, CommandItem,
    CommandPalette, CommandQuote, CommandScroll, CommandState,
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
fn combobox_single_select_filtering_navigation_and_popup_rendering() {
    let picker = Combobox::new(
        "combo-fw",
        "Frameworks",
        "Select framework...",
        "host:combo",
        vec![
            ComboboxOption::new("Next.js"),
            ComboboxOption::new("SvelteKit"),
            ComboboxOption::new("Astro"),
        ],
    );
    let mut state = ComboboxState::new();

    let closed = picker.render(&state);
    assert_eq!(attr(&closed, "id"), Some("combo-fw"));
    assert_eq!(attr(&closed, "expanded"), Some("false"));
    assert!(find_by_id(&closed, "combo-fw-popup").is_none());

    assert!(picker.apply(&mut state, "trigger"));
    assert!(state.is_open());
    state.set_query("sVeLtE");
    assert_eq!(picker.matching_indices(state.query()), vec![1]);

    let open = picker.render(&state);
    assert_eq!(attr(&open, "expanded"), Some("true"));
    assert!(find_by_id(&open, "combo-fw-popup").is_some());
    assert!(find_by_id(&open, "combo-fw-query-clear").is_some());
    let row = find_by_id(&open, "combo-fw-row-0").expect("Filtered row 0 exists");
    assert_eq!(attr(row, "checked"), Some("false"));
    assert_eq!(
        text_content(find_by_id(&open, "combo-fw-row-0-label").unwrap()),
        Some("SvelteKit")
    );

    assert!(picker.apply(&mut state, "confirm"));
    assert!(!state.is_open());
    assert!(state.has_trigger_focus());
    assert_eq!(picker.selected_labels(&state), vec!["SvelteKit"]);

    assert!(picker.apply(&mut state, "trigger"));
    state.set_query("astro");
    assert!(picker.apply(&mut state, "dismiss"));
    assert!(!state.is_open());
    assert_eq!(picker.selected_labels(&state), vec!["SvelteKit"]);
}

#[test]
fn combobox_grouped_search_and_disabled_items() {
    let picker = Combobox::new(
        "combo-food",
        "Food",
        "Select food...",
        "host:combo",
        vec![
            ComboboxOption::new("Apples").with_group(0),
            ComboboxOption::new("Carrots").with_group(1),
            ComboboxOption::new("Broccoli").with_group(1).with_enabled(false),
            ComboboxOption::new("Tea").with_group(2),
        ],
    )
    .with_groups(vec![
        ComboboxGroup::new("Fruits"),
        ComboboxGroup::new("Vegetables"),
        ComboboxGroup::new("Beverages"),
    ]);
    let mut state = ComboboxState::with_selected([0]);
    assert!(picker.apply(&mut state, "trigger"));

    state.set_query("Vegetables");
    assert_eq!(picker.matching_indices(state.query()), vec![1, 2]);
    let group_view = picker.render(&state);
    assert_eq!(
        text_content(find_by_id(&group_view, "combo-food-heading-1").unwrap()),
        Some("Vegetables")
    );
    assert!(picker.apply(&mut state, "row-1"));
    assert_eq!(state.selected(), &[0]);

    state.set_query("Tea");
    assert_eq!(picker.matching_indices(state.query()), vec![3]);
    assert!(picker.apply(&mut state, "row-0"));
    assert_eq!(state.selected(), &[3]);
}

#[test]
fn combobox_badges_overflow_count_pinned_and_maximum_limits() {
    let options = vec![
        ComboboxOption::new("React").with_pinned(true),
        ComboboxOption::new("Nextjs"),
        ComboboxOption::new("Angular"),
        ComboboxOption::new("Astro").with_badge("Featured"),
    ];

    let badges = Combobox::new(
        "combo-badges",
        "Badges",
        "Select...",
        "host:combo",
        options.clone(),
    )
    .with_selection_mode(ComboboxSelectionMode::Multiple {
        max_selections: None,
    })
    .with_trigger_mode(ComboboxTriggerMode::Badges);
    let mut badge_state = ComboboxState::with_selected([1, 2]);
    let rendered_badges = badges.render(&badge_state);
    assert_eq!(
        text_content(find_by_id(&rendered_badges, "combo-badges-label").unwrap()),
        Some("Nextjs")
    );
    assert_eq!(
        text_content(find_by_id(&rendered_badges, "combo-badges-more").unwrap()),
        Some("+1")
    );
    assert!(find_by_id(&rendered_badges, "combo-badges-caret").is_some());
    assert!(badges.apply(&mut badge_state, "close"));
    assert_eq!(badge_state.selected(), &[2]);

    let overflow = Combobox::new(
        "combo-overflow",
        "Overflow",
        "Select...",
        "host:combo",
        options.clone(),
    )
    .with_selection_mode(ComboboxSelectionMode::Multiple {
        max_selections: None,
    })
    .with_trigger_mode(ComboboxTriggerMode::Overflow { max_visible: 2 });
    let overflow_state = ComboboxState::with_selected([0, 1, 2, 3]);
    let rendered_overflow = overflow.render(&overflow_state);
    assert_eq!(
        text_content(find_by_id(&rendered_overflow, "combo-overflow-first").unwrap()),
        Some("React")
    );
    assert_eq!(
        text_content(find_by_id(&rendered_overflow, "combo-overflow-second").unwrap()),
        Some("Nextjs")
    );
    assert_eq!(
        text_content(find_by_id(&rendered_overflow, "combo-overflow-more").unwrap()),
        Some("+2 more")
    );
    assert!(find_by_id(&rendered_overflow, "combo-overflow-caret").is_none());

    let count = Combobox::new(
        "combo-count",
        "Count",
        "Select...",
        "host:combo",
        options.clone(),
    )
    .with_trigger_mode(ComboboxTriggerMode::Count {
        noun: "frameworks selected".into(),
    });
    let rendered_count = count.render(&overflow_state);
    assert_eq!(
        text_content(find_by_id(&rendered_count, "combo-count-number").unwrap()),
        Some("4")
    );
    assert!(find_by_id(&rendered_count, "combo-count-caret").is_none());

    let max_picker = Combobox::new("combo-max", "Max", "Select...", "host:combo", options)
        .with_selection_mode(ComboboxSelectionMode::Multiple {
            max_selections: Some(2),
        })
        .with_filter_options(false)
        .with_footer(ComboboxFooterAction::new("add", "Add item"));
    let mut max_state = ComboboxState::with_selected([1, 2]);
    assert!(max_picker.apply(&mut max_state, "trigger"));
    assert!(max_picker.is_option_checked(&max_state, 0));
    assert!(max_picker.is_option_disabled(&max_state, 0));
    assert!(max_picker.is_option_disabled(&max_state, 3));
    assert!(!max_picker.choose(&mut max_state, 3));
    assert!(max_picker.choose(&mut max_state, 2));
    assert!(!max_picker.is_option_disabled(&max_state, 3));
    assert!(max_picker.choose(&mut max_state, 3));

    max_state.set_query("unmatched");
    assert_eq!(max_picker.matching_indices(max_state.query()).len(), 4);
    let rendered_max = max_picker.render(&max_state);
    assert!(find_by_id(&rendered_max, "combo-max-add").is_some());
    assert_eq!(
        text_content(find_by_id(&rendered_max, "combo-max-row-3-badge").unwrap()),
        Some("Featured")
    );
}

#[test]
fn command_palette_filtering_groups_shortcuts_and_cursor_navigation() {
    let palette = CommandPalette::new(
        "cmd-main",
        "host:cmd",
        vec![
            CommandItem::new("Calendar").with_group(0),
            CommandItem::new("Search Emoji")
                .with_aliases(["smile", "icon"])
                .with_group(0)
                .with_checked(true),
            CommandItem::new("Calculator")
                .with_group(0)
                .with_enabled(false),
            CommandItem::new("Settings")
                .with_group(1)
                .with_shortcut("s"),
            CommandItem::new("Delete")
                .with_group(1)
                .with_shortcut("backspace"),
        ],
    )
    .with_groups(vec![
        CommandGroup::new("Suggestions"),
        CommandGroup::new("Settings"),
    ]);

    let mut state = CommandState::new();
    let idle = palette.render_palette(&state, false, true);
    let query_classes = attr(find_by_id(&idle, "cmd-main-query").unwrap(), "class").unwrap();
    assert!(query_classes.contains("shortcut-mod-s-cmd-main-row-3"));
    assert!(query_classes.contains("shortcut-backspace-cmd-main-row-4"));
    assert!(find_by_id(&idle, "cmd-main-row-1-check").is_some());
    let shortcut = find_by_id(&idle, "cmd-main-row-3-hint").unwrap();
    assert_eq!(attr(shortcut, "class"), Some("kbd kbd-plain command-key"));

    assert_eq!(
        palette.apply(&mut state, "query", "smile"),
        CommandEventResult::Updated
    );
    assert_eq!(state.cursor(), 1);
    assert_eq!(palette.matching_indices(&state), vec![1]);

    let filtered = palette.render_palette(&state, false, true);
    assert!(find_by_id(&filtered, "cmd-main-row-1").is_some());
    assert!(find_by_id(&filtered, "cmd-main-row-0").is_none());

    assert_eq!(
        palette.apply(&mut state, "confirm", ""),
        CommandEventResult::Confirmed(1)
    );
    assert_eq!(
        palette.apply(&mut state, "query", ""),
        CommandEventResult::Updated
    );
    assert_eq!(state.cursor(), 0);
    palette.navigate(&mut state, true);
    assert_eq!(state.cursor(), 1);
    palette.navigate(&mut state, true);
    assert_eq!(state.cursor(), 3);
    assert_eq!(
        palette.apply(&mut state, "row-2", ""),
        CommandEventResult::Updated
    );
}

#[test]
fn command_palette_dialog_quotes_and_async_pending_state() {
    let palette = CommandPalette::new(
        "cmd-stock",
        "host:cmd",
        vec![
            CommandItem::new("AAPL.US")
                .with_group(0)
                .with_quote(CommandQuote::new("AAPL.US", "Apple Inc.", "228.52", "+1.24%")),
            CommandItem::new("NVDA.US")
                .with_group(0)
                .with_quote(CommandQuote::new("NVDA.US", "NVIDIA Corp", "134.81", "-0.62%")),
            CommandItem::new("TSLA.US")
                .with_group(0)
                .with_quote(CommandQuote::new("TSLA.US", "Tesla, Inc.", "251.44", "+3.18%")),
        ],
    )
    .with_groups(vec![CommandGroup::new("Popular")])
    .with_dialog_header("Stocks")
    .with_modal_title("Search Stocks")
    .with_hints(true)
    .with_dismissible(true)
    .with_empty_icon(true)
    .with_empty_label("No stock found.")
    .with_groups_when_querying(false)
    .with_empty_query_limit(Some(2))
    .with_async_search(true)
    .with_scroll(CommandScroll::new("command-quotes").with_id("cmd-stock-list"));

    let mut state = CommandState::new();
    let initial = palette.render_modal(&state, true);
    let modal = find_by_id(&initial, "cmd-stock-modal").unwrap();
    assert!(
        attr(modal, "class")
            .unwrap()
            .contains("sheet-overlay-closable")
    );
    assert_eq!(
        find_by_id(&initial, "cmd-stock-dismiss")
            .unwrap()
            .tag
            .as_ref()
            .and_then(|tag| tag.name()),
        Some("CancelButton")
    );
    assert_eq!(
        text_content(find_by_id(&initial, "cmd-stock-count").unwrap()),
        Some("2 matches")
    );
    assert!(find_by_id(&initial, "cmd-stock-hints").is_some());
    assert_eq!(
        attr(find_by_id(&initial, "cmd-stock-hint-up").unwrap(), "class"),
        Some("kbd kbd-plain command-key")
    );
    assert!(find_by_id(&initial, "cmd-stock-group-0").is_some());
    assert!(find_by_id(&initial, "cmd-stock-row-2").is_none());

    assert_eq!(
        palette.apply(&mut state, "query", "tesla"),
        CommandEventResult::Updated
    );
    assert!(state.is_pending());
    let loading = palette.render_palette(&state, true, true);
    assert!(find_by_id(&loading, "cmd-stock-loading").is_some());
    assert!(find_by_id(&loading, "cmd-stock-resolve").is_some());

    assert_eq!(
        palette.apply(&mut state, "resolve", ""),
        CommandEventResult::Updated
    );
    assert!(!state.is_pending());
    let resolved = palette.render_palette(&state, true, true);
    assert!(find_by_id(&resolved, "cmd-stock-group-0").is_none());
    assert_eq!(
        text_content(find_by_id(&resolved, "cmd-stock-row-2-symbol").unwrap()),
        Some("TSLA.US")
    );
    assert_eq!(
        attr(find_by_id(&resolved, "cmd-stock-row-2-change").unwrap(), "class"),
        Some("command-gain")
    );

    assert_eq!(
        palette.apply(&mut state, "query", "zzz"),
        CommandEventResult::Updated
    );
    let _ = palette.apply(&mut state, "resolve", "");
    let empty = palette.render_palette(&state, true, true);
    assert!(find_by_id(&empty, "cmd-stock-empty-icon").is_some());
    assert_eq!(
        text_content(find_by_id(&empty, "cmd-stock-empty").unwrap()),
        Some("No stock found.")
    );
    assert_eq!(
        palette.apply(&mut state, "dismiss", ""),
        CommandEventResult::Dismissed
    );
}
