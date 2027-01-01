//! Verify live Web `GridLayout` multi-column coordinates, spans, resize handles, and pointer drag.

use component_explorer::server::app;
use foundation_browser::Page;
use foundation_core::valtron::{block_on_future_scoped, valtron_test};

use crate::browser::{
    assert_rendered_control, capture, click, open_component_route, run_browser, POLL, TIMEOUT,
};

#[derive(Clone, Copy, Debug)]
struct Rect {
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
    width: f64,
    height: f64,
}

fn rect_of(page: &Page<'_>, id: &str) -> Rect {
    let quoted = serde_json::to_string(id).expect("Encode element id");
    let value = page
        .eval(&format!(
            "(() => {{ \
                const el = document.getElementById({quoted}); \
                if (!el) return null; \
                const r = el.getBoundingClientRect(); \
                return {{ left: r.left, top: r.top, right: r.right, bottom: r.bottom, width: r.width, height: r.height }}; \
            }})()"
        ))
        .unwrap_or_else(|error| panic!("Measure #{id}: {error}"));
    assert!(!value.is_null(), "Expected element #{id} in DOM");
    Rect {
        left: value["left"].as_f64().expect("left"),
        top: value["top"].as_f64().expect("top"),
        right: value["right"].as_f64().expect("right"),
        bottom: value["bottom"].as_f64().expect("bottom"),
        width: value["width"].as_f64().expect("width"),
        height: value["height"].as_f64().expect("height"),
    }
}

fn overlaps(a: Rect, b: Rect) -> bool {
    let tol = 1.0;
    a.left < b.right - tol
        && a.right > b.left + tol
        && a.top < b.bottom - tol
        && a.bottom > b.top + tol
}

fn assert_no_overlaps(label: &str, rects: &[(&str, Rect)]) {
    for i in 0..rects.len() {
        for j in (i + 1)..rects.len() {
            let (id_a, a) = rects[i];
            let (id_b, b) = rects[j];
            assert!(
                !overlaps(a, b),
                "{label}: tiles #{id_a} ({a:?}) and #{id_b} ({b:?}) overlap"
            );
        }
    }
}

fn frame_seq(page: &Page<'_>) -> u64 {
    page.eval("window.__primalFrames?.seq ?? 0")
        .ok()
        .and_then(|value| value.as_u64())
        .unwrap_or(0)
}

fn wait_for_frame_after(page: &Page<'_>, before: u64) {
    let _ = block_on_future_scoped(page.wait_for_observation(
        &format!("frame seq > {before}"),
        TIMEOUT,
        POLL,
        || Ok((frame_seq(page) > before).then_some(())),
    ));
}

fn drag_element_cdp(page: &Page<'_>, id: &str, dx: f64, dy: f64) {
    page.locator(&format!("#{id}"))
        .scroll_into_view()
        .unwrap_or_else(|error| panic!("Scroll #{id} into view: {error}"));
    let _ = page.wait_for_reactive(25, 1_000);
    let rect = rect_of(page, id);
    let start_x = rect.left + rect.width / 2.0;
    let start_y = rect.top + rect.height / 2.0;
    let before = frame_seq(page);
    let steps = 8;
    page.mouse_move(start_x, start_y)
        .unwrap_or_else(|error| panic!("Move pointer to #{id}: {error}"));
    page.mouse_down(start_x, start_y)
        .unwrap_or_else(|error| panic!("Press pointer on #{id}: {error}"));
    for step in 1..=steps {
        let t = f64::from(step) / f64::from(steps);
        page.mouse_move_at(start_x + dx * t, start_y + dy * t, 1)
            .unwrap_or_else(|error| panic!("Drag pointer step {step} on #{id}: {error}"));
    }
    page.mouse_up(start_x + dx, start_y + dy)
        .unwrap_or_else(|error| panic!("Release pointer on #{id}: {error}"));
    wait_for_frame_after(page, before);
    let _ = page.wait_for_reactive(25, 2_000);
}

#[valtron_test]
fn grid_layout_web_coordinates_spans_and_handles() {
    let ctx = foundation_core::env::host();
    run_browser(
        app(ctx.clone()).expect("Build component_explorer server app"),
        ctx,
        |_browser, page, address| {
            page.set_viewport(1280, 960)
                .expect("Set desktop viewport for GridLayout");
            open_component_route(page, address, "grid-layout", "GridLayout");
            capture(page, "light", "grid-layout");

            for id in [
                "grid-dash-controls",
                "grid-dash-canvas",
                "grid-dash-tile-revenue",
                "grid-dash-tile-orders",
                "grid-dash-tile-visitors",
                "grid-dash-tile-conversion",
                "grid-dash-tile-refunds",
                "grid-dash-tile-inventory",
                "grid-dash-tile-notes",
                "grid-handle-canvas",
                "grid-handle-tile-revenue",
                "grid-handle-tile-orders",
                "grid-handle-tile-visitors",
                "grid-handle-tile-conversion",
            ] {
                assert_rendered_control(page, &format!("#{id}"));
            }

            // Scroll back to top of detail pane before measuring dashboard coordinates.
            let _ = page.eval("document.getElementById('panel-detail-scroll').scrollTop = 0");
            let _ = page.wait_for_reactive(25, 1_000);

            let rev = rect_of(page, "grid-dash-tile-revenue");
            let ord = rect_of(page, "grid-dash-tile-orders");
            let vis = rect_of(page, "grid-dash-tile-visitors");
            let conv = rect_of(page, "grid-dash-tile-conversion");
            let refu = rect_of(page, "grid-dash-tile-refunds");
            let inv = rect_of(page, "grid-dash-tile-inventory");
            let notes = rect_of(page, "grid-dash-tile-notes");

            assert_no_overlaps(
                "Dashboard grid",
                &[
                    ("grid-dash-tile-revenue", rev),
                    ("grid-dash-tile-orders", ord),
                    ("grid-dash-tile-visitors", vis),
                    ("grid-dash-tile-conversion", conv),
                    ("grid-dash-tile-refunds", refu),
                    ("grid-dash-tile-inventory", inv),
                    ("grid-dash-tile-notes", notes),
                ],
            );

            // Top row: revenue (0,0,6,4), orders (6,0,3,2), visitors (9,0,3,2) share the same top edge.
            assert!(
                (rev.top - ord.top).abs() <= 2.0 && (ord.top - vis.top).abs() <= 2.0,
                "Top row tiles are not horizontally aligned: rev.top={}, ord.top={}, vis.top={}",
                rev.top,
                ord.top,
                vis.top
            );
            assert!(
            ord.left >= rev.right + 8.0 && vis.left >= ord.right + 8.0,
            "Top row tiles are not placed in columns left-to-right: rev={rev:?}, ord={ord:?}, vis={vis:?}"
        );

            // Column & row spans: revenue is 6x4 (196px tall), orders is 3x2 (92px tall).
            assert!(
                (rev.height - 196.0).abs() <= 3.0,
                "Revenue 4-row tile height should be ~196px (4*40 + 3*12), got {}",
                rev.height
            );
            assert!(
                (ord.height - 92.0).abs() <= 3.0,
                "Orders 2-row tile height should be ~92px (2*40 + 1*12), got {}",
                ord.height
            );
            assert!(
            rev.width > ord.width * 1.8,
            "Revenue (6 cols) must be ~2x wider than Orders (3 cols): rev.width={}, ord.width={}",
            rev.width,
            ord.width
        );

            // Conversion (6,2,6,2) sits beneath Orders & Visitors and aligns with Revenue's bottom edge.
            assert!(
                (conv.left - ord.left).abs() <= 2.0,
                "Conversion should align with Orders left edge: conv.left={}, ord.left={}",
                conv.left,
                ord.left
            );
            assert!(
                conv.top >= ord.bottom + 8.0,
                "Conversion should sit below Orders: conv.top={}, ord.bottom={}",
                conv.top,
                ord.bottom
            );
            assert!(
                (conv.bottom - rev.bottom).abs() <= 3.0,
                "Conversion bottom should align with Revenue bottom: conv.bottom={}, rev.bottom={}",
                conv.bottom,
                rev.bottom
            );
            assert!(
                (conv.width - rev.width).abs() <= 3.0,
                "Conversion (6 cols) and Revenue (6 cols) must have equal width: conv={}, rev={}",
                conv.width,
                rev.width
            );

            // Bottom row: refunds (0,4,4,3), inventory (4,4,4,3), notes (8,4,4,3).
            assert!(
                (refu.top - inv.top).abs() <= 2.0 && (inv.top - notes.top).abs() <= 2.0,
                "Bottom row tiles are not aligned: refu.top={}, inv.top={}, notes.top={}",
                refu.top,
                inv.top,
                notes.top
            );
            assert!(
            inv.left >= refu.right + 8.0 && notes.left >= inv.right + 8.0,
            "Bottom row tiles are not side-by-side: refu={refu:?}, inv={inv:?}, notes={notes:?}"
        );
            assert!(
                (refu.width - inv.width).abs() <= 3.0 && (inv.width - notes.width).abs() <= 3.0,
                "Bottom 4-col tiles must have equal widths: refu={}, inv={}, notes={}",
                refu.width,
                inv.width,
                notes.width
            );
            assert!(
                (refu.height - 144.0).abs() <= 3.0,
                "Refunds 3-row tile height should be ~144px (3*40 + 2*12), got {}",
                refu.height
            );

            // Resize handle is anchored to the bottom-right corner of Revenue; Notes is pinned (no resize handle).
            let rev_resize = rect_of(page, "grid-dash-tile-revenue-resize");
            assert!(
            (rev_resize.right - rev.right).abs() <= 3.0
                && (rev_resize.bottom - rev.bottom).abs() <= 3.0
                && rev_resize.width <= 20.0
                && rev_resize.height <= 20.0,
            "Revenue resize handle must sit in bottom-right corner: handle={rev_resize:?}, tile={rev:?}"
        );
            let notes_resize_exists = page
                .eval("document.getElementById('grid-dash-tile-notes-resize') !== null")
                .expect("Check notes resize handle")
                .as_bool()
                .unwrap_or(true);
            assert!(
                !notes_resize_exists,
                "Pinned Notes tile must not have a resize handle"
            );

            // Drag Handle section (6 cols): revenue (0,0,3,3), orders (3,0,3,3), visitors (0,3,2,2), conversion (2,3,4,2).
            let h_rev = rect_of(page, "grid-handle-tile-revenue");
            let h_ord = rect_of(page, "grid-handle-tile-orders");
            let h_vis = rect_of(page, "grid-handle-tile-visitors");
            let h_conv = rect_of(page, "grid-handle-tile-conversion");
            assert_no_overlaps(
                "Drag Handle grid",
                &[
                    ("grid-handle-tile-revenue", h_rev),
                    ("grid-handle-tile-orders", h_ord),
                    ("grid-handle-tile-visitors", h_vis),
                    ("grid-handle-tile-conversion", h_conv),
                ],
            );
            assert!(
                (h_rev.top - h_ord.top).abs() <= 2.0 && h_ord.left >= h_rev.right + 8.0,
                "Drag Handle top row tiles must sit side-by-side: rev={h_rev:?}, ord={h_ord:?}"
            );
            assert!(
            (h_vis.top - h_conv.top).abs() <= 2.0 && h_conv.left >= h_vis.right + 8.0,
            "Drag Handle bottom row tiles must sit side-by-side: vis={h_vis:?}, conv={h_conv:?}"
        );
            assert!(
            h_conv.width > h_vis.width * 1.8,
            "Drag Handle Conversion (4 cols) must be ~2x wider than Visitors (2 cols): conv={}, vis={}",
            h_conv.width,
            h_vis.width
        );

            // Capture dark theme as well when EWE_EXPLORER_CAPTURES is set.
            let _ = page.eval("document.documentElement.setAttribute('data-theme', 'dark')");
            let _ = page.wait_for_reactive(25, 500);
            capture(page, "dark", "grid-layout");
        },
    );
}

#[valtron_test]
fn grid_layout_web_one_column_and_pointer_drag() {
    let ctx = foundation_core::env::host();
    run_browser(
        app(ctx.clone()).expect("Build component_explorer server app"),
        ctx,
        |_browser, page, address| {
            page.set_viewport(1280, 960)
                .expect("Set desktop viewport for GridLayout interactions");
            open_component_route(page, address, "grid-layout", "GridLayout");

            // Toggle One column switch: all tiles stack in one full-width column.
            let before = frame_seq(page);
            click(page, "grid-dash-one-column");
            wait_for_frame_after(page, before);
            let _ = page.wait_for_reactive(25, 1_000);

            let rev_one = rect_of(page, "grid-dash-tile-revenue");
            let ord_one = rect_of(page, "grid-dash-tile-orders");
            assert!(
                (rev_one.left - ord_one.left).abs() <= 2.0 && ord_one.top >= rev_one.bottom + 8.0,
                "One column mode must stack tiles vertically: rev={rev_one:?}, ord={ord_one:?}"
            );
            assert!(
                (rev_one.width - ord_one.width).abs() <= 2.0,
                "One column mode tiles must share full width: rev={}, ord={}",
                rev_one.width,
                ord_one.width
            );

            // Restore multi-column mode.
            let before = frame_seq(page);
            click(page, "grid-dash-one-column");
            wait_for_frame_after(page, before);
            let _ = page.wait_for_reactive(25, 1_000);

            // Resize Revenue narrower by 1 column via real CDP pointer drag on its corner handle.
            let canvas = rect_of(page, "grid-dash-canvas");
            let col_step = (canvas.width - 12.0 * 11.0) / 12.0 + 12.0;
            let rev_before = rect_of(page, "grid-dash-tile-revenue");
            drag_element_cdp(page, "grid-dash-tile-revenue-resize", -col_step, 0.0);
            let rev_after = rect_of(page, "grid-dash-tile-revenue");
            assert!(
                rev_after.width < rev_before.width - 20.0,
                "Dragging revenue resize handle left must shrink tile: before={}, after={}",
                rev_before.width,
                rev_after.width
            );
            let report = page
                .locator("#grid-dash-report")
                .text()
                .expect("Read grid-dash-report");
            assert!(
                report.contains("revenue (0, 0) 5×4"),
                "Expected saved layout report to record revenue (0, 0) 5×4, got: {report}"
            );

            // Reset layout restores original 6-column Revenue width.
            let before = frame_seq(page);
            click(page, "grid-layout-reset-layout");
            wait_for_frame_after(page, before);
            let _ = page.wait_for_reactive(25, 1_000);
            let rev_reset = rect_of(page, "grid-dash-tile-revenue");
            assert!(
                (rev_reset.width - rev_before.width).abs() <= 3.0,
                "Reset layout must restore Revenue width: orig={}, reset={}",
                rev_before.width,
                rev_reset.width
            );
        },
    );
}
