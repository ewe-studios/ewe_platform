//! Web visual acceptance tests for the `Empty` component.
//!
//! Captures focused element crops in Light and Dark themes for Empty gallery
//! sections and interactive state transitions without self-bootstrapping
//! unverified Web baselines.

use std::io::Cursor;

use foundation_ui_native::inspect::visual::VisualCaptureConfig;
use image::ImageReader;

use crate::harness::web::{with_web_session, WebVisualPage};

fn assert_non_uniform_crop(png: &[u8], label: &str, config: VisualCaptureConfig) {
    assert!(!png.is_empty(), "{label} capture must not be empty");
    let img = ImageReader::new(Cursor::new(png))
        .with_guessed_format()
        .expect("Detect Web PNG format")
        .decode()
        .expect("Decode Web PNG")
        .to_rgba8();
    assert!(
        img.width() < config.viewport_width || img.height() < config.viewport_height,
        "{label} crop {}x{} must be focused below viewport {}x{}",
        img.width(),
        img.height(),
        config.viewport_width,
        config.viewport_height
    );
    let first = img.get_pixel(0, 0);
    assert!(
        img.pixels().any(|px| px != first),
        "{label} capture must contain non-uniform visual content"
    );
}

fn capture_light_and_dark(
    page: &WebVisualPage<'_>,
    config: VisualCaptureConfig,
    selector: &str,
    label: &str,
) -> (Vec<u8>, Vec<u8>) {
    page.set_theme("light");
    page.assert_no_errors(&format!("empty-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_non_uniform_crop(&light, &format!("{label} light"), config);

    page.set_theme("dark");
    page.assert_no_errors(&format!("empty-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert_non_uniform_crop(&dark, &format!("{label} dark"), config);

    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
    (light, dark)
}

#[test]
fn empty_web_primary_sections_light_and_dark() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Empty");
        capture_light_and_dark(page, config, "#empty-default-section-frame", "default");
        capture_light_and_dark(page, config, "#empty-outline-section-frame", "outline");
        capture_light_and_dark(
            page,
            config,
            "#empty-background-section-frame",
            "background",
        );
        capture_light_and_dark(
            page,
            config,
            "#empty-constrained-section-frame",
            "constrained",
        );
        capture_light_and_dark(page, config, "#empty-minimal-section-frame", "minimal");
    });
}

#[test]
fn empty_web_create_project_and_search_transitions_change_rendered_frames() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Empty");
        page.set_theme("light");

        let default_initial = page
            .capture_element("#empty-default-section-frame")
            .expect("Capture initial default Empty frame");
        assert_non_uniform_crop(&default_initial, "default initial light", config);

        page.click_id("empty-create-project");
        page.wait_for_condition(
            "created project state rendered",
            "Boolean(document.getElementById('empty-default-project'))",
        );
        page.settle_reactive();

        let (default_created_light, _) = capture_light_and_dark(
            page,
            config,
            "#empty-default-section-frame",
            "default-created",
        );
        assert_ne!(
            default_initial, default_created_light,
            "Created project state must differ from initial Empty frame"
        );

        page.set_theme("light");
        let search_initial = page
            .capture_element("#empty-search-section-frame")
            .expect("Capture initial search Empty frame");
        assert_non_uniform_crop(&search_initial, "search initial light", config);

        page.click_id("empty-clear-search");
        page.wait_for_condition(
            "project rows rendered after clear search",
            "Boolean(document.getElementById('empty-project-row-0'))",
        );
        page.settle_reactive();

        let (search_results_light, _) = capture_light_and_dark(
            page,
            config,
            "#empty-search-section-frame",
            "search-results",
        );
        assert_ne!(
            search_initial, search_results_light,
            "Populated search results must differ from empty search frame"
        );
    });
}
