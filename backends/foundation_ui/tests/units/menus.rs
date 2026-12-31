//! Unit tests for rich `Menu` and `DropdownButton` rendering.

use foundation_ui::components::{
    menus::{
        DropdownButton, Menu, MenuCheckSide, MenuCommand, MenuDetailLayout, MenuEntry, MenuIcons,
        MenuPopupPlacement, MenuSurface, MenuTriggerMode, NativeMenu,
    },
    Button,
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
fn menu_command_rich_renders_left_and_right_checks_icons_details_and_shortcuts() {
    let icons = MenuIcons::from_root("/assets");
    let command = MenuCommand::new("menu-item-check", "Check Side", "host:menu", "check")
        .with_checked(true)
        .with_icon("/assets/info.svg", 14)
        .with_display_label("Check Side Some(Left)")
        .with_detail("active", MenuDetailLayout::Inline)
        .with_shortcut_hint("Ctrl+T");

    let left = command.render_rich(MenuCheckSide::Left, &icons);
    let left_face = &left.children[1];
    assert_eq!(
        attr(&left_face.children[0], "id"),
        Some("menu-item-check-check")
    );
    assert_eq!(
        attr(&left_face.children[1], "id"),
        Some("menu-item-check-icon")
    );
    assert_eq!(
        attr(&left_face.children[0], "source"),
        Some("/assets/check.svg")
    );
    let shortcut = find_by_id(&left, "menu-item-check-shortcut").expect("Shortcut exists");
    assert_eq!(text_content(shortcut), Some("Ctrl+T"));

    let right = command.render_rich(MenuCheckSide::Right, &icons);
    let right_face = &right.children[1];
    assert_eq!(
        attr(&right_face.children[0], "id"),
        Some("menu-item-check-icon")
    );
    assert!(find_by_id(&right, "menu-item-check-check").is_some());

    let none = command.render_rich(MenuCheckSide::None, &icons);
    assert!(find_by_id(&none, "menu-item-check-check").is_none());
}

#[test]
fn menu_command_rich_renders_destructive_link_submenu_and_subtitle_rows() {
    let icons = MenuIcons::from_root("/assets");
    let link = MenuCommand::new("menu-item-docs", "Docs", "host:menu", "docs")
        .with_link(true)
        .with_external_indicator(true)
        .render_rich(MenuCheckSide::None, &icons);
    let link_btn = find_by_id(&link, "menu-item-docs").expect("Link button exists");
    assert!(attr(link_btn, "class")
        .expect("Link class exists")
        .contains("external-link"));
    assert!(find_by_id(&link, "menu-item-docs-external").is_some());

    let branch = MenuCommand::new("menu-item-more", "More", "host:menu", "more")
        .with_submenu_indicator(true)
        .render_rich(MenuCheckSide::None, &icons);
    let branch_btn = find_by_id(&branch, "menu-item-more").expect("Branch button exists");
    assert!(attr(branch_btn, "class")
        .expect("Branch class exists")
        .contains("menu-submenu"));
    assert!(find_by_id(&branch, "menu-item-more-arrow").is_some());

    let subtitle = MenuCommand::new("menu-item-sub", "Custom", "host:menu", "sub")
        .with_detail("Subtitle text", MenuDetailLayout::Subtitle)
        .with_destructive(true)
        .render_rich(MenuCheckSide::None, &icons);
    let sub_btn = find_by_id(&subtitle, "menu-item-sub").expect("Subtitle button exists");
    assert!(attr(sub_btn, "class")
        .expect("Subtitle class exists")
        .contains("kit-menu-tall"));
    let label = find_by_id(&subtitle, "menu-item-sub-label").expect("Label exists");
    assert_eq!(attr(label, "class"), Some("kit-menu-danger"));
    let detail = find_by_id(&subtitle, "menu-item-sub-detail").expect("Detail exists");
    assert_eq!(text_content(detail), Some("Subtitle text"));
}

#[test]
fn menu_popup_renders_labels_named_separators_placement_and_scroll_region() {
    let entries = vec![
        MenuEntry::Label {
            id: "menu-item-total".into(),
            text: "Total 100 items".into(),
        },
        MenuEntry::Separator,
        MenuEntry::Command(MenuCommand::new(
            "menu-item-0",
            "Item 0",
            "host:menu",
            "item-0",
        )),
    ];
    let popup = Menu::popup("menu-popup", entries)
        .with_rich_items(true)
        .with_separator_prefix("menu-separator-0")
        .with_popup_anchor("menu-long")
        .with_popup_placement(MenuPopupPlacement::TopRight)
        .with_popup_classes("kit-menu-popup menu-root kit-menu-list")
        .with_scrollable("menu-scroll")
        .render_popup();

    assert_eq!(attr(&popup, "id"), Some("menu-popup"));
    let class = attr(&popup, "class").expect("Popup class exists");
    assert!(class.contains("menu-entries"));
    assert!(class.contains("popup-anchor-menu-long"));
    assert!(class.contains("popup-top-right"));
    assert!(find_by_id(&popup, "menu-scroll").is_some());
    assert!(find_by_id(&popup, "menu-scroll-entries").is_some());
    assert!(find_by_id(&popup, "menu-separator-0-0").is_some());
    let caption = find_by_id(&popup, "menu-item-total-label").expect("Label exists");
    assert_eq!(text_content(caption), Some("Total 100 items"));
}

#[test]
fn dropdown_button_renders_joined_split_pair_tooltip_and_popup_menu() {
    let primary = Button::new("dropdown-save-primary", "Save", "host:save")
        .with_utility_classes("button-demo joined-left");
    let trigger = Button::new("dropdown-save-arrow", "More options", "host:menu")
        .with_utility_classes("button-demo joined-right split-trigger");
    let menu = Menu::new(
        "dropdown-save-menu-wrap",
        "More options",
        trigger,
        vec![MenuEntry::Command(
            MenuCommand::new("dropdown-save-item-0", "Save as template", "host:menu", "t")
                .with_utility_classes("accordion-option"),
        )],
    )
    .with_container_classes("split-menu")
    .with_container_spacing("0")
    .with_trigger_selected(false)
    .with_popup_id("dropdown-save-menu")
    .with_popup_classes("button-demo-menu")
    .with_popup_anchor("dropdown-save-arrow")
    .with_popup_placement(MenuPopupPlacement::Dropdown)
    .with_popup_spacing("0");

    let control = DropdownButton::new("dropdown-save-pair", primary, menu)
        .with_joined(true)
        .with_utility_classes("button-demo-joined")
        .with_primary_tooltip("dropdown-save-tip", "Save the current document")
        .render(true);

    assert_eq!(attr(&control, "id"), Some("dropdown-save-pair"));
    assert_eq!(attr(&control, "spacing"), Some("0"));
    assert_eq!(attr(&control, "align"), Some("center"));
    assert!(attr(&control, "class")
        .expect("Control class exists")
        .contains("button-demo-joined"));
    let tip = find_by_id(&control, "dropdown-save-tip").expect("Tooltip exists");
    assert_eq!(text_content(tip), Some("Save the current document"));
    let popup = find_by_id(&control, "dropdown-save-menu").expect("Dropdown popup exists");
    let popup_class = attr(popup, "class").expect("Popup class exists");
    assert!(popup_class.contains("popup-anchor-dropdown-save-arrow"));
    assert!(popup_class.contains("popup-dropdown"));
    assert!(find_by_id(popup, "dropdown-save-item-0").is_some());
}

#[test]
fn native_menu_popup_emits_checked_submenus_and_native_dropdown_for_desktop_only() {
    let deep_menu = Menu::new(
        "nm-menu-more",
        "More",
        Button::new("nm-native-more", "More", "host:menu").with_utility_classes("menu-item"),
        vec![MenuEntry::Command(MenuCommand::new(
            "nm-native-project-c",
            "project-c",
            "host:menu",
            "nm-native-project-c",
        ))],
    );
    let recent_menu = Menu::new(
        "nm-menu-open-recent",
        "Open Recent",
        Button::new("nm-item-open-recent", "Open Recent", "host:menu")
            .with_value("nm-item-open-recent"),
        vec![
            MenuEntry::Command(MenuCommand::new(
                "nm-native-project-a",
                "project-a",
                "host:menu",
                "nm-native-project-a",
            )),
            MenuEntry::Separator,
            MenuEntry::Submenu(deep_menu, false),
        ],
    );
    let root = Menu::popup(
        "nm-popup",
        vec![
            MenuEntry::Command(
                MenuCommand::new("nm-item-word-wrap", "Word Wrap", "host:menu", "word-wrap")
                    .with_checked(true),
            ),
            MenuEntry::Command(MenuCommand::new("nm-item-cut", "Cut", "host:menu", "cut")),
            MenuEntry::Submenu(recent_menu, false),
        ],
    )
    .with_rich_items(true)
    .with_check_side(MenuCheckSide::Left)
    .with_popup_anchor("nm-builder-trigger")
    .with_popup_placement(MenuSurface::Desktop.context_popup_placement())
    .with_popup_classes("kit-menu-popup menu-root");

    let desktop_popup =
        NativeMenu::new(root.clone()).render_popup_for_surface(MenuSurface::Desktop);
    let desktop_class = attr(&desktop_popup, "class").expect("Desktop popup class exists");
    assert!(desktop_class.contains("native-dropdown"));
    assert!(desktop_class.contains("menu-context-popup"));

    let checked_item =
        find_by_id(&desktop_popup, "nm-item-word-wrap").expect("Checked item exists");
    assert_eq!(attr(checked_item, "checked"), Some("true"));
    let unchecked_item = find_by_id(&desktop_popup, "nm-item-cut").expect("Unchecked item exists");
    assert_eq!(attr(unchecked_item, "checked"), None);

    let submenu_wrap =
        find_by_id(&desktop_popup, "nm-menu-open-recent").expect("Desktop wraps submenu");
    assert_eq!(attr(submenu_wrap, "class"), Some("menu"));
    assert_eq!(attr(submenu_wrap, "a11y_label"), Some("Open Recent"));
    let submenu_trigger =
        find_by_id(submenu_wrap, "nm-item-open-recent").expect("Submenu trigger row exists");
    assert!(attr(submenu_trigger, "class")
        .expect("Submenu trigger class")
        .contains("menu-submenu"));
    assert!(find_by_id(submenu_wrap, "nm-item-open-recent-arrow").is_some());
    let hidden_entries =
        find_by_id(submenu_wrap, "nm-menu-open-recent-entries").expect("Hidden entries exist");
    assert_eq!(attr(hidden_entries, "hidden"), Some("true"));
    assert!(find_by_id(hidden_entries, "nm-native-project-a").is_some());
    let deep_wrap = find_by_id(hidden_entries, "nm-menu-more").expect("Deep submenu exists");
    assert!(find_by_id(deep_wrap, "nm-native-project-c").is_some());

    let web_popup = NativeMenu::new(root).render_popup_for_surface(MenuSurface::Web);
    let web_class = attr(&web_popup, "class").expect("Web popup class exists");
    assert!(!web_class.contains("native-dropdown"));
    let web_checked = find_by_id(&web_popup, "nm-item-word-wrap").expect("Web item exists");
    assert_eq!(attr(web_checked, "checked"), None);
    assert!(find_by_id(&web_popup, "nm-item-word-wrap-check").is_some());
    assert!(find_by_id(&web_popup, "nm-menu-open-recent").is_none());
    let web_submenu =
        find_by_id(&web_popup, "nm-item-open-recent").expect("Web renders flat submenu row");
    assert!(attr(web_submenu, "class")
        .expect("Web submenu class")
        .contains("menu-submenu"));
}

#[test]
fn native_menu_context_trigger_and_trigger_mode_select_surface_classes() {
    for (surface, expected_class, expected_prompt) in [
        (MenuSurface::Desktop, "context-trigger", "Right-click here"),
        (MenuSurface::Web, "menu-trigger", "Click to open menu"),
        (MenuSurface::Mobile, "menu-trigger", "Tap to open menu"),
    ] {
        let trigger = Button::new("nm-trigger", surface.context_trigger_prompt(), "host:menu")
            .with_utility_classes("menu-region");
        let rendered = NativeMenu::render_context_trigger(
            trigger,
            "nm-trigger-label",
            surface,
            "kit-nm-muted",
        );
        let button = find_by_id(&rendered, "nm-trigger").expect("Trigger button exists");
        let classes = attr(button, "class").expect("Trigger classes exist");
        assert!(classes.contains(expected_class));
        assert!(classes.contains("menu-region"));
        let label = find_by_id(&rendered, "nm-trigger-label").expect("Trigger label exists");
        assert_eq!(text_content(label), Some(expected_prompt));
    }

    let context_menu = Menu::new(
        "ctx-menu",
        "Context",
        Button::new("ctx-trigger", "Context", "host:menu"),
        vec![MenuEntry::Command(MenuCommand::new(
            "ctx-copy",
            "Copy",
            "host:copy",
            "copy",
        ))],
    )
    .with_trigger_mode(MenuTriggerMode::Context);
    let rendered = context_menu.render(false);
    let trigger = find_by_id(&rendered, "ctx-trigger").expect("Context menu trigger exists");
    let classes = attr(trigger, "class").expect("Context menu trigger class");
    assert!(classes.contains("context-trigger"));
    assert!(!classes.contains("menu-trigger"));
}
