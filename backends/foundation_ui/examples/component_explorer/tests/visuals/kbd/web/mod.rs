//! Web visual acceptance tests for the `Kbd` component.
//!
//! Captures focused element crops in Light and Dark themes for all three
//! gallery sections without self-bootstrapping unverified Web baselines.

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
    page.assert_no_errors(&format!("kbd-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_non_uniform_crop(&light, &format!("{label} light"), config);

    page.set_theme("dark");
    page.assert_no_errors(&format!("kbd-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert_non_uniform_crop(&dark, &format!("{label} dark"), config);

    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
    (light, dark)
}

#[test]
fn kbd_web_gallery_sections_light_and_dark() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Kbd");
        capture_light_and_dark(page, config, "#kbd-default-frame", "default");
        capture_light_and_dark(page, config, "#kbd-outlined-frame", "outlined");
        capture_light_and_dark(page, config, "#kbd-label-frame", "label");
    });
}

#[test]
fn kbd_web_plain_and_outlined_keycaps_render_distinctly() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Kbd");
        page.set_theme("light");
        page.assert_no_errors("kbd-web-keycaps-light");
        let plain = page
            .capture_element("#kbd-shift-p")
            .expect("Capture plain Shift+P keycap");
        assert_non_uniform_crop(&plain, "plain shift-p light", config);

        let outlined = page
            .capture_element("#kbd-outlined-shift-p")
            .expect("Capture outlined Shift+P keycap");
        assert_non_uniform_crop(&outlined, "outlined shift-p light", config);

        assert_ne!(
            plain, outlined,
            "Plain and outlined Shift+P keycaps must render distinctly"
        );
    });
}
