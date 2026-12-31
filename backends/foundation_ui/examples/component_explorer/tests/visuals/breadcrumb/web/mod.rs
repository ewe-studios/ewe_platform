//! Web visual acceptance tests for the `Breadcrumb` component.
//!
//! Captures focused element crops in Light and Dark themes for the Default
//! and Interactive breadcrumb sections without self-bootstrapping unverified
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
    page.assert_no_errors(&format!("breadcrumb-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_non_uniform_crop(&light, &format!("{label} light"), config);

    page.set_theme("dark");
    page.assert_no_errors(&format!("breadcrumb-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert_non_uniform_crop(&dark, &format!("{label} dark"), config);

    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
    (light, dark)
}

#[test]
fn breadcrumb_web_default_and_interactive_frames_light_and_dark() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Breadcrumb");
        capture_light_and_dark(page, config, "#breadcrumb-default-frame", "default-frame");
        capture_light_and_dark(
            page,
            config,
            "#breadcrumb-interactive-frame",
            "interactive-frame",
        );
    });
}

#[test]
fn breadcrumb_web_interactive_selection_and_contrast_styling() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Breadcrumb");
        page.set_theme("light");
        let initial_frame = page
            .capture_element("#breadcrumb-interactive-frame")
            .expect("Capture initial interactive breadcrumb frame");
        assert_non_uniform_crop(&initial_frame, "interactive initial light", config);

        // Click Documents and confirm selection report renders inside the frame.
        page.click_id("breadcrumb-documents");
        page.wait_for_condition(
            "breadcrumb selection report rendered",
            "(document.getElementById('breadcrumb-result')?.textContent ?? '').trim() === 'Selected: Documents'",
        );
        page.settle_reactive();

        // Verify distinct muted vs current color and chevron separator visibility.
        let style_audit = page.eval(
            "(() => { \
                const home = document.getElementById('breadcrumb-home'); \
                const docs = document.getElementById('breadcrumb-documents'); \
                const current = document.getElementById('breadcrumb-current'); \
                const sep = document.getElementById('breadcrumb-interactive-separator-0'); \
                const homeColor = home ? getComputedStyle(home).color : null; \
                const docsColor = docs ? getComputedStyle(docs).color : null; \
                const currentColor = current ? getComputedStyle(current).color : null; \
                const sepRect = sep ? sep.getBoundingClientRect() : null; \
                return { \
                    ok: Boolean(homeColor && docsColor && currentColor) \
                        && homeColor !== currentColor \
                        && docsColor !== currentColor \
                        && Boolean(sepRect && sepRect.width > 0 && sepRect.height > 0), \
                    homeColor, \
                    docsColor, \
                    currentColor, \
                }; \
            })()",
        );
        assert!(
            style_audit.get("ok").and_then(serde_json::Value::as_bool) == Some(true),
            "Breadcrumb muted/current contrast and chevron geometry must hold on Web: {style_audit}"
        );

        let (selected_light, _) = capture_light_and_dark(
            page,
            config,
            "#breadcrumb-interactive-frame",
            "interactive-selected",
        );
        assert_ne!(
            initial_frame, selected_light,
            "Selected Breadcrumb capture must differ from initial state"
        );
    });
}
