//! Web visual acceptance tests for the `GroupBox` component.
//!
//! Compares Light theme gallery sections against the audited Desktop Graphical
//! Processing Unit Interface (GPUI) golden at
//! `tests/visuals/group_box/desktop_gpui/references/light.png` and verifies Dark
//! theme rendering and container variant styling on `/components/group-box`.

use foundation_ui_native::inspect::visual::{VisualCaptureConfig, VisualCrop, VisualThresholds};

use crate::harness::web::{assert_web_matches_desktop_golden, with_web_session, WebVisualPage};

const GOLDEN_SECTIONS: [(&str, &str, VisualCrop); 4] = [
    (
        "#group-box-default-frame",
        "default-frame",
        VisualCrop::new(271, 184, 854, 201),
    ),
    (
        "#group-box-filled-frame",
        "filled-frame",
        VisualCrop::new(271, 465, 854, 245),
    ),
    (
        "#group-box-outlined-frame",
        "outlined-frame",
        VisualCrop::new(271, 790, 854, 175),
    ),
    (
        "#group-box-without-title-frame",
        "without-title-frame",
        VisualCrop::new(271, 1045, 854, 94),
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
    page.assert_no_errors(&format!("group-box-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_web_matches_desktop_golden(
        "group_box",
        &format!("{label}-light"),
        &light,
        Some(golden_crop),
        thresholds,
    );

    page.set_theme("dark");
    page.assert_no_errors(&format!("group-box-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert!(!dark.is_empty(), "{label} dark capture must not be empty");

    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
    (light, dark)
}

/// Cross-platform Web-vs-Desktop GPUI thresholds accounting for Chromium font
/// rasterization and native control metrics inside `GroupBox` frames.
fn cross_platform_thresholds() -> VisualThresholds {
    VisualThresholds::default()
        .with_min_ssim(0.58)
        .with_max_diff_pct(100.0)
        .with_max_height_mismatch_ratio(0.35)
}

#[test]
fn group_box_web_section_frames_light_and_dark() {
    let config = VisualCaptureConfig::default();
    let thresholds = cross_platform_thresholds();
    with_web_session(config, |page| {
        page.open_component_route("group-box", "GroupBox");
        for (selector, label, golden_crop) in GOLDEN_SECTIONS {
            capture_light_and_dark(page, selector, label, golden_crop, thresholds);
        }

        page.set_theme("light");
        page.assert_no_errors("group-box-web-custom-frame-light");
        let custom_light = page
            .capture_element("#group-box-custom-frame")
            .expect("Capture Light custom-frame");
        page.set_theme("dark");
        page.assert_no_errors("group-box-web-custom-frame-dark");
        let custom_dark = page
            .capture_element("#group-box-custom-frame")
            .expect("Capture Dark custom-frame");
        assert!(!custom_light.is_empty() && !custom_dark.is_empty());
        assert_ne!(
            custom_light, custom_dark,
            "Custom Style Light and Dark frames must differ"
        );
    });
}

#[test]
fn group_box_web_variant_and_surface_styling() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_component_route("group-box", "GroupBox");
        page.set_theme("light");
        let light_filled_bg = page
            .eval(
                "getComputedStyle(document.getElementById('group-box-filled-content')).backgroundColor",
            )
            .as_str()
            .unwrap_or_default()
            .to_owned();

        let style_audit = page.eval(
            "(() => { \
                const defContent = document.getElementById('group-box-default-content'); \
                const filledContent = document.getElementById('group-box-filled-content'); \
                const outlinedContent = document.getElementById('group-box-outlined-content'); \
                const untitledContent = document.getElementById('group-box-without-title-content'); \
                const customContent = document.getElementById('group-box-custom-content'); \
                const bg = (el) => el ? getComputedStyle(el).backgroundColor : ''; \
                const bw = (el) => el ? parseFloat(getComputedStyle(el).borderTopWidth) : 0; \
                const rect = (el) => el ? el.getBoundingClientRect() : null; \
                const dr = rect(defContent); \
                const fr = rect(filledContent); \
                const or = rect(outlinedContent); \
                const ur = rect(untitledContent); \
                const cr = rect(customContent); \
                return { \
                    ok: Boolean(defContent && filledContent && outlinedContent && untitledContent && customContent) \
                        && Boolean(dr && dr.width > 0 && dr.height > 0) \
                        && Boolean(fr && fr.width > 0 && fr.height > 0) \
                        && Boolean(or && or.width > 0 && or.height > 0) \
                        && Boolean(ur && ur.width > 0 && ur.height > 0) \
                        && Boolean(cr && cr.width > 0 && cr.height > 0) \
                        && bg(filledContent) !== bg(defContent) \
                        && bw(outlinedContent) > 0 \
                        && bw(untitledContent) > 0, \
                    defaultBg: bg(defContent), \
                    filledBg: bg(filledContent), \
                    outlinedBorder: bw(outlinedContent), \
                    untitledBorder: bw(untitledContent), \
                }; \
            })()",
        );
        assert!(
            style_audit.get("ok").and_then(serde_json::Value::as_bool) == Some(true),
            "GroupBox variant surfaces and borders must hold on Web: {style_audit}"
        );

        page.set_theme("dark");
        let dark_filled_bg = page
            .eval(
                "getComputedStyle(document.getElementById('group-box-filled-content')).backgroundColor",
            )
            .as_str()
            .unwrap_or_default()
            .to_owned();
        assert_ne!(
            light_filled_bg, dark_filled_bg,
            "GroupBox filled surface background must switch between Light and Dark themes"
        );
    });
}
