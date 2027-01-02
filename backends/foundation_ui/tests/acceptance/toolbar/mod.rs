//! Verify `Toolbar`, `ToolbarGroup`, `ToolbarSize`, and toolbar controls without a renderer.

use foundation_ui::components::{
    Button, Toggle, Toolbar, ToolbarButton, ToolbarCombobox, ToolbarComboboxState, ToolbarGroup,
    ToolbarOption, ToolbarSearch, ToolbarSelect, ToolbarSelectState, ToolbarSize, ToolbarToggle,
    ToolbarToggleGroupState,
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
    node.children.iter().find_map(|child| find_by_id(child, id))
}

#[test]
fn toolbar_size_labels_classes_and_icon_sizes_cover_all_densities() {
    assert_eq!(ToolbarSize::default(), ToolbarSize::Medium);
    let cases = [
        (
            ToolbarSize::XSmall,
            "XSmall",
            "toolbar-bar-xsmall",
            "toolbar-item-xsmall",
            12,
        ),
        (
            ToolbarSize::Small,
            "Small",
            "toolbar-bar-small",
            "toolbar-item-small",
            14,
        ),
        (
            ToolbarSize::Medium,
            "Medium",
            "toolbar-bar-medium",
            "toolbar-item-medium",
            16,
        ),
    ];
    for (size, label, bar_class, item_class, icon_size) in cases {
        assert_eq!(size.label(), label);
        assert_eq!(size.bar_class(), bar_class);
        assert_eq!(size.item_class(), item_class);
        assert_eq!(size.icon_size(), icon_size);
    }
}

#[test]
fn toolbar_toggle_group_state_manages_independent_pressed_toggles() {
    let mut state = ToolbarToggleGroupState::with_pressed(["bold", "bold"]);
    assert!(state.is_pressed("bold"));
    assert!(!state.is_pressed("italic"));
    assert!(!state.is_pressed("underline"));

    state.toggle("italic");
    assert!(state.is_pressed("bold"));
    assert!(state.is_pressed("italic"));

    state.toggle("bold");
    assert!(!state.is_pressed("bold"));
    assert!(state.is_pressed("italic"));

    state.set("underline", true);
    state.set("italic", false);
    assert!(!state.is_pressed("italic"));
    assert!(state.is_pressed("underline"));
}

#[test]
fn toolbar_select_state_handles_open_choose_and_close() {
    let mut state = ToolbarSelectState::with_selected("inter");
    assert_eq!(state.selected(), Some("inter"));
    assert!(!state.is_open());

    assert!(state.set_open(true));
    assert!(state.is_open());
    state.close();
    assert!(!state.is_open());
    assert_eq!(state.selected(), Some("inter"));

    assert!(state.set_open(true));
    state.choose("georgia");
    assert_eq!(state.selected(), Some("georgia"));
    assert!(!state.is_open());
}

#[test]
fn toolbar_combobox_state_filters_case_insensitively_and_confirms_first_match() {
    let options = vec![
        ToolbarOption::new("open", "Open"),
        ToolbarOption::new("in-progress", "In progress"),
        ToolbarOption::new("filled", "Filled"),
        ToolbarOption::new("cancelled", "Cancelled"),
    ];
    let mut state = ToolbarComboboxState::default();
    assert_eq!(state.selected(), None);
    assert!(!state.is_open());
    assert_eq!(state.query(), "");

    state.set_open(true);
    assert!(state.is_open());
    state.set_query("PRO");
    assert_eq!(state.query(), "PRO");
    let matched: Vec<&str> = state
        .matching(&options)
        .into_iter()
        .map(ToolbarOption::value)
        .collect();
    assert_eq!(matched, vec!["in-progress"]);

    assert!(state.confirm_first(&options));
    assert_eq!(state.selected(), Some("in-progress"));
    assert!(!state.is_open());
    assert_eq!(state.query(), "");

    state.set_open(true);
    state.set_query("no-such-status");
    assert!(!state.confirm_first(&options));
    assert_eq!(state.selected(), Some("in-progress"));
    state.close();
    assert!(!state.is_open());
    assert_eq!(state.query(), "");
}

#[test]
fn toolbar_button_and_toggle_render_enabled_disabled_caption_and_action_state() {
    let captioned = ToolbarButton::new("cmd-save", "Save", "toolbar_act")
        .with_icon("/explorer-media/save.svg")
        .with_caption("Save")
        .with_size(ToolbarSize::Small)
        .with_action_state(true)
        .render(true);
    let save_btn = find_by_id(&captioned, "cmd-save").expect("save button");
    assert!(has_class(save_btn, "toolbar-cmd"));
    assert!(has_class(save_btn, "toolbar-item-small"));
    assert!(!has_class(save_btn, "toolbar-cmd-disabled"));
    assert!(find_by_id(&captioned, "cmd-save-icon").is_some());
    assert!(find_by_id(&captioned, "cmd-save-label").is_some());

    let disabled_icon = ToolbarButton::new("cmd-undo", "Undo", "toolbar_act")
        .with_icon("/explorer-media/undo-2.svg")
        .with_size(ToolbarSize::XSmall)
        .render(false);
    let undo_btn = find_by_id(&disabled_icon, "cmd-undo").expect("undo button");
    assert!(has_class(undo_btn, "toolbar-icon-btn"));
    assert!(has_class(undo_btn, "toolbar-item-xsmall"));
    assert!(has_class(undo_btn, "toolbar-cmd-disabled"));
    assert_eq!(attr(undo_btn, "enabled"), Some("false"));

    let pressed_toggle = ToolbarToggle::new("fmt-bold", "Bold", "B", "toolbar_act")
        .with_size(ToolbarSize::Medium)
        .with_action_state(true)
        .render(true, true);
    let bold_tgl = find_by_id(&pressed_toggle, "fmt-bold").expect("bold toggle");
    assert_eq!(attr(bold_tgl, "checked"), Some("true"));
    assert!(has_class(bold_tgl, "toolbar-toggle"));
    assert!(has_class(bold_tgl, "toolbar-toggle-pressed"));
    assert!(!has_class(bold_tgl, "toolbar-toggle-disabled"));

    let disabled_toggle = ToolbarToggle::new("fmt-italic", "Italic", "I", "toolbar_act")
        .with_size(ToolbarSize::Small)
        .render(false, false);
    let italic_tgl = find_by_id(&disabled_toggle, "fmt-italic").expect("italic toggle");
    assert_eq!(attr(italic_tgl, "checked"), Some("false"));
    assert_eq!(attr(italic_tgl, "enabled"), Some("false"));
    assert!(has_class(italic_tgl, "toolbar-toggle-disabled"));
}

#[test]
fn toolbar_search_select_and_combobox_render_popups_disabled_guards_and_results() {
    let search_enabled = ToolbarSearch::new("tb-search", "Search", "Search", "toolbar_act")
        .with_width_class("toolbar-w-40")
        .with_size(ToolbarSize::Small)
        .with_action_state(true)
        .render("AAPL", true);
    assert_eq!(attr(&search_enabled, "id"), Some("tb-search-box"));
    assert!(has_class(&search_enabled, "toolbar-search-box"));
    assert!(!has_class(&search_enabled, "toolbar-search-box-disabled"));
    let search_input = find_by_id(&search_enabled, "tb-search").expect("search input");
    assert_eq!(attr(search_input, "value"), Some("AAPL"));
    assert_eq!(attr(search_input, "enabled"), Some("true"));

    let search_disabled =
        ToolbarSearch::new("tb-search-off", "Search", "Search", "toolbar_act").render("", false);
    assert!(has_class(&search_disabled, "toolbar-search-box-disabled"));

    let select = ToolbarSelect::new(
        "tb-font",
        "Font",
        "Font",
        "toolbar_act",
        vec![
            ToolbarOption::new("inter", "Inter"),
            ToolbarOption::new("georgia", "Georgia"),
        ],
    )
    .with_size(ToolbarSize::Medium)
    .with_action_state(true);

    let open_select = select.render(Some("inter"), true, true);
    assert_eq!(attr(&open_select, "expanded"), Some("true"));
    assert!(find_by_id(&open_select, "tb-font-menu").is_some());
    assert!(find_by_id(&open_select, "tb-font-georgia").is_some());

    let disabled_select = select.render(Some("inter"), true, false);
    assert_eq!(attr(&disabled_select, "expanded"), Some("false"));
    assert_eq!(attr(&disabled_select, "enabled"), Some("false"));
    assert!(find_by_id(&disabled_select, "tb-font-menu").is_none());

    let combobox = ToolbarCombobox::new(
        "tb-status",
        "Order status",
        "toolbar_act",
        vec![
            ToolbarOption::new("open", "Open"),
            ToolbarOption::new("filled", "Filled"),
        ],
    )
    .with_placeholder("Order status")
    .with_query_label("Filter status")
    .with_query_placeholder("Filter...")
    .with_action_state(true);
    assert_eq!(combobox.options().len(), 2);

    let open_combo = combobox.render(None, true, "fill", true);
    assert_eq!(attr(&open_combo, "expanded"), Some("true"));
    assert!(find_by_id(&open_combo, "tb-status-query").is_some());
    assert!(find_by_id(&open_combo, "tb-status-filled").is_some());
    assert!(find_by_id(&open_combo, "tb-status-open").is_none());

    let disabled_combo = combobox.render(Some("filled"), true, "", false);
    assert_eq!(attr(&disabled_combo, "expanded"), Some("false"));
    assert!(find_by_id(&disabled_combo, "tb-status-menu").is_none());
}

#[test]
fn toolbar_and_group_render_vertical_orientation_separators_spacers_and_visible_labels() {
    let group = ToolbarGroup::new("grp-edit", "Edit")
        .with_visible_label(true)
        .with_vertical(true)
        .with_utility_classes("custom-group")
        .with_command(Button::new("btn-cut", "Cut", "act"), true)
        .with_toggle(Toggle::new("tgl-wrap", "Wrap", "act"), true, true);
    let bar = Toolbar::new("vertical-tb", "Vertical toolbar")
        .with_vertical(true)
        .with_size(ToolbarSize::Small)
        .with_utility_classes("custom-bar")
        .with_group(group)
        .with_separator("sep-1")
        .with_spacer("spc-1")
        .render();

    assert_eq!(attr(&bar, "id"), Some("vertical-tb"));
    assert_eq!(attr(&bar, "axis"), Some("vertical"));
    assert!(has_class(&bar, "toolbar-bar"));
    assert!(has_class(&bar, "toolbar-bar-small"));
    assert!(has_class(&bar, "custom-bar"));

    let rendered_group = find_by_id(&bar, "grp-edit").expect("group node");
    assert_eq!(attr(rendered_group, "axis"), Some("vertical"));
    assert!(has_class(rendered_group, "toolbar-group"));
    assert!(has_class(rendered_group, "custom-group"));
    assert!(find_by_id(&bar, "grp-edit-label").is_some());

    let sep = find_by_id(&bar, "sep-1").expect("separator node");
    assert_eq!(attr(sep, "axis"), Some("horizontal"));
    assert!(has_class(sep, "toolbar-separator"));

    let spacer = find_by_id(&bar, "spc-1").expect("spacer node");
    assert!(has_class(spacer, "toolbar-spacer"));
}

#[test]
fn toolbar_preserves_direction_neutral_element_inside_ltr_and_rtl_containers() {
    for dir in ["ltr", "rtl"] {
        let bar = Toolbar::new("dir-tb", "Toolbar")
            .with_size(ToolbarSize::Medium)
            .with_command(Button::new("dir-new", "New", "act"), true)
            .render();
        let mut container = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("container-{dir}").into()),
                ("dir".into(), dir.into()),
            ],
            false,
        );
        container.children.push(bar);

        assert_eq!(attr(&container, "dir"), Some(dir));
        let rendered = find_by_id(&container, "dir-tb").expect("toolbar");
        assert_eq!(attr(rendered, "dir"), None);
    }
}
