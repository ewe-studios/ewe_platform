//! Verify `Combobox` variants, filtering, selection, clear actions, groups, and popup states.

use core::num::NonZeroU32;

use foundation_ui::components::pickers::{
    ChoiceActions, ChoiceGroup, ChoiceOption, ChoicePicker, Combobox, ComboboxFooterAction,
    ComboboxGroup, ComboboxIcons, ComboboxOption, ComboboxSelectionMode, ComboboxState,
    ComboboxTriggerMode, DropdownMode, PickerPresentation,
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

fn has_class(node: &Html, expected: &str) -> bool {
    attr(node, "class").is_some_and(|classes| classes.split_whitespace().any(|c| c == expected))
}

fn text_content(node: &Html) -> Option<&str> {
    node.children.iter().find_map(|child| child.text.as_deref())
}

#[test]
fn combobox_single_select_search_clear_and_empty_state() {
    let picker = Combobox::new(
        "combo-default",
        "Default",
        "Select framework...",
        "host:combo",
        vec![
            ComboboxOption::new("Next.js"),
            ComboboxOption::new("SvelteKit"),
            ComboboxOption::new("Nuxt.js"),
            ComboboxOption::new("Remix"),
            ComboboxOption::new("Astro"),
        ],
    );
    let mut state = ComboboxState::new();

    // Verify closed trigger defaults and absent popup.
    let closed = picker.render(&state);
    assert_eq!(attr(&closed, "id"), Some("combo-default"));
    assert_eq!(attr(&closed, "expanded"), Some("false"));
    assert_eq!(attr(&closed, "enabled"), Some("true"));
    assert!(find_by_id(&closed, "combo-default-popup").is_none());
    assert_eq!(
        text_content(find_by_id(&closed, "combo-default-label").unwrap()),
        Some("Select framework...")
    );
    assert!(has_class(
        find_by_id(&closed, "combo-default-label").unwrap(),
        "kit-combo-muted"
    ));

    // Verify invalid actions when closed return false.
    assert!(!picker.apply(&mut state, "row-0"));
    assert!(!picker.apply(&mut state, "dismiss"));

    // Open popup and verify search bar omits clear button when query is empty.
    assert!(picker.apply(&mut state, "trigger"));
    assert!(state.is_open());
    assert!(!state.has_trigger_focus());
    let opened = picker.render(&state);
    assert_eq!(attr(&opened, "expanded"), Some("true"));
    assert!(has_class(
        find_by_id(&opened, "combo-default-trigger").unwrap(),
        "kit-combo-trigger-open"
    ));
    assert!(find_by_id(&opened, "combo-default-popup").is_some());
    assert!(find_by_id(&opened, "combo-default-query").is_some());
    assert!(find_by_id(&opened, "combo-default-query-clear").is_none());
    assert!(find_by_id(&opened, "combo-default-empty-icon").is_none());

    // Filter with mixed case and verify clear button appears.
    state.set_query("sVeLtE");
    assert_eq!(state.cursor(), 0);
    assert_eq!(picker.matching_indices(state.query()), vec![1]);
    let filtered = picker.render(&state);
    assert!(find_by_id(&filtered, "combo-default-query-clear").is_some());
    assert_eq!(
        text_content(find_by_id(&filtered, "combo-default-row-0-label").unwrap()),
        Some("SvelteKit")
    );
    assert!(find_by_id(&filtered, "combo-default-row-1").is_none());

    // Clear query via interaction suffix and restore all rows.
    assert!(picker.apply(&mut state, "query-clear"));
    assert_eq!(state.query(), "");
    assert_eq!(picker.matching_indices(state.query()), vec![0, 1, 2, 3, 4]);

    // Unmatched search renders empty state icon and keeps popup open on confirm.
    state.set_query("zzzz-no-match");
    assert!(picker.matching_indices(state.query()).is_empty());
    let empty = picker.render(&state);
    assert!(find_by_id(&empty, "combo-default-empty-icon").is_some());
    assert!(find_by_id(&empty, "combo-default-row-0").is_none());
    assert!(picker.apply(&mut state, "confirm"));
    assert!(state.is_open());

    // Filter again and confirm selection to close popup and restore trigger focus.
    state.set_query("astro");
    assert!(picker.apply(&mut state, "confirm"));
    assert!(!state.is_open());
    assert!(state.has_trigger_focus());
    assert_eq!(state.query(), "");
    assert_eq!(picker.selected_labels(&state), vec!["Astro"]);

    let selected = picker.render(&state);
    assert!(has_class(
        find_by_id(&selected, "combo-default-trigger").unwrap(),
        "focus-on-update"
    ));
    assert_eq!(
        text_content(find_by_id(&selected, "combo-default-label").unwrap()),
        Some("Astro")
    );

    // Silent dismissal closes without requesting trigger focus.
    assert!(picker.apply(&mut state, "trigger"));
    assert_eq!(state.cursor(), 4);
    state.dismiss_silently();
    assert!(!state.is_open());
    assert!(!state.has_trigger_focus());

    // Clear selection resets selected list and cursor.
    state.clear_selection();
    assert!(state.selected().is_empty());
    assert_eq!(state.cursor(), 0);
}

#[test]
fn combobox_multiple_maximum_and_pinned_policies() {
    let options = vec![
        ComboboxOption::new("React").with_pinned(true),
        ComboboxOption::new("Nextjs"),
        ComboboxOption::new("Angular"),
        ComboboxOption::new("Astro"),
    ];
    let picker = Combobox::new("combo-max", "Max", "Select...", "host:combo", options)
        .with_selection_mode(ComboboxSelectionMode::Multiple {
            max_selections: Some(2),
        });
    let mut state = ComboboxState::new();
    assert!(picker.apply(&mut state, "trigger"));

    // Pinned option 0 is checked and cannot be toggled.
    assert!(picker.is_option_checked(&state, 0));
    assert!(picker.is_option_disabled(&state, 0));
    assert!(!picker.choose(&mut state, 0));
    assert!(state.selected().is_empty());

    // Cursor navigation skips pinned row 0 and wraps across enabled rows.
    assert_eq!(state.cursor(), 0);
    assert!(picker.apply(&mut state, "down"));
    assert_eq!(state.cursor(), 1);
    assert!(picker.apply(&mut state, "up"));
    assert_eq!(state.cursor(), 3);

    // Selecting two options keeps popup open and disables remaining unselected items.
    assert!(picker.apply(&mut state, "row-1"));
    assert!(state.is_open());
    assert!(picker.apply(&mut state, "row-2"));
    assert_eq!(picker.selected_labels(&state), vec!["Nextjs", "Angular"]);
    assert!(picker.is_option_disabled(&state, 3));
    assert!(!picker.choose(&mut state, 3));

    // Deselecting one item frees a slot so option 3 becomes enabled again.
    assert!(picker.choose(&mut state, 2));
    assert!(!picker.is_option_disabled(&state, 3));
    assert!(picker.choose(&mut state, 3));
    assert_eq!(picker.selected_labels(&state), vec!["Nextjs", "Astro"]);

    // Out-of-bounds option index is disabled and cannot be chosen.
    assert!(picker.is_option_disabled(&state, 99));
    assert!(!picker.choose(&mut state, 99));
    assert!(!picker.apply(&mut state, "row-99"));
}

#[test]
fn combobox_groups_disabled_items_and_cursor_skipping() {
    let picker = Combobox::new(
        "combo-groups",
        "Food",
        "Select food...",
        "host:combo",
        vec![
            ComboboxOption::new("Apples").with_group(0),
            ComboboxOption::new("Bananas").with_group(0),
            ComboboxOption::new("Carrots").with_group(1),
            ComboboxOption::new("Broccoli")
                .with_group(1)
                .with_enabled(false),
            ComboboxOption::new("Spinach").with_group(1),
            ComboboxOption::new("Juice"),
        ],
    )
    .with_groups(vec![
        ComboboxGroup::new("Fruits"),
        ComboboxGroup::new("Vegetables"),
    ]);
    let mut state = ComboboxState::with_selected([0]);
    assert!(picker.apply(&mut state, "trigger"));

    // Group heading search matches all options in that group when no option matches.
    state.set_query("Vegetables");
    assert_eq!(picker.matching_indices(state.query()), vec![2, 3, 4]);
    let grouped = picker.render(&state);
    assert_eq!(
        text_content(find_by_id(&grouped, "combo-groups-heading-1").unwrap()),
        Some("Vegetables")
    );
    assert!(find_by_id(&grouped, "combo-groups-heading-0").is_none());

    // Disabled row carries disabled class and rejects selection.
    let disabled_row = find_by_id(&grouped, "combo-groups-row-1").unwrap();
    assert!(has_class(disabled_row, "kit-combo-row-disabled"));
    assert!(picker.apply(&mut state, "row-1"));
    assert_eq!(picker.selected_labels(&state), vec!["Apples"]);

    // Cursor navigation skips disabled row 1 (Broccoli) to land on row 2 (Spinach).
    assert_eq!(state.cursor(), 0);
    assert!(picker.apply(&mut state, "down"));
    assert_eq!(state.cursor(), 2);
    assert!(picker.apply(&mut state, "confirm"));
    assert!(!state.is_open());
    assert_eq!(picker.selected_labels(&state), vec!["Spinach"]);

    // Child matches win over group heading matches, and ungrouped items follow groups.
    state.clear_query();
    assert_eq!(picker.matching_indices("j"), vec![5]);
    assert_eq!(picker.matching_indices("a"), vec![0, 1, 2, 4]);
}

#[test]
fn combobox_trigger_modes_badges_overflow_count_and_custom_pill() {
    let options = vec![
        ComboboxOption::new("React"),
        ComboboxOption::new("Nextjs"),
        ComboboxOption::new("Angular"),
        ComboboxOption::new("VueJS"),
    ];

    // Badges mode renders removable chip, count summary, caret, and close action.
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
    let mut badge_state = ComboboxState::with_selected([0, 2]);
    let badge_view = badges.render(&badge_state);
    assert_eq!(
        text_content(find_by_id(&badge_view, "combo-badges-label").unwrap()),
        Some("React")
    );
    assert_eq!(
        text_content(find_by_id(&badge_view, "combo-badges-more").unwrap()),
        Some("+1")
    );
    assert!(find_by_id(&badge_view, "combo-badges-close").is_some());
    assert!(find_by_id(&badge_view, "combo-badges-caret").is_some());
    assert!(badges.apply(&mut badge_state, "close"));
    assert_eq!(badges.selected_labels(&badge_state), vec!["Angular"]);

    // Overflow mode renders up to max_visible chips, +N more chip, and no caret.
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
    .with_trigger_mode(ComboboxTriggerMode::Overflow { max_visible: 3 });
    let overflow_state = ComboboxState::with_selected([0, 1, 2, 3]);
    let overflow_view = overflow.render(&overflow_state);
    assert_eq!(
        text_content(find_by_id(&overflow_view, "combo-overflow-first").unwrap()),
        Some("React")
    );
    assert_eq!(
        text_content(find_by_id(&overflow_view, "combo-overflow-second").unwrap()),
        Some("Nextjs")
    );
    assert_eq!(
        text_content(find_by_id(&overflow_view, "combo-overflow-chip-2").unwrap()),
        Some("Angular")
    );
    assert_eq!(
        text_content(find_by_id(&overflow_view, "combo-overflow-more").unwrap()),
        Some("+1 more")
    );
    assert!(find_by_id(&overflow_view, "combo-overflow-caret").is_none());

    // Count mode renders circular count badge, noun, and 99+ cap above 99 items.
    let many_options: Vec<_> = (0..105)
        .map(|i| ComboboxOption::new(format!("Item {i}")))
        .collect();
    let count = Combobox::new(
        "combo-count",
        "Count",
        "Select...",
        "host:combo",
        many_options,
    )
    .with_trigger_mode(ComboboxTriggerMode::Count {
        noun: "frameworks selected".into(),
    });
    let small_count_view = count.render(&ComboboxState::with_selected([0, 1, 2]));
    assert_eq!(
        text_content(find_by_id(&small_count_view, "combo-count-number").unwrap()),
        Some("3")
    );
    assert_eq!(
        text_content(find_by_id(&small_count_view, "combo-count-label").unwrap()),
        Some("frameworks selected")
    );
    assert!(find_by_id(&small_count_view, "combo-count-caret").is_none());

    let capped_count_view = count.render(&ComboboxState::with_selected(0..100));
    assert_eq!(
        text_content(find_by_id(&capped_count_view, "combo-count-number").unwrap()),
        Some("99+")
    );

    // Custom trigger icon and pill styling switch when a selection exists.
    let custom = Combobox::new("combo-custom", "Custom", "Select...", "host:combo", options)
        .with_trigger_icon("/explorer-media/palette.svg")
        .with_pill_trigger(true);
    let custom_empty = custom.render(&ComboboxState::new());
    assert!(find_by_id(&custom_empty, "combo-custom-icon").is_some());
    assert!(has_class(
        find_by_id(&custom_empty, "combo-custom-label").unwrap(),
        "kit-combo-muted"
    ));
    let custom_selected = custom.render(&ComboboxState::with_selected([1]));
    assert!(has_class(
        find_by_id(&custom_selected, "combo-custom-label").unwrap(),
        "kit-combo-pill"
    ));
}

#[test]
fn combobox_icons_check_mark_rich_badge_footer_and_presentation() {
    let picker = Combobox::new(
        "combo-rich",
        "Rich",
        "Select...",
        "host:combo",
        vec![
            ComboboxOption::new("Next.js")
                .with_icon("/explorer-media/cpu.svg")
                .with_badge("Featured"),
            ComboboxOption::new("Healthcare").with_icon("/explorer-media/heart.svg"),
        ],
    )
    .with_option_icons(true)
    .with_selected_option_icon(true)
    .with_check_icon("/explorer-media/circle-check.svg")
    .with_footer(
        ComboboxFooterAction::new("add", "New entry").with_icon("/explorer-media/plus.svg"),
    )
    .with_icons(ComboboxIcons::from_root("/custom-icons/"))
    .with_popup_width("320")
    .with_filter_options(false)
    .with_action_state(true)
    .with_mode(DropdownMode::Native);

    assert_eq!(picker.presentation(), PickerPresentation::Native);

    let mut state = ComboboxState::with_selected([0]);
    state.open();
    state.set_query("unmatched");
    // Unfiltered mode preserves both options regardless of query.
    assert_eq!(picker.matching_indices(state.query()), vec![0, 1]);

    let view = picker.render(&state);
    assert!(has_class(&view, "native-picker"));
    assert!(has_class(&view, "native-dropdown"));
    assert!(find_by_id(&view, "combo-rich-icon").is_some());
    assert!(find_by_id(&view, "combo-rich-row-0-icon").is_some());
    assert!(find_by_id(&view, "combo-rich-row-0-mark").is_some());
    assert_eq!(
        text_content(find_by_id(&view, "combo-rich-row-0-badge").unwrap()),
        Some("Featured")
    );
    assert!(find_by_id(&view, "combo-rich-row-1-mark").is_none());
    assert!(find_by_id(&view, "combo-rich-row-1-badge").is_none());
    assert_eq!(
        text_content(find_by_id(&view, "combo-rich-add-label").unwrap()),
        Some("New entry")
    );

    // Disabled combobox reports enabled=false and never opens popup.
    let disabled_picker = picker.with_enabled(false);
    let disabled_view = disabled_picker.render(&state);
    assert_eq!(attr(&disabled_view, "enabled"), Some("false"));
    assert_eq!(attr(&disabled_view, "expanded"), Some("false"));
    assert!(find_by_id(&disabled_view, "combo-rich-popup").is_none());
}

#[test]
fn choice_picker_combobox_groups_filtering_and_empty_results() {
    let picker = ChoicePicker::combobox(
        "food-picker",
        "Choose a vegetable",
        ChoiceActions::new("toggle", "query", "select"),
        vec![],
    )
    .with_group(ChoiceGroup::new(
        "vegetables",
        "Vegetables",
        vec![
            ChoiceOption::new("carrot", "Carrot", true),
            ChoiceOption::new("broccoli", "Broccoli", false),
        ],
    ))
    .with_results_panel(NonZeroU32::new(96).unwrap(), "No vegetables found");

    let closed = picker.render(None, false, "", true);
    assert_eq!(attr(&closed, "expanded"), Some("false"));
    assert!(find_by_id(&closed, "food-picker-query").is_none());

    let filtered = picker.render(Some("carrot"), true, "bro", true);
    assert_eq!(attr(&filtered, "expanded"), Some("true"));
    assert!(find_by_id(&filtered, "food-picker-broccoli").is_some());
    assert!(find_by_id(&filtered, "food-picker-carrot").is_none());

    let empty = picker.render(None, true, "zzz", true);
    assert!(find_by_id(&empty, "food-picker-empty").is_some());
}
