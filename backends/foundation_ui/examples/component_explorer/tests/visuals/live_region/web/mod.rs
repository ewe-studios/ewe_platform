//! Web visual acceptance tests for the `LiveRegion` component.
//!
//! Compares Light theme `LiveRegion` frames directly against their audited
//! Desktop Graphical Processing Unit Interface (GPUI) golden crops at
//! `tests/visuals/live_region/desktop_gpui/references/light.png` and verifies
//! Dark theme rendering, active polite/assertive updates, and theme contrast on
//! `/components/live-region`.

use std::{env, fs, path::PathBuf};

use foundation_ui_native::inspect::visual::{VisualCaptureConfig, VisualCrop, VisualThresholds};

use crate::harness::web::{assert_web_matches_desktop_golden, with_web_session, WebVisualPage};

const GOLDEN_FRAMES: [(&str, &str, VisualCrop); 2] = [
    (
        "#live-region-polite-frame",
        "polite-frame",
        VisualCrop::new(271, 203, 854, 66),
    ),
    (
        "#live-region-assertive-frame",
        "assertive-frame",
        VisualCrop::new(271, 368, 854, 66),
    ),
];

fn save_critic_artifact(file_name: &str, png_bytes: &[u8]) {
    let Some(dir) = env::var_os("EWE_LAYOUT_LIVE_CRITIC_DIR").filter(|value| !value.is_empty())
    else {
        return;
    };
    let dir = PathBuf::from(dir);
    fs::create_dir_all(&dir).expect("Create EWE_LAYOUT_LIVE_CRITIC_DIR directory");
    fs::write(dir.join(file_name), png_bytes).expect("Write LiveRegion critic PNG");
}

fn capture_light_and_dark(
    page: &WebVisualPage<'_>,
    selector: &str,
    label: &str,
    golden_crop: VisualCrop,
    thresholds: VisualThresholds,
) -> (Vec<u8>, Vec<u8>) {
    page.set_theme("light");
    page.assert_no_errors(&format!("live-region-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_web_matches_desktop_golden(
        "live_region",
        &format!("{label}-light"),
        &light,
        Some(golden_crop),
        thresholds,
    );

    page.set_theme("dark");
    page.assert_no_errors(&format!("live-region-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert!(!dark.is_empty(), "{label} dark capture must not be empty");

    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
    (light, dark)
}

fn cross_platform_thresholds() -> VisualThresholds {
    VisualThresholds::default()
        .with_min_ssim(0.75)
        .with_max_diff_pct(15.0)
        .with_max_height_mismatch_ratio(0.15)
}

#[test]
fn live_region_web_all_section_frames_light_and_dark() {
    let config = VisualCaptureConfig::default().with_viewport(1141, 1000);
    let thresholds = cross_platform_thresholds();
    with_web_session(config, |page| {
        page.open_component_route("live-region", "LiveRegion");
        page.set_theme("light");
        save_critic_artifact("live-region-light.png", &page.capture_png_bytes());
        page.set_theme("dark");
        save_critic_artifact("live-region-dark.png", &page.capture_png_bytes());

        for (selector, label, golden_crop) in GOLDEN_FRAMES {
            capture_light_and_dark(page, selector, label, golden_crop, thresholds);
        }
    });
}

#[test]
fn live_region_web_active_announcements_render_in_light_and_dark() {
    let config = VisualCaptureConfig::default().with_viewport(1141, 1000);
    with_web_session(config, |page| {
        page.open_component_route("live-region", "LiveRegion");
        page.set_theme("light");
        let initial_assertive = page
            .capture_element("#live-region-assertive-frame")
            .expect("Capture initial Light assertive frame");

        page.click_id("live-region-save");
        page.wait_for_text("live-region-save-status", "Saved 1 time");
        page.click_id("live-region-fail");
        page.wait_for_text("live-region-error-status", "Could not save: disk full");
        page.assert_no_errors("live-region-web-active-light");
        save_critic_artifact("live-region-active-light.png", &page.capture_png_bytes());

        let active_light = page
            .capture_element("#live-region-assertive-frame")
            .expect("Capture active Light assertive frame");
        assert_ne!(
            initial_assertive, active_light,
            "Active assertive error message must change frame rendering"
        );

        page.set_theme("dark");
        page.assert_no_errors("live-region-web-active-dark");
        save_critic_artifact("live-region-active-dark.png", &page.capture_png_bytes());
        let active_dark = page
            .capture_element("#live-region-assertive-frame")
            .expect("Capture active Dark assertive frame");
        assert_ne!(
            active_light, active_dark,
            "Light and Dark active assertive frames must differ"
        );
    });
}

#[test]
fn live_region_web_surface_and_text_theme_contrast() {
    let config = VisualCaptureConfig::default().with_viewport(1141, 1000);
    with_web_session(config, |page| {
        page.open_component_route("live-region", "LiveRegion");
        page.click_id("live-region-fail");
        page.wait_for_text("live-region-error-status", "Could not save: disk full");
        page.set_theme("light");

        let light_btn_bg = page
            .eval("getComputedStyle(document.getElementById('live-region-save')).backgroundColor")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let light_status_color = page
            .eval("getComputedStyle(document.getElementById('live-region-save-status')).color")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let light_error_color = page
            .eval("getComputedStyle(document.getElementById('live-region-error-status')).color")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let light_frame_border = page
            .eval(
                "getComputedStyle(document.getElementById('live-region-polite-frame')).borderColor",
            )
            .as_str()
            .unwrap_or_default()
            .to_owned();

        assert_eq!(
            light_error_color, "rgb(220, 38, 38)",
            "Light Mode assertive error must use red semantic color"
        );

        page.set_theme("dark");
        let dark_btn_bg = page
            .eval("getComputedStyle(document.getElementById('live-region-save')).backgroundColor")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let dark_status_color = page
            .eval("getComputedStyle(document.getElementById('live-region-save-status')).color")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let dark_error_color = page
            .eval("getComputedStyle(document.getElementById('live-region-error-status')).color")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let dark_frame_border = page
            .eval(
                "getComputedStyle(document.getElementById('live-region-polite-frame')).borderColor",
            )
            .as_str()
            .unwrap_or_default()
            .to_owned();

        assert_ne!(
            light_btn_bg, dark_btn_bg,
            "LiveRegion button background must switch between Light and Dark themes"
        );
        assert_ne!(
            light_status_color, dark_status_color,
            "LiveRegion polite status text must switch between Light and Dark themes"
        );
        assert_ne!(
            light_error_color, dark_error_color,
            "LiveRegion assertive error color must switch between Light and Dark themes"
        );
        assert_eq!(
            dark_error_color, "rgb(248, 113, 113)",
            "Dark Mode assertive error must use high-contrast red semantic color"
        );
        assert_ne!(
            light_frame_border, dark_frame_border,
            "LiveRegion frame border must switch between Light and Dark themes"
        );
    });
}
