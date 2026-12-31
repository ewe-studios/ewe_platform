//! Web visual acceptance tests for the `Link` component.
//!
//! Captures focused element crops in Light and Dark themes for Story 49 (`Link`,
//! shared `Bubble` section 5 "Links and buttons") without self-bootstrapping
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
    page.assert_no_errors(&format!("link-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_non_uniform_crop(&light, &format!("{label} light"), config);

    page.set_theme("dark");
    page.assert_no_errors(&format!("link-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert_non_uniform_crop(&dark, &format!("{label} dark"), config);

    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
    (light, dark)
}

#[test]
fn link_web_section_and_bubbles_light_and_dark() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Bubble");
        capture_light_and_dark(page, config, "#bubble-frame-5", "links-frame");
        capture_light_and_dark(page, config, "#bubble-guide-surface", "guide-link-bubble");
        capture_light_and_dark(
            page,
            config,
            "#bubble-report-surface",
            "report-button-bubble",
        );
    });
}

#[test]
fn link_web_underline_contrast_and_button_separation() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Bubble");
        page.set_theme("light");

        let style_audit = page.eval(
            "(() => { \
                const docLink = document.getElementById('bubble-documentation-link'); \
                const guide = document.getElementById('bubble-guide'); \
                const openBtn = document.getElementById('bubble-open-report'); \
                if (!docLink || !guide || !openBtn) return { ok: false }; \
                const linkStyle = getComputedStyle(docLink); \
                const linkRect = docLink.getBoundingClientRect(); \
                const guideRect = guide.getBoundingClientRect(); \
                const btnRect = openBtn.getBoundingClientRect(); \
                return { \
                    ok: linkStyle.textDecorationLine.includes('underline') \
                        && docLink.classList.contains('external-link') \
                        && !openBtn.classList.contains('external-link') \
                        && linkRect.width > 0 && linkRect.height > 0 \
                        && btnRect.width > 0 && btnRect.height > 0 \
                        && linkRect.top >= guideRect.bottom - 1, \
                    decoration: linkStyle.textDecorationLine, \
                    color: linkStyle.color, \
                }; \
            })()",
        );
        assert_eq!(
            style_audit.get("ok").and_then(serde_json::Value::as_bool),
            Some(true),
            "Link underline, external-link class, and geometry must hold on Web: {style_audit}"
        );

        let (light_crop, dark_crop) = capture_light_and_dark(
            page,
            config,
            "#bubble-documentation-link",
            "documentation-link",
        );
        assert_ne!(
            light_crop, dark_crop,
            "Documentation link Light and Dark captures must differ"
        );
    });
}
