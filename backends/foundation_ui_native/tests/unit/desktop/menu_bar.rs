//! Unit tests for renderer-free `AppMenuBar` state transitions.

use foundation_ui::components::{
    menus::{AppMenuBar, Menu, MenuCommand, MenuEntry},
    Button,
};

fn app_menu_bar_fixture(active: Option<usize>) -> AppMenuBar {
    let choose = "host:desktop_menu_fixture_choose";
    let sub = Menu::new(
        "language",
        "Language",
        Button::passive("language-trigger", "Language"),
        vec![MenuEntry::Command(
            MenuCommand::new("lang-fr", "Français", choose, "pdf").with_checked(true),
        )],
    );
    let file = Menu::new(
        "file",
        "File",
        Button::passive("file-trigger", "File"),
        vec![
            MenuEntry::Command(
                MenuCommand::new("open-menu-item", "Open...", choose, "search")
                    .with_shortcut("primary-o"),
            ),
            MenuEntry::Submenu(sub, false),
            MenuEntry::Separator,
            MenuEntry::Command(
                MenuCommand::new("locked-menu-item", "Locked", choose, "locked")
                    .with_enabled(false),
            ),
        ],
    );
    let edit = Menu::new(
        "edit",
        "Edit",
        Button::passive("edit-trigger", "Edit"),
        vec![MenuEntry::Command(MenuCommand::new(
            "pdf-menu-item",
            "Copy",
            choose,
            "pdf",
        ))],
    );
    AppMenuBar::new("app-bar", "Application menu", vec![file, edit]).with_active(active)
}

// WHY: Base AppMenuBar behavior must work without a renderer and keep at most one menu open.
// WHAT: Start with File open, move right once so Edit opens and File closes, then press Escape.
#[test]
fn app_menu_bar_base_moves_right_from_file_to_edit_and_escapes() {
    let mut bar = app_menu_bar_fixture(Some(0));
    assert_eq!(bar.active(), Some(0));
    assert!(bar.is_menu_open("file"));
    assert!(!bar.is_menu_open("edit"));

    assert_eq!(bar.move_right(), Some(1));
    assert_eq!(bar.active(), Some(1));
    assert!(bar.is_menu_open("edit"));
    assert!(!bar.is_menu_open("file"));

    assert!(bar.escape());
    assert_eq!(bar.active(), None);
    assert!(!bar.is_menu_open("edit"));
    assert!(!bar.is_menu_open("file"));
}
