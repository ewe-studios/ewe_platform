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

fn rect_of_selector(page: &Page<'_>, selector: &str) -> Rect {
    let quoted = serde_json::to_string(selector).expect("Encode selector");
    let value = page
        .eval(&format!(
            "(() => {{ \
                const el = document.querySelector({quoted}); \
                if (!el) return null; \
                const r = el.getBoundingClientRect(); \
                return {{ left: r.left, top: r.top, right: r.right, bottom: r.bottom, width: r.width, height: r.height }}; \
            }})()"
        ))
        .unwrap_or_else(|error| panic!("Measure {selector}: {error}"));
    assert!(!value.is_null(), "Expected element {selector} in DOM");
    Rect {
        left: value["left"].as_f64().expect("left"),
        top: value["top"].as_f64().expect("top"),
        right: value["right"].as_f64().expect("right"),
        bottom: value["bottom"].as_f64().expect("bottom"),
        width: value["width"].as_f64().expect("width"),
        height: value["height"].as_f64().expect("height"),
    }
}

fn assert_rect_close(label: &str, expected: Rect, actual: Rect) {
    let tol = 2.5;
    assert!(
        (expected.left - actual.left).abs() <= tol
            && (expected.top - actual.top).abs() <= tol
            && (expected.width - actual.width).abs() <= tol
            && (expected.height - actual.height).abs() <= tol,
        "{label}: rect shifted between preview and drop: preview={expected:?}, committed={actual:?}"
    );
}

fn maybe_save_critic_shot(page: &Page<'_>, name: &str) {
    let Ok(dir) = std::env::var("EWE_GRID_CRITIC_DIR") else {
        return;
    };
    let path = std::path::PathBuf::from(dir).join(format!("{name}.png"));
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("Create critic screenshot directory");
    }
    page.screenshot(&path)
        .unwrap_or_else(|error| panic!("Capture critic screenshot {}: {error}", path.display()));
}

const DASHBOARD_TILES: [&str; 7] = [
    "grid-dash-tile-revenue",
    "grid-dash-tile-orders",
    "grid-dash-tile-visitors",
    "grid-dash-tile-conversion",
    "grid-dash-tile-refunds",
    "grid-dash-tile-inventory",
    "grid-dash-tile-notes",
];

fn assert_tile_text_not_clipped(page: &Page<'_>, tile_id: &str) {
    let tile = rect_of(page, tile_id);
    for suffix in ["title", "value", "detail"] {
        let child_id = format!("{tile_id}-{suffix}");
        let child = rect_of(page, &child_id);
        assert!(
            child.top >= tile.top - 0.5 && child.bottom <= tile.bottom + 0.5,
            "#{child_id} clips vertically outside #{tile_id}: child={child:?}, tile={tile:?}"
        );
        assert!(
            child.left >= tile.left - 0.5 && child.right <= tile.right + 0.5,
            "#{child_id} clips horizontally outside #{tile_id}: child={child:?}, tile={tile:?}"
        );
    }
}

fn measure_dashboard(page: &Page<'_>) -> Vec<(&'static str, Rect)> {
    DASHBOARD_TILES
        .iter()
        .map(|&id| (id, rect_of(page, id)))
        .collect()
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

fn wait_for_grid_animations(page: &Page<'_>) {
    let _ = block_on_future_scoped(page.wait_for_observation(
        "grid tile transitions finished",
        TIMEOUT,
        POLL,
        || {
            let done = page
                .eval(
                    "(() => { \
                        const canvases = document.querySelectorAll('.grid-layout-canvas'); \
                        for (const c of canvases) { \
                            if (c.getAnimations && !c.getAnimations({ subtree: true }).every(a => a.playState !== 'running')) return false; \
                        } \
                        return true; \
                    })()",
                )
                .ok()
                .and_then(|v| v.as_bool())
                .unwrap_or(true);
            Ok(done.then_some(()))
        },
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
            for tile_id in DASHBOARD_TILES {
                assert_tile_text_not_clipped(page, tile_id);
            }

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
            for tile_id in [
                "grid-handle-tile-revenue",
                "grid-handle-tile-orders",
                "grid-handle-tile-visitors",
                "grid-handle-tile-conversion",
            ] {
                assert_tile_text_not_clipped(page, tile_id);
            }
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

#[valtron_test]
fn grid_layout_web_live_resize_and_move_reflow_zero_drop_jump() {
    let ctx = foundation_core::env::host();
    run_browser(
        app(ctx.clone()).expect("Build component_explorer server app"),
        ctx,
        |_browser, page, address| {
            page.set_viewport(1280, 960)
                .expect("Set desktop viewport for live GridLayout reflow");
            open_component_route(page, address, "grid-layout", "GridLayout");
            for id in DASHBOARD_TILES {
                assert_rendered_control(page, &format!("#{id}"));
            }
            let _ = page.eval("document.getElementById('panel-detail-scroll').scrollTop = 0");
            let _ = page.wait_for_reactive(25, 1_000);
            maybe_save_critic_shot(page, "light-initial");

            let canvas = rect_of(page, "grid-dash-canvas");
            let col_step = (canvas.width - 12.0 * 11.0) / 12.0 + 12.0;

            // 1. Live resize: widen Revenue by 1 column (6 -> 7) and verify neighbors reflow
            //    BEFORE mouse_up, then verify mouse_up causes ZERO secondary rearrangement.
            let rev_orig = rect_of(page, "grid-dash-tile-revenue");
            let ord_orig = rect_of(page, "grid-dash-tile-orders");
            let resize_handle = rect_of(page, "grid-dash-tile-revenue-resize");
            let r_start_x = resize_handle.left + resize_handle.width / 2.0;
            let r_start_y = resize_handle.top + resize_handle.height / 2.0;
            let r_dx = col_step;

            page.mouse_move(r_start_x, r_start_y)
                .expect("Move to revenue resize handle");
            page.mouse_down(r_start_x, r_start_y)
                .expect("Press revenue resize handle");
            for step in 1..=8 {
                let t = f64::from(step) / 8.0;
                page.mouse_move_at(r_start_x + r_dx * t, r_start_y, 1)
                    .expect("Drag revenue resize handle right");
            }
            // Wait for 180ms neighbor transform transition to settle while mouse is still down.
            wait_for_grid_animations(page);

            let preview_after_resize = measure_dashboard(page);
            assert_no_overlaps("Mid-resize preview", &preview_after_resize);
            let rev_mid = preview_after_resize[0].1;
            let ord_mid = preview_after_resize[1].1;
            assert!(
                rev_mid.width > rev_orig.width + 20.0,
                "Revenue must widen live during resize before mouse_up: orig={}, mid={}",
                rev_orig.width,
                rev_mid.width
            );
            assert!(
                ord_mid.top > ord_orig.top + 40.0,
                "Orders must reflow downward live during resize before mouse_up: orig={}, mid={}",
                ord_orig.top,
                ord_mid.top
            );

            let before = frame_seq(page);
            page.mouse_up(r_start_x + r_dx, r_start_y)
                .expect("Release revenue resize handle");
            wait_for_frame_after(page, before);
            let _ = page.wait_for_reactive(50, 1_000);

            let committed_after_resize = measure_dashboard(page);
            assert_no_overlaps("Post-resize commit", &committed_after_resize);
            for ((id, prev), (_, committed)) in preview_after_resize
                .iter()
                .zip(committed_after_resize.iter())
            {
                assert_rect_close(&format!("Post-resize {id}"), *prev, *committed);
            }
            maybe_save_critic_shot(page, "light-after-resize");

            // Reset layout before live move test.
            let before = frame_seq(page);
            click(page, "grid-layout-reset-layout");
            wait_for_frame_after(page, before);
            let _ = page.wait_for_reactive(50, 1_000);

            // 2. Live move: drag Orders left into Revenue's column and verify Revenue reflows
            //    BEFORE mouse_up, then verify mouse_up causes ZERO secondary rearrangement.
            let rev_before_move = rect_of(page, "grid-dash-tile-revenue");
            let ord_before_move = rect_of(page, "grid-dash-tile-orders");
            let m_start_x = ord_before_move.left + ord_before_move.width / 2.0;
            let m_start_y = ord_before_move.top + ord_before_move.height / 2.0;
            let m_dx = -6.0 * col_step;

            page.mouse_move(m_start_x, m_start_y)
                .expect("Move to orders tile");
            page.mouse_down(m_start_x, m_start_y)
                .expect("Press orders tile");
            for step in 1..=10 {
                let t = f64::from(step) / 10.0;
                page.mouse_move_at(m_start_x + m_dx * t, m_start_y, 1)
                    .expect("Drag orders tile left");
            }
            wait_for_grid_animations(page);

            let placeholder_mid = rect_of_selector(page, "#grid-dash-canvas .ewe-grid-placeholder");
            let preview_after_move = measure_dashboard(page);
            let rev_mid_move = preview_after_move[0].1;
            assert!(
                rev_mid_move.top > rev_before_move.top + 40.0,
                "Revenue must reflow downward live during Orders drag before mouse_up: orig={}, mid={}",
                rev_before_move.top,
                rev_mid_move.top
            );
            assert!(
                (placeholder_mid.left - rev_before_move.left).abs() <= 3.0
                    && (placeholder_mid.top - rev_before_move.top).abs() <= 3.0,
                "Placeholder must mark exact drop slot (0, 0): placeholder={placeholder_mid:?}, rev_orig={rev_before_move:?}"
            );

            let before = frame_seq(page);
            page.mouse_up(m_start_x + m_dx, m_start_y)
                .expect("Release orders tile");
            wait_for_frame_after(page, before);
            let _ = page.wait_for_reactive(50, 1_000);

            let committed_after_move = measure_dashboard(page);
            assert_no_overlaps("Post-move commit", &committed_after_move);
            assert_rect_close(
                "Post-move orders vs placeholder",
                placeholder_mid,
                committed_after_move[1].1,
            );
            for ((id, prev), (_, committed)) in
                preview_after_move.iter().zip(committed_after_move.iter())
            {
                if *id == "grid-dash-tile-orders" {
                    continue;
                }
                assert_rect_close(&format!("Post-move {id}"), *prev, *committed);
            }
            maybe_save_critic_shot(page, "light-after-move");

            // Dark mode critic captures (after-move, reset initial, and after-resize).
            let _ = page.eval("document.documentElement.setAttribute('data-theme', 'dark')");
            let _ = page.wait_for_reactive(50, 500);
            maybe_save_critic_shot(page, "dark-after-move");

            let before = frame_seq(page);
            click(page, "grid-layout-reset-layout");
            wait_for_frame_after(page, before);
            let _ = page.wait_for_reactive(50, 1_000);
            maybe_save_critic_shot(page, "dark-initial");

            drag_element_cdp(page, "grid-dash-tile-revenue-resize", col_step, 0.0);
            let _ = page.wait_for_reactive(50, 1_000);
            maybe_save_critic_shot(page, "dark-after-resize");

            // 3. Fast second drag immediately after resize (before pending commit clears):
            //    verify clearing pending commit does not leak inline --ewe-grid-w/--ewe-grid-h
            //    or leave overlapping tiles.
            let before = frame_seq(page);
            click(page, "grid-layout-reset-layout");
            wait_for_frame_after(page, before);
            let _ = page.wait_for_reactive(50, 1_000);

            let fast_handle = rect_of(page, "grid-dash-tile-revenue-resize");
            let fh_x = fast_handle.left + fast_handle.width / 2.0;
            let fh_y = fast_handle.top + fast_handle.height / 2.0;
            page.mouse_move(fh_x, fh_y)
                .expect("Move to revenue resize handle for fast-second-drag");
            page.mouse_down(fh_x, fh_y)
                .expect("Press revenue resize handle for fast-second-drag");
            for step in 1..=4 {
                let t = f64::from(step) / 4.0;
                page.mouse_move_at(fh_x + col_step * t, fh_y, 1)
                    .expect("Drag revenue resize handle right for fast-second-drag");
            }
            let before_fast = frame_seq(page);
            page.mouse_up(fh_x + col_step, fh_y)
                .expect("Release revenue resize handle for fast-second-drag");

            // Immediately press Visitors while the resize pending commit is active so
            // clearGridPendingCommit runs before the server frame arrives.
            let vis_fast = rect_of(page, "grid-dash-tile-visitors");
            let vf_x = vis_fast.left + vis_fast.width / 2.0;
            let vf_y = vis_fast.top + vis_fast.height / 2.0;
            page.mouse_move(vf_x, vf_y)
                .expect("Move to visitors tile immediately after resize");
            page.mouse_down(vf_x, vf_y)
                .expect("Press visitors tile while pending commit may be active");
            let during_fast = measure_dashboard(page);
            assert_no_overlaps("During fast second pointerdown post-resize", &during_fast);
            wait_for_frame_after(page, before_fast);
            let before_select = frame_seq(page);
            page.mouse_up(vf_x, vf_y).expect("Release visitors tile");
            wait_for_frame_after(page, before_select);
            let _ = page.wait_for_reactive(50, 1_000);
            let after_fast = measure_dashboard(page);
            assert_no_overlaps("After fast second interaction post-resize", &after_fast);
        },
    );
}

const HANDLE_TILES: [&str; 4] = [
    "grid-handle-tile-revenue",
    "grid-handle-tile-orders",
    "grid-handle-tile-visitors",
    "grid-handle-tile-conversion",
];

fn measure_handle_grid(page: &Page<'_>) -> Vec<(&'static str, Rect)> {
    HANDLE_TILES
        .iter()
        .map(|&id| (id, rect_of(page, id)))
        .collect()
}

#[valtron_test]
fn grid_layout_web_drag_handle_and_all_modes() {
    let ctx = foundation_core::env::host();
    run_browser(
        app(ctx.clone()).expect("Build component_explorer server app"),
        ctx,
        |_browser, page, address| {
            page.set_viewport(1280, 960)
                .expect("Set desktop viewport for GridLayout full audit");
            open_component_route(page, address, "grid-layout", "GridLayout");
            let _ = page.eval("document.getElementById('panel-detail-scroll').scrollTop = 0");
            let _ = page.wait_for_reactive(25, 1_000);

            let dash_canvas = rect_of(page, "grid-dash-canvas");
            let dash_col_step = (dash_canvas.width - 12.0 * 11.0) / 12.0 + 12.0;

            // 1. Pinned tile (Notes) cannot be moved.
            let notes_before = rect_of(page, "grid-dash-tile-notes");
            drag_element_cdp(page, "grid-dash-tile-notes", -2.0 * dash_col_step, 0.0);
            let notes_after = rect_of(page, "grid-dash-tile-notes");
            assert_rect_close("Pinned Notes stays fixed", notes_before, notes_after);

            // 2. Prevent collision blocks resizing Revenue into Orders (both preview and commit).
            let before = frame_seq(page);
            click(page, "grid-dash-prevent-collision");
            wait_for_frame_after(page, before);
            let _ = page.wait_for_reactive(50, 1_000);

            let rev_before_block = rect_of(page, "grid-dash-tile-revenue");
            let ord_before_block = rect_of(page, "grid-dash-tile-orders");
            let rev_handle = rect_of(page, "grid-dash-tile-revenue-resize");
            let rh_x = rev_handle.left + rev_handle.width / 2.0;
            let rh_y = rev_handle.top + rev_handle.height / 2.0;
            page.mouse_move(rh_x, rh_y).expect("Move to revenue resize");
            page.mouse_down(rh_x, rh_y).expect("Press revenue resize");
            for step in 1..=6 {
                let t = f64::from(step) / 6.0;
                page.mouse_move_at(rh_x + dash_col_step * t, rh_y, 1)
                    .expect("Drag revenue resize right under prevent-collision");
            }
            wait_for_grid_animations(page);
            assert_rect_close(
                "Prevent collision blocks live preview resize",
                rev_before_block,
                rect_of(page, "grid-dash-tile-revenue"),
            );
            assert_rect_close(
                "Prevent collision keeps Orders unmoved during preview",
                ord_before_block,
                rect_of(page, "grid-dash-tile-orders"),
            );
            let before = frame_seq(page);
            page.mouse_up(rh_x + dash_col_step, rh_y)
                .expect("Release blocked revenue resize");
            wait_for_frame_after(page, before);
            let _ = page.wait_for_reactive(50, 1_000);
            assert_rect_close(
                "Prevent collision blocks committed resize",
                rev_before_block,
                rect_of(page, "grid-dash-tile-revenue"),
            );

            // Disable Prevent collision and test Editable=off.
            let before = frame_seq(page);
            click(page, "grid-dash-prevent-collision");
            wait_for_frame_after(page, before);
            let before = frame_seq(page);
            click(page, "grid-dash-editable");
            wait_for_frame_after(page, before);
            let _ = page.wait_for_reactive(50, 1_000);

            let ord_locked = rect_of(page, "grid-dash-tile-orders");
            drag_element_cdp(page, "grid-dash-tile-orders", -3.0 * dash_col_step, 0.0);
            assert_rect_close(
                "Editable=off blocks Orders drag",
                ord_locked,
                rect_of(page, "grid-dash-tile-orders"),
            );

            // Re-enable Editable, switch to Horizontal compaction, verify live resize matches commit.
            let before = frame_seq(page);
            click(page, "grid-dash-editable");
            wait_for_frame_after(page, before);
            let before = frame_seq(page);
            click(page, "grid-layout-mode-horizontal");
            wait_for_frame_after(page, before);
            let _ = page.wait_for_reactive(50, 1_000);

            let h_rev_handle = rect_of(page, "grid-dash-tile-revenue-resize");
            let hrh_x = h_rev_handle.left + h_rev_handle.width / 2.0;
            let hrh_y = h_rev_handle.top + h_rev_handle.height / 2.0;
            page.mouse_move(hrh_x, hrh_y)
                .expect("Move to handle in horizontal mode");
            page.mouse_down(hrh_x, hrh_y)
                .expect("Press handle in horizontal mode");
            for step in 1..=6 {
                let t = f64::from(step) / 6.0;
                page.mouse_move_at(hrh_x - dash_col_step * t, hrh_y, 1)
                    .expect("Shrink revenue in horizontal mode");
            }
            wait_for_grid_animations(page);
            let horiz_preview = measure_dashboard(page);
            assert_no_overlaps("Horizontal mode mid-resize", &horiz_preview);
            let before = frame_seq(page);
            page.mouse_up(hrh_x - dash_col_step, hrh_y)
                .expect("Release horizontal resize");
            wait_for_frame_after(page, before);
            let _ = page.wait_for_reactive(50, 1_000);
            let horiz_committed = measure_dashboard(page);
            for ((id, prev), (_, committed)) in horiz_preview.iter().zip(horiz_committed.iter()) {
                assert_rect_close(&format!("Horizontal post-resize {id}"), *prev, *committed);
            }

            // 3. Drag Handle section: scroll into view, verify body drag ignored, header drag
            //    and corner resize both reflow live with zero drop jump.
            page.locator("#grid-handle-canvas")
                .scroll_into_view()
                .expect("Scroll Drag Handle canvas into view");
            let _ = page.wait_for_reactive(50, 1_000);
            for tile_id in HANDLE_TILES {
                assert_tile_text_not_clipped(page, tile_id);
            }
            maybe_save_critic_shot(page, "light-drag-handle");

            let handle_canvas = rect_of(page, "grid-handle-canvas");
            let h_col_step = (handle_canvas.width - 12.0 * 5.0) / 6.0 + 12.0;

            // Dragging body must NOT move the tile.
            let h_rev_before = rect_of(page, "grid-handle-tile-revenue");
            let h_body = rect_of(page, "grid-handle-tile-revenue-body");
            let hb_x = h_body.left + h_body.width / 2.0;
            let hb_y = h_body.top + h_body.height / 2.0;
            page.mouse_move(hb_x, hb_y).expect("Move to handle body");
            page.mouse_down(hb_x, hb_y).expect("Press handle body");
            for step in 1..=6 {
                let t = f64::from(step) / 6.0;
                page.mouse_move_at(hb_x + 3.0 * h_col_step * t, hb_y, 1)
                    .expect("Drag handle body");
            }
            page.mouse_up(hb_x + 3.0 * h_col_step, hb_y)
                .expect("Release handle body");
            let _ = page.wait_for_reactive(50, 500);
            assert_rect_close(
                "Handle-only body drag must not move tile",
                h_rev_before,
                rect_of(page, "grid-handle-tile-revenue"),
            );

            // Dragging header moves Revenue right and reflows Orders live before mouse_up.
            let h_hdr = rect_of(page, "grid-handle-tile-revenue-header");
            let hh_x = h_hdr.left + h_hdr.width / 2.0;
            let hh_y = h_hdr.top + h_hdr.height / 2.0;
            page.mouse_move(hh_x, hh_y).expect("Move to handle header");
            page.mouse_down(hh_x, hh_y).expect("Press handle header");
            for step in 1..=8 {
                let t = f64::from(step) / 8.0;
                page.mouse_move_at(hh_x + 3.0 * h_col_step * t, hh_y, 1)
                    .expect("Drag handle header right");
            }
            wait_for_grid_animations(page);
            let h_placeholder = rect_of_selector(page, "#grid-handle-canvas .ewe-grid-placeholder");
            let h_move_preview = measure_handle_grid(page);
            let before = frame_seq(page);
            page.mouse_up(hh_x + 3.0 * h_col_step, hh_y)
                .expect("Release handle header");
            wait_for_frame_after(page, before);
            let _ = page.wait_for_reactive(50, 1_000);
            let h_move_committed = measure_handle_grid(page);
            assert_no_overlaps("Drag Handle post-move", &h_move_committed);
            assert_rect_close(
                "Drag Handle revenue vs placeholder",
                h_placeholder,
                h_move_committed[0].1,
            );
            for ((id, prev), (_, committed)) in h_move_preview.iter().zip(h_move_committed.iter()) {
                if *id == "grid-handle-tile-revenue" {
                    continue;
                }
                assert_rect_close(&format!("Drag Handle post-move {id}"), *prev, *committed);
            }

            // Resizing Drag Handle tile (Orders) works smoothly with live reflow and zero drop jump.
            page.locator("#grid-handle-tile-orders-resize")
                .scroll_into_view()
                .expect("Scroll handle orders resize into view");
            let h_ord_before = rect_of(page, "grid-handle-tile-orders");
            let h_ord_resize = rect_of(page, "grid-handle-tile-orders-resize");
            let hor_x = h_ord_resize.left + h_ord_resize.width / 2.0;
            let hor_y = h_ord_resize.top + h_ord_resize.height / 2.0;
            page.mouse_move(hor_x, hor_y)
                .expect("Move to handle orders resize");
            page.mouse_down(hor_x, hor_y)
                .expect("Press handle orders resize");
            for step in 1..=6 {
                let t = f64::from(step) / 6.0;
                page.mouse_move_at(hor_x - h_col_step * t, hor_y, 1)
                    .expect("Shrink handle orders");
            }
            wait_for_grid_animations(page);
            let h_resize_preview = measure_handle_grid(page);
            assert!(
                h_resize_preview[1].1.width < h_ord_before.width - 20.0,
                "Drag Handle Orders must shrink live before mouse_up"
            );
            let before = frame_seq(page);
            page.mouse_up(hor_x - h_col_step, hor_y)
                .expect("Release handle orders resize");
            wait_for_frame_after(page, before);
            let _ = page.wait_for_reactive(50, 1_000);
            let h_resize_committed = measure_handle_grid(page);
            assert_no_overlaps("Drag Handle post-resize", &h_resize_committed);
            for ((id, prev), (_, committed)) in
                h_resize_preview.iter().zip(h_resize_committed.iter())
            {
                assert_rect_close(&format!("Drag Handle post-resize {id}"), *prev, *committed);
            }

            // Capture Dark Mode Drag Handle screenshot.
            let _ = page.eval("document.documentElement.setAttribute('data-theme', 'dark')");
            let _ = page.wait_for_reactive(50, 500);
            maybe_save_critic_shot(page, "dark-drag-handle");
        },
    );
}
