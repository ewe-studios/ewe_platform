//! Web visual acceptance tests for the `TimeField` component.
//!
//! Compares Light theme gallery sections against the audited Desktop Graphical
//! Processing Unit Interface (GPUI) golden at
//! `tests/visuals/time_field/desktop_gpui/references/light.png` and verifies
//! Dark theme rendering and theme contrast on `/components/time-field`.

use foundation_ui_native::inspect::visual::{VisualCaptureConfig, VisualCrop, VisualThresholds};

use crate::harness::web::{assert_web_matches_desktop_golden, with_web_session, WebVisualPage};

const GOLDEN_SECTIONS: [(&str, &str, VisualCrop); 5] = [
    (
        "#time-field-default-frame",
        "default-frame",
        VisualCrop::new(271, 239, 854, 101),
    ),
    (
        "#time-field-seconds-frame",
        "seconds-frame",
        VisualCrop::new(271, 427, 854, 66),
    ),
    (
        "#time-field-twelve-frame",
        "twelve-frame",
        VisualCrop::new(271, 580, 854, 66),
    ),
    (
        "#time-field-disabled-frame",
        "disabled-frame",
        VisualCrop::new(271, 714, 854, 66),
    ),
    (
        "#time-field-invalid-frame",
        "invalid-frame",
        VisualCrop::new(271, 867, 854, 66),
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
    page.assert_no_errors(&format!("time-field-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_web_matches_desktop_golden(
        "time_field",
        &format!("{label}-light"),
        &light,
        Some(golden_crop),
        thresholds,
    );

    page.set_theme("dark");
    page.assert_no_errors(&format!("time-field-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert!(!dark.is_empty(), "{label} dark capture must not be empty");

    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
    (light, dark)
}

/// Cross-platform Web-vs-Desktop GPUI thresholds accounting for font
/// rasterization and border hinting differences.
fn cross_platform_thresholds() -> VisualThresholds {
    VisualThresholds::default()
        .with_min_ssim(0.70)
        .with_max_diff_pct(15.0)
        .with_max_height_mismatch_ratio(0.25)
}

#[test]
fn time_field_web_all_section_frames_light_and_dark() {
    let config = VisualCaptureConfig::default();
    let thresholds = cross_platform_thresholds();
    with_web_session(config, |page| {
        page.open_component_route("time-field", "TimeField");
        for (selector, label, golden_crop) in GOLDEN_SECTIONS {
            capture_light_and_dark(page, selector, label, golden_crop, thresholds);
        }
    });
}

#[test]
fn time_field_web_default_disabled_and_invalid_theme_contrast() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_component_route("time-field", "TimeField");
        page.set_theme("light");

        let light_default_bg = page
            .eval("getComputedStyle(document.getElementById('time-field-default')).backgroundColor")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let light_disabled_bg = page
            .eval(
                "getComputedStyle(document.getElementById('time-field-disabled')).backgroundColor",
            )
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let light_invalid_border = page
            .eval("getComputedStyle(document.getElementById('time-field-invalid')).borderColor")
            .as_str()
            .unwrap_or_default()
            .to_owned();

        page.set_theme("dark");
        let dark_default_bg = page
            .eval("getComputedStyle(document.getElementById('time-field-default')).backgroundColor")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let dark_disabled_bg = page
            .eval(
                "getComputedStyle(document.getElementById('time-field-disabled')).backgroundColor",
            )
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let dark_invalid_border = page
            .eval("getComputedStyle(document.getElementById('time-field-invalid')).borderColor")
            .as_str()
            .unwrap_or_default()
            .to_owned();

        assert_ne!(
            light_default_bg, dark_default_bg,
            "Default TimeField background must switch between Light and Dark themes"
        );
        assert_ne!(
            light_disabled_bg, dark_disabled_bg,
            "Disabled TimeField background must switch between Light and Dark themes"
        );
        assert_ne!(
            light_invalid_border, dark_invalid_border,
            "Invalid TimeField border must switch between Light and Dark themes"
        );
    });
}
