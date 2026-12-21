//! Verify desktop `DataTable` layout, accessibility, and wheel event routing.

use crate::simulated_datatable::{
    click, enter, filter_gallery, secondary_click, wheel, wheel_page,
};
use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use gpui::{point, Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};

fn option(app: &mut HeadlessDesktop, name: &str) {
    enter(app, "stock-options");
    enter(app, &format!("stock-option-{name}"));
}

fn assert_accessible_selected_row(app: &HeadlessDesktop, label: &str) {
    let tree: serde_json::Value = serde_json::from_str(
        &app.current_accessibility_tree()
            .expect("Read the accessibility tree"),
    )
    .expect("Parse the accessibility tree");
    let mut rows = tree["nodes"]
        .as_object()
        .expect("Read accessible nodes")
        .values()
        .map(|node| &node["aria"])
        .filter(|aria| aria["label"] == label && aria["role"] == "Row");
    assert_eq!(rows.next().expect("Find selected row")["selected"], true);
    assert!(rows.next().is_none(), "Duplicate {label}");
}

#[valtron_test]
async fn datatable_file_and_stock_viewports_have_distinct_bounds() {
    for server in [false, true] {
        let mut app = crate::explorer(server).await;
        enter(&mut app, "DataTable");
        let files = app
            .named_bounds("data-table-viewport")
            .expect("File viewport");
        let stocks = app.named_bounds("stock-viewport").expect("Stock viewport");
        let detail = app
            .named_bounds("panel-detail-scroll")
            .expect("Detail viewport");
        let record = app.named_bounds("stock-row-1").expect("First stock record");
        assert!(
            files.top() >= detail.top() && files.bottom() <= detail.bottom(),
            "File viewport {files:?} in {detail:?}"
        );
        assert!(
            files.bottom() <= stocks.top(),
            "Distinct file {files:?} and stock {stocks:?} viewports"
        );
        assert_eq!(
            stocks.size.height,
            record.size.height * 4.,
            "Four stock rows in {stocks:?}, first {record:?}"
        );
    }
}

#[valtron_test]
async fn datatable_notes_keep_one_accessible_selected_row_after_sort_and_wheel() {
    for server in [false, true] {
        let mut app = crate::explorer(server).await;
        enter(&mut app, "DataTable");
        let files = app
            .named_bounds("data-table-viewport")
            .expect("File viewport");
        let detail = app
            .named_bounds("panel-detail-scroll")
            .expect("Detail viewport");
        click(&mut app, "data-table-select-notes");
        enter(&mut app, "data-table-sort-title");
        assert_accessible_selected_row(&app, "Notes");
        for _ in 0..5 {
            wheel(&mut app, "data-table-viewport", -160.);
        }
        let moved = app.named_bounds("data-table-viewport").unwrap();
        if moved.center().y < detail.top() {
            // The final wheel event can pass through the last row to the detail page.
            assert!(moved.top() < files.top());
            assert!(!detail.contains(&moved.center()));
            wheel_page(&mut app, f32::from(files.top() - moved.top()));
            assert_eq!(app.named_bounds("data-table-viewport"), Some(files));
        }
        for _ in 0..5 {
            wheel(&mut app, "data-table-viewport", 160.);
        }
        assert_accessible_selected_row(&app, "Notes");
    }
}

#[valtron_test]
async fn datatable_generated_file_has_one_accessible_selected_row_with_full_label() {
    for server in [false, true] {
        let mut app = crate::explorer(server).await;
        app.resize(size(px(640.), px(760.)));
        filter_gallery(&mut app);
        enter(&mut app, "gallery-data-table-select-file-3");
        enter(&mut app, "DataTable");
        assert_accessible_selected_row(&app, "Task file 3");
    }
}

#[valtron_test]
async fn datatable_column_width_order_and_stripe_follow_stock_options() {
    for server in [false, true] {
        let mut app = crate::explorer(server).await;
        enter(&mut app, "DataTable");
        for flag in ["resize", "order", "sort", "column", "row", "cell"] {
            option(&mut app, flag);
            option(&mut app, flag);
        }
        enter(&mut app, "stock-column");
        enter(&mut app, "stock-cell-1-1");
        let width = app.named_bounds("stock-cell-1-1").unwrap().size.width;
        enter(&mut app, "stock-widen");
        assert!(app.named_bounds("stock-cell-1-1").unwrap().size.width > width);
        let left = app.named_bounds("stock-cell-1-1").unwrap().left();
        enter(&mut app, "stock-move");
        assert!(app.named_bounds("stock-cell-1-1").unwrap().left() > left);
        option(&mut app, "groups");
        option(&mut app, "row-header");
        option(&mut app, "fixed");
        enter(&mut app, "stock-next");
        option(&mut app, "refresh");
        option(&mut app, "stripes");
        assert!(app.named_bounds("stock-stripe-2").is_some());
    }
}

#[valtron_test]
async fn datatable_secondary_click_size_choice_increases_the_invoked_stock_row_height() {
    for server in [false, true] {
        let mut app = crate::explorer(server).await;
        enter(&mut app, "DataTable");
        let row = app.named_bounds("stock-row-1").unwrap();
        secondary_click(&mut app, "stock-row-1");
        enter(&mut app, "stock-context-48");
        assert!(app.named_bounds("stock-row-1").unwrap().size.height > row.size.height);
    }
}

#[valtron_test]
async fn datatable_stock_size_and_header_choices_set_their_exact_heights() {
    for server in [false, true] {
        let mut app = crate::explorer(server).await;
        enter(&mut app, "DataTable");
        enter(&mut app, "stock-row-1");
        for (size, height) in [
            ("xsmall", 24.),
            ("small", 28.),
            ("medium", 34.),
            ("large", 40.),
            ("48", 48.),
        ] {
            enter(&mut app, "stock-size");
            enter(&mut app, &format!("stock-size-{size}"));
            assert_eq!(
                app.named_bounds("stock-row-1").unwrap().size.height,
                px(height)
            );
        }
        for (choice, height) in [("40", 40.), ("48", 48.), ("default", 48.)] {
            enter(&mut app, "stock-header");
            enter(&mut app, &format!("stock-header-{choice}"));
            assert_eq!(
                app.named_bounds("stock-sort").unwrap().size.height,
                px(height)
            );
        }
    }
}

#[valtron_test]
async fn datatable_independent_viewports_keep_row_positions_and_accessibility() {
    for server in [false, true] {
        let mut app = crate::explorer(server).await;
        enter(&mut app, "DataTable");
        let title = "data-table-select-notes";
        enter(&mut app, title);
        enter(&mut app, "data-table-sort-title");
        let initial = app.named_bounds(title).unwrap();
        app.scroll_to_offset("stock-viewport", px(-340.));
        app.redraw();
        assert_eq!(app.named_bounds(title), Some(initial));
        let stock = app
            .named_bounds("stock-row-11")
            .expect("Find stock record 11");
        app.scroll_to_offset("data-table-viewport", px(-280.));
        app.redraw();
        assert_eq!(app.named_bounds("stock-row-11"), Some(stock));
        app.scroll_to_offset("data-table-viewport", px(0.));
        app.redraw();
        assert_accessible_selected_row(&app, "Notes");
    }
}

#[valtron_test]
async fn datatable_wheel_moves_only_the_inner_rows_until_either_edge() {
    for server in [false, true] {
        let mut app = crate::explorer(server).await;
        enter(&mut app, "DataTable");
        let list = "data-table-viewport";
        let first = "data-table-select-brief";
        let top = app.named_bounds(list).unwrap().top();
        let initial = app.named_bounds(first).unwrap().top();
        app.scroll_event(ScrollEvent {
            position: app.named_bounds(list).unwrap().center(),
            delta: ScrollDelta::Pixels(point(px(-56.), px(0.))),
            modifiers: Modifiers::default(),
            touch_phase: TouchPhase::Moved,
            source: ScrollSource::Pointer,
        });
        app.redraw();
        assert_eq!(
            app.named_bounds(first).map(|row| row.top()),
            Some(initial),
            "Ignore horizontal motion on a vertical file list"
        );
        assert_eq!(app.named_bounds(list).unwrap().top(), top);
        wheel(&mut app, list, -56.);
        assert_eq!(
            app.named_bounds(list).unwrap().top(),
            top,
            "Keep the page still while the file list moves"
        );
        assert!(app
            .named_bounds(first)
            .is_none_or(|row| row.top() < initial));
        wheel(&mut app, list, 56.);
        assert_eq!(app.named_bounds(list).unwrap().top(), top);
        assert_eq!(app.named_bounds(first).unwrap().top(), initial);
        wheel_page(&mut app, -56.);
        assert!(app.named_bounds(list).unwrap().top() < top);
        wheel(&mut app, list, 56.);
        assert_eq!(
            app.named_bounds(list).unwrap().top(),
            top,
            "Pass upward at the first file"
        );
        // A large delta can reach the edge. Only the next wheel event may cross it.
        wheel(&mut app, list, -1024.);
        assert_eq!(app.named_bounds(list).unwrap().top(), top);
        wheel(&mut app, list, -1024.);
        assert_eq!(app.named_bounds(list).unwrap().top(), top);
        assert_eq!(
            app.named_text("data-table-loading").as_deref(),
            Some("Two batches loaded")
        );
        assert!(app.named_bounds("data-table-select-file-20").is_some());
        wheel_page(&mut app, -56.);
        let inset = app.named_bounds(list).unwrap().top();
        assert!(inset < top);
        wheel(&mut app, list, 1024.);
        assert_eq!(app.named_bounds(list).unwrap().top(), inset);
        assert!(app.named_bounds(first).is_some());
        wheel(&mut app, list, 1024.);
        assert_eq!(app.named_bounds(list).unwrap().top(), top);
        wheel(&mut app, list, -1024.);
        assert_eq!(app.named_bounds(list).unwrap().top(), top);
        assert!(app.named_bounds("data-table-select-file-20").is_some());
        wheel(&mut app, list, -56.);
        assert!(
            app.named_bounds(list).unwrap().top() < top,
            "Pass downward at the last file"
        );
    }
}
