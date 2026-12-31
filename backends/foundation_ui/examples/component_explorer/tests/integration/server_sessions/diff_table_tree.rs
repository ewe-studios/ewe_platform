//! Verify stateless signed server sessions independently for Diff, Table, and Tree.

use super::{named, Panel};
use foundation_core::valtron::valtron_test;

#[valtron_test]
async fn signed_diff_preserves_independent_sessions_and_options() {
    let mut first = Panel::open("Diff").await;
    let second = Panel::open("Diff").await;

    assert_eq!(
        named(&first.view, "diff-example-name")["text"],
        "Pull request"
    );
    first.tap("diff-next").await;
    assert_eq!(
        named(&first.view, "diff-line-1")["props"]["UTILITY_CLASSES"],
        "diff-line diff-removed diff-current editor-diff-code"
    );
    first.tap("diff-review-resolve").await;
    assert_eq!(
        named(&first.view, "diff-review-0-status")["text"],
        "Resolved"
    );
    first.tap("diff-mode-split").await;
    first.tap("diff-options").await;
    first.tap("diff-sub-example").await;
    first.tap("diff-ex-10").await;
    assert_eq!(
        named(&first.view, "diff-example-name")["text"],
        "Source file"
    );
    assert_eq!(
        named(&first.view, "diff-previous")["props"]["ENABLED"],
        "false"
    );
    assert_eq!(named(&first.view, "diff-next")["props"]["ENABLED"], "false");

    assert_eq!(
        named(&second.view, "diff-example-name")["text"],
        "Pull request"
    );
    assert_eq!(
        named(&second.view, "diff-review-0-status")["text"],
        "Review comment"
    );
    assert_eq!(named(&second.view, "diff-next")["props"]["ENABLED"], "true");
}

#[valtron_test]
async fn signed_table_updates_size_without_affecting_sibling_session() {
    let mut first = Panel::open("Table").await;
    let second = Panel::open("Table").await;

    assert_eq!(named(&first.view, "table-size")["text"], "Size: Medium");
    first.tap("table-size").await;
    first.tap("table-size-large").await;
    assert_eq!(named(&first.view, "table-size")["text"], "Size: Large");
    assert_eq!(named(&first.view, "table-header-shared")["text"], "Status");
    assert_eq!(
        named(&first.view, "table-default-total-amount")["text"],
        "$2,250.00"
    );
    assert_eq!(
        named(&first.view, "table-bordered-row-6-invoice")["text"],
        "INV006"
    );

    assert_eq!(named(&second.view, "table-size")["text"], "Size: Medium");
}

#[valtron_test]
async fn signed_tree_updates_expansion_selection_and_menu_independently() {
    let mut first = Panel::open("Tree").await;
    let second = Panel::open("Tree").await;

    first.tap("tree-select-src").await;
    first.tap("tree-select-tree-rs").await;
    assert_eq!(
        named(&first.view, "tree-path")["text"],
        "Selected: gpui-component/crates/component/src/tree.rs"
    );
    first.tap("tree-select-tree-rs-context").await;
    first.tap("tree-copy").await;
    first.tap("tree-copy-path").await;
    assert_eq!(
        named(&first.view, "tree-last-action")["text"],
        "Copying path: gpui-component/crates/component/src/tree.rs"
    );

    assert_eq!(
        named(&second.view, "tree-action-count")["text"],
        "Commands: 0"
    );
}
