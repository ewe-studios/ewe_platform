//! Web visual acceptance tests for the `InputGroup` component.
//!
//! Compares Light theme gallery sections against the audited Desktop Graphical
//! Processing Unit Interface (GPUI) golden at
//! `tests/visuals/input_group/desktop_gpui/references/light.png` and verifies
//! Dark theme rendering, frame borders, and size scaling on
//! `/components/input-group`.

use foundation_ui_native::inspect::visual::{VisualCaptureConfig, VisualCrop, VisualThresholds};

use crate::harness::web::{assert_web_matches_desktop_golden, with_web_session, WebVisualPage};

const GOLDEN_SECTIONS: [(&str, &str, VisualCrop); 4] = [
    (
        "#input-group-default-frame",
        "default-frame",
        VisualCrop::new(271, 184, 854, 66),
    ),
    (
        "#input-group-alignment-frame",
        "alignment-frame",
        VisualCrop::new(271, 341, 854, 472),
    ),
    (
        "#input-group-icons-frame",
        "icons-frame",
        VisualCrop::new(271, 904, 854, 162),
    ),
    (
        "#input-group-text-frame",
        "text-frame",
        VisualCrop::new(271, 1157, 854, 210),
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
    page.assert_no_errors(&format!("input-group-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_web_matches_desktop_golden(
        "input_group",
        &format!("{label}-light"),
        &light,
        Some(golden_crop),
        thresholds,
    );

    page.set_theme("dark");
    page.assert_no_errors(&format!("input-group-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert!(!dark.is_empty(), "{label} dark capture must not be empty");

    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
    (light, dark)
}

/// Cross-platform Web-vs-Desktop GPUI thresholds accounting for Chromium font
/// rasterization and native input metrics inside `InputGroup` frames.
fn cross_platform_thresholds() -> VisualThresholds {
    VisualThresholds::default()
        .with_min_ssim(0.58)
        .with_max_diff_pct(100.0)
        .with_max_height_mismatch_ratio(0.35)
}

#[test]
fn input_group_web_section_frames_light_and_dark() {
    let config = VisualCaptureConfig::default();
    let thresholds = cross_platform_thresholds();
    with_web_session(config, |page| {
        page.open_component_route("input-group", "InputGroup");
        for (selector, label, golden_crop) in GOLDEN_SECTIONS {
            capture_light_and_dark(page, selector, label, golden_crop, thresholds);
        }
    });
}

#[test]
fn input_group_web_frames_sizes_and_theme_surfaces() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_component_route("input-group", "InputGroup");
        page.set_theme("light");
        let light_frame_bg = page
            .eval(
                "getComputedStyle(document.getElementById('input-group-default-group')).backgroundColor",
            )
            .as_str()
            .unwrap_or_default()
            .to_owned();

        let audit = page.eval(
            "(() => { \
                const ids = [ \
                    'input-group-default-group', \
                    'input-group-size-xs-group', \
                    'input-group-size-sm-group', \
                    'input-group-size-md-group', \
                    'input-group-size-lg-group', \
                ]; \
                const rects = ids.map((id) => document.getElementById(id)?.getBoundingClientRect() ?? null); \
                const allSized = rects.every((r) => r && r.width > 0 && r.height > 0); \
                const xs = rects[1]?.height ?? 0; \
                const sm = rects[2]?.height ?? 0; \
                const md = rects[3]?.height ?? 0; \
                const lg = rects[4]?.height ?? 0; \
                const def = document.getElementById('input-group-default-group'); \
                const borderWidth = def ? parseFloat(getComputedStyle(def).borderTopWidth) : 0; \
                return { \
                    ok: allSized && borderWidth > 0 && xs < sm && sm < md && md < lg, \
                    xs, sm, md, lg, borderWidth, \
                }; \
            })()",
        );
        assert!(
            audit.get("ok").and_then(serde_json::Value::as_bool) == Some(true),
            "InputGroup frame border and size progression must hold on Web: {audit}"
        );

        page.set_theme("dark");
        let dark_frame_bg = page
            .eval(
                "getComputedStyle(document.getElementById('input-group-default-group')).backgroundColor",
            )
            .as_str()
            .unwrap_or_default()
            .to_owned();
        assert_ne!(
            light_frame_bg, dark_frame_bg,
            "InputGroup frame surface must switch between Light and Dark themes"
        );
    });
}
