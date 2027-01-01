//! Web visual acceptance tests for the `Spinner` component.
//!
//! Captures focused element crops in Light and Dark themes for all five Spinner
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
    page.assert_no_errors(&format!("spinner-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_non_uniform_crop(&light, &format!("{label} light"), config);

    page.set_theme("dark");
    page.assert_no_errors(&format!("spinner-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert_non_uniform_crop(&dark, &format!("{label} dark"), config);

    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
    (light, dark)
}

#[test]
fn spinner_web_all_section_frames_light_and_dark() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Spinner");
        for (selector, label) in [
            ("#spinner-default-frame", "default-frame"),
            ("#spinner-color-frame", "color-frame"),
            ("#spinner-custom-size-frame", "custom-size-frame"),
            ("#spinner-icon-frame", "icon-frame"),
            ("#spinner-easing-frame", "easing-frame"),
        ] {
            capture_light_and_dark(page, config, selector, label);
        }
    });
}

#[test]
fn spinner_web_theme_colors_and_custom_size_styling() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Spinner");
        page.set_theme("light");

        let light_fg = page
            .eval("getComputedStyle(document.getElementById('spinner-default-0')).color")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let light_blue = page
            .eval("getComputedStyle(document.getElementById('spinner-color-0')).color")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let light_green = page
            .eval("getComputedStyle(document.getElementById('spinner-color-1')).color")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let light_cyan = page
            .eval("getComputedStyle(document.getElementById('spinner-icon-1')).color")
            .as_str()
            .unwrap_or_default()
            .to_owned();

        assert_ne!(
            light_fg, light_blue,
            "Blue spinner must differ from default ink"
        );
        assert_ne!(
            light_fg, light_green,
            "Green spinner must differ from default ink"
        );
        assert_ne!(
            light_fg, light_cyan,
            "Cyan spinner must differ from default ink"
        );
        assert_ne!(
            light_blue, light_green,
            "Blue and green spinners must differ"
        );

        let geometry = page.eval(
            "(() => { \
                const def = document.getElementById('spinner-default-0'); \
                const custom = document.getElementById('spinner-custom-0'); \
                const ds = def ? getComputedStyle(def) : null; \
                const cs = custom ? getComputedStyle(custom) : null; \
                const dw = ds ? parseFloat(ds.width) : 0; \
                const dh = ds ? parseFloat(ds.height) : 0; \
                const cw = cs ? parseFloat(cs.width) : 0; \
                const ch = cs ? parseFloat(cs.height) : 0; \
                return { \
                    ok: dw > 0 && dh > 0 \
                        && Math.abs(dw - 16) <= 1 && Math.abs(dh - 16) <= 1 \
                        && Math.abs(cw - 64) <= 1 && Math.abs(ch - 64) <= 1, \
                    defaultW: dw, \
                    customW: cw, \
                }; \
            })()",
        );
        assert_eq!(
            geometry.get("ok").and_then(serde_json::Value::as_bool),
            Some(true),
            "Spinner default vs 64px custom sizing must hold on Web: {geometry}"
        );

        page.set_theme("dark");
        let dark_fg = page
            .eval("getComputedStyle(document.getElementById('spinner-default-0')).color")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        assert_ne!(
            light_fg, dark_fg,
            "Spinner foreground color must switch between Light and Dark themes"
        );
    });
}
