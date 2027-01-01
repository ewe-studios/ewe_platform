//! Web visual acceptance tests for the `DescriptionList` component.
//!
//! Compares Light theme gallery sections against the audited Desktop Graphical
//! Processing Unit Interface (GPUI) golden at
//! `tests/visuals/description_list/desktop_gpui/references/light.png` and verifies
//! Dark theme rendering and surface contrast on `/components/description-list`.

use foundation_ui_native::inspect::visual::{VisualCaptureConfig, VisualCrop, VisualThresholds};

use crate::harness::web::{assert_web_matches_desktop_golden, with_web_session, WebVisualPage};

const GOLDEN_SECTIONS: [(&str, &str, VisualCrop); 1] = [(
    "#description-list-sample",
    "summary-table",
    VisualCrop::new(338, 216, 720, 382),
)];

fn capture_light_and_dark(
    page: &WebVisualPage<'_>,
    selector: &str,
    label: &str,
    golden_crop: VisualCrop,
    thresholds: VisualThresholds,
) -> (Vec<u8>, Vec<u8>) {
    page.set_theme("light");
    page.assert_no_errors(&format!("description-list-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_web_matches_desktop_golden(
        "description_list",
        &format!("{label}-light"),
        &light,
        Some(golden_crop),
        thresholds,
    );

    page.set_theme("dark");
    page.assert_no_errors(&format!("description-list-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert!(!dark.is_empty(), "{label} dark capture must not be empty");

    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
    (light, dark)
}

/// Cross-platform Web-vs-Desktop GPUI thresholds accounting for font
/// rasterization and text wrapping differences across table cells.
fn cross_platform_thresholds() -> VisualThresholds {
    VisualThresholds::default()
        .with_min_ssim(0.78)
        .with_max_diff_pct(15.0)
        .with_max_height_mismatch_ratio(0.25)
}

#[test]
fn description_list_web_summary_table_light_and_dark() {
    let config = VisualCaptureConfig::default();
    let thresholds = cross_platform_thresholds();
    with_web_session(config, |page| {
        page.open_component_route("description-list", "DescriptionList");
        for (selector, label, golden_crop) in GOLDEN_SECTIONS {
            capture_light_and_dark(page, selector, label, golden_crop, thresholds);
        }
    });
}

#[test]
fn description_list_web_border_and_term_theme_contrast() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_component_route("description-list", "DescriptionList");
        page.set_theme("light");

        let light_border = page
            .eval(
                "getComputedStyle(document.getElementById('description-list-sample')).borderColor",
            )
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let light_term_color = page
            .eval("getComputedStyle(document.getElementById('description-list-name-label')).color")
            .as_str()
            .unwrap_or_default()
            .to_owned();

        page.set_theme("dark");
        let dark_border = page
            .eval(
                "getComputedStyle(document.getElementById('description-list-sample')).borderColor",
            )
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let dark_term_color = page
            .eval("getComputedStyle(document.getElementById('description-list-name-label')).color")
            .as_str()
            .unwrap_or_default()
            .to_owned();

        assert_ne!(
            light_border, dark_border,
            "DescriptionList outline border must switch between Light and Dark themes"
        );
        assert_ne!(
            light_term_color, dark_term_color,
            "DescriptionList term label color must switch between Light and Dark themes"
        );
    });
}
