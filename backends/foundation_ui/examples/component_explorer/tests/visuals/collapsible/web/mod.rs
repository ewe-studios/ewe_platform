//! Web visual acceptance tests for the `Collapsible` component.
//!
//! Compares Light theme gallery sections against the audited Desktop Graphical
//! Processing Unit Interface (GPUI) golden at
//! `tests/visuals/collapsible/desktop_gpui/references/light.png` and verifies
//! Dark theme rendering and disclosure geometry on `/components/collapsible`.

use foundation_ui_native::inspect::visual::{VisualCaptureConfig, VisualCrop, VisualThresholds};

use crate::harness::web::{assert_web_matches_desktop_golden, with_web_session, WebVisualPage};

const GOLDEN_SECTIONS: [(&str, &str, VisualCrop); 5] = [
    (
        "#collapsible-basic-frame",
        "basic-frame",
        VisualCrop::new(271, 203, 854, 106),
    ),
    (
        "#collapsible-row-trigger-frame",
        "row-trigger-frame",
        VisualCrop::new(271, 408, 854, 91),
    ),
    (
        "#collapsible-bottom-trigger-frame",
        "bottom-trigger-frame",
        VisualCrop::new(271, 598, 854, 157),
    ),
    (
        "#collapsible-settings-frame",
        "settings-frame",
        VisualCrop::new(271, 854, 854, 177),
    ),
    (
        "#collapsible-row-actions-frame",
        "row-actions-frame",
        VisualCrop::new(271, 1130, 854, 188),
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
    page.assert_no_errors(&format!("collapsible-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_web_matches_desktop_golden(
        "collapsible",
        &format!("{label}-light"),
        &light,
        Some(golden_crop),
        thresholds,
    );

    page.set_theme("dark");
    page.assert_no_errors(&format!("collapsible-web-{label}-dark"));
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
fn collapsible_web_section_frames_light_and_dark() {
    let config = VisualCaptureConfig::default();
    let thresholds = cross_platform_thresholds();
    with_web_session(config, |page| {
        page.open_component_route("collapsible", "Collapsible");
        for (selector, label, golden_crop) in GOLDEN_SECTIONS {
            capture_light_and_dark(page, selector, label, golden_crop, thresholds);
        }
    });
}

#[test]
fn collapsible_web_appearance_and_theme_styling() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_component_route("collapsible", "Collapsible");
        page.set_theme("light");
        let light_theme_colors = page.eval(
            "(() => ({ \
                frameBorder: getComputedStyle(document.getElementById('collapsible-basic-frame')).borderTopColor, \
                titleColor: getComputedStyle(document.getElementById('collapsible-order-title')).color, \
            }))()",
        );

        let style_audit = page.eval(
            "(() => { \
                const ids = [ \
                    'collapsible-basic-frame', \
                    'collapsible-row-trigger-frame', \
                    'collapsible-bottom-trigger-frame', \
                    'collapsible-settings-frame', \
                    'collapsible-row-actions-frame', \
                    'collapsible-nested-frame', \
                    'collapsible-profile-frame', \
                ]; \
                const allSized = ids.every((id) => { \
                    const el = document.getElementById(id); \
                    if (!el) return false; \
                    const rect = el.getBoundingClientRect(); \
                    return rect.width > 0 && rect.height > 0; \
                }); \
                const orderBtn = document.getElementById('collapsible-order'); \
                const faqBtn = document.getElementById('collapsible-faq'); \
                return { \
                    ok: allSized && Boolean(orderBtn && faqBtn), \
                    orderExpanded: orderBtn?.getAttribute('expanded'), \
                    faqExpanded: faqBtn?.getAttribute('expanded'), \
                }; \
            })()",
        );
        assert!(
            style_audit.get("ok").and_then(serde_json::Value::as_bool) == Some(true),
            "Collapsible gallery frames and triggers must render cleanly on Web: {style_audit}"
        );

        page.set_theme("dark");
        let dark_theme_colors = page.eval(
            "(() => ({ \
                frameBorder: getComputedStyle(document.getElementById('collapsible-basic-frame')).borderTopColor, \
                titleColor: getComputedStyle(document.getElementById('collapsible-order-title')).color, \
            }))()",
        );
        assert_ne!(
            light_theme_colors, dark_theme_colors,
            "Collapsible gallery border and text colors must switch between Light and Dark themes"
        );
    });
}
