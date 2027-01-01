//! Web visual acceptance tests for the `Skeleton` component.
//!
//! Compares Light theme gallery sections against the audited Desktop Graphical
//! Processing Unit Interface (GPUI) golden at
//! `tests/visuals/skeleton/desktop_gpui/references/light.png` and verifies Dark
//! theme rendering and placeholder geometry on `/components/skeleton`.

use foundation_ui_native::inspect::visual::{VisualCaptureConfig, VisualCrop, VisualThresholds};

use crate::harness::web::{assert_web_matches_desktop_golden, with_web_session, WebVisualPage};

const TEXT_FRAME_GOLDEN_CROP: VisualCrop = VisualCrop::new(271, 200, 854, 88);
const CARD_FRAME_GOLDEN_CROP: VisualCrop = VisualCrop::new(271, 382, 854, 266);

fn capture_light_and_dark(
    page: &WebVisualPage<'_>,
    selector: &str,
    label: &str,
    golden_crop: VisualCrop,
    thresholds: VisualThresholds,
) -> (Vec<u8>, Vec<u8>) {
    page.set_theme("light");
    page.assert_no_errors(&format!("skeleton-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_web_matches_desktop_golden(
        "skeleton",
        &format!("{label}-light"),
        &light,
        Some(golden_crop),
        thresholds,
    );

    page.set_theme("dark");
    page.assert_no_errors(&format!("skeleton-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert!(!dark.is_empty(), "{label} dark capture must not be empty");

    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
    (light, dark)
}

/// Cross-platform Web-vs-Desktop GPUI thresholds accounting for Chromium
/// rendering and the toned Light gallery surface.
fn cross_platform_thresholds() -> VisualThresholds {
    VisualThresholds::default()
        .with_min_ssim(0.85)
        .with_max_diff_pct(15.0)
        .with_max_height_mismatch_ratio(0.25)
}

#[test]
fn skeleton_web_text_and_card_frames_light_and_dark() {
    let config = VisualCaptureConfig::default();
    let thresholds = cross_platform_thresholds();
    with_web_session(config, |page| {
        page.open_component_route("skeleton", "Skeleton");
        capture_light_and_dark(
            page,
            "#skeleton-text-frame",
            "text-frame",
            TEXT_FRAME_GOLDEN_CROP,
            thresholds,
        );
        capture_light_and_dark(
            page,
            "#skeleton-card-frame",
            "card-frame",
            CARD_FRAME_GOLDEN_CROP,
            thresholds,
        );
    });
}

#[test]
fn skeleton_web_placeholder_surface_and_geometry_styling() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_component_route("skeleton", "Skeleton");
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
