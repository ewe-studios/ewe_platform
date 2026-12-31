//! Verify `Tree`, `TreeEntry`, `TreeIcons`, `TreeMenuState`, and context menus.

use foundation_ui::components::collections::{
    Tree, TreeCommandEvent, TreeContextCommand, TreeContextMenuConfig, TreeContextMenuLabels,
    TreeEntry, TreeIcons, TreeInputOutcome, TreeMenuState,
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

fn collect_text(node: &Html, out: &mut String) {
    if let Some(text) = &node.text {
        out.push_str(text.as_ref());
    }
    for child in &node.children {
        collect_text(child, out);
    }
}

fn text_by_id(root: &Html, id: &str) -> String {
    let node = find_by_id(root, id).unwrap_or_else(|| panic!("Missing node with id {id:?}"));
    let mut out = String::new();
    collect_text(node, &mut out);
    out
}

fn collect_row_ids(node: &Html, out: &mut Vec<String>) {
    if has_class(node, "tree-item") {
        if let Some(id) = attr(node, "id") {
            out.push(String::from(id));
        }
    }
    for child in &node.children {
        collect_row_ids(child, out);
    }
}

fn sample_icons() -> TreeIcons {
    TreeIcons {
        folder: "/explorer-media/folder.svg".into(),
        folder_open: "/explorer-media/folder-open.svg".into(),
        file: "/explorer-media/file.svg".into(),
        classes: "kit-tree-icon".into(),
        size: 16,
    }
}

fn sample_tree() -> Tree {
    let root = TreeEntry::new("tree-select-gpui-component", "gpui-component")
        .with_path("gpui-component")
        .with_expanded(true)
        .with_child(
            TreeEntry::new("tree-select-crates", "crates")
                .with_path("gpui-component/crates")
                .with_expanded(true)
                .with_child(
                    TreeEntry::new("tree-select-ui", "ui")
                        .with_path("gpui-component/crates/component")
                        .with_expanded(true)
                        .with_child(
                            TreeEntry::new("tree-select-src", "src")
                                .with_path("gpui-component/crates/component/src")
                                .with_child(
                                    TreeEntry::new("tree-select-tree-rs", "tree.rs")
                                        .with_path("gpui-component/crates/component/src/tree.rs"),
                                )
                                .with_child(
                                    TreeEntry::new("tree-select-mod-rs", "mod.rs").with_path(
                                        "gpui-component/crates/component/src/list/mod.rs",
                                    ),
                                ),
                        )
                        .with_child(
                            TreeEntry::new("tree-select-cargo-toml", "Cargo.toml")
                                .with_path("gpui-component/crates/component/Cargo.toml"),
                        ),
                )
                .with_child(
                    TreeEntry::new("tree-select-story", "story")
                        .with_path("gpui-component/crates/story")
                        .with_child(
                            TreeEntry::new("tree-select-tree_story-rs", "tree_story.rs")
                                .with_path("gpui-component/crates/story/src/stories/tree_story.rs"),
                        )
                        .with_child(
                            TreeEntry::new("tree-select-gallery-rs", "gallery.rs")
                                .with_path("gpui-component/crates/story/src/gallery.rs"),
                        ),
                ),
        )
        .with_child(
            TreeEntry::new("tree-select-readme-md", "README.md")
                .with_path("gpui-component/README.md"),
        );

    Tree::new("tree-rows", [root], "tree_action")
        .with_file_rows()
        .with_icons(sample_icons())
        .with_expansion_action("tree_action", "Expand folder", "Collapse folder")
        .with_context_action("tree_action")
}

fn menu_config(attach_state: bool) -> TreeContextMenuConfig {
    TreeContextMenuConfig {
        prefix: "tree".into(),
        action: "tree_menu_action".into(),
        value_prefix: "Tree/".into(),
        arrow_asset: "/explorer-media/chevron-right.svg".into(),
        attach_state,
    }
}

fn menu_labels(target: &str) -> TreeContextMenuLabels {
    TreeContextMenuLabels {
        title: format!("Actions for {target}").into(),
        open: "Open".into(),
        rename: "Rename".into(),
        rename_shortcut: "Enter".into(),
        copy: "Copy".into(),
        copy_name: "Name".into(),
        copy_path: "Path".into(),
        delete: "Delete".into(),
        close: "Close file menu".into(),
    }
}

#[test]
fn tree_renders_visible_hierarchy_depths_icons_and_controls() {
    let tree = sample_tree();
    assert_eq!(tree.root_count(), 1);
    assert!(tree.contains("tree-select-gpui-component"));
    assert!(tree.contains("tree-select-tree-rs"));
    assert!(!tree.contains("tree-select-missing"));
    assert!(tree.is_folder("tree-select-src"));
    assert!(!tree.is_folder("tree-select-readme-md"));

    let entry = tree
        .entry("tree-select-mod-rs")
        .expect("Locate nested mod.rs entry");
    assert_eq!(entry.key(), "tree-select-mod-rs");
    assert_eq!(entry.label(), "mod.rs");
    assert_eq!(
        entry.path(),
        "gpui-component/crates/component/src/list/mod.rs"
    );
    assert!(!entry.is_folder());
    assert!(entry.children().is_empty());

    let plain_entry = TreeEntry::new("plain-file", "notes.txt");
    assert_eq!(plain_entry.path(), "notes.txt");

    let html = tree.render();
    assert_eq!(attr(&html, "id"), Some("tree-rows"));
    assert!(has_class(&html, "collection-tree"));
    assert!(has_class(&html, "file-tree"));

    let mut visible_ids = Vec::new();
    collect_row_ids(&html, &mut visible_ids);
    assert_eq!(
        visible_ids,
        vec![
            "tree-select-gpui-component",
            "tree-select-crates",
            "tree-select-ui",
            "tree-select-src",
            "tree-select-cargo-toml",
            "tree-select-story",
            "tree-select-readme-md",
        ]
    );

    let root_row = find_by_id(&html, "tree-select-gpui-component").expect("Root row");
    assert!(has_class(root_row, "tree-depth-0"));
    assert_eq!(attr(root_row, "expanded"), Some("true"));

    let crates_row = find_by_id(&html, "tree-select-crates").expect("Crates row");
    assert!(has_class(crates_row, "tree-depth-1"));

    let ui_row = find_by_id(&html, "tree-select-ui").expect("Ui row");
    assert!(has_class(ui_row, "tree-depth-2"));

    let src_row = find_by_id(&html, "tree-select-src").expect("Src row");
    assert!(has_class(src_row, "tree-depth-3"));
    assert_eq!(attr(src_row, "expanded"), Some("false"));

    let root_icon = find_by_id(&html, "tree-select-gpui-component-icon").expect("Root icon");
    assert_eq!(
        attr(root_icon, "source"),
        Some("/explorer-media/folder-open.svg")
    );
    assert_eq!(attr(root_icon, "width"), Some("16"));
    assert_eq!(attr(root_icon, "height"), Some("16"));

    let src_icon = find_by_id(&html, "tree-select-src-icon").expect("Src icon");
    assert_eq!(attr(src_icon, "source"), Some("/explorer-media/folder.svg"));

    let readme_icon = find_by_id(&html, "tree-select-readme-md-icon").expect("Readme icon");
    assert_eq!(
        attr(readme_icon, "source"),
        Some("/explorer-media/file.svg")
    );

    let src_toggle = find_by_id(&html, "tree-select-src-expansion").expect("Src expansion button");
    assert_eq!(attr(src_toggle, "value"), Some("expand:tree-select-src"));
    assert_eq!(attr(src_toggle, "hidden"), Some("true"));

    let src_context = find_by_id(&html, "tree-select-src-context").expect("Src context button");
    assert_eq!(attr(src_context, "value"), Some("context:tree-select-src"));
    assert_eq!(attr(src_context, "hidden"), Some("true"));
}

#[test]
fn tree_expand_collapse_toggle_and_retained_selection_work() {
    let mut tree = sample_tree();

    assert!(tree.selected().is_none());
    assert!(tree.visible_selected_entry().is_none());
    assert!(tree.selected_index().is_none());
    assert!(tree
        .render_selection_details(
            "idx",
            "path",
            |i| format!("{i}").into(),
            |p| String::from(p).into(),
        )
        .is_none());

    // Hidden child cannot be selected until parent expands.
    assert!(!tree.select("tree-select-tree-rs"));
    // Leaf cannot expand or collapse.
    assert!(!tree.expand("tree-select-readme-md"));
    assert!(!tree.collapse("tree-select-readme-md"));
    assert!(!tree.toggle("tree-select-readme-md"));

    // Expand src and select tree.rs.
    assert!(tree.expand("tree-select-src"));
    assert!(!tree.expand("tree-select-src"));
    assert!(tree.select("tree-select-tree-rs"));
    assert!(!tree.select("tree-select-tree-rs"));
    assert_eq!(tree.selected(), Some("tree-select-tree-rs"));
    assert_eq!(tree.selected_index(), Some(4));

    let footer = tree
        .render_selection_details(
            "tree-index",
            "tree-path",
            |index| format!("Selected Index: {index}").into(),
            |path| format!("Selected: {path}").into(),
        )
        .expect("Visible selection renders footer");
    assert!(has_class(&footer, "kit-tree-footer"));
    assert_eq!(text_by_id(&footer, "tree-index"), "Selected Index: 4");
    assert_eq!(
        text_by_id(&footer, "tree-path"),
        "Selected: gpui-component/crates/component/src/tree.rs"
    );

    // Collapsing ancestor keeps selection and open descendants.
    assert!(tree.collapse("tree-select-crates"));
    assert!(!tree.collapse("tree-select-crates"));
    assert_eq!(tree.selected(), Some("tree-select-tree-rs"));
    assert!(tree.visible_selected_entry().is_none());
    assert!(tree.selected_index().is_none());
    assert!(tree.entry("tree-select-ui").unwrap().is_expanded());
    assert!(tree.entry("tree-select-src").unwrap().is_expanded());

    // Toggling crates back open restores visible selection and index.
    assert!(tree.toggle("tree-select-crates"));
    assert_eq!(tree.selected(), Some("tree-select-tree-rs"));
    assert_eq!(tree.selected_index(), Some(4));
}

#[test]
fn tree_disabled_entries_and_custom_icons_are_respected() {
    let custom_icon = Html::view_element(
        "Image",
        vec![
            ("id".into(), "custom-row-icon".into()),
            ("source".into(), "/custom.svg".into()),
        ],
        true,
    );
    let mut tree = Tree::new(
        "disabled-tree",
        [
            TreeEntry::new("root-a", "Root A")
                .with_icon(custom_icon)
                .with_expanded(true)
                .with_child(TreeEntry::new("disabled-child", "Locked").with_enabled(false)),
            TreeEntry::new("disabled-root", "Disabled Root")
                .with_enabled(false)
                .with_child(TreeEntry::new("hidden-leaf", "Hidden")),
        ],
        "row_action",
    )
    .with_expansion_action("row_action", "Open", "Close")
    .with_context_action("row_action");

    assert!(!tree.select("disabled-child"));
    assert!(!tree.select("disabled-root"));
    assert!(!tree.select_root_at(1));
    assert!(!tree.select_root_at(99));
    assert!(!tree.expand("disabled-root"));
    assert!(tree.select_root_at(0));
    assert_eq!(tree.selected(), Some("root-a"));

    let html = tree.render();
    assert!(has_class(&html, "collection-tree"));
    assert!(!has_class(&html, "file-tree"));
    assert!(find_by_id(&html, "custom-row-icon").is_some());
    assert!(find_by_id(&html, "root-a-context").is_some());
    assert!(find_by_id(&html, "disabled-root-context").is_none());
    assert!(find_by_id(&html, "disabled-child-context").is_none());
    // Without with_file_rows, folder expansion toggles stay visible.
    let toggle = find_by_id(&html, "root-a-expansion").expect("Root expansion button");
    assert_eq!(attr(toggle, "hidden"), None);
}

#[test]
fn tree_apply_input_handles_click_select_expand_collapse_choose_and_rename() {
    let mut tree = sample_tree();
    let mut menu = TreeMenuState::Closed;

    // Select without toggling folder expansion.
    assert_eq!(
        tree.apply_input(&mut menu, "select:tree-select-src", |_| Some(0)),
        Some(TreeInputOutcome::Updated)
    );
    assert_eq!(tree.selected(), Some("tree-select-src"));
    assert!(!tree.entry("tree-select-src").unwrap().is_expanded());

    // Explicit expand and collapse do not alter selection.
    assert_eq!(
        tree.apply_input(&mut menu, "expand:tree-select-src", |_| Some(0)),
        Some(TreeInputOutcome::Updated)
    );
    assert!(tree.entry("tree-select-src").unwrap().is_expanded());
    assert_eq!(tree.selected(), Some("tree-select-src"));

    assert_eq!(
        tree.apply_input(&mut menu, "collapse:tree-select-src", |_| Some(0)),
        Some(TreeInputOutcome::Updated)
    );
    assert!(!tree.entry("tree-select-src").unwrap().is_expanded());

    // Expand/collapse rejected on leaf file.
    assert_eq!(
        tree.apply_input(&mut menu, "expand:tree-select-readme-md", |_| Some(0)),
        None
    );
    assert_eq!(
        tree.apply_input(&mut menu, "collapse:tree-select-readme-md", |_| Some(0)),
        None
    );

    // Click toggles folder and selects it.
    assert_eq!(
        tree.apply_input(&mut menu, "click:tree-select-src", |_| Some(0)),
        Some(TreeInputOutcome::Updated)
    );
    assert!(tree.entry("tree-select-src").unwrap().is_expanded());
    assert_eq!(tree.selected(), Some("tree-select-src"));

    // Rename requires row to be currently selected.
    assert_eq!(
        tree.apply_input(&mut menu, "rename:tree-select-tree-rs", |_| Some(0)),
        None
    );
    assert_eq!(
        tree.apply_input(&mut menu, "click:tree-select-tree-rs", |_| Some(0)),
        Some(TreeInputOutcome::Updated)
    );
    let rename = tree.apply_input(&mut menu, "rename:tree-select-tree-rs", |_| Some(0));
    assert_eq!(
        rename,
        Some(TreeInputOutcome::Command(TreeCommandEvent {
            command: TreeContextCommand::Rename,
            key: String::from("tree-select-tree-rs"),
            label: String::from("tree.rs"),
            path: String::from("gpui-component/crates/component/src/tree.rs"),
        }))
    );

    // Choose root selects single root without calling chooser.
    assert_eq!(
        tree.apply_input(&mut menu, "choose:root", |_| unreachable!("Single root")),
        Some(TreeInputOutcome::Updated)
    );
    assert_eq!(tree.selected(), Some("tree-select-gpui-component"));

    // Multi-root tree uses chooser index modulo root count.
    let mut multi = Tree::new(
        "multi-root",
        [
            TreeEntry::new("r0", "First"),
            TreeEntry::new("r1", "Second"),
            TreeEntry::new("r2", "Third"),
        ],
        "multi_action",
    );
    assert_eq!(
        multi.apply_input(&mut menu, "choose:root", |count| {
            assert_eq!(count, 3);
            Some(5)
        }),
        Some(TreeInputOutcome::Updated)
    );
    assert_eq!(multi.selected(), Some("r2"));

    // Unknown operation or key returns None.
    assert_eq!(
        tree.apply_input(&mut menu, "unknown:tree-select-src", |_| Some(0)),
        None
    );
    assert_eq!(
        tree.apply_input(&mut menu, "click:nonexistent", |_| Some(0)),
        None
    );
}

#[test]
fn tree_context_menu_state_commands_and_rendering_work_for_files_and_folders() {
    let mut tree = sample_tree();
    let mut menu = TreeMenuState::Closed;
    assert_eq!(menu.target(), None);
    assert!(!menu.is_copy_open());
    assert!(!menu.toggle_copy());
    assert!(tree
        .render_context_menu(&menu, &menu_config(false), menu_labels("tree.rs"))
        .is_none());

    assert!(tree.expand("tree-select-src"));
    assert!(tree.select("tree-select-tree-rs"));

    // Context menu on file exposes Open, Rename, Copy, Delete, and Copy submenu.
    assert_eq!(
        tree.apply_input(&mut menu, "context:tree-select-tree-rs", |_| Some(0)),
        Some(TreeInputOutcome::Updated)
    );
    assert_eq!(menu.target(), Some("tree-select-tree-rs"));

    let file_popup = tree
        .render_context_menu(&menu, &menu_config(true), menu_labels("tree.rs"))
        .expect("File context menu renders");
    assert_eq!(attr(&file_popup, "id"), Some("tree-file-menu"));
    assert!(has_class(&file_popup, "popup-anchor-tree-select-tree-rs"));
    assert!(find_by_id(&file_popup, "tree-open").is_some());
    assert!(find_by_id(&file_popup, "tree-rename").is_some());
    assert_eq!(text_by_id(&file_popup, "tree-rename-shortcut"), "Enter");
    assert!(find_by_id(&file_popup, "tree-copy").is_some());
    assert!(find_by_id(&file_popup, "tree-delete-divider").is_some());
    assert!(find_by_id(&file_popup, "tree-delete").is_some());
    assert!(find_by_id(&file_popup, "tree-close-menu").is_some());
    assert!(find_by_id(&file_popup, "tree-copy-name").is_none());

    // Open Copy submenu and verify Name / Path items appear.
    assert_eq!(
        tree.apply_menu_command(&mut menu, "copy"),
        Some(TreeInputOutcome::Updated)
    );
    assert!(menu.is_copy_open());
    let copy_popup = tree
        .render_context_menu(&menu, &menu_config(false), menu_labels("tree.rs"))
        .expect("Copy submenu renders");
    assert!(find_by_id(&copy_popup, "tree-copy-name").is_some());
    assert!(find_by_id(&copy_popup, "tree-copy-path").is_some());

    // Invoke Open, CopyName, CopyPath, Delete, and check log lines.
    let copy_name = tree.apply_menu_command(&mut menu, "copy-name");
    match copy_name {
        Some(TreeInputOutcome::Command(event)) => {
            assert_eq!(event.command, TreeContextCommand::CopyName);
            assert_eq!(event.log_line(), "Copying name: tree.rs");
        }
        other => panic!("Expected CopyName, got {other:?}"),
    }
    assert_eq!(menu, TreeMenuState::Closed);

    menu.open("tree-select-tree-rs");
    let open_evt = tree.apply_menu_command(&mut menu, "open");
    match open_evt {
        Some(TreeInputOutcome::Command(event)) => {
            assert_eq!(event.command, TreeContextCommand::Open);
            assert_eq!(
                event.log_line(),
                "Opening: tree.rs (gpui-component/crates/component/src/tree.rs)"
            );
        }
        other => panic!("Expected Open, got {other:?}"),
    }

    menu.open("tree-select-tree-rs");
    let delete_evt = tree.apply_menu_command(&mut menu, "delete");
    match delete_evt {
        Some(TreeInputOutcome::Command(event)) => {
            assert_eq!(event.command, TreeContextCommand::Delete);
            assert_eq!(
                event.log_line(),
                "Deleting: tree.rs (gpui-component/crates/component/src/tree.rs)"
            );
        }
        other => panic!("Expected Delete, got {other:?}"),
    }

    // Folder context menu omits Open and closes cleanly with close-menu.
    menu.open("tree-select-src");
    let folder_popup = tree
        .render_context_menu(&menu, &menu_config(false), menu_labels("src"))
        .expect("Folder context menu renders");
    assert!(find_by_id(&folder_popup, "tree-open").is_none());
    assert!(find_by_id(&folder_popup, "tree-rename").is_some());
    assert_eq!(tree.apply_menu_command(&mut menu, "open"), None);
    assert_eq!(
        tree.apply_menu_command(&mut menu, "close-menu"),
        Some(TreeInputOutcome::Updated)
    );
    assert_eq!(menu, TreeMenuState::Closed);
}
