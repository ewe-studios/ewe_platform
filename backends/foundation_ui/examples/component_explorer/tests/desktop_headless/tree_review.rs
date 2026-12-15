//! Exercise the file tree and its named commands in both delivery modes.

use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

use super::{explorer, type_into};

fn click(app: &mut HeadlessDesktop, name: &str) {
    let point = app
        .named_bounds(name)
        .unwrap_or_else(|| panic!("Find {name}"))
        .center();
    app.pointer_press(point);
    app.pointer_release(point);
    app.redraw();
}

fn accessible(app: &HeadlessDesktop, label: &str, role: &str) -> bool {
    let tree: serde_json::Value =
        serde_json::from_str(&app.current_accessibility_tree().unwrap()).unwrap();
    tree["nodes"]
        .as_object()
        .unwrap()
        .values()
        .any(|node| node["aria"]["label"] == label && node["aria"]["role"] == role)
}

#[valtron_test]
async fn file_tree_commands_target_the_selected_file_and_dismiss_in_both_modes() {
    for server in [false, true] {
        let mut app = explorer(server).await;
        assert!(app.enter_named("Tree"));
        app.redraw();
        assert!(app.named_bounds("tree-select-brief").is_none());
        click(&mut app, "tree-select-documents-expansion");
        click(&mut app, "tree-select-brief");
        assert_eq!(app.selected_flag("tree-select-brief"), Some(true));
        assert!(accessible(&app, "Project brief.pdf", "TreeItem"));
        assert_eq!(
            app.named_text("tree-path").as_deref(),
            Some("Documents/Project brief.pdf")
        );

        for (command, expected) in [
            ("open", "Open: Project brief.pdf"),
            ("rename", "Rename: Project brief.pdf"),
            ("copy-name", "Copy Name: Project brief.pdf"),
            ("copy-path", "Copy Path: Documents/Project brief.pdf"),
            ("delete", "Delete: Project brief.pdf"),
        ] {
            assert!(app.focus_named("tree-select-brief"));
            app.press_key("shift-f10");
            app.redraw();
            assert_eq!(
                app.named_text("tree-menu-target").as_deref(),
                Some("Actions for Project brief.pdf")
            );
            assert!(accessible(&app, "Open", "MenuItem"));
            assert!(app.named_bounds("tree-copy-name").is_none());
            if command.starts_with("copy-") {
                assert!(app.enter_named("tree-copy"));
                app.redraw();
                assert!(accessible(&app, "Name", "MenuItem"));
                assert!(accessible(&app, "Path", "MenuItem"));
            }
            let name = format!("tree-{command}");
            if command == "open" {
                click(&mut app, &name);
            } else {
                assert!(app.enter_named(&name), "Choose {name}");
                app.redraw();
            }
            assert_eq!(
                app.named_text("tree-last-action").as_deref(),
                Some(expected)
            );
            assert!(app.named_bounds("tree-menu-target").is_none());
            assert!(app.named_bounds("tree-copy-path").is_none());
        }
        assert!(app.enter_named("tree-reset"));
        assert!(app.named_bounds("tree-last-action").is_none());
        assert!(app.named_bounds("tree-path").is_none());
        assert_eq!(
            app.named_text("tree-current").as_deref(),
            Some("No selected file")
        );
    }
}

#[valtron_test]
async fn file_tree_preview_keeps_selection_and_discards_closed_menus() {
    for server in [false, true] {
        let mut app = explorer(server).await;
        assert!(app.enter_named("catalog-components"));
        type_into(&mut app, "component-search", "tree");
        let folder = "gallery-tree-select-documents";
        let file = "gallery-tree-select-brief";
        assert!(app.focus_named(folder));
        app.press_key("right");
        assert_eq!(app.named_expanded(folder), Some(true));
        assert!(app.focus_named(folder));
        app.press_key("down");
        assert_eq!(app.focused_name().as_deref(), Some(file));
        app.press_key("enter");
        assert_eq!(app.selected_flag(file), Some(true));
        assert!(app.enter_named("gallery-tree-actions"));
        assert!(app.enter_named("gallery-tree-copy"));
        assert!(app.enter_named("gallery-tree-close-menu"));
        assert!(app.named_bounds("gallery-tree-last-action").is_none());
        assert!(app.named_bounds("gallery-tree-copy-name").is_none());
        assert!(app.focus_named(file));
        app.press_key("left");
        assert_eq!(app.focused_name().as_deref(), Some(folder));
        app.press_key("left");
        app.redraw();
        assert_eq!(app.named_expanded(folder), Some(false));
        assert!(app.named_bounds(file).is_none());
        assert!(!accessible(&app, "Project brief.pdf", "TreeItem"));
        assert!(app.named_bounds("gallery-tree-actions").is_none());
        assert!(app.enter_named("Tree"));
        assert!(app.enter_named("tree-open-documents"));
        assert_eq!(app.selected_flag("tree-select-brief"), Some(true));
        assert!(app.enter_named("tree-actions"));
        assert!(app.named_bounds("tree-copy-name").is_none());
        assert!(app.enter_named("tree-rename"));
        assert_eq!(
            app.named_text("tree-last-action").as_deref(),
            Some("Rename: Project brief.pdf")
        );
    }
}

#[valtron_test]
async fn folder_context_follows_focus_and_escape_returns_to_the_folder() {
    for server in [false, true] {
        let mut app = explorer(server).await;
        assert!(app.enter_named("Tree"));
        assert!(app.enter_named("tree-open-documents"));
        assert!(app.enter_named("tree-select-brief"));
        assert!(app.focus_named("tree-select-documents"));
        assert_eq!(app.selected_flag("tree-select-brief"), Some(true));
        app.press_key("shift-f10");
        assert_eq!(
            app.named_text("tree-menu-target").as_deref(),
            Some("Actions for Documents")
        );
        assert!(app.focus_named("tree-rename"));
        app.press_key("escape");
        assert!(app.named_bounds("tree-menu-target").is_none());
        assert_eq!(app.focused_name().as_deref(), Some("tree-select-documents"));
        assert!(app.named_bounds("tree-last-action").is_none());
        app.press_key("shift-f10");
        assert!(app.enter_named("tree-rename"));
        assert_eq!(
            app.named_text("tree-last-action").as_deref(),
            Some("Rename: Documents")
        );
    }
}

#[valtron_test]
async fn secondary_click_targets_the_invoked_row_instead_of_the_previous_selection() {
    for server in [false, true] {
        let mut app = explorer(server).await;
        assert!(app.enter_named("Tree"));
        assert!(app.enter_named("tree-open-documents"));
        let folder = "tree-select-documents";
        let file = "tree-select-brief";
        for (row, selected, expected) in [
            (file, folder, "Copy Path: Documents/Project brief.pdf"),
            (folder, file, "Copy Path: Documents"),
        ] {
            assert!(app.focus_named(selected));
            app.press_key("space");
            assert_eq!(app.selected_flag(selected), Some(true));
            let point = app.named_bounds(row).expect("Visible row").center();
            let before = face(&mut app, row);
            app.pointer_secondary_click(point);
            app.redraw();
            assert_eq!(app.selected_flag(selected), Some(true));
            assert_eq!(app.selected_flag(row), Some(false));
            assert_ne!(face(&mut app, row).background, before.background);
            assert_eq!(app.named_bounds("tree-open").is_some(), row == file);
            click(&mut app, "tree-copy");
            click(&mut app, "tree-copy-path");
            assert_eq!(
                app.named_text("tree-last-action").as_deref(),
                Some(expected)
            );
            assert!(app.named_bounds("tree-menu-target").is_none());
            assert_eq!(app.selected_flag(selected), Some(true));
            assert_eq!(app.selected_flag(row), Some(false));
            assert_eq!(app.focused_name().as_deref(), Some(row));
            assert_eq!(face(&mut app, row).background, before.background);
        }
    }
}

fn face(app: &mut HeadlessDesktop, name: &str) -> gpui::Quad {
    let bounds = app
        .named_bounds(name)
        .expect("Visible tree element")
        .scale(app.scale_factor());
    app.painted_quads()
        .into_iter()
        .find(|quad| quad.bounds == bounds)
        .unwrap_or_else(|| panic!("Find painted {name}"))
}

#[valtron_test]
async fn folder_menu_excludes_open_and_separates_delete() {
    for server in [false, true] {
        let mut app = explorer(server).await;
        assert!(app.enter_named("Tree"));
        assert!(app.focus_named("tree-select-documents"));
        app.press_key("shift-f10");
        assert!(app.named_bounds("tree-rename").is_some());
        assert!(!accessible(&app, "Open", "MenuItem"));
        assert!(app.named_bounds("tree-open").is_none());
        let divider = app
            .named_bounds("tree-delete-divider")
            .expect("Divider before Delete");
        assert!(divider.size.height > px(0.));
        assert!(divider.top() >= app.named_bounds("tree-copy").unwrap().bottom());
        assert!(divider.bottom() <= app.named_bounds("tree-delete").unwrap().top());
        assert!(app.enter_named("tree-delete"));
        assert_eq!(
            app.named_text("tree-last-action").as_deref(),
            Some("Delete: Documents")
        );
        assert_eq!(app.selected_flag("tree-select-documents"), Some(false));
    }
}

#[valtron_test]
async fn folder_row_toggles_on_click_and_space_selects_before_enter_rename() {
    for server in [false, true] {
        let mut app = explorer(server).await;
        assert!(app.enter_named("Tree"));
        let folder = "tree-select-documents";
        let file = "tree-select-brief";
        let start = app.named_bounds(folder).unwrap().center();
        let away = app.named_bounds("tree-reset").unwrap().center();
        app.pointer_press(start);
        app.pointer_drag(away);
        app.pointer_release(away);
        assert_eq!(app.named_expanded(folder), Some(false));
        assert_eq!(app.selected_flag(folder), Some(false));
        click(&mut app, folder);
        assert_eq!(app.named_expanded(folder), Some(true));
        assert_eq!(app.selected_flag(folder), Some(true));
        assert_eq!(
            app.named_text("tree-index").as_deref(),
            Some("Selected Index: 0")
        );
        assert!(app.focus_named(file));
        app.press_key("space");
        assert_eq!(
            app.named_text("tree-index").as_deref(),
            Some("Selected Index: 1")
        );
        assert!(app.named_bounds("tree-last-action").is_none());
        assert!(app.focus_named(file));
        app.press_key("enter");
        assert_eq!(
            app.named_text("tree-last-action").as_deref(),
            Some("Rename: Project brief.pdf")
        );
        click(&mut app, folder);
        assert_eq!(app.named_expanded(folder), Some(false));
        assert!(app.named_bounds(file).is_none());
        assert_eq!(app.named_text("tree-path").as_deref(), Some("Documents"));
        assert!(app.focus_named(folder));
        app.press_key("enter");
        assert_eq!(
            app.named_text("tree-last-action").as_deref(),
            Some("Rename: Documents")
        );
        assert_eq!(app.named_expanded(folder), Some(false));
    }
}

#[valtron_test]
async fn file_tree_appearance_tracks_focus_depth_and_selected_path() {
    for server in [false, true] {
        let mut app = explorer(server).await;
        assert!(app.enter_named("Tree"));
        let instructions = app
            .named_text("tree-instructions")
            .expect("Keyboard and pointer help");
        assert!(instructions.contains("Enter") && instructions.contains("Right-click"));
        assert!(app.named_bounds("tree-folder-closed").is_some());
        assert!(app.focus_named("tree-reset"));
        app.redraw();
        let frame = face(&mut app, "tree-rows");
        assert!(app.focus_named("tree-select-documents"));
        app.redraw();
        assert_ne!(face(&mut app, "tree-rows").border_color, frame.border_color);
        app.press_key("right");
        assert!(app.named_bounds("tree-folder-closed").is_none());
        let folder = app
            .named_bounds("tree-folder-open")
            .expect("Open folder icon");
        let file = app
            .named_bounds("tree-brief-icon")
            .expect("Child file icon");
        assert_eq!(file.left() - folder.left(), px(16.));
        assert!(app.enter_named("tree-select-brief"));
        let index = app.named_bounds("tree-index").unwrap();
        let path = app.named_bounds("tree-path").unwrap();
        assert!(path.left() >= index.right());
        assert!(path.top() >= app.named_bounds("tree-rows").unwrap().bottom());
        assert_eq!(
            app.named_text("tree-path").as_deref(),
            Some("Documents/Project brief.pdf")
        );
    }
}

async fn root_choices(server: bool, empty_first: bool) -> Vec<String> {
    let ctx = foundation_core::env::simulated_ctx(2435);
    let (view, core) = super::catalog_with_context(server, ctx).await;
    let mut app = HeadlessDesktop::open_with_launch(
        view,
        Some(core),
        size(px(1320.), px(900.)),
        super::native_theme().unwrap(),
        &super::launch_assets(),
        !server,
    );
    assert!(app.enter_named("Tree"));
    if empty_first {
        type_into(&mut app, "tree-filter", "missing");
        assert!(app.named_bounds("tree-select-documents").is_none());
        assert!(app.enter_named("tree-select-item"));
        assert_eq!(
            app.named_text("tree-current").as_deref(),
            Some("No selected file")
        );
        assert!(app.named_bounds("tree-index").is_none());
        assert!(app.named_bounds("tree-last-action").is_none());
        assert!(app.enter_named("tree-reset"));
    }
    let mut choices = Vec::new();
    for _ in 0..8 {
        assert!(app.enter_named("tree-select-item"));
        let path = app.named_text("tree-path").expect("Chosen root");
        assert!(matches!(path.as_str(), "Documents" | "Notes.txt"));
        choices.push(path);
    }
    choices
}

#[valtron_test]
async fn select_item_replays_root_choices_and_skips_an_empty_tree() {
    for server in [false, true] {
        let expected = root_choices(server, false).await;
        assert!(expected.iter().any(|path| path == "Documents"));
        assert!(expected.iter().any(|path| path == "Notes.txt"));
        assert_eq!(root_choices(server, true).await, expected);
    }
}

fn expect_focus(app: &mut HeadlessDesktop, name: &str) {
    assert_eq!(app.focused_name().as_deref(), Some(name));
}

#[valtron_test]
async fn tree_copy_arrows_accept_or_cancel_and_return_focus() {
    for server in [false, true] {
        let mut app = explorer(server).await;
        assert!(app.enter_named("Tree"));
        assert!(app.enter_named("tree-open-documents"));
        assert!(app.enter_named("tree-select-brief"));
        assert!(app.focus_named("tree-select-brief"));
        for cancel in [true, false] {
            app.press_key("shift-f10");
            expect_focus(&mut app, "tree-open");
            app.press_key("down");
            expect_focus(&mut app, "tree-rename");
            app.press_key("down");
            expect_focus(&mut app, "tree-copy");
            app.press_key("right");
            expect_focus(&mut app, "tree-copy-name");
            app.press_key("down");
            expect_focus(&mut app, "tree-copy-path");
            if cancel {
                app.press_key("escape");
                expect_focus(&mut app, "tree-copy");
                assert!(app.named_bounds("tree-copy-name").is_none());
                assert!(app.named_bounds("tree-rename").is_some());
                app.press_key("escape");
                assert!(app.named_bounds("tree-last-action").is_none());
            } else {
                app.press_key("enter");
                assert_eq!(
                    app.named_text("tree-last-action").as_deref(),
                    Some("Copy Path: Documents/Project brief.pdf")
                );
            }
            expect_focus(&mut app, "tree-select-brief");
            assert!(app.named_bounds("tree-menu-target").is_none());
        }
    }
}

fn command_count(app: &mut HeadlessDesktop, count: usize) {
    assert_eq!(
        app.named_text("tree-action-count"),
        Some(format!("Commands: {count}"))
    );
}

#[valtron_test]
async fn tree_commands_count_each_accepted_activation_once() {
    for server in [false, true] {
        let mut app = explorer(server).await;
        assert!(app.enter_named("Tree"));
        command_count(&mut app, 0);
        assert!(app.enter_named("tree-open-documents"));
        click(&mut app, "tree-select-brief");
        assert!(app.focus_named("tree-select-brief"));
        app.press_key("shift-f10");
        assert!(app.enter_named("tree-close-menu"));
        command_count(&mut app, 0);
        for (index, command) in ["open", "rename", "copy-name", "copy-path", "delete"]
            .into_iter()
            .enumerate()
        {
            assert!(app.enter_named("tree-actions"));
            if command.starts_with("copy-") {
                assert!(app.enter_named("tree-copy"));
            }
            command_count(&mut app, index);
            let name = format!("tree-{command}");
            if index % 2 == 0 {
                click(&mut app, &name);
            } else {
                assert!(app.enter_named(&name));
            }
            command_count(&mut app, index + 1);
            assert!(app.named_bounds("tree-menu-target").is_none());
        }
        assert!(app.focus_named("tree-select-brief"));
        app.press_key("enter");
        command_count(&mut app, 6);
        assert!(app.enter_named("tree-reset"));
        command_count(&mut app, 0);
    }
}

#[valtron_test]
async fn tree_back_closes_transient_menus_and_keeps_selection() {
    for server in [false, true] {
        let mut app = explorer(server).await;
        assert!(app.enter_named("catalog-components"));
        type_into(&mut app, "component-search", "tree");
        assert!(app.enter_named("Tree"));
        assert!(app.enter_named("tree-open-documents"));
        assert!(app.enter_named("tree-select-brief"));
        assert!(app.enter_named("tree-actions"));
        assert!(app.enter_named("tree-copy"));
        assert!(app.named_bounds("tree-copy-path").is_some());
        assert!(app.enter_named("panel-back"));
        assert_eq!(app.named_value("component-search").as_deref(), Some("tree"));
        expect_focus(&mut app, "Tree");
        assert_eq!(app.selected_flag("gallery-tree-select-brief"), Some(true));
        assert!(app.named_bounds("gallery-tree-menu-target").is_none());
        assert!(app.named_bounds("gallery-tree-copy-path").is_none());
        assert!(app.enter_named("Tree"));
        assert_eq!(app.selected_flag("tree-select-brief"), Some(true));
        assert!(app.named_bounds("tree-menu-target").is_none());
        assert!(app.named_bounds("tree-last-action").is_none());
    }
}
