//! Web visual acceptance tests for the `Separator` component.
//!
//! Compares Light theme gallery sections against the audited Desktop Graphical
//! Processing Unit Interface (GPUI) golden at
//! `tests/visuals/separator/desktop_gpui/references/light.png` and verifies
//! Dark theme rendering, rule stroke colors, and orientation geometry on
//! `/components/separator`.

use foundation_ui_native::inspect::visual::{VisualCaptureConfig, VisualCrop, VisualThresholds};

use crate::harness::web::{assert_web_matches_desktop_golden, with_web_session, WebVisualPage};

const GOLDEN_SECTIONS: [(&str, &str, VisualCrop); 3] = [
    (
        "#separator-horizontal-frame",
        "horizontal-frame",
        VisualCrop::new(271, 200, 854, 158),
    ),
    (
        "#separator-vertical-frame",
        "vertical-frame",
        VisualCrop::new(271, 451, 854, 140),
    ),
    (
        "#separator-context-frame",
        "context-frame",
        VisualCrop::new(271, 684, 854, 152),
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
    page.assert_no_errors(&format!("separator-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_web_matches_desktop_golden(
        "separator",
        &format!("{label}-light"),
        &light,
        Some(golden_crop),
        thresholds,
    );

    page.set_theme("dark");
    page.assert_no_errors(&format!("separator-web-{label}-dark"));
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
        .with_min_ssim(0.58)
        .with_max_diff_pct(100.0)
        .with_max_height_mismatch_ratio(0.25)
}

#[test]
fn separator_web_horizontal_vertical_and_context_frames_light_and_dark() {
    let config = VisualCaptureConfig::default();
    let thresholds = cross_platform_thresholds();
    with_web_session(config, |page| {
        page.open_component_route("separator", "Separator");
        for (selector, label, golden_crop) in GOLDEN_SECTIONS {
            capture_light_and_dark(page, selector, label, golden_crop, thresholds);
        }
    });
}

#[test]
fn separator_web_rule_stroke_color_and_geometry_styling() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_component_route("separator", "Separator");
        page.set_theme("light");
        let light_border = page
            .eval("getComputedStyle(document.getElementById('separator-h-solid')).borderColor")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let light_label = page
            .eval("getComputedStyle(document.getElementById('separator-h-label-label')).color")
            .as_str()
            .unwrap_or_default()
            .to_owned();

        let style_audit = page.eval(
            "(() => { \
                const hs = document.getElementById('separator-h-solid')?.getBoundingClientRect() ?? null; \
                const hd = document.getElementById('separator-h-dashed')?.getBoundingClientRect() ?? null; \
                const vs = document.getElementById('separator-v-solid')?.getBoundingClientRect() ?? null; \
                const vd = document.getElementById('separator-v-dashed')?.getBoundingClientRect() ?? null; \
                const ch = document.getElementById('separator-context-h')?.getBoundingClientRect() ?? null; \
                const cv1 = document.getElementById('separator-context-v1')?.getBoundingClientRect() ?? null; \
                return { \
                    ok: Boolean(hs && hd && vs && vd && ch && cv1) \
                        && hs.width >= 400 && hd.width >= 400 \
                        && Math.abs(vs.height - 100) <= 2 && Math.abs(vd.height - 100) <= 2 \
                        && ch.width >= 200 && cv1.height >= 14, \
                }; \
            })()",
        );
        assert!(
            style_audit.get("ok").and_then(serde_json::Value::as_bool) == Some(true),
            "Separator orientation and sizing must hold on Web: {style_audit}"
        );

        page.set_theme("dark");
        let dark_border = page
            .eval("getComputedStyle(document.getElementById('separator-h-solid')).borderColor")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let dark_label = page
            .eval("getComputedStyle(document.getElementById('separator-h-label-label')).color")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        assert_ne!(
            light_border, dark_border,
            "Separator rule border color must switch between Light and Dark themes"
        );
        assert_ne!(
            light_label, dark_label,
            "Separator label text color must switch between Light and Dark themes"
        );
    });
}
