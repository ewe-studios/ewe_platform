use foundation_core::valtron::valtron_test;

use super::{
    super::{named, tap},
    open,
};

// WHY: Each Collection sample must use its real public component and named route.
// WHAT: Exercise an independent detail command for every interactive sample.
#[valtron_test]
async fn collection_details_demonstrate_the_eight_named_controls() {
    let (core, mut table) = open("DataTable").await;
    tap(&core, &mut table, "data-table-select-notes").await;
    tap(&core, &mut table, "data-table-sort-title").await;
    assert_eq!(
        named(&table, "data-table-selection")["text"],
        "Selected: Notes"
    );
    tap(&core, &mut table, "data-table-load-more").await;
    assert_eq!(
        named(&table, "data-table-selection")["text"],
        "Selected: Notes"
    );
    assert_eq!(named(&table, "data-table-select-guide")["text"], "Guide");

    let (core, mut empty) = open("Empty").await;
    assert_eq!(
        named(&empty, "empty-message")["props"]["A11Y_LABEL"],
        "No saved files"
    );
    tap(&core, &mut empty, "empty-add-file").await;
    assert_eq!(
        named(&empty, "empty-current-file")["text"],
        "Project brief.pdf"
    );

    let (core, mut list) = open("List").await;
    tap(&core, &mut list, "list-go-to").await;
    assert_eq!(named(&list, "list-current")["text"], "Selected: Item 50");

    let (core, mut pagination) = open("Pagination").await;
    tap(&core, &mut pagination, "pagination-next").await;
    assert_eq!(
        named(&pagination, "pagination-current")["text"],
        "Page 2 of 50"
    );
    assert_eq!(
        named(&pagination, "pagination-locked-next")["props"]["ENABLED"],
        "false"
    );

    let (core, mut scrollbar) = open("Scrollbar").await;
    tap(&core, &mut scrollbar, "scrollbar-change-side").await;
    assert_eq!(named(&scrollbar, "scrollbar-side")["text"], "Top and left");

    let (core, mut table) = open("Table").await;
    tap(&core, &mut table, "table-change-style").await;
    assert_eq!(named(&table, "table-header-shared")["text"], "Status");
    assert_eq!(named(&table, "table-style")["text"], "Bordered");

    let (core, mut tree) = open("Tree").await;
    tap(&core, &mut tree, "tree-select-src").await;
    tap(&core, &mut tree, "tree-select-tree-rs").await;
    assert_eq!(
        named(&tree, "tree-path")["text"],
        "Selected: gpui-component/crates/component/src/tree.rs"
    );

    let (core, mut rows) = open("VirtualList").await;
    tap(&core, &mut rows, "virtual-list-restore").await;
    assert_eq!(
        named(&rows, "virtual-list-current")["text"],
        "Selected: Row 50"
    );
    tap(&core, &mut rows, "virtual-list-next").await;
    assert_eq!(
        named(&rows, "virtual-list-current")["text"],
        "Selected: Row 51"
    );
}
