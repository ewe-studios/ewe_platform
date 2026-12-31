//! Web visual acceptance tests for the `Tree` component.
//!
//! Compares Light theme toolbar, section frame, and initial tree rows against
//! the audited Desktop Graphical Processing Unit Interface (GPUI) golden at
//! `tests/visuals/tree/desktop_gpui/references/light.png` and verifies Dark
//! theme rendering, expansion, selection, and depth indentation on
//! `/components/tree`.

use foundation_ui_native::inspect::visual::{VisualCaptureConfig, VisualCrop, VisualThresholds};

use crate::harness::web::{assert_web_matches_desktop_golden, with_web_session, WebVisualPage};

const GOLDEN_SECTIONS: [(&str, &str, VisualCrop); 3] = [
    (
        "#tree-select-item",
        "select-item",
        VisualCrop::new(271, 152, 95, 32),
    ),
    (
        "#tree-section-frame",
        "section-frame",
        VisualCrop::new(271, 228, 854, 590),
    ),
    (
        "#tree-rows",
        "rows-initial",
        VisualCrop::new(458, 245, 480, 540),
    ),
];

fn capture_light_and_dark(
    page: &WebVisualPage<'_>,
    selector: &str,
    label: &str,
    golden_crop: Option<VisualCrop>,
    thresholds: VisualThresholds,
) -> (Vec<u8>, Vec<u8>) {
    page.set_theme("light");
    page.assert_no_errors(&format!("tree-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert!(!light.is_empty(), "{label} light capture must not be empty");
    if let Some(crop) = golden_crop {
        assert_web_matches_desktop_golden(
            "tree",
            &format!("{label}-light"),
            &light,
            Some(crop),
            thresholds,
        );
    }

    page.set_theme("dark");
    page.assert_no_errors(&format!("tree-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert!(!dark.is_empty(), "{label} dark capture must not be empty");

    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
    (light, dark)
}

/// Cross-platform Web-vs-Desktop GPUI thresholds accounting for Chromium font
/// rasterization and Web tree row spacing.
fn cross_platform_thresholds() -> VisualThresholds {
    VisualThresholds::default()
        .with_min_ssim(0.70)
        .with_max_diff_pct(35.0)
        .with_max_height_mismatch_ratio(0.25)
}

#[test]
fn tree_web_initial_frame_and_toolbar_light_and_dark() {
    let config = VisualCaptureConfig::default();
    let thresholds = cross_platform_thresholds();
    with_web_session(config, |page| {
        page.open_component_route("tree", "Tree");
        for (selector, label, golden_crop) in GOLDEN_SECTIONS {
            capture_light_and_dark(page, selector, label, Some(golden_crop), thresholds);
        }
    });
}

#[test]
fn tree_web_expanded_selection_and_depth_indentation() {
    let config = VisualCaptureConfig::default();
    let thresholds = VisualThresholds::default();
    with_web_session(config, |page| {
        page.open_component_route("tree", "Tree");
        page.set_theme("light");
        let initial_rows = page
            .capture_element("#tree-rows")
            .expect("Capture initial tree rows");
        assert!(
            !initial_rows.is_empty(),
            "Initial tree rows capture must not be empty"
        );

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
            capture_light_and_dark(page, "#tree-results", "expanded-selected", None, thresholds);
        assert_ne!(
            initial_rows, expanded_light,
            "Expanded and selected Tree capture must differ from initial state"
        );
    });
}
