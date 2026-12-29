//! Run live Web acceptance checks for the `EditorDiff` panel.

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use crate::browser::{click, read, run_browser, wait_until_ready, POLL, TIMEOUT};

const SETTLE_MS: u64 = 40;
const REACTIVE_TIMEOUT_MS: u64 = 4_000;
const VIEWPORT_WIDTH: u32 = 1141;
const VIEWPORT_HEIGHT: u32 = 1399;

fn settle(page: &Page<'_>) {
    page.wait_for_reactive(SETTLE_MS, REACTIVE_TIMEOUT_MS)
        .expect("Wait for reactive frame to settle");
}

fn wait_for_id(page: &Page<'_>, id: &str) {
    block_on_future_scoped(page.wait_for_observation(
        &format!("element #{id}"),
        TIMEOUT,
        POLL,
        || {
            page.eval(&format!("document.getElementById('{id}') !== null"))
                .map(|v| (v.as_bool() == Some(true)).then_some(()))
        },
    ))
    .unwrap_or_else(|e| panic!("Wait for #{id}: {e}"));
}

fn click_and_settle(page: &Page<'_>, id: &str) {
    wait_for_id(page, id);
    click(page, id);
    settle(page);
}

fn with_editor_diff_page(run: impl FnOnce(&Page<'_>) + Send) {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        page.set_viewport(VIEWPORT_WIDTH, VIEWPORT_HEIGHT).unwrap();
        page.goto(address).unwrap();
        wait_until_ready(page);
        click_and_settle(page, "EditorDiff");
        wait_for_id(page, "editor-diff-revision-comparison");
        run(page);
    });
}

#[test]
fn editor_diff_web_headings_syntax_highlighting_and_center_gutters() {
    with_editor_diff_page(|page| {
        read(page, "panel-title", "Editor Diff");
        read(
            page,
            "editor-diff-revision-original-heading",
            "Original · editor_preview.rs",
        );
        read(
            page,
            "editor-diff-revision-modified-heading",
            "Modified · editor_preview.rs",
        );

        // Verify syntax highlighting tokens exist inside the comparison panes.
        let syn_count = page
            .eval("document.querySelectorAll('#editor-diff-revision-comparison .ewe-syn-kw, #editor-diff-revision-comparison .ewe-syn-ty, #editor-diff-revision-comparison .ewe-syn-num').length")
            .ok()
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        assert!(
            syn_count >= 40,
            "Expected >= 40 Rust syntax tokens inside EditorDiff, found {syn_count}"
        );

        // Verify whitespace indentation is preserved (white-space: pre).
        let ws = page
            .eval("getComputedStyle(document.getElementById('editor-diff-revision-before-9')).whiteSpace")
            .ok()
            .and_then(|v| v.as_str().map(ToOwned::to_owned))
            .unwrap_or_default();
        assert_eq!(
            ws, "pre",
            "Expected white-space: pre on EditorDiff code lines, got {ws}"
        );

        // Verify center-facing gutter geometry: original line number is to the right of original code.
        let center_ok = page
            .eval("(() => { \
                const code = document.getElementById('editor-diff-revision-before-9').getBoundingClientRect(); \
                const num = document.getElementById('editor-diff-revision-line-number-9').getBoundingClientRect(); \
                return num.left >= code.right - 2; \
            })()")
            .ok()
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        assert!(center_ok, "Expected center-facing gutter on original pane");

        // Verify Options menu switches gutters to Both on left and back.
        click_and_settle(page, "editor-diff-options");
        click_and_settle(page, "editor-diff-gutters-left");
        block_on_future_scoped(page.wait_for_observation(
            "left-side gutter after switching to Both on left",
            TIMEOUT,
            POLL,
            || {
                page.eval(
                    "(() => { \
                        const code = document.getElementById('editor-diff-revision-before-9')?.getBoundingClientRect(); \
                        const num = document.getElementById('editor-diff-revision-line-number-9')?.getBoundingClientRect(); \
                        return Boolean(code && num && num.right <= code.left + 2); \
                    })()",
                )
                .map(|v| (v.as_bool() == Some(true)).then_some(()))
            },
        ))
        .expect("Expected left-side gutter after switching to Both on left");
    });
}
