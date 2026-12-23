use foundation_ui::components::collections::{
    Tree, TreeContextCommand, TreeEntry, TreeInputOutcome, TreeMenuState,
};

fn browser_tree() -> Tree {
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

    Tree::new("tree-rows", [root], "tree_action").with_file_rows()
}

#[test]
fn selecting_nested_mod_rs_keeps_display_parent_and_full_path_separate() {
    let mut tree = browser_tree();
    let mut menu = TreeMenuState::Closed;

    assert!(tree.expand("tree-select-src"));
    assert_eq!(
        tree.apply_input(&mut menu, "click:tree-select-mod-rs", |_| Some(0)),
        Some(TreeInputOutcome::Updated)
    );
    assert_eq!(tree.selected(), Some("tree-select-mod-rs"));
    assert_eq!(tree.selected_index(), Some(5));
    assert!(tree.entry("tree-select-src").unwrap().is_expanded());
    assert_eq!(
        tree.visible_selected_entry().unwrap().path(),
        "gpui-component/crates/component/src/list/mod.rs"
    );
    assert!(tree.entry("tree-select-list").is_none());
}

#[test]
fn clicking_expanded_folder_collapses_it_and_moves_selection() {
    let mut tree = browser_tree();
    let mut menu = TreeMenuState::Closed;

    assert!(tree.expand("tree-select-src"));
    assert!(tree.select("tree-select-tree-rs"));
    assert_eq!(tree.selected_index(), Some(4));

    assert_eq!(
        tree.apply_input(&mut menu, "click:tree-select-src", |_| Some(0)),
        Some(TreeInputOutcome::Updated)
    );
    assert!(!tree.entry("tree-select-src").unwrap().is_expanded());
    assert_eq!(tree.selected(), Some("tree-select-src"));
    assert_eq!(tree.selected_index(), Some(3));
}

#[test]
fn collapsing_parent_preserves_open_descendants() {
    let mut tree = browser_tree();
    assert!(tree.expand("tree-select-src"));
    assert!(tree.collapse("tree-select-crates"));
    assert!(!tree.entry("tree-select-crates").unwrap().is_expanded());
    assert!(tree.entry("tree-select-ui").unwrap().is_expanded());
    assert!(tree.entry("tree-select-src").unwrap().is_expanded());

    assert!(tree.expand("tree-select-crates"));
    assert!(tree.select("tree-select-tree-rs"));
    assert_eq!(tree.selected_index(), Some(4));
}

#[test]
fn empty_root_list_leaves_select_item_without_a_target() {
    let mut tree = Tree::new("tree-rows", Vec::<TreeEntry>::new(), "tree_action").with_file_rows();
    let mut menu = TreeMenuState::Closed;

    assert_eq!(
        tree.apply_input(&mut menu, "choose:root", |_| Some(0)),
        Some(TreeInputOutcome::Unchanged)
    );
    assert_eq!(tree.selected(), None);
    assert_eq!(tree.selected_index(), None);
}

#[test]
fn context_menu_commands_enforce_folder_and_submenu_rules() {
    let mut tree = browser_tree();
    let mut menu = TreeMenuState::Closed;

    assert!(tree.expand("tree-select-src"));
    assert!(tree.select("tree-select-tree-rs"));

    assert_eq!(
        tree.apply_input(&mut menu, "context:tree-select-src", |_| Some(0)),
        Some(TreeInputOutcome::Updated)
    );
    assert_eq!(tree.apply_menu_command(&mut menu, "open"), None);
    assert_eq!(tree.apply_menu_command(&mut menu, "copy-name"), None);
    assert_eq!(
        tree.apply_menu_command(&mut menu, "copy"),
        Some(TreeInputOutcome::Updated)
    );
    let outcome = tree.apply_menu_command(&mut menu, "copy-path");
    match outcome {
        Some(TreeInputOutcome::Command(event)) => {
            assert_eq!(event.command, TreeContextCommand::CopyPath);
            assert_eq!(
                event.log_line(),
                "Copying path: gpui-component/crates/component/src"
            );
        }
        other => panic!("Expected CopyPath command, got {other:?}"),
    }
    assert_eq!(menu, TreeMenuState::Closed);
    assert_eq!(tree.selected(), Some("tree-select-tree-rs"));
}
