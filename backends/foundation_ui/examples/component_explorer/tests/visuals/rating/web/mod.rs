//! Web visual acceptance tests for the `Rating` component.
//!
//! Opens the direct `/components/rating` route, compares Light theme gallery
//! captures against the audited Desktop GPUI golden crops, and verifies Dark
//! theme rendering and star icon geometry.

use foundation_ui_native::inspect::visual::{VisualCaptureConfig, VisualCrop, VisualThresholds};

use crate::harness::web::{assert_web_matches_desktop_golden, with_web_session, WebVisualPage};

/// Cross-platform Web-vs-Desktop GPUI thresholds for Rating frames.
fn cross_platform_thresholds() -> VisualThresholds {
    VisualThresholds::default()
        .with_min_ssim(0.85)
        .with_max_diff_pct(15.0)
        .with_max_height_mismatch_ratio(0.25)
}

fn verify_frame_light_and_dark(
    page: &WebVisualPage<'_>,
    selector: &str,
    label: &str,
    desktop_crop: VisualCrop,
) {
    page.set_theme("light");
    page.assert_no_errors(&format!("rating-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_web_matches_desktop_golden(
        "rating",
        &format!("{label}-light"),
        &light,
        Some(desktop_crop),
        cross_platform_thresholds(),
    );

    page.set_theme("dark");
    page.assert_no_errors(&format!("rating-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
}

#[test]
fn rating_web_frames_match_desktop_golden_light_and_switch_dark() {
    let config = VisualCaptureConfig::default().with_viewport(1141, 900);
    with_web_session(config, |page| {
        page.open_component_route("rating", "Rating");
        verify_frame_light_and_dark(
            page,
            "#rating-stars-frame",
            "default-frame",
            VisualCrop::new(271, 239, 854, 54),
        );
        verify_frame_light_and_dark(
            page,
            "#rating-disabled-frame",
            "disabled-frame",
            VisualCrop::new(271, 361, 854, 54),
        );
        verify_frame_light_and_dark(
            page,
            "#rating-green-frame",
            "color-frame",
            VisualCrop::new(271, 483, 854, 54),
        );
    });
}

#[test]
fn rating_web_star_geometry_and_theme_borders() {
    let config = VisualCaptureConfig::default().with_viewport(1141, 900);
    with_web_session(config, |page| {
        page.open_component_route("rating", "Rating");
        page.set_theme("light");

        let light_border = page
            .eval("getComputedStyle(document.getElementById('rating-stars-frame')).borderTopColor")
            .as_str()
            .unwrap_or_default()
            .to_owned();

        let geometry = page.eval(
            "(() => { \
                const ids = ['rating-stars-1', 'rating-stars-2', 'rating-stars-3', 'rating-stars-4', 'rating-stars-5']; \
                const rects = ids.map((id) => document.getElementById(id)?.getBoundingClientRect() ?? null); \
                const allVisible = rects.every((r) => r && r.width > 0 && r.height > 0); \
                const ordered = allVisible && rects.every((r, i) => i === 0 || r.left >= rects[i - 1].left); \
                const frame = document.getElementById('rating-stars-frame')?.getBoundingClientRect(); \
                return { \
                    ok: allVisible && ordered && Boolean(frame && frame.width > 0 && frame.height > 0), \
                    allVisible, \
                    ordered, \
                }; \
            })()",
        );
        assert_eq!(
            geometry.get("ok").and_then(serde_json::Value::as_bool),
            Some(true),
            "Rating stars must render horizontally with positive bounds on Web: {geometry}"
        );

        page.set_theme("dark");
        let dark_border = page
            .eval("getComputedStyle(document.getElementById('rating-stars-frame')).borderTopColor")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        assert_ne!(
            light_border, dark_border,
            "Rating frame border color must switch between Light and Dark themes"
        );
    });
}
