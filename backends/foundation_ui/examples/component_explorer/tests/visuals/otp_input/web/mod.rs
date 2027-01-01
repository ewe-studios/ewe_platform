//! Web visual acceptance tests for the `OtpInput` component.
//!
//! Open `/components/otp-input` and compare Light captures against audited
//! Desktop Graphical Processing Unit Interface (GPUI) golden crops.
//! Also verify Dark theme rendering and cell layout geometry.

use foundation_ui_native::inspect::visual::{VisualCaptureConfig, VisualCrop, VisualThresholds};

use crate::harness::web::{assert_web_matches_desktop_golden, with_web_session, WebVisualPage};

/// Cross-platform Web-vs-Desktop GPUI thresholds for `OtpInput` frames.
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
    page.assert_no_errors(&format!("otp-input-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_web_matches_desktop_golden(
        "otp_input",
        &format!("{label}-light"),
        &light,
        Some(desktop_crop),
        cross_platform_thresholds(),
    );

    page.set_theme("dark");
    page.assert_no_errors(&format!("otp-input-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
}

#[test]
fn otp_input_web_frames_match_desktop_golden_light_and_switch_dark() {
    let config = VisualCaptureConfig::default().with_viewport(1141, 1000);
    with_web_session(config, |page| {
        page.open_component_route("otp-input", "OtpInput");
        verify_frame_light_and_dark(
            page,
            "#otp-input-default-frame",
            "default-frame",
            VisualCrop::new(271, 247, 854, 66),
        );
        verify_frame_light_and_dark(
            page,
            "#otp-input-grouping-frame",
            "grouping-frame",
            VisualCrop::new(271, 408, 854, 114),
        );
        verify_frame_light_and_dark(
            page,
            "#otp-input-custom-frame",
            "custom-frame",
            VisualCrop::new(271, 617, 854, 89),
        );
        verify_frame_light_and_dark(
            page,
            "#otp-input-disabled-frame",
            "disabled-frame",
            VisualCrop::new(271, 801, 854, 66),
        );
    });
}

#[test]
fn otp_input_web_cell_geometry_and_theme_borders() {
    let config = VisualCaptureConfig::default().with_viewport(1141, 1000);
    with_web_session(config, |page| {
        page.open_component_route("otp-input", "OtpInput");
        page.set_theme("light");

        let light_border = page
            .eval(
                "getComputedStyle(document.getElementById('otp-input-default-frame')).borderTopColor",
            )
            .as_str()
            .unwrap_or_default()
            .to_owned();

        let geometry = page.eval(
            "(() => { \
                const ids = [ \
                    'otp-input-code-cell-1', 'otp-input-code-cell-2', 'otp-input-code-cell-3', \
                    'otp-input-code-cell-4', 'otp-input-code-cell-5', 'otp-input-code-cell-6' \
                ]; \
                const rects = ids.map((id) => document.getElementById(id)?.getBoundingClientRect() ?? null); \
                const allVisible = rects.every((r) => r && r.width > 0 && r.height > 0); \
                const ordered = allVisible && rects.every((r, i) => i === 0 || r.left >= rects[i - 1].left); \
                const gapBetweenGroups = allVisible ? (rects[3].left - rects[2].right) : 0; \
                const gapWithinGroup = allVisible ? (rects[1].left - rects[0].right) : 0; \
                const grouped = allVisible && gapBetweenGroups > gapWithinGroup; \
                const custom = document.getElementById('otp-input-custom-cell-1')?.getBoundingClientRect(); \
                const customOk = Boolean(custom && Math.abs(custom.width - 55) <= 2 && Math.abs(custom.height - 55) <= 2); \
                return { \
                    ok: allVisible && ordered && grouped && customOk, \
                    allVisible, \
                    ordered, \
                    grouped, \
                    customOk, \
                }; \
            })()",
        );
        assert_eq!(
            geometry.get("ok").and_then(serde_json::Value::as_bool),
            Some(true),
            "OtpInput cells must render horizontally with distinct group spacing and 55px custom cells on Web: {geometry}"
        );

        page.set_theme("dark");
        let dark_border = page
            .eval(
                "getComputedStyle(document.getElementById('otp-input-default-frame')).borderTopColor",
            )
            .as_str()
            .unwrap_or_default()
            .to_owned();
        assert_ne!(
            light_border, dark_border,
            "OtpInput frame border color must switch between Light and Dark themes"
        );
    });
}
