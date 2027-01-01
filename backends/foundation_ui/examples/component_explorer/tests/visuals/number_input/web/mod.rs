//! Web visual acceptance tests for the `NumberInput` component.
//!
//! Compares Light theme gallery sections against the audited Desktop Graphical
//! Processing Unit Interface (GPUI) golden at
//! `tests/visuals/number_input/desktop_gpui/references/light.png` and verifies
//! Dark theme rendering and theme contrast on `/components/number-input`.

use foundation_ui_native::inspect::visual::{VisualCaptureConfig, VisualCrop, VisualThresholds};

use crate::harness::web::{assert_web_matches_desktop_golden, with_web_session, WebVisualPage};

const GOLDEN_SECTIONS: [(&str, &str, VisualCrop); 6] = [
    (
        "#number-input-default-card",
        "default-card",
        VisualCrop::new(271, 203, 854, 66),
    ),
    (
        "#number-input-disabled-card",
        "disabled-card",
        VisualCrop::new(271, 356, 854, 66),
    ),
    (
        "#number-input-suffix-card",
        "suffix-card",
        VisualCrop::new(271, 509, 854, 58),
    ),
    (
        "#number-input-range-card",
        "range-card",
        VisualCrop::new(271, 654, 854, 66),
    ),
    (
        "#number-input-format-card",
        "format-card",
        VisualCrop::new(271, 807, 854, 66),
    ),
    (
        "#number-input-custom-card",
        "custom-card",
        VisualCrop::new(271, 960, 854, 66),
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
    page.assert_no_errors(&format!("number-input-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_web_matches_desktop_golden(
        "number_input",
        &format!("{label}-light"),
        &light,
        Some(golden_crop),
        thresholds,
    );

    page.set_theme("dark");
    page.assert_no_errors(&format!("number-input-web-{label}-dark"));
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
        .with_min_ssim(0.70)
        .with_max_diff_pct(15.0)
        .with_max_height_mismatch_ratio(0.25)
}

#[test]
fn number_input_web_all_section_cards_light_and_dark() {
    let config = VisualCaptureConfig::default();
    let default_thresholds = cross_platform_thresholds();
    let custom_thresholds = VisualThresholds::default()
        .with_min_ssim(0.80)
        .with_max_diff_pct(35.0)
        .with_max_height_mismatch_ratio(0.25);
    with_web_session(config, |page| {
        page.open_component_route("number-input", "NumberInput");
        for (selector, label, golden_crop) in GOLDEN_SECTIONS {
            let thresholds = if label == "custom-card" {
                custom_thresholds
            } else {
                default_thresholds
            };
            capture_light_and_dark(page, selector, label, golden_crop, thresholds);
        }
    });
}

#[test]
fn number_input_web_frame_and_custom_theme_contrast() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_component_route("number-input", "NumberInput");
        page.set_theme("light");

        let light_default_border = page
            .eval(
                "getComputedStyle(document.getElementById('number-input-default-frame')).borderColor",
            )
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let light_custom_bg = page
            .eval(
                "getComputedStyle(document.getElementById('number-input-custom-frame')).backgroundColor",
            )
            .as_str()
            .unwrap_or_default()
            .to_owned();

        page.set_theme("dark");
        let dark_default_border = page
            .eval(
                "getComputedStyle(document.getElementById('number-input-default-frame')).borderColor",
            )
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let dark_custom_bg = page
            .eval(
                "getComputedStyle(document.getElementById('number-input-custom-frame')).backgroundColor",
            )
            .as_str()
            .unwrap_or_default()
            .to_owned();

        assert_ne!(
            light_default_border, dark_default_border,
            "Default NumberInput border must switch between Light and Dark themes"
        );
        assert_ne!(
            light_custom_bg, dark_custom_bg,
            "Custom NumberInput background must switch between Light and Dark themes"
        );
    });
}
