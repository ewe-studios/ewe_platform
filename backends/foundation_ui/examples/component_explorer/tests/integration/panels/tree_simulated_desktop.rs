//! Verify the native accessibility tree, paint and 480x540 geometry for Tree.

use crate::simulated_tree::{click, open, secondary_click};
use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::{px, HeadlessDesktop};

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
        click(&mut app, "tree-select-src");
        click(&mut app, "tree-select-tree-rs");
        assert!(accessible(&app, "tree.rs", "TreeItem"));

        for command in ["open", "rename", "copy-name", "copy-path", "delete"] {
            focus(&mut app, "tree-select-tree-rs");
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
        focus(&mut app, "tree-select-src");
        app.press_key("shift-f10");
        assert!(!accessible(&app, "Open", "MenuItem"));
        assert!(accessible(&app, "Rename", "MenuItem"));
    }
}

#[valtron_test]
async fn tree_preview_collapse_removes_the_child_from_accessibility() {
    for server in [false, true] {
        let mut app = open(server).await;
        enter(&mut app, "catalog-components");
        crate::type_into(&mut app, "component-search", "tree");
        let folder = "gallery-tree-select-src";
        let file = "gallery-tree-select-tree-rs";
        focus(&mut app, folder);
        app.press_key("right");
        focus(&mut app, folder);
        app.press_key("down");
        app.press_key("enter");
        assert!(accessible(&app, "tree.rs", "TreeItem"));
        focus(&mut app, file);
        app.press_key("left");
        app.press_key("left");
        app.redraw();
        assert!(!accessible(&app, "tree.rs", "TreeItem"));
    }
}

fn face(app: &mut HeadlessDesktop, name: &str) -> Option<gpui::Quad> {
    let bounds = app
        .named_bounds(name)
        .expect("Show the tree element")
        .scale(app.scale_factor());
    app.painted_quads()
        .into_iter()
        .rev()
        .find(|quad| quad.bounds == bounds)
}

#[valtron_test]
async fn tree_secondary_click_paints_then_clears_each_target_highlight() {
    for server in [false, true] {
        let mut app = open(server).await;
        enter(&mut app, "Tree");
        click(&mut app, "tree-select-src");
        let folder = "tree-select-src";
        let file = "tree-select-tree-rs";
        for (row, selected) in [(file, folder), (folder, file)] {
            focus(&mut app, selected);
            app.press_key("space");
            let before = face(&mut app, row).map(|quad| quad.background);
            secondary_click(&mut app, row);
            assert_ne!(face(&mut app, row).map(|quad| quad.background), before);
            click(&mut app, "tree-copy");
            click(&mut app, "tree-copy-path");
            assert_eq!(face(&mut app, row).map(|quad| quad.background), before);
        }
    }
}

#[valtron_test]
async fn tree_folder_menu_places_a_positive_divider_between_copy_and_delete() {
    for server in [false, true] {
        let mut app = open(server).await;
        enter(&mut app, "Tree");
        focus(&mut app, "tree-select-src");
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
async fn tree_renderer_shows_frame_geometry_focus_depth_icons_and_selection_layout() {
    for server in [false, true] {
        let mut app = open(server).await;
        enter(&mut app, "Tree");

        let tree_bounds = app
            .named_bounds("tree-rows")
            .expect("Measure the tree frame");
        assert_eq!(tree_bounds.size.width, px(480.));
        assert_eq!(tree_bounds.size.height, px(540.));

        assert_eq!(
            app.image_source("tree-select-src-icon").as_deref(),
            Some("/explorer-media/folder.svg")
        );

        focus(&mut app, "tree-select-item");
        app.redraw();
        let unfocused_border = face(&mut app, "tree-rows")
            .expect("Paint the unfocused tree frame")
            .border_color;
        focus(&mut app, "tree-select-src");
        app.redraw();
        assert_ne!(
            face(&mut app, "tree-rows")
                .expect("Paint the focused tree frame")
                .border_color,
            unfocused_border
        );

        app.press_key("right");
        assert_eq!(
            app.image_source("tree-select-src-icon").as_deref(),
            Some("/explorer-media/folder-open.svg")
        );
        assert_eq!(
            app.image_source("tree-select-tree-rs-icon").as_deref(),
            Some("/explorer-media/file.svg")
        );

        let folder_icon = app
            .named_bounds("tree-select-src-icon")
            .expect("Draw the open folder icon");
        let file_icon = app
            .named_bounds("tree-select-tree-rs-icon")
            .expect("Draw the child file icon");
        assert_eq!(file_icon.left() - folder_icon.left(), px(16.));

        click(&mut app, "tree-select-tree-rs");
        let index = app.named_bounds("tree-index").unwrap();
        let path = app.named_bounds("tree-path").unwrap();
        assert!(path.left() >= index.right());
        assert!(path.top() >= app.named_bounds("tree-rows").unwrap().bottom());
    }
}
