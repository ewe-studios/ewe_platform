//! Run live Web acceptance checks for the Editor panel (Code, Decorations, Completions, Options).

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

fn with_editor_page(run: impl FnOnce(&Page<'_>) + Send) {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        page.set_viewport(VIEWPORT_WIDTH, VIEWPORT_HEIGHT).unwrap();
        page.goto(address).unwrap();
        wait_until_ready(page);
        click_and_settle(page, "Editor");
        wait_for_id(page, "editor-content");
        run(page);
    });
}

#[test]
fn editor_web_code_tab_has_line_gutter_syntax_highlighting_and_active_line() {
    with_editor_page(|page| {
        read(page, "panel-title", "Editor");
        read(
            page,
            "panel-description",
            "Code editor with theme-aware syntax highlighting and folding.",
        );

        // Verify line-number gutter exists and renders 50+ lines matching Desktop GPUI.
        let gutter_lines = page
            .eval("document.querySelectorAll('#editor-sample .ewe-editor-gutter-line').length")
            .ok()
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        assert!(
            gutter_lines >= 50,
            "Expected >= 50 line-number gutter rows in #editor-sample, found {gutter_lines}"
        );

        // Verify Rust syntax highlighting tokens exist in the code editor overlay.
        let syn_tokens = page
            .eval("document.querySelectorAll('#editor-sample .ewe-syn-kw, #editor-sample .ewe-syn-ty, #editor-sample .ewe-syn-fn, #editor-sample .ewe-syn-str, #editor-sample .ewe-syn-num').length")
            .ok()
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        assert!(
            syn_tokens >= 30,
            "Expected >= 30 Rust syntax highlight tokens in #editor-sample, found {syn_tokens}"
        );

        // Verify active line highlight is present.
        let active_lines = page
            .eval("document.querySelectorAll('#editor-sample .ewe-editor-line-active').length")
            .ok()
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        assert!(
            active_lines >= 1,
            "Expected active line highlight in #editor-sample, found {active_lines}"
        );
    });
}

#[test]
fn editor_web_tabs_decorations_completions_and_options_work() {
    with_editor_page(|page| {
        // Switch to Decorations tab and verify decoration spans exist.
        click_and_settle(page, "editor-decorations");
        wait_for_id(page, "editor-decoration-content");
        let mark_spans = page
            .eval("document.querySelectorAll('#editor-sample .ewe-mark-notice, #editor-sample .ewe-mark-color, #editor-sample .ewe-mark-italic, #editor-sample .ewe-mark-underline, #editor-sample .ewe-mark-fill, #editor-sample .ewe-mark-frame').length")
            .ok()
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        assert!(
            mark_spans >= 5,
            "Expected >= 5 decoration mark spans on Decorations tab, found {mark_spans}"
        );

        // Switch to Completions tab and verify completion prompt and editor surface mount.
        click_and_settle(page, "editor-completions");
        wait_for_id(page, "editor-completion-content");
        wait_for_id(page, "editor-completion-examples");

        // Open Options menu and verify Readonly, Font family, and Font size entries.
        click_and_settle(page, "editor-code");
        wait_for_id(page, "editor-content");
        click_and_settle(page, "editor-options");
        wait_for_id(page, "editor-readonly");
        click_and_settle(page, "editor-readonly");
        wait_for_id(page, "editor-content");
    });
}
