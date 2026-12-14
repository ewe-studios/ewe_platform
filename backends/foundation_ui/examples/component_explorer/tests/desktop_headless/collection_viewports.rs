//! Check the approved long-list behaviors with desktop pointer and key input.

use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::{px, HeadlessDesktop};
use gpui::{point, Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};

use super::{explorer, type_into};

fn tap(desktop: &mut HeadlessDesktop, name: &str) {
    assert!(desktop.enter_named(name), "Activate {name}");
    desktop.redraw();
}

fn wheel(desktop: &mut HeadlessDesktop, name: &str, x: f32, y: f32) {
    let bounds = desktop
        .named_bounds(name)
        .unwrap_or_else(|| panic!("Measure {name}"));
    desktop.scroll_event(ScrollEvent {
        position: bounds.center(),
        delta: ScrollDelta::Pixels(point(px(x), px(y))),
        modifiers: Modifiers::default(),
        touch_phase: TouchPhase::Moved,
        source: ScrollSource::Pointer,
    });
    desktop.redraw();
}

fn visible_row(desktop: &HeadlessDesktop, viewport: &str, row: &str) -> bool {
    let Some(viewport) = desktop.named_bounds(viewport) else {
        return false;
    };
    desktop
        .named_bounds(row)
        .is_some_and(|row| row.top() >= viewport.top() && row.bottom() <= viewport.bottom())
}

// WHY: A collection sample must use the actual named viewport for loading and returning.
// WHAT: Scroll to append a batch, then jump to the top and restore the selected virtual row.
#[valtron_test]
async fn collection_viewports_load_and_restore_named_rows_in_both_modes() {
    for server in [false, true] {
        let mut desktop = explorer(server).await;
        tap(&mut desktop, "DataTable");
        tap(&mut desktop, "data-table-select-notes");
        tap(&mut desktop, "data-table-sort-title");
        assert_eq!(desktop.selected_flag("data-table-select-notes"), Some(true));
        assert_eq!(
            desktop.named_text("data-table-loading").as_deref(),
            Some("One batch loaded")
        );
        for _ in 0..4 {
            wheel(&mut desktop, "data-table-viewport", 0., -160.);
        }
        assert_eq!(
            desktop.named_text("data-table-loading").as_deref(),
            Some("Two batches loaded")
        );
        wheel(&mut desktop, "data-table-viewport", 0., -240.);
        assert_eq!(
            desktop.named_text("data-table-loading").as_deref(),
            Some("Two batches loaded")
        );
        tap(&mut desktop, "panel-back");
        tap(&mut desktop, "VirtualList");
        tap(&mut desktop, "virtual-list-restore");
        assert!(visible_row(
            &desktop,
            "virtual-list-rows",
            "virtual-list-row-50"
        ));
        tap(&mut desktop, "virtual-list-top");
        assert!(visible_row(
            &desktop,
            "virtual-list-rows",
            "virtual-list-row-1"
        ));
        assert_eq!(
            desktop.named_text("virtual-list-current").as_deref(),
            Some("Selected: Row 50")
        );
        tap(&mut desktop, "virtual-list-restore");
        assert!(visible_row(
            &desktop,
            "virtual-list-rows",
            "virtual-list-row-50"
        ));
        tap(&mut desktop, "panel-back");
        tap(&mut desktop, "Scrollbar");
        tap(&mut desktop, "scrollbar-wide");
        let start = desktop.named_bounds("scrollbar-row-1").unwrap();
        wheel(&mut desktop, "scrollbar-rows", -180., 0.);
        let moved = desktop.named_bounds("scrollbar-row-1").unwrap();
        assert!(moved.left() < start.left());
        assert_eq!(moved.top(), start.top());
        tap(&mut desktop, "scrollbar-change-side");
        assert_eq!(desktop.named_bounds("scrollbar-row-1"), Some(moved));
    }
}

// WHY: Empty and tree examples must provide the same named recovery actions as their catalogs.
// WHAT: Search and clear, invoke the selected file menu, and collapse its folder.
#[valtron_test]
async fn collection_search_and_tree_context_use_named_actions_in_both_modes() {
    for server in [false, true] {
        let mut desktop = explorer(server).await;
        tap(&mut desktop, "Empty");
        type_into(&mut desktop, "empty-search", "missing");
        assert_eq!(
            desktop.named_text("empty-search-status").as_deref(),
            Some("No projects found")
        );
        tap(&mut desktop, "empty-clear-search");
        assert_eq!(desktop.named_value("empty-search").as_deref(), Some(""));
        tap(&mut desktop, "panel-back");
        tap(&mut desktop, "List");
        tap(&mut desktop, "list-go-to");
        assert!(desktop.named_bounds("list-item-50").is_some());
        type_into(&mut desktop, "list-search", "missing");
        assert_eq!(
            desktop.named_text("list-current").as_deref(),
            Some("No selected row")
        );
        assert!(desktop.named_bounds("list-item-50").is_none());
        tap(&mut desktop, "panel-back");
        tap(&mut desktop, "Tree");
        tap(&mut desktop, "tree-open-documents");
        tap(&mut desktop, "tree-select-brief");
        assert!(desktop.focus_named("tree-select-brief"));
        desktop.press_key("shift-f10");
        assert_eq!(
            desktop.named_text("tree-menu-target").as_deref(),
            Some("Actions for Project brief.pdf")
        );
        tap(&mut desktop, "tree-close-menu");
        tap(&mut desktop, "tree-open-documents");
        assert!(desktop.named_bounds("tree-select-brief").is_none());
    }
}
