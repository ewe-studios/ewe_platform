//! Web visual acceptance tests for the `Empty` component.
//!
//! Opens the direct `/components/empty` route, compares Light theme gallery
//! captures against the audited Desktop GPUI golden crops, and verifies Dark
//! theme rendering and interactive project/search transitions.

use foundation_ui_native::inspect::visual::{VisualCaptureConfig, VisualCrop, VisualThresholds};

use crate::harness::web::{assert_web_matches_desktop_golden, with_web_session, WebVisualPage};

/// Cross-platform Web-vs-Desktop GPUI thresholds for Empty sections.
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
    desktop_crop: Option<VisualCrop>,
) {
    page.set_theme("light");
    page.assert_no_errors(&format!("empty-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    if let Some(crop) = desktop_crop {
        assert_web_matches_desktop_golden(
            "empty",
            &format!("{label}-light"),
            &light,
            Some(crop),
            cross_platform_thresholds(),
        );
    }

    page.set_theme("dark");
    page.assert_no_errors(&format!("empty-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
}

#[test]
fn empty_web_primary_sections_light_and_dark() {
    let config = VisualCaptureConfig::default().with_viewport(1141, 900);
    with_web_session(config, |page| {
        page.open_component_route("empty", "Empty");
        verify_section_light_and_dark(
            page,
            "#empty-default-section-frame",
            "default",
            Some(VisualCrop::new(271, 150, 854, 376)),
        );
        verify_section_light_and_dark(
            page,
            "#empty-outline-section-frame",
            "outline",
            Some(VisualCrop::new(271, 566, 854, 306)),
        );
        verify_section_light_and_dark(
            page,
            "#empty-background-section-frame",
            "background",
            Some(VisualCrop::new(271, 910, 854, 336)),
        );
        verify_section_light_and_dark(
            page,
            "#empty-constrained-section-frame",
            "constrained",
            None,
        );
        verify_section_light_and_dark(page, "#empty-minimal-section-frame", "minimal", None);
    });
}

#[test]
fn empty_web_create_project_and_search_transitions_change_rendered_frames() {
    let config = VisualCaptureConfig::default().with_viewport(1141, 900);
    with_web_session(config, |page| {
        page.open_component_route("empty", "Empty");
        page.set_theme("light");

        let default_initial = page
            .capture_element("#empty-default-section-frame")
            .expect("Capture initial default Empty frame");

        page.click_id("empty-create-project");
        page.wait_for_condition(
            "created project state rendered",
            "Boolean(document.getElementById('empty-default-project'))",
        );
        page.settle_reactive();

        let default_created_light = page
            .capture_element("#empty-default-section-frame")
            .expect("Capture created project Light frame");
        page.set_theme("dark");
        let default_created_dark = page
            .capture_element("#empty-default-section-frame")
            .expect("Capture created project Dark frame");
        assert_ne!(
            default_created_light, default_created_dark,
            "Created project Light and Dark crops must differ"
        );
        assert_ne!(
            default_initial, default_created_light,
            "Created project state must differ from initial Empty frame"
        );

        page.set_theme("light");
        let search_initial = page
            .capture_element("#empty-search-section-frame")
            .expect("Capture initial search Empty frame");

        page.click_id("empty-clear-search");
        page.wait_for_condition(
            "project rows rendered after clear search",
            "Boolean(document.getElementById('empty-project-row-0'))",
        );
        page.settle_reactive();

        let search_results_light = page
            .capture_element("#empty-search-section-frame")
            .expect("Capture search results Light frame");
        page.set_theme("dark");
        let search_results_dark = page
            .capture_element("#empty-search-section-frame")
            .expect("Capture search results Dark frame");
        assert_ne!(
            search_results_light, search_results_dark,
            "Search results Light and Dark crops must differ"
        );
        assert_ne!(
            search_initial, search_results_light,
            "Populated search results must differ from empty search frame"
        );
    });
}
