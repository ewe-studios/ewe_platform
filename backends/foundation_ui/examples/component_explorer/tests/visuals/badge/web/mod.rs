//! Web visual acceptance tests for the `Badge` component.
//!
//! Opens the direct `/components/badge` route, compares Light theme gallery
//! captures against the audited Desktop GPUI golden crops, and verifies Dark
//! theme rendering and size changes.

use foundation_ui_native::inspect::visual::{VisualCaptureConfig, VisualCrop, VisualThresholds};

use crate::harness::web::{assert_web_matches_desktop_golden, with_web_session, WebVisualPage};

/// Cross-platform Web-vs-Desktop GPUI thresholds for Badge gallery frames.
fn cross_platform_thresholds() -> VisualThresholds {
    VisualThresholds::default()
        .with_min_ssim(0.80)
        .with_max_diff_pct(18.0)
        .with_max_height_mismatch_ratio(0.25)
}

fn verify_section_light_and_dark(
    page: &WebVisualPage<'_>,
    selector: &str,
    label: &str,
    desktop_crop: VisualCrop,
) {
    page.set_theme("light");
    page.assert_no_errors(&format!("badge-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_web_matches_desktop_golden(
        "badge",
        &format!("{label}-light"),
        &light,
        Some(desktop_crop),
        cross_platform_thresholds(),
    );

    page.set_theme("dark");
    page.assert_no_errors(&format!("badge-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
}

#[test]
fn badge_web_gallery_sections_light_and_dark() {
    let config = VisualCaptureConfig::default().with_viewport(1141, 900);
    with_web_session(config, |page| {
        page.open_component_route("badge", "Badge");
        verify_section_light_and_dark(
            page,
            "#badge-icon-box",
            "icon",
            VisualCrop::new(271, 220, 854, 52),
        );
        verify_section_light_and_dark(
            page,
            "#badge-count-box",
            "count",
            VisualCrop::new(271, 336, 854, 84),
        );
        verify_section_light_and_dark(
            page,
            "#badge-badge-icon-box",
            "badge-icon",
            VisualCrop::new(271, 488, 854, 84),
        );
        verify_section_light_and_dark(
            page,
            "#badge-dot-box",
            "dot",
            VisualCrop::new(271, 636, 854, 84),
        );
        verify_section_light_and_dark(
            page,
            "#badge-color-box",
            "color",
            VisualCrop::new(271, 788, 854, 84),
        );
        verify_section_light_and_dark(
            page,
            "#badge-nested-box",
            "nested",
            VisualCrop::new(271, 938, 854, 114),
        );
    });
}

#[test]
fn badge_web_size_change_updates_rendered_gallery() {
    let config = VisualCaptureConfig::default().with_viewport(1141, 900);
    with_web_session(config, |page| {
        page.open_component_route("badge", "Badge");
        page.set_theme("light");
        let medium = page
            .capture_element("#badge-count-box")
            .expect("Capture Medium count box");

        page.click_id("badge-current-size");
        page.wait_for_condition(
            "badge size menu opened",
            "Boolean(document.getElementById('badge-size-large'))",
        );
        page.click_id("badge-size-large");
        page.wait_for_condition(
            "badge size updated to Large",
            "(document.getElementById('badge-current-size')?.textContent ?? '').trim() === 'Size: Large'",
        );
        page.settle_reactive();

        let large_light = page
            .capture_element("#badge-count-box")
            .expect("Capture Large count box in Light theme");
        page.set_theme("dark");
        let large_dark = page
            .capture_element("#badge-count-box")
            .expect("Capture Large count box in Dark theme");
        assert_ne!(
            large_light, large_dark,
            "Large Badge count box Light and Dark crops must differ"
        );
        assert_ne!(
            medium, large_light,
            "Large Badge count box must differ visually from Medium"
        );
    });
}
