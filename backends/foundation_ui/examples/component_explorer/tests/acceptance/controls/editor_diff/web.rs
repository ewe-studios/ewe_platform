//! Run live Web acceptance checks for the `EditorDiff` panel.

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

fn measure_editor_diff_theme(page: &Page<'_>) -> serde_json::Value {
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
                origHeader: inspect('#editor-diff-revision-original-heading'),
                modHeader: inspect('#editor-diff-revision-modified-heading'),
                origCell: inspect('#editor-diff-revision-before-cell-0'),
                modCell: inspect('#editor-diff-revision-after-cell-0'),
                removedCell: inspect('#editor-diff-revision-comparison .editor-diff-removed'),
                addedCell: inspect('#editor-diff-revision-comparison .editor-diff-added'),
                plainCode: inspect('#editor-diff-revision-before-0'),
                kw: inspect('#editor-diff-revision-comparison .ewe-syn-kw'),
                ty: inspect('#editor-diff-revision-comparison .ewe-syn-ty'),
                fnTok: inspect('#editor-diff-revision-comparison .ewe-syn-fn'),
                num: inspect('#editor-diff-revision-comparison .ewe-syn-num'),
                str: inspect('#editor-diff-revision-comparison .ewe-syn-str'),
                gutter: inspect('#editor-diff-revision-line-number-0'),
            };
        })()",
    )
    .expect("Measure EditorDiff surface luminance and WCAG contrast")
}

fn assert_editor_diff_theme_contrast(page: &Page<'_>, dark: bool, label: &str) {
    let m = measure_editor_diff_theme(page);
    if let Some(dir) = std::env::var_os("EWE_EXPLORER_CAPTURES") {
        let _ = std::fs::create_dir_all(&dir);
        let _ =
            page.screenshot(std::path::Path::new(&dir).join(format!("editor-diff-{label}.png")));
    }
    for key in [
        "origHeader",
        "modHeader",
        "origCell",
        "modCell",
        "removedCell",
        "addedCell",
    ] {
        let lum = m[key]["bgLum"].as_f64().unwrap_or(-1.0);
        if dark {
            assert!(
                lum < 0.15,
                "[{label}] Expected dark EditorDiff {key} surface (luminance < 0.15), got {lum:.4} (bg={}, full={m})",
                m[key]["bg"]
            );
        } else {
            assert!(
                lum > 0.70,
                "[{label}] Expected light EditorDiff {key} surface (luminance > 0.70), got {lum:.4} (bg={}, full={m})",
                m[key]["bg"]
            );
        }
    }
    for key in [
        "origHeader",
        "modHeader",
        "plainCode",
        "kw",
        "ty",
        "fnTok",
        "num",
        "gutter",
    ] {
        assert!(
            !m[key].is_null(),
            "[{label}] Missing required EditorDiff element '{key}' in measurement: {m}"
        );
        let ratio = m[key]["contrast"].as_f64().unwrap_or(0.0);
        assert!(
            ratio >= 4.5,
            "[{label}] EditorDiff '{key}' failed WCAG AA contrast (>= 4.5:1): got {ratio:.2}:1 (fg={}, bg={})",
            m[key]["fg"],
            m[key]["bg"]
        );
    }
    if !m["str"].is_null() {
        let ratio = m["str"]["contrast"].as_f64().unwrap_or(0.0);
        assert!(
            ratio >= 4.5,
            "[{label}] EditorDiff 'str' failed WCAG AA contrast (>= 4.5:1): got {ratio:.2}:1 (fg={}, bg={})",
            m["str"]["fg"],
            m["str"]["bg"]
        );
    }
}

#[test]
fn editor_diff_web_dark_and_light_surface_and_token_contrast() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        page.set_viewport(VIEWPORT_WIDTH, VIEWPORT_HEIGHT).unwrap();
        open_component_route(page, address, "editor-diff", "Editor Diff");
        wait_for_id(page, "editor-diff-revision-comparison");
        assert_rendered_control(page, "#editor-diff-revision-original-heading");
        assert_rendered_control(page, "#editor-diff-revision-modified-heading");

        let os_dark = page
            .eval("window.matchMedia('(prefers-color-scheme: dark)').matches")
            .ok()
            .and_then(|v| v.as_bool())
            .unwrap_or(false);

        assert_editor_diff_theme_contrast(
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

        assert_editor_diff_theme_contrast(
            page,
            !os_dark,
            if os_dark {
                "toggled-light"
            } else {
                "toggled-dark"
            },
        );

        assert_no_browser_errors(
            page,
            "editor_diff_web_dark_and_light_surface_and_token_contrast",
        );
    });
}
