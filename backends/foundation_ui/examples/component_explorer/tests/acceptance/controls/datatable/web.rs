//! Verify `DataTable` smooth wheel scrolling and viewport updates on the live Web host.

use std::{thread, time::Duration};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use crate::browser::{
    assert_no_browser_errors, assert_rendered_control, open_component_route, run_browser, POLL,
    TIMEOUT,
};

fn viewport_center(page: &Page<'_>) -> (f64, f64) {
    let rect = page
        .eval(
            "(() => { \
                const el = document.getElementById('kit-dt-viewport'); \
                if (!el) return null; \
                const r = el.getBoundingClientRect(); \
                return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; \
            })()",
        )
        .expect("Read #kit-dt-viewport bounds");
    let x = rect
        .get("x")
        .and_then(serde_json::Value::as_f64)
        .expect("Viewport center x");
    let y = rect
        .get("y")
        .and_then(serde_json::Value::as_f64)
        .expect("Viewport center y");
    (x, y)
}

fn wait_for_viewport_ready(page: &Page<'_>) {
    block_on_future_scoped(page.wait_for_observation(
        "#kit-dt-viewport initialized with rows",
        TIMEOUT,
        POLL,
        || {
            page.eval(
                "(() => { \
                    const el = document.getElementById('kit-dt-viewport'); \
                    return Boolean(el && el.hasAttribute('data-ewe-viewport') && el.scrollHeight > el.clientHeight); \
                })()",
            )
            .map(|value| (value.as_bool() == Some(true)).then_some(()))
        },
    ))
    .expect("Wait for #kit-dt-viewport to initialize");
}

fn install_scroll_probe(page: &Page<'_>) {
    page.eval(
        r"(() => {
            const initial = document.getElementById('kit-dt-viewport');
            const state = {
                active: true,
                initialNode: initial,
                lastNode: initial,
                nodeReplacements: 0,
                samples: [],
                backwardJumps: [],
                maxScrollTop: initial ? initial.scrollTop : 0,
            };
            window.__dtScrollProbe = state;
            const record = (source) => {
                const el = document.getElementById('kit-dt-viewport');
                if (!el) return;
                if (el !== state.lastNode) {
                    state.nodeReplacements += 1;
                    state.lastNode = el;
                    el.addEventListener('scroll', () => record('scroll'), { passive: true });
                }
                const top = el.scrollTop;
                const seq = window.__primalFrames?.seq ?? 0;
                const prev = state.samples.length > 0
                    ? state.samples[state.samples.length - 1].scrollTop
                    : top;
                if (top < prev - 1) {
                    state.backwardJumps.push({
                        from: prev,
                        to: top,
                        delta: top - prev,
                        seq,
                        source,
                    });
                }
                if (top > state.maxScrollTop) {
                    state.maxScrollTop = top;
                }
                state.samples.push({ scrollTop: top, seq, source });
            };
            if (initial) {
                initial.addEventListener('scroll', () => record('scroll'), { passive: true });
            }
            const tick = () => {
                record('raf');
                if (state.active) requestAnimationFrame(tick);
            };
            requestAnimationFrame(tick);
        })()",
    )
    .expect("Install continuous scroll probe");
}

fn read_scroll_probe(page: &Page<'_>) -> serde_json::Value {
    page.eval(
        r"(() => {
            const state = window.__dtScrollProbe;
            state.active = false;
            const el = document.getElementById('kit-dt-viewport');
            const currentText = document.getElementById('kit-dt-current')?.textContent ?? '';
            const rowIds = el
                ? Array.from(el.querySelectorAll('.kit-dt-row[id]')).map(r => r.id)
                : [];
            return {
                finalScrollTop: el ? el.scrollTop : -1,
                maxScrollTop: state.maxScrollTop,
                nodeReplacements: state.nodeReplacements,
                backwardJumps: state.backwardJumps,
                sampleCount: state.samples.length,
                currentText,
                firstRowId: rowIds[0] ?? null,
                lastRowId: rowIds[rowIds.length - 1] ?? null,
            };
        })()",
    )
    .expect("Read scroll probe report")
}

#[test]
fn data_table_wheel_scroll_is_smooth_and_monotonic() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        open_component_route(page, address, "data-table", "DataTable");
        assert_rendered_control(page, "#kit-dt-viewport");
        wait_for_viewport_ready(page);
        install_scroll_probe(page);

        let (cx, cy) = viewport_center(page);
        for _ in 0..12 {
            page.mouse_wheel(cx, cy, 0.0, 120.0)
                .expect("Dispatch real CDP mouse_wheel on #kit-dt-viewport");
            thread::sleep(Duration::from_millis(35));
        }

        // Wait for the server viewport range to catch up with the scrolled position while still sampling.
        block_on_future_scoped(page.wait_for_observation(
            "#kit-dt-current advances past rows 0..",
            TIMEOUT,
            POLL,
            || {
                page.eval(
                    "(() => { \
                        const text = document.getElementById('kit-dt-current')?.textContent ?? ''; \
                        return text.includes('rows ') && !text.includes('rows 0..'); \
                    })()",
                )
                .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .expect("Wait for #kit-dt-current to reflect scrolled rows");
        let _ = page.wait_for_reactive(150, 3_000);

        let report = read_scroll_probe(page);
        let final_scroll_top = report
            .get("finalScrollTop")
            .and_then(serde_json::Value::as_f64)
            .unwrap_or(0.0);
        let node_replacements = report
            .get("nodeReplacements")
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(u64::MAX);
        let backward_jumps = report
            .get("backwardJumps")
            .and_then(serde_json::Value::as_array)
            .expect("backwardJumps array");

        assert!(
            backward_jumps.is_empty(),
            "DataTable scrollTop jumped backward during wheel scrolling! Report: {report}"
        );
        assert_eq!(
            node_replacements, 0,
            "DataTable #kit-dt-viewport DOM node was replaced during scroll! Report: {report}"
        );
        assert!(
            final_scroll_top >= 600.0,
            "Expected DataTable scrollTop to advance >= 600px after 12x120px wheel ticks, got {final_scroll_top}. Report: {report}"
        );
        let current_text = report
            .get("currentText")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("");
        assert!(
            !current_text.contains("rows 0.."),
            "Expected DataTable server viewport range to advance past row 0, got '{current_text}'. Report: {report}"
        );
        assert_no_browser_errors(page, "DataTable smooth wheel scroll");
    });
}
