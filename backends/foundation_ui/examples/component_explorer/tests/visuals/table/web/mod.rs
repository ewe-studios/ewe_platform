//! Web visual acceptance tests for the `Table` component.
//!
//! Compares Light theme toolbar, default table, and bordered table sections
//! against the audited Desktop Graphical Processing Unit Interface (GPUI)
//! golden at `tests/visuals/table/desktop_gpui/references/light.png` and
//! verifies Dark theme rendering and density presets on `/components/table`.

use foundation_ui_native::inspect::visual::{VisualCaptureConfig, VisualCrop, VisualThresholds};

use crate::harness::web::{assert_web_matches_desktop_golden, with_web_session, WebVisualPage};

const SECTION_SELECTORS: [(&str, &str, VisualCrop); 3] = [
    (
        "#table-toolbar",
        "toolbar",
        VisualCrop::new(270, 145, 855, 40),
    ),
    (
        "#table-default-frame",
        "default-frame",
        VisualCrop::new(270, 195, 855, 425),
    ),
    (
        "#table-bordered-frame",
        "bordered-frame",
        VisualCrop::new(270, 681, 855, 294),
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
    page.assert_no_errors(&format!("table-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert!(!light.is_empty(), "{label} light capture must not be empty");
    if let Some(crop) = golden_crop {
        assert_web_matches_desktop_golden(
            "table",
            &format!("{label}-light"),
            &light,
            Some(crop),
            thresholds,
        );
    }

    page.set_theme("dark");
    page.assert_no_errors(&format!("table-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert!(!dark.is_empty(), "{label} dark capture must not be empty");

    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
    (light, dark)
}

/// Cross-platform Web-vs-Desktop GPUI thresholds accounting for Chromium font
/// rasterization and Web table column metrics.
fn cross_platform_thresholds() -> VisualThresholds {
    VisualThresholds::default()
        .with_min_ssim(0.52)
        .with_max_diff_pct(35.0)
        .with_max_height_mismatch_ratio(0.25)
}

#[test]
fn table_web_sections_light_and_dark() {
    let config = VisualCaptureConfig::default();
    let thresholds = cross_platform_thresholds();
    with_web_session(config, |page| {
        page.open_component_route("table", "Table");
        for (selector, label, golden_crop) in SECTION_SELECTORS {
            capture_light_and_dark(page, selector, label, Some(golden_crop), thresholds);
        }
    });
}

#[test]
fn table_web_size_menu_and_density_variants() {
    let config = VisualCaptureConfig::default();
    let thresholds = VisualThresholds::default();
    with_web_session(config, |page| {
        page.open_component_route("table", "Table");
        page.set_theme("light");

        page.click_id("table-size");
        page.wait_for_condition(
            "table size menu opened",
            "Boolean(document.getElementById('table-size-menu'))",
        );
        page.settle_reactive();
        capture_light_and_dark(page, "#table-size-menu", "size-menu", None, thresholds);

        page.set_theme("light");
        page.click_id("table-size-xsmall");
        page.wait_for_text("table-size", "Size: XSmall");
        page.wait_for_condition(
            "table size menu closed after XSmall",
            "!document.getElementById('table-size-menu')",
        );
        page.settle_reactive();
        let (xsmall_default, _) = capture_light_and_dark(
            page,
            "#table-default-frame",
            "default-xsmall",
            None,
            thresholds,
        );
        let (xsmall_bordered, _) = capture_light_and_dark(
            page,
            "#table-bordered-frame",
            "bordered-xsmall",
            None,
            thresholds,
        );

        page.set_theme("light");
        page.click_id("table-size");
        page.wait_for_condition(
            "table size menu reopened for Large",
            "Boolean(document.getElementById('table-size-menu'))",
        );
        page.click_id("table-size-large");
        page.wait_for_text("table-size", "Size: Large");
        page.wait_for_condition(
            "table size menu closed after Large",
            "!document.getElementById('table-size-menu')",
        );
        page.settle_reactive();
        let (large_default, _) = capture_light_and_dark(
            page,
            "#table-default-frame",
            "default-large",
            None,
            thresholds,
        );
        let (large_bordered, _) = capture_light_and_dark(
            page,
            "#table-bordered-frame",
            "bordered-large",
            None,
            thresholds,
        );

        assert_ne!(
            xsmall_default, large_default,
            "XSmall and Large Default Table frames must render distinctly"
        );
        assert_ne!(
            xsmall_bordered, large_bordered,
            "XSmall and Large Bordered Table frames must render distinctly"
        );
    });
}
