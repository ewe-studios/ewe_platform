//! Verify live Web `Dock` layout, tab strip alignment, viewport height stability, and edge drag.

use component_explorer::server::app;
use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use crate::browser::{
    assert_rendered_control, capture, open_component_route, run_browser, POLL, TIMEOUT,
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

fn computed_cursor(page: &Page<'_>, id: &str) -> String {
    let quoted = serde_json::to_string(id).expect("Encode element id");
    page.eval(&format!(
        "getComputedStyle(document.getElementById({quoted})).cursor"
    ))
    .unwrap_or_else(|error| panic!("Read cursor on #{id}: {error}"))
    .as_str()
    .unwrap_or_default()
    .to_owned()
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

fn drag_divider_cdp(page: &Page<'_>, id: &str, dx: f64, dy: f64) {
    page.locator(&format!("#{id}"))
        .scroll_into_view()
        .unwrap_or_else(|error| panic!("Scroll #{id} into view: {error}"));
    let _ = page.wait_for_reactive(25, 1_000);
    let rect = rect_of(page, id);
    let start_x = rect.left + rect.width / 2.0;
    let start_y = rect.top + rect.height / 2.0;
    let before = frame_seq(page);
    let steps = 6;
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
    let _ = page.wait_for_reactive(80, 2_000);
}

#[test]
fn dock_web_layout_toolbar_tabs_and_short_viewport() {
    let ctx = foundation_core::env::host();
    run_browser(
        app(ctx.clone()).expect("Build component_explorer server app"),
        ctx,
        |_browser, page, address| {
            page.set_viewport(1280, 800)
                .expect("Set desktop viewport for Dock");
            open_component_route(page, address, "dock", "Dock");
            capture(page, "dock", "desktop-1280x800");

            // Top toolbar buttons must not be sliced off at the top of the scroll viewport.
            let scroll = rect_of(page, "panel-detail-scroll");
            for id in ["dock-save-layout", "dock-options"] {
                let btn = rect_of(page, id);
                assert!(
                btn.top >= scroll.top - 1.0,
                "Toolbar button #{id} is clipped above #panel-detail-scroll: btn.top={} < scroll.top={}",
                btn.top,
                scroll.top
            );
                assert_rendered_control(page, &format!("#{id}"));
            }

            // Bottom status bar must sit cleanly inside the viewport without bottom clipping.
            let status = rect_of(page, "panel-status-name");
            let viewport_h = page
                .eval("window.innerHeight")
                .expect("Read innerHeight")
                .as_f64()
                .expect("innerHeight f64");
            assert!(
                status.bottom <= viewport_h + 1.0 && status.height >= 20.0,
                "Status bar #panel-status-name is clipped: bottom={}, height={}, viewport_h={}",
                status.bottom,
                status.height,
                viewport_h
            );

            // Left dock tabs must sit side-by-side on one row with zero overlap on body text.
            let explorer = rect_of(page, "dock-tab-explorer");
            let search = rect_of(page, "dock-tab-search");
            let explorer_body = rect_of(page, "dock-body-explorer-text");
            assert!(
            (explorer.top - search.top).abs() <= 2.0 && search.left >= explorer.right - 2.0,
            "Left dock tabs stacked vertically instead of horizontally: explorer={explorer:?}, search={search:?}"
        );
            assert!(
                search.bottom <= explorer_body.top + 1.0,
                "Left dock tab #dock-tab-search overlaps body text: search.bottom={} > body.top={}",
                search.bottom,
                explorer_body.top
            );

            // Bottom dock tabs must sit side-by-side on one row with zero overlap on body text.
            page.locator("#dock-tab-terminal")
                .scroll_into_view()
                .expect("Scroll bottom dock into view");
            let terminal = rect_of(page, "dock-tab-terminal");
            let problems = rect_of(page, "dock-tab-problems");
            let terminal_body = rect_of(page, "dock-body-terminal-text");
            assert!(
            (terminal.top - problems.top).abs() <= 2.0 && problems.left >= terminal.right - 2.0,
            "Bottom dock tabs stacked vertically instead of horizontally: terminal={terminal:?}, problems={problems:?}"
        );
            assert!(
            problems.bottom <= terminal_body.top + 1.0,
            "Bottom dock tab #dock-tab-problems overlaps body text: problems.bottom={} > body.top={}",
            problems.bottom,
            terminal_body.top
        );

            // A short viewport simulates open developer tools.
            // Keep the Dock workspace height fixed and keep the top toolbar accessible.
            page.set_viewport(1280, 520)
                .expect("Set short DevTools viewport");
            let _ = page.eval("document.getElementById('panel-detail-scroll').scrollTop = 0");
            let _ = page.wait_for_reactive(25, 1_000);
            capture(page, "dock", "short-1280x520");
            let frame_short = rect_of(page, "dock-workspace-frame");
            assert!(
                frame_short.height >= 580.0,
                "Dock workspace frame squashed at short viewport 1280x520: height={}",
                frame_short.height
            );
            let scroll_short = rect_of(page, "panel-detail-scroll");
            let save_short = rect_of(page, "dock-save-layout");
            assert!(
                save_short.top >= scroll_short.top - 1.0,
                "Toolbar button clipped at short viewport: save.top={} < scroll.top={}",
                save_short.top,
                scroll_short.top
            );
            assert_rendered_control(page, "#dock-save-layout");
            assert_rendered_control(page, "#dock-options");
        },
    );
}

#[test]
fn dock_web_edge_divider_drag_resizes_panes() {
    let ctx = foundation_core::env::host();
    run_browser(
        app(ctx.clone()).expect("Build component_explorer server app"),
        ctx,
        |_browser, page, address| {
            page.set_viewport(1280, 800)
                .expect("Set desktop viewport for Dock drag");
            open_component_route(page, address, "dock", "Dock");

            // 1. Left dock divider: horizontal normal drag (+60px widens left pane).
            assert_eq!(computed_cursor(page, "dock-divider-left"), "col-resize");
            let left_div = rect_of(page, "dock-divider-left");
            assert!(
                left_div.width >= 5.0,
                "Left dock divider hit target is too narrow: width={}",
                left_div.width
            );
            let left_before = rect_of(page, "dock-pane-left").width;
            drag_divider_cdp(page, "dock-divider-left", 60.0, 0.0);
            let left_after = rect_of(page, "dock-pane-left").width;
            assert!(
            (left_after - (left_before + 60.0)).abs() <= 12.0,
            "Dragging #dock-divider-left +60px did not resize #dock-pane-left: before={left_before}, after={left_after}"
        );

            // 2. Right dock divider: horizontal reverse drag (-50px widens right pane).
            assert_eq!(computed_cursor(page, "dock-divider-right"), "col-resize");
            let right_before = rect_of(page, "dock-pane-right").width;
            drag_divider_cdp(page, "dock-divider-right", -50.0, 0.0);
            let right_after = rect_of(page, "dock-pane-right").width;
            assert!(
            (right_after - (right_before + 50.0)).abs() <= 12.0,
            "Dragging #dock-divider-right -50px did not widen #dock-pane-right: before={right_before}, after={right_after}"
        );

            // 3. Center split divider: measured horizontal drag (+50px widens editor pane).
            assert_eq!(computed_cursor(page, "dock-divider-center"), "col-resize");
            let editor_before = rect_of(page, "dock-pane-editor").width;
            drag_divider_cdp(page, "dock-divider-center", 50.0, 0.0);
            let editor_after = rect_of(page, "dock-pane-editor").width;
            assert!(
            (editor_after - (editor_before + 50.0)).abs() <= 12.0,
            "Dragging #dock-divider-center +50px did not widen #dock-pane-editor: before={editor_before}, after={editor_after}"
        );

            // 4. Bottom dock divider: vertical reverse drag (-50px grows bottom pane height).
            assert_eq!(computed_cursor(page, "dock-divider-bottom"), "row-resize");
            let bottom_div = rect_of(page, "dock-divider-bottom");
            assert!(
                bottom_div.height >= 5.0,
                "Bottom dock divider hit target is too thin: height={}",
                bottom_div.height
            );
            let bottom_before = rect_of(page, "dock-pane-bottom").height;
            drag_divider_cdp(page, "dock-divider-bottom", 0.0, -50.0);
            let bottom_after = rect_of(page, "dock-pane-bottom").height;
            assert!(
            (bottom_after - (bottom_before + 50.0)).abs() <= 12.0,
            "Dragging #dock-divider-bottom -50px did not heighten #dock-pane-bottom: before={bottom_before}, after={bottom_after}"
        );
        },
    );
}
