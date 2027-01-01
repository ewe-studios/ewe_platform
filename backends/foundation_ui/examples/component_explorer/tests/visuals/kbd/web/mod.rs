//! Web visual acceptance tests for the `Kbd` component.
//!
//! Opens the direct `/components/kbd` route, compares Light theme gallery
//! captures against the audited Desktop GPUI golden crops, and verifies Dark
//! theme rendering and plain-vs-outlined keycap contrast.

use foundation_ui_native::inspect::visual::{VisualCaptureConfig, VisualCrop, VisualThresholds};

use crate::harness::web::{assert_web_matches_desktop_golden, with_web_session, WebVisualPage};

/// Cross-platform Web-vs-Desktop GPUI thresholds for Kbd gallery frames
/// (accounts for Chromium keycap glyph spacing and font metrics).
fn cross_platform_thresholds() -> VisualThresholds {
    VisualThresholds::default()
        .with_min_ssim(0.72)
        .with_max_diff_pct(15.0)
        .with_max_height_mismatch_ratio(0.25)
}

fn verify_section_light_and_dark(
    page: &WebVisualPage<'_>,
    selector: &str,
    label: &str,
    desktop_crop: VisualCrop,
) {
    page.set_theme("light");
    page.assert_no_errors(&format!("kbd-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_web_matches_desktop_golden(
        "kbd",
        &format!("{label}-light"),
        &light,
        Some(desktop_crop),
        cross_platform_thresholds(),
    );

    page.set_theme("dark");
    page.assert_no_errors(&format!("kbd-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
}

#[test]
fn kbd_web_gallery_sections_light_and_dark() {
    let config = VisualCaptureConfig::default().with_viewport(1141, 900);
    with_web_session(config, |page| {
        page.open_component_route("kbd", "Kbd");
        verify_section_light_and_dark(
            page,
            "#kbd-default-frame",
            "default",
            VisualCrop::new(271, 198, 854, 62),
        );
        verify_section_light_and_dark(
            page,
            "#kbd-outlined-frame",
            "outlined",
            VisualCrop::new(271, 348, 854, 62),
        );
        verify_section_light_and_dark(
            page,
            "#kbd-label-frame",
            "label",
            VisualCrop::new(271, 498, 854, 62),
        );
    });
}

#[test]
fn kbd_web_plain_and_outlined_keycaps_render_distinctly() {
    let config = VisualCaptureConfig::default().with_viewport(1141, 900);
    with_web_session(config, |page| {
        page.open_component_route("kbd", "Kbd");
        page.set_theme("light");
        page.assert_no_errors("kbd-web-keycaps-light");
        let plain = page
            .capture_element("#kbd-shift-p")
            .expect("Capture plain Shift+P keycap");

        let outlined = page
            .capture_element("#kbd-outlined-shift-p")
            .expect("Capture outlined Shift+P keycap");

        assert_ne!(
            plain, outlined,
            "Plain and outlined Shift+P keycaps must render distinctly"
        );
    });
}
