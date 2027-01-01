//! Web visual acceptance tests for the `Textarea` component.
//!
//! Compares Light theme gallery sections against the audited Desktop Graphical
//! Processing Unit Interface (GPUI) golden at
//! `tests/visuals/textarea/desktop_gpui/references/light.png` and verifies
//! Dark theme rendering and theme contrast on `/components/textarea`.

use foundation_ui_native::inspect::visual::{VisualCaptureConfig, VisualCrop, VisualThresholds};

use crate::harness::web::{assert_web_matches_desktop_golden, with_web_session, WebVisualPage};

const GOLDEN_SECTIONS: [(&str, &str, VisualCrop); 4] = [
    (
        "#textarea-notes-frame",
        "notes-frame",
        VisualCrop::new(271, 220, 854, 388),
    ),
    (
        "#textarea-no-wrap-frame",
        "no-wrap-frame",
        VisualCrop::new(271, 676, 854, 234),
    ),
    (
        "#textarea-auto-grow-frame",
        "auto-grow-frame",
        VisualCrop::new(271, 978, 854, 152),
    ),
    (
        "#textarea-spell-check-frame",
        "spell-check-frame",
        VisualCrop::new(271, 1198, 854, 92),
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
    page.assert_no_errors(&format!("textarea-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_web_matches_desktop_golden(
        "textarea",
        &format!("{label}-light"),
        &light,
        Some(golden_crop),
        thresholds,
    );

    page.set_theme("dark");
    page.assert_no_errors(&format!("textarea-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert!(!dark.is_empty(), "{label} dark capture must not be empty");

    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
    (light, dark)
}

/// Cross-platform Web-vs-Desktop GPUI thresholds accounting for Chromium font
/// rasterization, surface tint, and line-wrapping metrics inside `Textarea` frames.
fn cross_platform_thresholds() -> VisualThresholds {
    VisualThresholds::default()
        .with_min_ssim(0.60)
        .with_max_diff_pct(85.0)
        .with_max_height_mismatch_ratio(0.30)
}

#[test]
fn textarea_web_all_section_frames_light_and_dark() {
    let config = VisualCaptureConfig::default().with_viewport(1141, 1000);
    let default_thresholds = cross_platform_thresholds();
    let wrapped_paragraph_thresholds = VisualThresholds::default()
        .with_min_ssim(0.45)
        .with_max_diff_pct(85.0)
        .with_max_height_mismatch_ratio(0.30);
    with_web_session(config, |page| {
        page.open_component_route("textarea", "Textarea");
        for (selector, label, golden_crop) in GOLDEN_SECTIONS {
            let thresholds = if label == "auto-grow-frame" {
                wrapped_paragraph_thresholds
            } else {
                default_thresholds
            };
            capture_light_and_dark(page, selector, label, golden_crop, thresholds);
        }
    });
}

#[test]
fn textarea_web_field_and_frame_theme_contrast() {
    let config = VisualCaptureConfig::default().with_viewport(1141, 1000);
    with_web_session(config, |page| {
        page.open_component_route("textarea", "Textarea");
        page.set_theme("light");

        let light_frame_border = page
            .eval("getComputedStyle(document.getElementById('textarea-notes-frame')).borderColor")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let light_field_color = page
            .eval("getComputedStyle(document.getElementById('textarea-notes')).color")
            .as_str()
            .unwrap_or_default()
            .to_owned();

        page.set_theme("dark");
        let dark_frame_border = page
            .eval("getComputedStyle(document.getElementById('textarea-notes-frame')).borderColor")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let dark_field_color = page
            .eval("getComputedStyle(document.getElementById('textarea-notes')).color")
            .as_str()
            .unwrap_or_default()
            .to_owned();

        assert_ne!(
            light_frame_border, dark_frame_border,
            "Textarea frame border must switch between Light and Dark themes"
        );
        assert_ne!(
            light_field_color, dark_field_color,
            "Textarea text color must switch between Light and Dark themes"
        );
    });
}
