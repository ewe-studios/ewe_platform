//! Web visual acceptance tests for the `Skeleton` component.
//!
//! Captures focused element crops in Light and Dark themes for the Text and
//! Card skeleton sections without self-bootstrapping unverified Web baselines.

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
    page.assert_no_errors(&format!("skeleton-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_non_uniform_crop(&light, &format!("{label} light"), config);

    page.set_theme("dark");
    page.assert_no_errors(&format!("skeleton-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert_non_uniform_crop(&dark, &format!("{label} dark"), config);

    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
    (light, dark)
}

#[test]
fn skeleton_web_text_and_card_frames_light_and_dark() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Skeleton");
        capture_light_and_dark(page, config, "#skeleton-text-frame", "text-frame");
        capture_light_and_dark(page, config, "#skeleton-card-frame", "card-frame");
    });
}

#[test]
fn skeleton_web_placeholder_surface_and_geometry_styling() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Skeleton");
        page.set_theme("light");
        let light_bg = page
            .eval("getComputedStyle(document.getElementById('skeleton-avatar')).backgroundColor")
            .as_str()
            .unwrap_or_default()
            .to_owned();

        let style_audit = page.eval(
            "(() => { \
                const avatar = document.getElementById('skeleton-avatar'); \
                const first = document.getElementById('skeleton-text-first'); \
                const second = document.getElementById('skeleton-text-second'); \
                const media = document.getElementById('skeleton-media'); \
                const ar = avatar ? avatar.getBoundingClientRect() : null; \
                const fr = first ? first.getBoundingClientRect() : null; \
                const sr = second ? second.getBoundingClientRect() : null; \
                const mr = media ? media.getBoundingClientRect() : null; \
                const avatarRadius = avatar ? parseFloat(getComputedStyle(avatar).borderTopLeftRadius) : 0; \
                const mediaRadius = media ? parseFloat(getComputedStyle(media).borderTopLeftRadius) : 0; \
                return { \
                    ok: Boolean(ar && fr && sr && mr) \
                        && ar.width > 0 && ar.height > 0 \
                        && fr.width > sr.width && sr.width > 0 \
                        && mr.height >= 170 \
                        && avatarRadius >= 20 \
                        && mediaRadius >= 4, \
                    avatarRadius, \
                    mediaRadius, \
                }; \
            })()",
        );
        assert!(
            style_audit.get("ok").and_then(serde_json::Value::as_bool) == Some(true),
            "Skeleton shape radii and geometry must hold on Web: {style_audit}"
        );

        page.set_theme("dark");
        let dark_bg = page
            .eval("getComputedStyle(document.getElementById('skeleton-avatar')).backgroundColor")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        assert_ne!(
            light_bg, dark_bg,
            "Skeleton placeholder fill must switch between Light and Dark themes"
        );
    });
}
