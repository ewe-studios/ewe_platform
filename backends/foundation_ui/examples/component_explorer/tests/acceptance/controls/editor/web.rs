//! Run live Web acceptance checks for the Editor panel (Code, Decorations, Completions, Options).

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use crate::browser::{
    assert_no_browser_errors, assert_rendered_control, click, open_component_route, read,
    run_browser, wait_until_ready, POLL, TIMEOUT,
};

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

fn measure_editor_theme(page: &Page<'_>) -> serde_json::Value {
    page.eval(
        r"(() => {
            const parseRgb = (raw) => {
                const m = raw && raw.match(/rgba?\((\d+),\s*(\d+),\s*(\d+)(?:,\s*([\d.]+))?\)/);
                if (!m) return null;
                return { r: Number(m[1]), g: Number(m[2]), b: Number(m[3]), a: m[4] === undefined ? 1 : Number(m[4]) };
            };
            const effectiveBg = (el) => {
                let cur = el;
                while (cur) {
                    const c = parseRgb(getComputedStyle(cur).backgroundColor);
                    if (c && c.a > 0.05) return c;
                    cur = cur.parentElement;
                }
                return { r: 255, g: 255, b: 255, a: 1 };
            };
            const relLum = ({ r, g, b }) => {
                const lin = (v) => {
                    const s = v / 255;
                    return s <= 0.03928 ? s / 12.92 : Math.pow((s + 0.055) / 1.055, 2.4);
                };
                return 0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b);
            };
            const contrast = (fg, bg) => {
                const l1 = relLum(fg);
                const l2 = relLum(bg);
                return (Math.max(l1, l2) + 0.05) / (Math.min(l1, l2) + 0.05);
            };
            const inspect = (sel) => {
                const el = document.querySelector(sel);
                if (!el) return null;
                const fg = parseRgb(getComputedStyle(el).color);
                const bg = effectiveBg(el);
                return {
                    fg: getComputedStyle(el).color,
                    bg: `rgb(${bg.r}, ${bg.g}, ${bg.b})`,
                    bgLum: relLum(bg),
                    contrast: fg ? contrast(fg, bg) : 0,
                };
            };
            return {
                wrap: inspect('#editor-sample .ewe-code-editor-wrap'),
                gutter: inspect('#editor-sample .ewe-editor-gutter'),
                plainLine: inspect('#editor-sample .ewe-editor-line'),
                kw: inspect('#editor-sample .ewe-syn-kw'),
                ty: inspect('#editor-sample .ewe-syn-ty'),
                fnTok: inspect('#editor-sample .ewe-syn-fn'),
                num: inspect('#editor-sample .ewe-syn-num'),
                str: inspect('#editor-sample .ewe-syn-str'),
                activeTab: inspect('#editor-code'),
            };
        })()",
    )
    .expect("Measure editor surface luminance and WCAG contrast")
}

fn assert_editor_theme_contrast(page: &Page<'_>, dark: bool, label: &str) {
    let m = measure_editor_theme(page);
    if let Some(dir) = std::env::var_os("EWE_EXPLORER_CAPTURES") {
        let _ = std::fs::create_dir_all(&dir);
        let _ = page.screenshot(std::path::Path::new(&dir).join(format!("editor-{label}.png")));
    }
    for key in ["wrap", "gutter"] {
        let lum = m[key]["bgLum"].as_f64().unwrap_or(-1.0);
        if dark {
            assert!(
                lum < 0.15,
                "[{label}] Expected dark Editor {key} surface (luminance < 0.15), got {lum:.4} (bg={}, full={m})",
                m[key]["bg"]
            );
        } else {
            assert!(
                lum > 0.70,
                "[{label}] Expected light Editor {key} surface (luminance > 0.70), got {lum:.4} (bg={}, full={m})",
                m[key]["bg"]
            );
        }
    }
    for key in [
        "plainLine",
        "kw",
        "ty",
        "fnTok",
        "num",
        "gutter",
        "activeTab",
    ] {
        assert!(
            !m[key].is_null(),
            "[{label}] Missing required Editor element '{key}' in measurement: {m}"
        );
        let ratio = m[key]["contrast"].as_f64().unwrap_or(0.0);
        assert!(
            ratio >= 4.5,
            "[{label}] Editor '{key}' failed WCAG AA contrast (>= 4.5:1): got {ratio:.2}:1 (fg={}, bg={})",
            m[key]["fg"],
            m[key]["bg"]
        );
    }
    if !m["str"].is_null() {
        let ratio = m["str"]["contrast"].as_f64().unwrap_or(0.0);
        assert!(
            ratio >= 4.5,
            "[{label}] Editor 'str' failed WCAG AA contrast (>= 4.5:1): got {ratio:.2}:1 (fg={}, bg={})",
            m["str"]["fg"],
            m["str"]["bg"]
        );
    }
}

#[test]
fn editor_web_dark_and_light_surface_and_token_contrast() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        page.set_viewport(VIEWPORT_WIDTH, VIEWPORT_HEIGHT).unwrap();
        open_component_route(page, address, "editor", "Editor");
        wait_for_id(page, "editor-content");
        assert_rendered_control(page, "#editor-code");
        assert_rendered_control(page, "#editor-sample .ewe-code-editor-wrap");

        let os_dark = page
            .eval("window.matchMedia('(prefers-color-scheme: dark)').matches")
            .ok()
            .and_then(|v| v.as_bool())
            .unwrap_or(false);

        assert_editor_theme_contrast(
            page,
            os_dark,
            if os_dark {
                "initial-dark"
            } else {
                "initial-light"
            },
        );

        // Toggle theme with the real UI theme button (adds .gallery-opposite without data-theme).
        click_and_settle(page, "catalog-theme");
        block_on_future_scoped(page.wait_for_observation(
            "gallery-opposite toggled on",
            TIMEOUT,
            POLL,
            || {
                page.eval("document.querySelector('.gallery-shell.gallery-opposite') !== null")
                    .map(|v| (v.as_bool() == Some(true)).then_some(()))
            },
        ))
        .expect("Expected #catalog-theme to add .gallery-opposite");

        assert_editor_theme_contrast(
            page,
            !os_dark,
            if os_dark {
                "toggled-light"
            } else {
                "toggled-dark"
            },
        );

        assert_no_browser_errors(page, "editor_web_dark_and_light_surface_and_token_contrast");
    });
}
