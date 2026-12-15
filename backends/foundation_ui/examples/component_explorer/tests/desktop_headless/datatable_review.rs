//! Check keyed rows and stock table controls through the desktop host.

use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use gpui::{point, Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};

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

fn enter(app: &mut HeadlessDesktop, name: &str) {
    assert!(app.focus_named(name), "Focus {name}");
    assert_eq!(app.focused_name().as_deref(), Some(name));
    app.press_key("enter");
    app.redraw();
}

fn wheel(app: &mut HeadlessDesktop, name: &str, delta: f32) {
    app.scroll_event(ScrollEvent {
        position: app.named_bounds(name).unwrap().center(),
        delta: ScrollDelta::Pixels(point(px(0.), px(delta))),
        modifiers: Modifiers::default(),
        touch_phase: TouchPhase::Moved,
        source: ScrollSource::Pointer,
    });
    app.redraw();
}

fn wheel_page(app: &mut HeadlessDesktop, delta: f32) {
    let page = app.named_bounds("panel-detail-scroll").unwrap();
    app.scroll_event(ScrollEvent {
        position: point(page.left() + px(3.), page.center().y),
        delta: ScrollDelta::Pixels(point(px(0.), px(delta))),
        modifiers: Modifiers::default(),
        touch_phase: TouchPhase::Moved,
        source: ScrollSource::Pointer,
    });
    app.redraw();
}

fn selected(app: &mut HeadlessDesktop, key: &str, label: &str) {
    assert_eq!(app.selected_flag(key), Some(true));
    let tree: serde_json::Value =
        serde_json::from_str(&app.current_accessibility_tree().unwrap()).unwrap();
    let mut buttons = tree["nodes"]
        .as_object()
        .unwrap()
        .values()
        .map(|node| &node["aria"])
        .filter(|aria| aria["label"] == label && aria["role"] == "Row");
    assert_eq!(buttons.next().expect("Find selected row")["selected"], true);
    assert!(buttons.next().is_none(), "Duplicate {label}");
    assert_eq!(
        app.named_text("data-table-selection"),
        Some(format!("Selected: {label}"))
    );
}

#[valtron_test]
async fn datatable_sort_moves_the_key_and_scroll_appends_once() {
    for server in [false, true] {
        let mut app = explorer(server).await;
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
        assert_eq!(
            app.named_text("stock-range").as_deref(),
            Some("Current · rows 0–3 · columns 1–4")
        );
        let notes = "data-table-select-notes";
        let brief = "data-table-select-brief";
        assert!(app.named_bounds(notes).unwrap().top() > app.named_bounds(brief).unwrap().top());
        click(&mut app, notes);
        enter(&mut app, "data-table-sort-title");
        assert!(app.named_bounds(notes).unwrap().top() < app.named_bounds(brief).unwrap().top());
        selected(&mut app, notes, "Notes");
        assert_eq!(app.selected_flag(brief), Some(false));
        assert_eq!(
            app.named_text("data-table-loading").as_deref(),
            Some("One batch loaded")
        );
        for _ in 0..5 {
            wheel(&mut app, "data-table-viewport", -160.);
        }
        assert_eq!(
            app.named_text("data-table-loading").as_deref(),
            Some("Two batches loaded")
        );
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
        selected(&mut app, notes, "Notes");
        assert!(
            app.named_bounds("data-table-select-guide").unwrap().top()
                < app.named_bounds(notes).unwrap().top()
        );
        assert!(!app.focus_named("data-table-load-more"));
        enter(&mut app, "data-table-reset");
        assert_eq!(
            app.named_text("data-table-selection").as_deref(),
            Some("No selected row")
        );
        assert!(app.focus_named("data-table-load-more"));
    }
}

#[valtron_test]
async fn datatable_preview_keeps_the_generated_file_name_in_detail_and_back() {
    for server in [false, true] {
        let mut app = explorer(server).await;
        app.resize(size(px(640.), px(760.)));
        enter(&mut app, "catalog-components");
        type_into(&mut app, "component-search", "datatable");
        enter(&mut app, "gallery-data-table-select-file-3");
        enter(&mut app, "DataTable");
        selected(&mut app, "data-table-select-file-3", "Task file 3");
        enter(&mut app, "panel-back");
        assert_eq!(
            app.selected_flag("gallery-data-table-select-file-3"),
            Some(true)
        );
    }
}

#[valtron_test]
async fn datatable_stock_settings_keep_the_selected_record() {
    for server in [false, true] {
        let mut app = explorer(server).await;
        enter(&mut app, "DataTable");
        enter(&mut app, "stock-row-1");
        for (menu, choice, total) in [
            ("size", "48", "5,000 rows · 45 columns"),
            ("header", "40", "5,000 rows · 45 columns"),
            ("rows", "100", "100 rows · 45 columns"),
            ("extra", "4", "100 rows · 49 columns"),
        ] {
            enter(&mut app, &format!("stock-{menu}"));
            enter(&mut app, &format!("stock-{menu}-{choice}"));
            assert_eq!(app.named_text("stock-total").as_deref(), Some(total));
            assert_eq!(app.selected_flag("stock-row-1"), Some(true));
        }
    }
}

fn option(app: &mut HeadlessDesktop, name: &str) {
    enter(app, "stock-options");
    enter(app, &format!("stock-option-{name}"));
}

#[valtron_test]
async fn datatable_navigation_selects_both_coordinates_and_wraps_only_on_request() {
    for server in [false, true] {
        let mut app = explorer(server).await;
        enter(&mut app, "DataTable");
        for (target, cell) in [("5-3", "stock-cell-6-3"), ("10-7", "stock-cell-11-7")] {
            enter(&mut app, "stock-go");
            enter(&mut app, &format!("stock-go-{target}"));
            assert_eq!(app.selected_flag(cell), Some(true));
            assert!(app.named_bounds(cell).is_some());
        }
        for (target, id) in [("bottom", 5000), ("top", 1)] {
            enter(&mut app, "stock-go");
            enter(&mut app, &format!("stock-go-{target}"));
            assert!(app.named_bounds(&format!("stock-row-{id}")).is_some());
        }
        enter(&mut app, "stock-row-1");
        app.press_key("up");
        assert_eq!(app.selected_flag("stock-row-1"), Some(true));
        option(&mut app, "loop");
        assert!(app.focus_named("stock-row-1"));
        app.press_key("up");
        app.redraw();
        assert_eq!(app.selected_flag("stock-row-5000"), Some(true));
        option(&mut app, "clear");
        assert_eq!(app.selected_flag("stock-row-5000"), Some(false));
    }
}

#[valtron_test]
async fn datatable_options_change_the_rendered_headers_rows_and_cells() {
    for server in [false, true] {
        let mut app = explorer(server).await;
        enter(&mut app, "DataTable");
        for (flag, name) in [
            ("resize", "stock-widen"),
            ("order", "stock-move"),
            ("sort", "stock-sort"),
            ("column", "stock-column"),
            ("row", "stock-row-1"),
            ("cell", "stock-cell-1-1"),
        ] {
            assert!(app.focus_named(name), "{name}");
            option(&mut app, flag);
            assert!(!app.focus_named(name), "{name}");
            option(&mut app, flag);
        }
        enter(&mut app, "stock-column");
        assert_eq!(app.selected_flag("stock-column"), Some(true));
        enter(&mut app, "stock-cell-1-1");
        assert_eq!(app.selected_flag("stock-cell-1-1"), Some(true));
        let width = app.named_bounds("stock-cell-1-1").unwrap().size.width;
        enter(&mut app, "stock-widen");
        assert!(app.named_bounds("stock-cell-1-1").unwrap().size.width > width);
        let left = app.named_bounds("stock-cell-1-1").unwrap().left();
        enter(&mut app, "stock-move");
        assert!(app.named_bounds("stock-cell-1-1").unwrap().left() > left);
        option(&mut app, "groups");
        assert!(app.named_bounds("stock-groups").is_none());
        option(&mut app, "row-header");
        assert!(app.named_bounds("stock-index-1").is_some());
        option(&mut app, "fixed");
        enter(&mut app, "stock-next");
        assert!(app.named_bounds("stock-cell-1-44").is_none());
        let price = app.named_text("stock-cell-1-7");
        assert!(price.is_some());
        option(&mut app, "refresh");
        assert_ne!(app.named_text("stock-cell-1-7"), price);
        option(&mut app, "stripes");
        assert!(app.named_bounds("stock-stripe-2").is_some());
        option(&mut app, "loading");
        assert!(app.named_bounds("stock-row-1").is_none());
        assert!(!app.focus_named("stock-export"));
        option(&mut app, "loading");
        assert!(app.named_bounds("stock-row-1").is_some());
    }
}

#[valtron_test]
async fn datatable_context_changes_size_and_lazy_loading_stops_at_completion() {
    for server in [false, true] {
        let mut app = explorer(server).await;
        enter(&mut app, "DataTable");
        let row = app.named_bounds("stock-row-1").unwrap();
        app.pointer_secondary_click(row.center());
        app.redraw();
        enter(&mut app, "stock-context-48");
        assert!(app.named_bounds("stock-row-1").unwrap().size.height > row.size.height);
        assert!(app.focus_named("stock-row-1"));
        app.press_key("shift-f10");
        enter(&mut app, "stock-context-detail");
        assert_eq!(app.selected_flag("stock-row-1"), Some(true));
        option(&mut app, "lazy");
        for count in ["5,200", "5,400", "5,600", "5,800", "6,000", "6,000"] {
            enter(&mut app, "stock-go");
            enter(&mut app, "stock-go-bottom");
            assert_eq!(
                app.named_text("stock-total"),
                Some(format!("{count} rows · 45 columns"))
            );
        }
        assert!(app.named_text("stock-range").unwrap().contains("complete"));
    }
}

#[valtron_test]
async fn datatable_no_export_destination_reports_an_error() {
    for server in [false, true] {
        let mut app = export_host(server, None).await;
        enter(&mut app, "DataTable");
        enter(&mut app, "stock-export");
        assert!(app
            .surface_error()
            .is_some_and(|message| message.contains("export directory")));
    }
}

use component_explorer::table_export::{configure, Destination, TableExport};
use std::{
    io::{self, Write},
    sync::{Arc, Mutex},
};

#[derive(Clone, Default)]
struct MemoryFile(Arc<Mutex<Vec<u8>>>);

impl Write for MemoryFile {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Destination for MemoryFile {
    fn create(&self) -> io::Result<Box<dyn Write + Send>> {
        if !self.0.lock().unwrap().is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "Existing export",
            ));
        }
        Ok(Box::new(self.clone()))
    }
}

async fn export_host(server: bool, file: Option<MemoryFile>) -> HeadlessDesktop {
    let ctx = foundation_core::env::host();
    if let Some(file) = file {
        ctx.store(TableExport(Arc::new(file)));
    }
    let (view, core) = super::catalog(server).await;
    HeadlessDesktop::open_with_launch(
        view,
        Some(core),
        size(px(1320.), px(1000.)),
        super::native_theme().unwrap(),
        &configure(super::launch_assets(), ctx),
        !server,
    )
}

#[valtron_test]
async fn datatable_export_writes_current_records_and_rejects_overwrite() {
    for server in [false, true] {
        let file = MemoryFile::default();
        let mut app = export_host(server, Some(file.clone())).await;
        enter(&mut app, "DataTable");
        enter(&mut app, "stock-rows");
        enter(&mut app, "stock-rows-100");
        enter(&mut app, "stock-extra");
        enter(&mut app, "stock-extra-4");
        enter(&mut app, "stock-move");
        enter(&mut app, "stock-sort");
        option(&mut app, "loading");
        assert!(!app.focus_named("stock-export"));
        assert!(file.0.lock().unwrap().is_empty());
        option(&mut app, "loading");
        enter(&mut app, "stock-export");
        let bytes = file.0.lock().unwrap().clone();
        let csv = std::str::from_utf8(&bytes).unwrap();
        let lines = csv.lines().collect::<Vec<_>>();
        assert_eq!(lines.len(), 101, "{:?}", app.surface_error());
        assert!(lines[0].starts_with("ID,Name,Market,Symbol,"));
        assert!(lines[0].ends_with("Column 1,Column 2,Column 3,Column 4,Price"));
        assert!(lines[1].starts_with("100,River,SG,RVR.SG,"));
        assert!(lines[100].starts_with("1,\"Oak, Inc.\",US,OAK.US,"));
        enter(&mut app, "stock-export");
        assert!(app
            .surface_error()
            .is_some_and(|s| s.contains("Existing export")));
        assert_eq!(*file.0.lock().unwrap(), bytes);
    }
}

#[valtron_test]
async fn datatable_invalid_export_cannot_create_a_file() {
    let file = MemoryFile::default();
    let service = TableExport(Arc::new(file.clone()));
    for value in [
        "unknown",
        r#"stock-export:{"rows":1000001,"extra":0,"descending":false,"swapped":false,"revision":0}"#,
    ] {
        assert!(service.export(value.to_owned()).await.is_err());
    }
    assert!(file.0.lock().unwrap().is_empty());
}

#[valtron_test]
async fn datatable_record_fifty_survives_scroll_sort_and_keyboard_navigation() {
    for server in [false, true] {
        let mut app = explorer(server).await;
        enter(&mut app, "DataTable");
        enter(&mut app, "stock-rows");
        enter(&mut app, "stock-rows-100");
        let height = app.named_bounds("stock-row-1").unwrap().size.height;
        app.scroll_to_offset("stock-viewport", height * -49.);
        app.redraw();
        enter(&mut app, "stock-row-50");
        enter(&mut app, "stock-go");
        enter(&mut app, "stock-go-top");
        assert!(app.named_bounds("stock-row-50").is_none());
        app.scroll_to_offset("stock-viewport", height * -49.);
        app.redraw();
        assert_eq!(app.selected_flag("stock-row-50"), Some(true));
        assert!(app.focus_named("stock-row-50"));
        app.press_key("down");
        app.redraw();
        assert_eq!(app.selected_flag("stock-row-51"), Some(true));
        enter(&mut app, "stock-sort");
        assert_eq!(app.selected_flag("stock-row-51"), Some(true));
        assert!(app.focus_named("stock-row-51"));
        app.press_key("down");
        app.redraw();
        assert_eq!(app.selected_flag("stock-row-50"), Some(true));
    }
}

#[valtron_test]
async fn datatable_all_size_height_and_capacity_choices_preserve_the_key() {
    for server in [false, true] {
        let mut app = explorer(server).await;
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
            assert_eq!(app.selected_flag("stock-row-1"), Some(true));
        }
        for (choice, height) in [("40", 40.), ("48", 48.), ("default", 48.)] {
            enter(&mut app, "stock-header");
            enter(&mut app, &format!("stock-header-{choice}"));
            assert_eq!(
                app.named_bounds("stock-sort").unwrap().size.height,
                px(height)
            );
        }
        for (rows, text) in [
            (100, "100"),
            (500, "500"),
            (5000, "5,000"),
            (10000, "10,000"),
            (1000000, "1,000,000"),
        ] {
            enter(&mut app, "stock-rows");
            enter(&mut app, &format!("stock-rows-{rows}"));
            assert_eq!(
                app.named_text("stock-total"),
                Some(format!("{text} rows · 45 columns"))
            );
            assert_eq!(app.selected_flag("stock-row-1"), Some(true));
            assert!(app.named_bounds("stock-row-20").is_none());
        }
        for n in [4, 8, 16, 32, 0] {
            enter(&mut app, "stock-extra");
            enter(&mut app, &format!("stock-extra-{n}"));
            assert_eq!(
                app.named_text("stock-total"),
                Some(format!("1,000,000 rows · {} columns", 45 + n))
            );
            assert_eq!(app.selected_flag("stock-row-1"), Some(true));
        }
    }
}

#[valtron_test]
async fn datatable_scrolling_one_viewport_keeps_the_other_range() {
    for server in [false, true] {
        let mut app = explorer(server).await;
        enter(&mut app, "DataTable");
        let title = "data-table-select-notes";
        enter(&mut app, title);
        enter(&mut app, "data-table-sort-title");
        let initial = app.named_bounds(title).unwrap();
        app.scroll_to_offset("stock-viewport", px(-340.));
        app.redraw();
        assert_eq!(app.named_bounds(title), Some(initial));
        assert!(app.named_bounds("stock-row-11").is_some());
        let stock = app.named_bounds("stock-row-11").unwrap();
        app.scroll_to_offset("data-table-viewport", px(-280.));
        app.redraw();
        assert_eq!(
            app.named_text("data-table-loading").as_deref(),
            Some("Two batches loaded")
        );
        assert_eq!(app.named_bounds("stock-row-11"), Some(stock));
        app.scroll_to_offset("data-table-viewport", px(0.));
        app.redraw();
        selected(&mut app, title, "Notes");
    }
}

#[valtron_test]
async fn datatable_wheel_moves_only_the_inner_rows_until_either_edge() {
    for server in [false, true] {
        let mut app = explorer(server).await;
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

#[valtron_test]
async fn datatable_gallery_export_requires_a_destination_and_uses_the_shared_order() {
    for server in [false, true] {
        for configured in [false, true] {
            let file = MemoryFile::default();
            let mut app = export_host(server, configured.then(|| file.clone())).await;
            enter(&mut app, "catalog-components");
            type_into(&mut app, "component-search", "datatable");
            enter(&mut app, "gallery-stock-rows");
            enter(&mut app, "gallery-stock-rows-100");
            enter(&mut app, "gallery-stock-sort");
            enter(&mut app, "gallery-stock-export");
            let bytes = file.0.lock().unwrap().clone();
            if configured {
                let records = std::str::from_utf8(&bytes)
                    .unwrap()
                    .lines()
                    .collect::<Vec<_>>();
                assert_eq!(records.len(), 101);
                assert!(records[0].starts_with("ID,Market,Name,Symbol,"));
                assert!(records[1].starts_with("100,SG,River,RVR.SG,"));
                assert!(records[100].starts_with("1,US,\"Oak, Inc.\",OAK.US,"));
                enter(&mut app, "DataTable");
                assert_eq!(
                    app.named_text("stock-total").as_deref(),
                    Some("100 rows · 45 columns")
                );
                assert!(app.named_bounds("stock-row-100").is_some());
            } else {
                assert!(app
                    .surface_error()
                    .is_some_and(|s| s.contains("export directory")));
                assert!(bytes.is_empty());
            }
        }
    }
}
