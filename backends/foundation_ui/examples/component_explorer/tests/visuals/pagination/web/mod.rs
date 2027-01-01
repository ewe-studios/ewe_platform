//! Web visual acceptance tests for the `Pagination` component.
//!
//! Compares Light theme gallery sections against the audited Desktop Graphical
//! Processing Unit Interface (GPUI) golden at
//! `tests/visuals/pagination/desktop_gpui/references/light.png` and verifies
//! Dark theme rendering and active page contrast on `/components/pagination`.

use foundation_ui_native::inspect::visual::{VisualCaptureConfig, VisualCrop, VisualThresholds};

use crate::harness::web::{assert_web_matches_desktop_golden, with_web_session, WebVisualPage};

const GOLDEN_SECTIONS: [(&str, &str, VisualCrop); 4] = [
    (
        "#pagination-default-frame",
        "default-frame",
        VisualCrop::new(271, 232, 854, 82),
    ),
    (
        "#pagination-frame",
        "visible-frame",
        VisualCrop::new(271, 413, 854, 82),
    ),
    (
        "#pagination-compact-frame",
        "compact-frame",
        VisualCrop::new(271, 575, 854, 82),
    ),
    (
        "#pagination-locked-frame",
        "disabled-frame",
        VisualCrop::new(271, 737, 854, 82),
    ),
];

fn capture_light_and_dark(
    page: &WebVisualPage<'_>,
    selector: &str,
    label: &str,
    golden_crop: VisualCrop,
    thresholds: VisualThresholds,
) -> (Vec<u8>, Vec<u8>) {
    page.set_theme("light");
    page.assert_no_errors(&format!("pagination-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_web_matches_desktop_golden(
        "pagination",
        &format!("{label}-light"),
        &light,
        Some(golden_crop),
        thresholds,
    );

    page.set_theme("dark");
    page.assert_no_errors(&format!("pagination-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert!(!dark.is_empty(), "{label} dark capture must not be empty");

    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
    (light, dark)
}

/// Cross-platform Web-vs-Desktop GPUI thresholds accounting for font
/// rasterization and SVG icon hinting differences.
fn cross_platform_thresholds() -> VisualThresholds {
    VisualThresholds::default()
        .with_min_ssim(0.78)
        .with_max_diff_pct(15.0)
        .with_max_height_mismatch_ratio(0.25)
}

#[test]
fn pagination_web_all_section_frames_light_and_dark() {
    let config = VisualCaptureConfig::default();
    let thresholds = cross_platform_thresholds();
    with_web_session(config, |page| {
        page.open_component_route("pagination", "Pagination");
        for (selector, label, golden_crop) in GOLDEN_SECTIONS {
            capture_light_and_dark(page, selector, label, golden_crop, thresholds);
        }
    });
}

#[test]
fn pagination_web_current_page_and_theme_contrast() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_component_route("pagination", "Pagination");
        page.set_theme("light");

        let light_frame_bg = page
            .eval(
                "getComputedStyle(document.getElementById('pagination-default-frame')).backgroundColor",
            )
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let light_current_border = page
            .eval(
                "getComputedStyle(document.getElementById('pagination-default-page-5')).borderColor",
            )
            .as_str()
            .unwrap_or_default()
            .to_owned();

        page.set_theme("dark");
        let dark_frame_bg = page
            .eval(
                "getComputedStyle(document.getElementById('pagination-default-frame')).backgroundColor",
            )
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let dark_current_border = page
            .eval(
                "getComputedStyle(document.getElementById('pagination-default-page-5')).borderColor",
            )
            .as_str()
            .unwrap_or_default()
            .to_owned();

        assert_ne!(
            light_frame_bg, dark_frame_bg,
            "Pagination frame background must switch between Light and Dark themes"
        );
        assert_ne!(
            light_current_border, dark_current_border,
            "Current page button border must switch between Light and Dark themes"
        );
    });
}
