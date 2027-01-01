//! Web visual acceptance tests for the `Progress` component.
//!
//! Compares Light theme gallery sections against the audited Desktop Graphical
//! Processing Unit Interface (GPUI) golden at
//! `tests/visuals/progress/desktop_gpui/references/light.png` and verifies Dark
//! theme rendering and card contrast on `/components/progress`.

use foundation_ui_native::inspect::visual::{VisualCaptureConfig, VisualCrop, VisualThresholds};

use crate::harness::web::{assert_web_matches_desktop_golden, with_web_session, WebVisualPage};

const UPLOAD_GOLDEN_CROP: VisualCrop = VisualCrop::new(271, 239, 854, 145);
const CIRCULAR_GOLDEN_CROP: VisualCrop = VisualCrop::new(271, 471, 854, 146);

fn assert_section_matches_golden_and_dark_differs(
    page: &WebVisualPage<'_>,
    selector: &str,
    label: &str,
    golden_crop: VisualCrop,
    thresholds: VisualThresholds,
) -> (Vec<u8>, Vec<u8>) {
    page.set_theme("light");
    page.assert_no_errors(&format!("progress-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_web_matches_desktop_golden(
        "progress",
        &format!("{label}-light"),
        &light,
        Some(golden_crop),
        thresholds,
    );

    page.set_theme("dark");
    page.assert_no_errors(&format!("progress-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert!(!dark.is_empty(), "{label} dark capture must not be empty");
    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
    (light, dark)
}

/// Cross-platform Web-vs-Desktop GPUI thresholds accounting for Chromium font
/// rasterization and the toned Light gallery frame background.
fn cross_platform_thresholds() -> VisualThresholds {
    VisualThresholds::default()
        .with_min_ssim(0.72)
        .with_max_diff_pct(85.0)
        .with_max_height_mismatch_ratio(0.25)
}

#[test]
fn progress_web_gallery_sections_light_and_dark() {
    let config = VisualCaptureConfig::default();
    let thresholds = cross_platform_thresholds();
    with_web_session(config, |page| {
        page.open_component_route("progress", "Progress");
        assert_section_matches_golden_and_dark_differs(
            page,
            "#progress-frame-upload",
            "upload",
            UPLOAD_GOLDEN_CROP,
            thresholds,
        );
        assert_section_matches_golden_and_dark_differs(
            page,
            "#progress-frame-circular",
            "circular",
            CIRCULAR_GOLDEN_CROP,
            thresholds,
        );
    });
}

#[test]
fn progress_web_linear_and_circular_cards_render_distinctly() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_component_route("progress", "Progress");
        page.set_theme("light");
        page.assert_no_errors("progress-web-cards-light");

        let upload = page
            .capture_element("#progress-upload-card")
            .expect("Capture upload progress card");
        let circular = page
            .capture_element("#progress-circular-card")
            .expect("Capture circular progress card");

        assert!(!upload.is_empty(), "upload card capture must not be empty");
        assert!(
            !circular.is_empty(),
            "circular card capture must not be empty"
        );
        assert_ne!(
            upload, circular,
            "Linear upload card and circular progress card must render distinctly"
        );
    });
}
