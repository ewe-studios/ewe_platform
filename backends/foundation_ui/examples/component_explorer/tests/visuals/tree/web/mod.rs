//! Web visual acceptance tests for the `Tree` component.
//!
//! Captures focused element crops in Light and Dark themes for the toolbar,
//! tree frame, expanded selection state, and context menu without
//! self-bootstrapping unverified Web baselines.

use std::io::Cursor;

use foundation_ui_native::inspect::visual::VisualCaptureConfig;
use image::ImageReader;

use crate::harness::web::{with_web_session, WebVisualPage};

fn assert_non_uniform_crop(png: &[u8], label: &str, config: VisualCaptureConfig) {
    assert!(!png.is_empty(), "{label} capture must not be empty");
    let img = ImageReader::new(Cursor::new(png))
        .with_guessed_format()
        .expect("Detect Web PNG format")
        .decode()
        .expect("Decode Web PNG")
        .to_rgba8();
    assert!(
        img.width() < config.viewport_width || img.height() < config.viewport_height,
        "{label} crop {}x{} must be focused below viewport {}x{}",
        img.width(),
        img.height(),
        config.viewport_width,
        config.viewport_height
    );
    let first = img.get_pixel(0, 0);
    assert!(
        img.pixels().any(|px| px != first),
        "{label} capture must contain non-uniform visual content"
    );
}

fn capture_light_and_dark(
    page: &WebVisualPage<'_>,
    config: VisualCaptureConfig,
    selector: &str,
    label: &str,
) -> (Vec<u8>, Vec<u8>) {
    page.set_theme("light");
    page.assert_no_errors(&format!("tree-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_non_uniform_crop(&light, &format!("{label} light"), config);

    page.set_theme("dark");
    page.assert_no_errors(&format!("tree-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert_non_uniform_crop(&dark, &format!("{label} dark"), config);

    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
    (light, dark)
}

#[test]
fn tree_web_initial_frame_and_toolbar_light_and_dark() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Tree");
        capture_light_and_dark(page, config, "#tree-select-item", "select-item");
        capture_light_and_dark(page, config, "#tree-section-frame", "section-frame");
        capture_light_and_dark(page, config, "#tree-rows", "rows-initial");
    });
}

#[test]
fn tree_web_expanded_selection_and_depth_indentation() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Tree");
        page.set_theme("light");
        let initial_rows = page
            .capture_element("#tree-rows")
            .expect("Capture initial tree rows");
        assert_non_uniform_crop(&initial_rows, "rows initial light", config);

        // Expand src and select tree.rs.
        page.click_id("tree-select-src");
        page.wait_for_condition(
            "tree.rs revealed after expanding src",
            "Boolean(document.getElementById('tree-select-tree-rs'))",
        );
        page.click_id("tree-select-tree-rs");
        page.wait_for_condition(
            "selection footer rendered",
            "Boolean(document.getElementById('tree-index')) && Boolean(document.getElementById('tree-path'))",
        );
        page.settle_reactive();

        // Verify depth indentation increases across hierarchy levels on Web.
        let indent_info = page.eval(
            "(() => { \
                const ids = [ \
                    'tree-select-gpui-component-icon', \
                    'tree-select-crates-icon', \
                    'tree-select-ui-icon', \
                    'tree-select-src-icon', \
                    'tree-select-tree-rs-icon', \
                ]; \
                const rects = ids.map(id => { \
                    const el = document.getElementById(id); \
                    const row = el?.closest('.button-with-content'); \
                    const btn = row?.querySelector('button'); \
                    return { \
                        id, \
                        left: el ? el.getBoundingClientRect().left : null, \
                        rowPad: row ? getComputedStyle(row).paddingLeft : null, \
                        btnClass: btn ? btn.className : null, \
                    }; \
                }); \
                const ok = rects.every(r => typeof r.left === 'number') \
                    && rects[1].left > rects[0].left \
                    && rects[2].left > rects[1].left \
                    && rects[3].left > rects[2].left \
                    && rects[4].left > rects[3].left; \
                return { ok, rects }; \
            })()",
        );
        assert!(
            indent_info.get("ok").and_then(serde_json::Value::as_bool) == Some(true),
            "Tree rows must indent progressively by depth on Web: {indent_info}"
        );

        let (expanded_light, _) =
            capture_light_and_dark(page, config, "#tree-results", "expanded-selected");
        assert_ne!(
            initial_rows, expanded_light,
            "Expanded and selected Tree capture must differ from initial state"
        );
    });
}
