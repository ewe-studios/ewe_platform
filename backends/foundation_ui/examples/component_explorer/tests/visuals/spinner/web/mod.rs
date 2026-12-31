//! Web visual acceptance tests for the `Spinner` component.
//!
//! Compares Light theme gallery sections against the audited Desktop Graphical
//! Processing Unit Interface (GPUI) golden at
//! `tests/visuals/spinner/desktop_gpui/references/light.png` and verifies Dark
//! theme rendering, color contrast, and custom sizing on `/components/spinner`.

use foundation_ui_native::inspect::visual::{VisualCaptureConfig, VisualCrop, VisualThresholds};

use crate::harness::web::{assert_web_matches_desktop_golden, with_web_session, WebVisualPage};

const GOLDEN_SECTIONS: [(&str, &str, VisualCrop); 5] = [
    (
        "#spinner-default-frame",
        "default-frame",
        VisualCrop::new(271, 237, 854, 54),
    ),
    (
        "#spinner-color-frame",
        "color-frame",
        VisualCrop::new(271, 374, 854, 54),
    ),
    (
        "#spinner-custom-size-frame",
        "custom-size-frame",
        VisualCrop::new(271, 511, 854, 102),
    ),
    (
        "#spinner-icon-frame",
        "icon-frame",
        VisualCrop::new(271, 696, 854, 54),
    ),
    (
        "#spinner-easing-frame",
        "easing-frame",
        VisualCrop::new(271, 833, 854, 54),
    ),
];

fn capture_light_and_dark(
    page: &WebVisualPage<'_>,
    selector: &str,
    label: &str,
    golden_crop: VisualCrop,
    thresholds: VisualThresholds,
) -> (Vec<u8>, Vec<u8>) {
    page.set_theme("light");
    page.assert_no_errors(&format!("spinner-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_web_matches_desktop_golden(
        "spinner",
        &format!("{label}-light"),
        &light,
        Some(golden_crop),
        thresholds,
    );

    page.set_theme("dark");
    page.assert_no_errors(&format!("spinner-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert!(!dark.is_empty(), "{label} dark capture must not be empty");

    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
    (light, dark)
}

/// Cross-platform Web-vs-Desktop GPUI thresholds accounting for spinner
/// rotation phase and Chromium vector rasterization.
fn cross_platform_thresholds() -> VisualThresholds {
    VisualThresholds::default()
        .with_min_ssim(0.78)
        .with_max_diff_pct(15.0)
        .with_max_height_mismatch_ratio(0.25)
}

#[test]
fn spinner_web_all_section_frames_light_and_dark() {
    let config = VisualCaptureConfig::default();
    let thresholds = cross_platform_thresholds();
    with_web_session(config, |page| {
        page.open_component_route("spinner", "Spinner");
        for (selector, label, golden_crop) in GOLDEN_SECTIONS {
            capture_light_and_dark(page, selector, label, golden_crop, thresholds);
        }
    });
}

#[test]
fn spinner_web_theme_colors_and_custom_size_styling() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_component_route("spinner", "Spinner");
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
