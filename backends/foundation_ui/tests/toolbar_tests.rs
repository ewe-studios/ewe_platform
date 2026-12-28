//! Base contract tests for `Toolbar` (Story 24) and `ToolbarGroup` (Story 25) without a renderer.

#![cfg(feature = "components")]

use foundation_ui::components::{
    Button, Toggle, Toolbar, ToolbarButton, ToolbarCombobox, ToolbarComboboxState, ToolbarGroup,
    ToolbarOption, ToolbarSearch, ToolbarSelect, ToolbarSelectState, ToolbarSize, ToolbarToggle,
    ToolbarToggleGroupState,
};
use foundation_ui_traits::{AttrName, Html};

fn attr<'a>(node: &'a Html, key: &str) -> Option<&'a str> {
    let target = AttrName::from_name(key);
    node.attributes
        .iter()
        .find(|(name, _)| *name == target)
        .map(|(_, value)| value.as_ref())
}

fn find_by_id<'a>(node: &'a Html, id: &str) -> Option<&'a Html> {
    if attr(node, "id") == Some(id) {
        return Some(node);
    }
    node.children.iter().find_map(|child| find_by_id(child, id))
}

#[test]
fn toolbar_toggle_group_state_keeps_bold_and_italic_independent() {
    let mut state = ToolbarToggleGroupState::default();
    assert!(!state.is_pressed("toolbar-bold"));
    assert!(!state.is_pressed("toolbar-italic"));

    // Story 25 base scenario: activate Italic while Bold and Italic are clear.
    state.set("toolbar-italic", true);
    assert!(state.is_pressed("toolbar-italic"));
    assert!(!state.is_pressed("toolbar-bold"));

    // Story 25 gallery invariant: clear Bold while both are pressed -> Italic stays pressed.
    state.set("toolbar-bold", true);
    state.set("toolbar-bold", false);
    assert!(!state.is_pressed("toolbar-bold"));
    assert!(state.is_pressed("toolbar-italic"));
}

#[test]
fn toolbar_select_and_combobox_states_stay_independent() {
    let mut formatting = ToolbarToggleGroupState::default();
    let mut font = ToolbarSelectState::with_selected("inter");
    let mut order_status = ToolbarComboboxState::default();
    let statuses = vec![
        ToolbarOption::new("open", "Open"),
        ToolbarOption::new("in-progress", "In progress"),
        ToolbarOption::new("filled", "Filled"),
        ToolbarOption::new("cancelled", "Cancelled"),
    ];

    // Story 24 base scenario: activate Bold while Font stays selected.
    formatting.set("toolbar-bold", true);
    assert!(formatting.is_pressed("toolbar-bold"));
    assert_eq!(font.selected(), Some("inter"));

    // Select Georgia and close popup.
    assert!(font.set_open(true));
    font.choose("georgia");
    assert_eq!(font.selected(), Some("georgia"));
    assert!(!font.is_open());

    // Filter Order status by "fill" and confirm first match.
    order_status.set_open(true);
    order_status.set_query("fill");
    let matches: Vec<&str> = order_status
        .matching(&statuses)
        .into_iter()
        .map(ToolbarOption::label)
        .collect();
    assert_eq!(matches, vec!["Filled"]);
    assert!(order_status.confirm_first(&statuses));
    assert_eq!(order_status.selected(), Some("filled"));
    assert!(!order_status.is_open());
    assert_eq!(order_status.query(), "");
    assert_eq!(font.selected(), Some("georgia"));
}

#[test]
fn toolbar_group_keeps_independent_toggle_states_and_accessible_label() {
    let group = ToolbarGroup::new("toolbar-group-formatting", "Formatting")
        .with_toolbar_toggle(
            ToolbarToggle::new("toolbar-bold", "Bold", "B", "act").with_size(ToolbarSize::Medium),
            false,
            true,
        )
        .with_toolbar_toggle(
            ToolbarToggle::new("toolbar-italic", "Italic", "I", "act")
                .with_size(ToolbarSize::Medium),
            true,
            true,
        )
        .render();

    assert_eq!(attr(&group, "id"), Some("toolbar-group-formatting"));
    assert_eq!(attr(&group, "a11y_label"), Some("Formatting"));
    assert_eq!(find_by_id(&group, "toolbar-group-formatting-label"), None);

    let bold = find_by_id(&group, "toolbar-bold").expect("Bold toggle must exist");
    let italic = find_by_id(&group, "toolbar-italic").expect("Italic toggle must exist");
    assert_eq!(attr(bold, "a11y_label"), Some("Bold"));
    assert_eq!(attr(bold, "checked"), Some("false"));
    assert_eq!(
        bold.children.first().and_then(|c| c.text.as_deref()),
        Some("B")
    );
    assert_eq!(attr(italic, "a11y_label"), Some("Italic"));
    assert_eq!(attr(italic, "checked"), Some("true"));
    assert_eq!(
        italic.children.first().and_then(|c| c.text.as_deref()),
        Some("I")
    );
}

#[test]
fn toolbar_group_with_visible_label_renders_group_caption() {
    let toolbar = Toolbar::new("app-toolbar", "Application toolbar")
        .with_group(
            ToolbarGroup::new("group-document", "Document")
                .with_visible_label(true)
                .with_command(Button::new("cmd-new", "New", "act"), true),
        )
        .with_group(
            ToolbarGroup::new("group-history", "History")
                .with_visible_label(true)
                .with_command(Button::new("cmd-undo", "Undo", "act"), true),
        )
        .with_group(
            ToolbarGroup::new("group-formatting", "Formatting")
                .with_visible_label(true)
                .with_toggle(Toggle::new("cmd-bold", "Bold", "act").with_text("B"), true, true),
        )
        .render();

    for (id, expected) in [
        ("group-document-label", "Document"),
        ("group-history-label", "History"),
        ("group-formatting-label", "Formatting"),
    ] {
        let label = find_by_id(&toolbar, id).expect("Visible group label must exist");
        assert_eq!(
            label.children.first().and_then(|c| c.text.as_deref()),
            Some(expected)
        );
    }
}

#[test]
fn toolbar_renders_three_separators_and_mixed_controls_with_size_classes() {
    let bar = Toolbar::new("toolbar-default", "Default toolbar")
        .with_size(ToolbarSize::XSmall)
        .with_group(
            ToolbarGroup::new("toolbar-group-document", "Document")
                .with_toolbar_button(
                    ToolbarButton::new("toolbar-new", "New", "act")
                        .with_icon("/explorer-media/plus.svg")
                        .with_caption("New")
                        .with_size(ToolbarSize::XSmall),
                    true,
                )
                .with_toolbar_button(
                    ToolbarButton::new("toolbar-save", "Save", "act")
                        .with_icon("/explorer-media/save.svg")
                        .with_caption("Save")
                        .with_size(ToolbarSize::XSmall),
                    true,
                ),
        )
        .with_separator("toolbar-divider-1")
        .with_group(
            ToolbarGroup::new("toolbar-group-history", "History").with_toolbar_button(
                ToolbarButton::new("toolbar-undo", "Undo", "act")
                    .with_icon("/explorer-media/undo-2.svg")
                    .with_size(ToolbarSize::XSmall),
                true,
            ),
        )
        .with_separator("toolbar-divider-2")
        .with_item(
            ToolbarSearch::new("toolbar-search", "Search", "Search", "act")
                .with_size(ToolbarSize::XSmall)
                .render("AAPL", true),
        )
        .with_separator("toolbar-divider-3")
        .with_item(
            ToolbarSelect::new(
                "toolbar-font",
                "Font",
                "Font",
                "act",
                vec![ToolbarOption::new("inter", "Inter")],
            )
            .with_size(ToolbarSize::XSmall)
            .render(Some("inter"), false, true),
        )
        .with_item(
            ToolbarCombobox::new(
                "toolbar-order-status",
                "Order status",
                "act",
                vec![ToolbarOption::new("filled", "Filled")],
            )
            .with_size(ToolbarSize::XSmall)
            .render(None, true, "fill", true),
        )
        .with_spacer("toolbar-spacer")
        .render();

    assert_eq!(attr(&bar, "class"), Some("toolbar-bar toolbar-bar-xsmall"));
    let child_ids: Vec<Option<&str>> = bar.children.iter().map(|child| attr(child, "id")).collect();
    assert_eq!(
        child_ids,
        vec![
            Some("toolbar-group-document"),
            Some("toolbar-divider-1"),
            Some("toolbar-group-history"),
            Some("toolbar-divider-2"),
            Some("toolbar-search-box"),
            Some("toolbar-divider-3"),
            Some("toolbar-font"),
            Some("toolbar-order-status"),
            Some("toolbar-spacer"),
        ]
    );
    let order_label = find_by_id(&bar, "toolbar-order-status-label")
        .expect("Order status placeholder label must exist");
    assert_eq!(
        order_label.children.first().and_then(|c| c.text.as_deref()),
        Some("Order status")
    );
}
