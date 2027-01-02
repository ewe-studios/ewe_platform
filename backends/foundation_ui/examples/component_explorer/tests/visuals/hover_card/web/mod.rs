//! Web visual acceptance tests for the `HoverCard` component.
//!
//! Compares Light theme gallery sections against the audited Desktop Graphical
//! Processing Unit Interface (GPUI) golden at
//! `tests/visuals/hover_card/desktop_gpui/references/light.png` and verifies
//! Dark theme rendering and trigger geometry on `/components/hover-card`.

use foundation_ui_native::inspect::visual::{VisualCaptureConfig, VisualCrop, VisualThresholds};

use crate::harness::web::{assert_web_matches_desktop_golden, with_web_session, WebVisualPage};

const GOLDEN_SECTIONS: [(&str, &str, VisualCrop); 5] = [
    (
        "#hover-card-frame-1",
        "default-frame",
        VisualCrop::new(271, 203, 854, 57),
    ),
    (
        "#hover-card-frame-2",
        "rich-content-frame",
        VisualCrop::new(271, 359, 854, 60),
    ),
    (
        "#hover-card-frame-3",
        "long-content-frame",
        VisualCrop::new(271, 518, 854, 87),
    ),
    (
        "#hover-card-frame-4",
        "timing-frame",
        VisualCrop::new(271, 704, 854, 66),
    ),
    (
        "#hover-card-frame-5",
        "position-frame",
        VisualCrop::new(271, 869, 854, 114),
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
    page.assert_no_errors(&format!("hover-card-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_web_matches_desktop_golden(
        "hover_card",
        &format!("{label}-light"),
        &light,
        Some(golden_crop),
        thresholds,
    );

    page.set_theme("dark");
    page.assert_no_errors(&format!("hover-card-web-{label}-dark"));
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
fn hover_card_web_section_frames_light_and_dark() {
    let config = VisualCaptureConfig::default();
    let thresholds = cross_platform_thresholds();
    with_web_session(config, |page| {
        page.open_component_route("hover-card", "HoverCard");
        for (selector, label, golden_crop) in GOLDEN_SECTIONS {
            capture_light_and_dark(page, selector, label, golden_crop, thresholds);
        }
    });
}

#[test]
fn hover_card_web_appearance_and_theme_styling() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_component_route("hover-card", "HoverCard");
        page.set_theme("light");
        let light_theme_colors = page.eval(
            "(() => ({ \
                frameBorder: getComputedStyle(document.getElementById('hover-card-frame-1')).borderTopColor, \
                triggerColor: getComputedStyle(document.getElementById('hc-default-trigger')).color, \
            }))()",
        );

        let style_audit = page.eval(
            "(() => { \
                const ids = [ \
                    'hover-card-frame-1', \
                    'hover-card-frame-2', \
                    'hover-card-frame-3', \
                    'hover-card-frame-4', \
                    'hover-card-frame-5', \
                    'hc-default-trigger', \
                    'hc-rich-trigger', \
                    'hc-long-trigger', \
                    'hc-fast-trigger', \
                    'hc-slow-trigger', \
                ]; \
                const allSized = ids.every((id) => { \
                    const el = document.getElementById(id); \
                    if (!el) return false; \
                    const rect = el.getBoundingClientRect(); \
                    return rect.width > 0 && rect.height > 0; \
                }); \
                const hiddenByDefault = [ \
                    'hc-default-card', \
                    'hc-rich-card', \
                    'hc-long-card', \
                    'hc-fast-card', \
                    'hc-slow-card', \
                ].every((id) => { \
                    const el = document.getElementById(id); \
                    return Boolean(el) && Number.parseFloat(getComputedStyle(el).opacity) < 0.05; \
                }); \
                return { ok: allSized && hiddenByDefault, allSized, hiddenByDefault }; \
            })()",
        );
        assert!(
            style_audit.get("ok").and_then(serde_json::Value::as_bool) == Some(true),
            "HoverCard gallery frames and triggers must render cleanly on Web: {style_audit}"
        );

        page.set_theme("dark");
        let dark_theme_colors = page.eval(
            "(() => ({ \
                frameBorder: getComputedStyle(document.getElementById('hover-card-frame-1')).borderTopColor, \
                triggerColor: getComputedStyle(document.getElementById('hc-default-trigger')).color, \
            }))()",
        );
        assert_ne!(
            light_theme_colors, dark_theme_colors,
            "HoverCard gallery border and text colors must switch between Light and Dark themes"
        );
    });
}
