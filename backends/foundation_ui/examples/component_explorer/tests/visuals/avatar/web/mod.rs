//! Web visual acceptance tests for the `Avatar` component.
//!
//! Captures focused element crops in Light and Dark themes for all five Avatar
//! sections and verifies size scaling, fallback parity, and group ordering
//! without self-bootstrapping unverified Web baselines.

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
    page.assert_no_errors(&format!("avatar-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_non_uniform_crop(&light, &format!("{label} light"), config);

    page.set_theme("dark");
    page.assert_no_errors(&format!("avatar-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert_non_uniform_crop(&dark, &format!("{label} dark"), config);

    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
    (light, dark)
}

#[test]
fn avatar_web_sections_render_light_and_dark() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Avatar");
        capture_light_and_dark(page, config, "#avatar-current-size", "size-toolbar");
        capture_light_and_dark(page, config, "#avatar-image-frame", "image-frame");
        capture_light_and_dark(page, config, "#avatar-fallback-frame", "fallback-frame");
        capture_light_and_dark(page, config, "#avatar-group-frame", "group-frame");
        capture_light_and_dark(page, config, "#avatar-shape-frame", "shape-frame");
        capture_light_and_dark(page, config, "#avatar-style-frame", "style-frame");
    });
}

#[test]
fn avatar_web_fallback_sizing_group_order_and_size_switch() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Avatar");
        page.set_theme("light");

        // Verify fallback initials and icon placeholders share the same portrait diameter.
        let fallback_metrics = page.eval(
            "(() => { \
                const ids = ['avatar-initials', 'avatar-user', 'avatar-building']; \
                const rects = ids.map(id => { \
                    const el = document.getElementById(id); \
                    const r = el ? el.getBoundingClientRect() : null; \
                    return { id, w: r ? r.width : 0, h: r ? r.height : 0 }; \
                }); \
                const ok = rects.every(r => r.w > 0 && Math.abs(r.w - r.h) <= 2) \
                    && Math.abs(rects[0].w - rects[1].w) <= 2 \
                    && Math.abs(rects[0].w - rects[2].w) <= 2; \
                return { ok, rects }; \
            })()",
        );
        assert!(
            fallback_metrics
                .get("ok")
                .and_then(serde_json::Value::as_bool)
                == Some(true),
            "Fallback initials and icon avatars must share matching diameters on Web: {fallback_metrics}"
        );

        // Verify limited group displays member 1 on the left and ellipsis on the right.
        let group_order = page.eval(
            "(() => { \
                const ids = ['avatar-limited-1', 'avatar-limited-2', 'avatar-limited-3', 'avatar-limited-4', 'avatar-limited-5', 'avatar-ellipsis']; \
                const xs = ids.map(id => ({ \
                    id, \
                    left: document.getElementById(id)?.getBoundingClientRect().left ?? null \
                })); \
                const ok = xs.every(item => typeof item.left === 'number') \
                    && xs[0].left < xs[1].left \
                    && xs[1].left < xs[2].left \
                    && xs[2].left < xs[3].left \
                    && xs[3].left < xs[4].left \
                    && xs[4].left < xs[5].left; \
                return { ok, xs }; \
            })()",
        );
        assert!(
            group_order.get("ok").and_then(serde_json::Value::as_bool) == Some(true),
            "Limited avatar group must order portraits left-to-right ending with ellipsis on Web: {group_order}"
        );

        let medium_frame = page
            .capture_element("#avatar-image-frame")
            .expect("Capture Medium image frame");
        assert_non_uniform_crop(&medium_frame, "image-frame medium", config);

        page.click_id("avatar-current-size");
        page.wait_for_condition(
            "size menu opened",
            "Boolean(document.getElementById('avatar-size-large'))",
        );
        page.click_id("avatar-size-large");
        page.wait_for_condition(
            "size updated to Large",
            "(document.getElementById('avatar-current-size')?.textContent ?? '').trim() === 'Size: Large'",
        );
        page.settle_reactive();

        let large_frame = page
            .capture_element("#avatar-image-frame")
            .expect("Capture Large image frame");
        assert_non_uniform_crop(&large_frame, "image-frame large", config);
        assert_ne!(
            medium_frame, large_frame,
            "Large Avatar image frame must differ visually from Medium"
        );
    });
}
