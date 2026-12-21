//! Verify the native accessibility tree, paint and geometry, and seeded root choices.

use crate::simulated_tree::{click, open, secondary_click};
use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

fn enter(app: &mut HeadlessDesktop, name: &str) {
    assert!(app.enter_named(name), "Activate {name}");
}

fn focus(app: &mut HeadlessDesktop, name: &str) {
    assert!(app.focus_named(name), "Focus {name}");
}

fn accessible(app: &HeadlessDesktop, label: &str, role: &str) -> bool {
    let tree: serde_json::Value = serde_json::from_str(
        &app.current_accessibility_tree()
            .expect("Read the accessibility tree"),
    )
    .expect("Parse the accessibility tree");
    tree["nodes"]
        .as_object()
        .expect("Read accessible nodes")
        .values()
        .any(|node| node["aria"]["label"] == label && node["aria"]["role"] == role)
}

#[valtron_test]
async fn tree_accessible_roles_follow_rows_and_command_menus() {
    for server in [false, true] {
        let mut app = open(server).await;
        enter(&mut app, "Tree");
        click(&mut app, "tree-select-documents-expansion");
        click(&mut app, "tree-select-brief");
        assert!(accessible(&app, "Project brief.pdf", "TreeItem"));

        for command in ["open", "rename", "copy-name", "copy-path", "delete"] {
            focus(&mut app, "tree-select-brief");
            app.press_key("shift-f10");
            assert!(accessible(&app, "Open", "MenuItem"), "Menu for {command}");
            if command.starts_with("copy-") {
                enter(&mut app, "tree-copy");
                assert!(accessible(&app, "Name", "MenuItem"), "Menu for {command}");
                assert!(accessible(&app, "Path", "MenuItem"), "Menu for {command}");
            }
            let name = format!("tree-{command}");
            if command == "open" {
                click(&mut app, &name);
            } else {
                enter(&mut app, &name);
            }
        }
        enter(&mut app, "tree-reset");
        focus(&mut app, "tree-select-documents");
        app.press_key("shift-f10");
        assert!(!accessible(&app, "Open", "MenuItem"));
    }
}

#[valtron_test]
async fn tree_preview_collapse_removes_the_child_from_accessibility() {
    for server in [false, true] {
        let mut app = open(server).await;
        enter(&mut app, "catalog-components");
        crate::type_into(&mut app, "component-search", "tree");
        let folder = "gallery-tree-select-documents";
        let file = "gallery-tree-select-brief";
        focus(&mut app, folder);
        app.press_key("right");
        focus(&mut app, folder);
        app.press_key("down");
        app.press_key("enter");
        enter(&mut app, "gallery-tree-actions");
        enter(&mut app, "gallery-tree-copy");
        enter(&mut app, "gallery-tree-close-menu");
        focus(&mut app, file);
        app.press_key("left");
        app.press_key("left");
        app.redraw();
        assert!(!accessible(&app, "Project brief.pdf", "TreeItem"));
    }
}

fn face(app: &mut HeadlessDesktop, name: &str) -> gpui::Quad {
    let bounds = app
        .named_bounds(name)
        .expect("Show the tree element")
        .scale(app.scale_factor());
    app.painted_quads()
        .into_iter()
        .find(|quad| quad.bounds == bounds)
        .unwrap_or_else(|| panic!("Find painted {name}"))
}

#[valtron_test]
async fn tree_secondary_click_paints_then_clears_each_target_highlight() {
    for server in [false, true] {
        let mut app = open(server).await;
        enter(&mut app, "Tree");
        enter(&mut app, "tree-open-documents");
        let folder = "tree-select-documents";
        let file = "tree-select-brief";
        for (row, selected) in [(file, folder), (folder, file)] {
            focus(&mut app, selected);
            app.press_key("space");
            let before = face(&mut app, row);
            secondary_click(&mut app, row);
            assert_ne!(face(&mut app, row).background, before.background);
            click(&mut app, "tree-copy");
            click(&mut app, "tree-copy-path");
            assert_eq!(face(&mut app, row).background, before.background);
        }
    }
}

#[valtron_test]
async fn tree_folder_menu_places_a_positive_divider_between_copy_and_delete() {
    for server in [false, true] {
        let mut app = open(server).await;
        enter(&mut app, "Tree");
        focus(&mut app, "tree-select-documents");
        app.press_key("shift-f10");
        let divider = app
            .named_bounds("tree-delete-divider")
            .expect("Draw a divider before Delete");
        assert!(divider.size.height > px(0.));
        assert!(divider.top() >= app.named_bounds("tree-copy").unwrap().bottom());
        assert!(divider.bottom() <= app.named_bounds("tree-delete").unwrap().top());
    }
}

#[valtron_test]
async fn tree_renderer_shows_focus_depth_icons_and_selection_layout() {
    for server in [false, true] {
        let mut app = open(server).await;
        enter(&mut app, "Tree");
        assert!(app.named_bounds("tree-folder-closed").is_some());
        focus(&mut app, "tree-reset");
        app.redraw();
        let frame = face(&mut app, "tree-rows");
        focus(&mut app, "tree-select-documents");
        app.redraw();
        assert_ne!(face(&mut app, "tree-rows").border_color, frame.border_color);

        app.press_key("right");
        assert!(app.named_bounds("tree-folder-closed").is_none());
        let folder = app
            .named_bounds("tree-folder-open")
            .expect("Draw the open folder icon");
        let file = app
            .named_bounds("tree-brief-icon")
            .expect("Draw the child file icon");
        assert_eq!(file.left() - folder.left(), px(16.));

        enter(&mut app, "tree-select-brief");
        let index = app.named_bounds("tree-index").unwrap();
        let path = app.named_bounds("tree-path").unwrap();
        assert!(path.left() >= index.right());
        assert!(path.top() >= app.named_bounds("tree-rows").unwrap().bottom());
    }
}

async fn root_choices(server: bool, empty_first: bool) -> Vec<String> {
    let ctx = foundation_core::env::simulated_ctx(2435);
    let (view, core) = crate::catalog_with_context(server, ctx).await;
    let mut app = HeadlessDesktop::open_with_launch(
        view,
        Some(core),
        size(px(1320.), px(900.)),
        crate::native_theme().unwrap(),
        &crate::launch_assets(),
        !server,
    );
    enter(&mut app, "Tree");
    if empty_first {
        crate::type_into(&mut app, "tree-filter", "missing");
        enter(&mut app, "tree-select-item");
        enter(&mut app, "tree-reset");
    }

    let mut choices = Vec::new();
    for _ in 0..8 {
        enter(&mut app, "tree-select-item");
        let path = app.named_text("tree-path").expect("Read the chosen root");
        assert!(matches!(path.as_str(), "Documents" | "Notes.txt"));
        choices.push(path);
    }
    choices
}

#[valtron_test]
async fn tree_seed_repeats_root_choices_after_an_empty_attempt() {
    for server in [false, true] {
        let expected = root_choices(server, false).await;
        assert!(expected.iter().any(|path| path == "Documents"));
        assert!(expected.iter().any(|path| path == "Notes.txt"));
        assert_eq!(root_choices(server, true).await, expected);
    }
}
