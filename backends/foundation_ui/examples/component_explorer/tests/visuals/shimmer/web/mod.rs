//! Web visual acceptance tests for the `Shimmer` component.
//!
//! Compares Light theme gallery sections against the audited Desktop Graphical
//! Processing Unit Interface (GPUI) golden at
//! `tests/visuals/shimmer/desktop_gpui/references/light.png` and verifies Dark
//! theme rendering and shimmer styling on `/components/shimmer`.

use foundation_ui_native::inspect::visual::{VisualCaptureConfig, VisualCrop, VisualThresholds};

use crate::harness::web::{assert_web_matches_desktop_golden, with_web_session, WebVisualPage};

const DEFAULT_FRAME_GOLDEN_CROP: VisualCrop = VisualCrop::new(271, 203, 854, 94);
const COLOR_FRAME_GOLDEN_CROP: VisualCrop = VisualCrop::new(271, 388, 854, 128);
const DURATION_FRAME_GOLDEN_CROP: VisualCrop = VisualCrop::new(271, 607, 854, 128);
const DIRECTION_FRAME_GOLDEN_CROP: VisualCrop = VisualCrop::new(271, 1079, 854, 94);
const PLAY_ONCE_FRAME_GOLDEN_CROP: VisualCrop = VisualCrop::new(271, 1264, 854, 104);

fn capture_light_and_dark(
    page: &WebVisualPage<'_>,
    selector: &str,
    label: &str,
    golden_crop: VisualCrop,
    thresholds: VisualThresholds,
) -> (Vec<u8>, Vec<u8>) {
    page.set_theme("light");
    page.assert_no_errors(&format!("shimmer-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_web_matches_desktop_golden(
        "shimmer",
        &format!("{label}-light"),
        &light,
        Some(golden_crop),
        thresholds,
    );

    page.set_theme("dark");
    page.assert_no_errors(&format!("shimmer-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert!(!dark.is_empty(), "{label} dark capture must not be empty");

    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
    (light, dark)
}

/// Cross-platform Web-vs-Desktop GPUI thresholds accounting for Chromium
/// text antialiasing and animated shimmer phase differences.
fn cross_platform_thresholds() -> VisualThresholds {
    VisualThresholds::default()
        .with_min_ssim(0.85)
        .with_max_diff_pct(15.0)
        .with_max_height_mismatch_ratio(0.25)
}

#[test]
fn shimmer_web_sections_match_desktop_golden_light_and_dark() {
    let config = VisualCaptureConfig::default();
    let thresholds = cross_platform_thresholds();
    with_web_session(config, |page| {
        page.open_component_route("shimmer", "Shimmer");
        for (selector, label, crop) in [
            (
                "#shimmer-default-frame",
                "default-frame",
                DEFAULT_FRAME_GOLDEN_CROP,
            ),
            (
                "#shimmer-color-frame",
                "color-frame",
                COLOR_FRAME_GOLDEN_CROP,
            ),
            (
                "#shimmer-duration-frame",
                "duration-frame",
                DURATION_FRAME_GOLDEN_CROP,
            ),
            (
                "#shimmer-direction-frame",
                "direction-frame",
                DIRECTION_FRAME_GOLDEN_CROP,
            ),
            (
                "#shimmer-play-once-frame",
                "play-once-frame",
                PLAY_ONCE_FRAME_GOLDEN_CROP,
            ),
        ] {
            capture_light_and_dark(page, selector, label, crop, thresholds);
        }
    });
}

#[test]
fn shimmer_web_surface_theme_and_typography_styling() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_component_route("shimmer", "Shimmer");
        page.set_theme("light");
        let light_color = page
            .eval("getComputedStyle(document.getElementById('shimmer-default-0')).color")
            .as_str()
            .unwrap_or_default()
            .to_owned();

        let style_audit = page.eval(
            "(() => { \
                const compact = document.getElementById('shimmer-typography-compact'); \
                const prominent = document.getElementById('shimmer-typography-prominent'); \
                const wrapBox = document.getElementById('shimmer-typography-wrap-box'); \
                const replay = document.getElementById('shimmer-replay'); \
                const cr = compact ? compact.getBoundingClientRect() : null; \
                const pr = prominent ? prominent.getBoundingClientRect() : null; \
                const wr = wrapBox ? wrapBox.getBoundingClientRect() : null; \
                const rr = replay ? replay.getBoundingClientRect() : null; \
                const compactFont = compact ? parseFloat(getComputedStyle(compact).fontSize) : 0; \
                const prominentFont = prominent ? parseFloat(getComputedStyle(prominent).fontSize) : 0; \
                return { \
                    ok: Boolean(cr && pr && wr && rr) \
                        && cr.width > 0 && cr.height > 0 \
                        && pr.width > 0 && pr.height > 0 \
                        && wr.width > 0 && rr.width > 0 && rr.height > 0 \
                        && prominentFont > compactFont, \
                    compactFont, \
                    prominentFont, \
                }; \
            })()",
        );
        assert_eq!(
            style_audit.get("ok").and_then(serde_json::Value::as_bool),
            Some(true),
            "Shimmer typography and layout checks must hold on Web: {style_audit}"
        );

        page.set_theme("dark");
        let dark_color = page
            .eval("getComputedStyle(document.getElementById('shimmer-default-0')).color")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        assert_ne!(
            light_color, dark_color,
            "Shimmer text color must switch between Light and Dark themes"
        );
    });
}
