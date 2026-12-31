//! Web visual acceptance tests for the `Label` component.
//!
//! Captures focused element crops in Light and Dark themes for all four gallery
//! sections and verifies masking updates without self-bootstrapping unverified
//! Web baselines.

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
    page.assert_no_errors(&format!("label-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_non_uniform_crop(&light, &format!("{label} light"), config);

    page.set_theme("dark");
    page.assert_no_errors(&format!("label-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert_non_uniform_crop(&dark, &format!("{label} dark"), config);

    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
    (light, dark)
}

#[test]
fn label_web_gallery_sections_light_and_dark() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Label");
        capture_light_and_dark(page, config, "#label-default-frame", "default");
        capture_light_and_dark(page, config, "#label-highlighting-frame", "highlighting");
        capture_light_and_dark(page, config, "#label-layout-frame", "layout");
        capture_light_and_dark(page, config, "#label-masked-frame", "masked");
    });
}

#[test]
fn label_web_mask_toggle_updates_rendered_gallery() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Label");
        page.set_theme("light");
        let unmasked = page
            .capture_element("#label-masked-box")
            .expect("Capture unmasked balance box");
        assert_non_uniform_crop(&unmasked, "masked-box unmasked light", config);

        page.click_id("label-masked-toggle");
        page.wait_for_condition(
            "balance masked",
            "(document.getElementById('label-masked-balance')?.textContent ?? '').trim() === '•••••••••'",
        );
        page.settle_reactive();

        let (masked_light, _) =
            capture_light_and_dark(page, config, "#label-masked-box", "masked-box-on");
        assert_ne!(
            unmasked, masked_light,
            "Masked balance box must differ visually from unmasked state"
        );
    });
}
