//! Web visual acceptance tests for the `Badge` component.
//!
//! Captures focused element crops in Light and Dark themes for all six gallery
//! groups and verifies size changes without self-bootstrapping unverified Web
//! baselines.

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
    page.assert_no_errors(&format!("badge-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_non_uniform_crop(&light, &format!("{label} light"), config);

    page.set_theme("dark");
    page.assert_no_errors(&format!("badge-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert_non_uniform_crop(&dark, &format!("{label} dark"), config);

    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
    (light, dark)
}

#[test]
fn badge_web_gallery_sections_light_and_dark() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Badge");
        capture_light_and_dark(page, config, "#badge-icon-box", "icon");
        capture_light_and_dark(page, config, "#badge-count-box", "count");
        capture_light_and_dark(page, config, "#badge-badge-icon-box", "badge-icon");
        capture_light_and_dark(page, config, "#badge-dot-box", "dot");
        capture_light_and_dark(page, config, "#badge-color-box", "color");
        capture_light_and_dark(page, config, "#badge-nested-box", "nested");
    });
}

#[test]
fn badge_web_size_change_updates_rendered_gallery() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Badge");
        page.set_theme("light");
        let medium = page
            .capture_element("#badge-count-box")
            .expect("Capture Medium count box");
        assert_non_uniform_crop(&medium, "count medium light", config);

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

        let (large_light, _) = capture_light_and_dark(page, config, "#badge-count-box", "count-lg");
        assert_ne!(
            medium, large_light,
            "Large Badge count box must differ visually from Medium"
        );
    });
}
