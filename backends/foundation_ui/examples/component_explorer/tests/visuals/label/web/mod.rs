//! Web visual acceptance tests for the `Label` component.
//!
//! Opens the direct `/components/label` route, compares Light theme gallery
//! captures against the audited Desktop GPUI golden crops, and verifies Dark
//! theme rendering and interactive balance masking.

use foundation_ui_native::inspect::visual::{VisualCaptureConfig, VisualCrop, VisualThresholds};

use crate::harness::web::{assert_web_matches_desktop_golden, with_web_session, WebVisualPage};

/// Cross-platform Web-vs-Desktop GPUI thresholds for Label gallery frames
/// (accounts for Chromium vs CoreText font rasterization).
fn cross_platform_thresholds() -> VisualThresholds {
    VisualThresholds::default()
        .with_min_ssim(0.80)
        .with_max_diff_pct(15.0)
        .with_max_height_mismatch_ratio(0.25)
}

fn verify_section_light_and_dark(
    page: &WebVisualPage<'_>,
    selector: &str,
    label: &str,
    desktop_crop: VisualCrop,
    thresholds: VisualThresholds,
) {
    page.set_theme("light");
    page.assert_no_errors(&format!("label-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_web_matches_desktop_golden(
        "label",
        &format!("{label}-light"),
        &light,
        Some(desktop_crop),
        thresholds,
    );

    page.set_theme("dark");
    page.assert_no_errors(&format!("label-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
}

#[test]
fn label_web_gallery_sections_light_and_dark() {
    let config = VisualCaptureConfig::default().with_viewport(1141, 900);
    with_web_session(config, |page| {
        page.open_component_route("label", "Label");
        let standard = cross_platform_thresholds();
        verify_section_light_and_dark(
            page,
            "#label-default-frame",
            "default",
            VisualCrop::new(271, 245, 854, 132),
            standard,
        );
        verify_section_light_and_dark(
            page,
            "#label-highlighting-frame",
            "highlighting",
            VisualCrop::new(271, 474, 854, 172),
            standard,
        );
        verify_section_light_and_dark(
            page,
            "#label-layout-frame",
            "layout",
            VisualCrop::new(271, 740, 854, 208),
            standard,
        );
        verify_section_light_and_dark(
            page,
            "#label-masked-frame",
            "masked",
            VisualCrop::new(271, 1044, 854, 116),
            standard,
        );
    });
}

#[test]
fn label_web_mask_toggle_updates_rendered_gallery() {
    let config = VisualCaptureConfig::default().with_viewport(1141, 900);
    with_web_session(config, |page| {
        page.open_component_route("label", "Label");
        page.set_theme("light");
        let unmasked = page
            .capture_element("#label-masked-box")
            .expect("Capture unmasked balance box");

        page.click_id("label-masked-toggle");
        page.wait_for_condition(
            "balance masked",
            "(document.getElementById('label-masked-balance')?.textContent ?? '').trim() === '•••••••••'",
        );
        page.settle_reactive();

        let masked_light = page
            .capture_element("#label-masked-box")
            .expect("Capture masked balance box in Light theme");
        page.set_theme("dark");
        let masked_dark = page
            .capture_element("#label-masked-box")
            .expect("Capture masked balance box in Dark theme");
        assert_ne!(
            masked_light, masked_dark,
            "Masked balance box Light and Dark crops must differ"
        );
        assert_ne!(
            unmasked, masked_light,
            "Masked balance box must differ visually from unmasked state"
        );
    });
}
