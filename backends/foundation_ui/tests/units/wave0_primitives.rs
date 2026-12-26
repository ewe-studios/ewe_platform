//! Unit tests for Wave 0 headless primitives, overlay `Panel`, dual dropdown modes, and composition.

use foundation_ui::components::{
    Button, SegmentedControl, SubmitButton, Tab, TabBar, TextInput, Toolbar, ToolbarCombobox,
    ToolbarOption, ToolbarSearch, ToolbarSelect,
    fields::{
        CalendarDate, ColorPicker, DatePicker, DatePickerDropdownLabels, RgbColor, TimeFieldLabels,
    },
    menus::{DropdownButton, InBuiltDropdown, Menu, MenuCommand, MenuEntry, NativeDropdown},
    navigation::{Collapsible, NavigationTitle},
    overlays::{
        CloseReason, Panel, Popover, ProgressRing, Sheet, SheetEdge, Shimmer, ShimmerVariant,
    },
    pickers::{
        Combobox, ComboboxOption, ComboboxState, DropdownMode, PickerPresentation, Select,
        SelectActions, SelectOption, SelectState,
    },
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
    node.children.iter().find_map(|child| child.text.as_deref())
}

#[test]
fn panel_supports_sizing_dismissal_focus_and_motion_and_composes_in_popover_and_sheet() {
    let mut panel = Panel::new("inspector-panel", "Inspector")
        .with_anchor("inspector-trigger")
        .with_width("320")
        .with_max_width("480")
        .with_height("240")
        .with_max_height("600")
        .with_dismiss_on_outside_click(false)
        .with_escape_dismiss(true)
        .with_auto_focus(true)
        .with_motion_classes("panel-enter panel-exit");

    assert!(!panel.dismiss_on_outside_click());
    assert!(panel.is_escape_dismissible());
    assert!(panel.is_auto_focus());
    assert!(panel.render(Html::new()).is_none());

    assert!(panel.open());
    let rendered = panel.render(Html::new()).expect("Open panel");
    assert_eq!(attr(&rendered, "id"), Some("inspector-panel"));
    assert_eq!(attr(&rendered, "width"), Some("320"));
    assert_eq!(attr(&rendered, "max_width"), Some("480"));
    assert_eq!(attr(&rendered, "height"), Some("240"));
    assert_eq!(attr(&rendered, "max_height"), Some("600"));
    let class = attr(&rendered, "class").expect("Panel class");
    assert!(class.contains("panel"));
    assert!(class.contains("popup-anchor-inspector-trigger"));
    assert!(class.contains("panel-locked"));
    assert!(class.contains("popup-escape-dismiss"));
    assert!(class.contains("popup-initial-focus"));
    assert!(class.contains("panel-enter panel-exit"));

    assert!(!panel.close(CloseReason::Backdrop));
    assert!(panel.is_open());
    assert!(panel.close(CloseReason::Escape));
    assert!(!panel.is_open());

    let mut popover = Popover::new("sized-popover", "Sized")
        .with_width("260")
        .with_max_height("400")
        .with_dismiss_on_outside_click(false)
        .with_auto_focus(true)
        .with_motion_classes("popup-dropdown");
    assert!(popover.open());
    let pop_node = popover.render(Html::new()).expect("Open popover");
    assert_eq!(attr(&pop_node, "width"), Some("260"));
    assert_eq!(attr(&pop_node, "max_height"), Some("400"));
    let pop_class = attr(&pop_node, "class").expect("Popover class");
    assert!(pop_class.contains("panel-locked"));
    assert!(pop_class.contains("popup-initial-focus"));
    assert!(pop_class.contains("popup-dropdown"));
    assert!(!popover.close(CloseReason::Backdrop));
    assert!(popover.close(CloseReason::Escape));

    let mut sheet = Sheet::new("drawer", "Details", SheetEdge::Right)
        .with_width("420")
        .with_max_width("90%")
        .with_escape_dismiss(false)
        .with_motion_classes("sheet-slide");
    assert!(sheet.open());
    let sheet_node = sheet.render(Html::new()).expect("Open sheet");
    assert_eq!(attr(&sheet_node, "width"), Some("420"));
    assert_eq!(attr(&sheet_node, "max_width"), Some("90%"));
    assert!(
        attr(&sheet_node, "class")
            .expect("Sheet class")
            .contains("sheet-slide")
    );
    assert!(!sheet.close(CloseReason::Escape));
    assert!(sheet.close(CloseReason::Backdrop));
}

#[test]
fn text_input_search_emits_search_input_with_explicit_enabled_attribute() {
    let field = TextInput::search("filter-box", "Filter items")
        .with_placeholder("Type to filter")
        .with_change("host:filter")
        .with_submit("host:submit");

    let enabled = field.render("alpha");
    assert_eq!(enabled.tag, Some("SearchInput".into()));
    assert_eq!(attr(&enabled, "id"), Some("filter-box"));
    assert_eq!(attr(&enabled, "enabled"), Some("true"));
    assert_eq!(attr(&enabled, "placeholder"), Some("Type to filter"));
    assert_eq!(attr(&enabled, "ewe:on:change"), Some("host:filter"));
    assert_eq!(attr(&enabled, "ewe:on:submit"), Some("host:submit"));

    let disabled = field.render_enabled("alpha", false);
    assert_eq!(disabled.tag, Some("SearchInput".into()));
    assert_eq!(attr(&disabled, "enabled"), Some("false"));
    assert_eq!(attr(&disabled, "ewe:on:change"), None);
    assert_eq!(attr(&disabled, "ewe:on:submit"), None);
}

#[test]
fn dual_built_in_and_native_dropdown_and_picker_modes_emit_semantic_markers() {
    let primary = Button::new("dd-primary", "Run", "host:run");
    let trigger = Button::new("dd-trigger", "More", "host:more");
    let menu = Menu::new(
        "dd-menu",
        "More",
        trigger,
        vec![MenuEntry::checkbox(
            "dd-check",
            "Auto",
            "host:auto",
            "auto",
            true,
        )],
    );

    let built_in: InBuiltDropdown =
        DropdownButton::in_built("dd-built-in", primary.clone(), menu.clone());
    assert_eq!(built_in.presentation(), PickerPresentation::BuiltIn);
    let built_in_node = built_in.render(false);
    assert_eq!(attr(&built_in_node, "presentation"), None);
    assert!(
        !attr(&built_in_node, "class")
            .expect("Class")
            .contains("native-dropdown")
    );

    let native: NativeDropdown = DropdownButton::native("dd-native", primary, menu);
    assert_eq!(native.presentation(), DropdownMode::Native);
    let native_node = native.render(false);
    assert_eq!(attr(&native_node, "presentation"), None);
    assert!(
        attr(&native_node, "class")
            .expect("Class")
            .contains("native-dropdown")
    );

    let select = Select::new(
        "country",
        "Country",
        SelectActions::single("host:country"),
        vec![SelectOption::new("us", "United States")],
    )
    .with_presentation(PickerPresentation::Native);
    let mut select_state = SelectState::new();
    select_state.open();
    let select_node = select.render(&select_state, true);
    assert_eq!(attr(&select_node, "presentation"), None);
    let select_class = attr(&select_node, "class").expect("Select class");
    assert!(select_class.contains("native-picker"));
    assert!(select_class.contains("native-dropdown"));
    let select_popup = find_by_id(&select_node, "country-menu").expect("Select popup");
    assert!(
        attr(select_popup, "class")
            .expect("Popup class")
            .contains("popup-dropdown")
    );

    let combobox = Combobox::new(
        "framework",
        "Framework",
        "Pick one",
        "host:fw",
        vec![ComboboxOption::new("Rust")],
    )
    .with_mode(DropdownMode::Native);
    let combo_node = combobox.render(&ComboboxState::new());
    assert_eq!(attr(&combo_node, "presentation"), None);
    let combo_class = attr(&combo_node, "class").expect("Combo class");
    assert!(combo_class.contains("native-picker"));
    assert!(combo_class.contains("native-dropdown"));
}

#[test]
fn native_date_and_color_picker_modes_emit_semantic_markers() {
    let date_picker = DatePicker::date("due", "Due date", "host:due")
        .with_presentation(PickerPresentation::Native);
    let today = CalendarDate::new(2026, 12, 25).expect("Valid date");
    let dp_labels = DatePickerDropdownLabels {
        weekdays: ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"].map(Into::into),
        months: [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ]
        .map(Into::into),
        previous: "Previous".into(),
        next: "Next".into(),
        choose_month: "Choose month".into(),
        choose_year: "Choose year".into(),
        time_label: "Time".into(),
        time_fields: TimeFieldLabels {
            hour: "Hour".into(),
            minute: "Minute".into(),
            second: "Second".into(),
        },
        clear: "Clear".into(),
        year_first: false,
        rtl: false,
    };
    let dp_node = date_picker.render_dropdown(&dp_labels, today);
    assert_eq!(attr(&dp_node, "presentation"), None);
    assert!(
        attr(&dp_node, "class")
            .expect("DatePicker class")
            .contains("native-picker")
    );

    let color_picker = ColorPicker::new("accent", "Accent", RgbColor::new(0x0025_63eb), "host:c")
        .with_presentation(PickerPresentation::Native);
    let cp_node = color_picker.render([("blue", "Blue", RgbColor::new(0x0025_63eb))]);
    assert_eq!(attr(&cp_node, "presentation"), None);
    assert!(
        attr(&cp_node, "class")
            .expect("ColorPicker class")
            .contains("native-picker")
    );
}

#[test]
fn shimmer_variant_and_collapsible_motion_classes_render() {
    let default_shimmer = Shimmer::new("load-default", "Loading").render();
    assert!(
        !attr(&default_shimmer, "class")
            .expect("Shimmer class")
            .contains("shimmer-gradient")
    );

    let gradient_shimmer = Shimmer::new("load-gradient", "Loading")
        .with_variant(ShimmerVariant::ClassicGradient)
        .render();
    assert!(
        attr(&gradient_shimmer, "class")
            .expect("Gradient class")
            .contains("shimmer-gradient")
    );

    let disclosure = Collapsible::new(
        "details",
        "details-panel",
        Button::new("details-btn", "Toggle", "host:toggle"),
    )
    .with_retained_content(true);

    let open = disclosure.render(true, true, Html::new());
    let open_panel = find_by_id(&open, "details-panel").expect("Open panel");
    let open_class = attr(open_panel, "class").expect("Open class");
    assert!(open_class.contains("accordion-slide"));
    assert!(open_class.contains("accordion-open"));

    let closed = disclosure.render(false, true, Html::new());
    let closed_panel = find_by_id(&closed, "details-panel").expect("Closed panel");
    let closed_class = attr(closed_panel, "class").expect("Closed class");
    assert!(closed_class.contains("accordion-slide"));
    assert!(closed_class.contains("accordion-closed"));
}

#[test]
fn new_builders_and_composed_menu_and_toolbar_primitives_render() {
    let nav_title = NavigationTitle::new("page-title", "Settings")
        .with_utility_classes("nav-heading")
        .render();
    assert_eq!(nav_title.tag, Some("NavigationTitle".into()));
    assert_eq!(attr(&nav_title, "id"), Some("page-title"));
    assert_eq!(attr(&nav_title, "class"), Some("nav-heading"));
    assert_eq!(text_content(&nav_title), Some("Settings"));

    let submit = SubmitButton::new("save-form", "Save", "host:save")
        .with_value("commit")
        .render(true);
    assert_eq!(submit.tag, Some("SubmitButton".into()));
    assert_eq!(attr(&submit, "id"), Some("save-form"));
    assert_eq!(attr(&submit, "ewe:on:tap"), Some("host:save"));

    let bar: TabBar = SegmentedControl::new("mode-bar")
        .with_utility_classes("mode-strip")
        .with_spacing("4");
    let strip = bar.render(vec![Tab::new("mode-a", "A", "host:a").render("a", true)]);
    assert_eq!(strip.tag, Some("SegmentedControl".into()));
    assert_eq!(attr(&strip, "id"), Some("mode-bar"));
    assert_eq!(attr(&strip, "class"), Some("tabs-strip mode-strip"));

    let ring = ProgressRing::new("upload-ring", 64)
        .with_label("Upload progress")
        .with_utility_classes("ring-accent");
    assert_eq!(ring.percent(), 64);
    let ring_node = ring.render();
    assert_eq!(attr(&ring_node, "value"), Some("64"));
    assert_eq!(attr(&ring_node, "class"), Some("progress-ring ring-accent"));
    let drawing_node = ring.render_drawing();
    assert_eq!(drawing_node.tag, Some("DrawingSurface".into()));

    let menu = Menu::popup(
        "view-menu",
        vec![
            MenuEntry::checkbox("item-grid", "Show Grid", "host:grid", "grid", true),
            MenuEntry::radio("item-list", "List View", "host:view", "list", false),
            MenuEntry::Separator,
            MenuEntry::Command(MenuCommand::radio(
                "item-board",
                "Board View",
                "host:view",
                "board",
                true,
            )),
        ],
    );
    let popup = menu.render_popup();
    let popup_class = attr(&popup, "class").expect("Menu popup class");
    assert!(popup_class.contains("popover"));
    assert!(popup_class.contains("menu-entries"));
    let grid = find_by_id(&popup, "item-grid").expect("Checkbox item");
    assert!(
        attr(grid, "class")
            .expect("Class")
            .contains("menu-checkbox")
    );
    assert_eq!(attr(grid, "checked"), Some("true"));
    let board = find_by_id(&popup, "item-board").expect("Radio item");
    assert!(attr(board, "class").expect("Class").contains("menu-radio"));
    assert_eq!(attr(board, "checked"), Some("true"));

    let toolbar = Toolbar::new("main-bar", "Main")
        .with_item(ToolbarSearch::new("tb-search", "Search", "Find...", "host:s").render("q", true))
        .with_separator("tb-sep")
        .with_item(
            ToolbarSelect::new(
                "tb-select",
                "Sort",
                "Sort",
                "host:sort",
                vec![ToolbarOption::new("asc", "Asc")],
            )
            .render(Some("asc"), true, true),
        )
        .with_item(
            ToolbarCombobox::new(
                "tb-combo",
                "Tag",
                "host:tag",
                vec![ToolbarOption::new("ui", "UI")],
            )
            .render(None, true, "", true),
        )
        .render();
    let sep = find_by_id(&toolbar, "tb-sep").expect("Toolbar separator");
    assert!(attr(sep, "class").expect("Sep class").contains("separator"));
    let tb_select_menu = find_by_id(&toolbar, "tb-select-menu").expect("Toolbar select menu");
    assert!(
        attr(tb_select_menu, "class")
            .expect("Menu class")
            .contains("popover")
    );
    let tb_combo_query = find_by_id(&toolbar, "tb-combo-query").expect("Toolbar combo query");
    assert_eq!(tb_combo_query.tag, Some("SearchInput".into()));
    assert_eq!(attr(tb_combo_query, "enabled"), Some("true"));
}
