//! Web visual acceptance tests for the `Stepper` component.
//!
//! Compares Light theme gallery sections against the audited Desktop Graphical
//! Processing Unit Interface (GPUI) golden at
//! `tests/visuals/stepper/desktop_gpui/references/light.png` and verifies Dark
//! theme rendering and active circle contrast on `/components/stepper`.

use foundation_ui_native::inspect::visual::{VisualCaptureConfig, VisualCrop, VisualThresholds};

use crate::harness::web::{assert_web_matches_desktop_golden, with_web_session, WebVisualPage};

const GOLDEN_SECTIONS: [(&str, &str, VisualCrop); 4] = [
    (
        "#stepper-sec-primary-frame",
        "primary-frame",
        VisualCrop::new(271, 220, 854, 85),
    ),
    (
        "#stepper-sec-icons-frame",
        "icons-frame",
        VisualCrop::new(271, 373, 854, 85),
    ),
    (
        "#stepper-sec-vertical-frame",
        "vertical-frame",
        VisualCrop::new(271, 526, 854, 314),
    ),
    (
        "#stepper-sec-center-frame",
        "center-frame",
        VisualCrop::new(271, 908, 854, 108),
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
    page.assert_no_errors(&format!("stepper-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_web_matches_desktop_golden(
        "stepper",
        &format!("{label}-light"),
        &light,
        Some(golden_crop),
        thresholds,
    );

    page.set_theme("dark");
    page.assert_no_errors(&format!("stepper-web-{label}-dark"));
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
fn stepper_web_all_section_frames_light_and_dark() {
    let config = VisualCaptureConfig::default();
    let thresholds = cross_platform_thresholds();
    with_web_session(config, |page| {
        page.open_component_route("stepper", "Stepper");
        for (selector, label, golden_crop) in GOLDEN_SECTIONS {
            capture_light_and_dark(page, selector, label, golden_crop, thresholds);
        }
    });
}

#[test]
fn stepper_web_active_circle_and_theme_contrast() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_component_route("stepper", "Stepper");
        page.set_theme("light");

        let light_active_bg = page
            .eval("getComputedStyle(document.getElementById('stepper-second-circle')).backgroundColor")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let light_inactive_bg = page
            .eval(
                "getComputedStyle(document.getElementById('stepper-third-circle')).backgroundColor",
            )
            .as_str()
            .unwrap_or_default()
            .to_owned();
        assert_ne!(
            light_active_bg, light_inactive_bg,
            "Active and upcoming stepper circles must have distinct backgrounds in Light theme"
        );

        page.set_theme("dark");
        let dark_active_bg = page
            .eval("getComputedStyle(document.getElementById('stepper-second-circle')).backgroundColor")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let dark_inactive_bg = page
            .eval(
                "getComputedStyle(document.getElementById('stepper-third-circle')).backgroundColor",
            )
            .as_str()
            .unwrap_or_default()
            .to_owned();
        assert_ne!(
            dark_active_bg, dark_inactive_bg,
            "Active and upcoming stepper circles must have distinct backgrounds in Dark theme"
        );
        assert_ne!(
            light_active_bg, dark_active_bg,
            "Active stepper circle background must switch between Light and Dark themes"
        );
    });
}
