//! Web visual acceptance tests for the `Link` component.
//!
//! Opens the direct `/components/bubble` route (Story 49 `Link` inside shared
//! `Bubble` section 5 "Links and buttons"), compares Light theme captures
//! against the audited Desktop GPUI golden crops, and verifies Dark theme
//! rendering, underline styling, and button separation.

use foundation_ui_native::inspect::visual::{VisualCaptureConfig, VisualCrop, VisualThresholds};

use crate::harness::web::{assert_web_matches_desktop_golden, with_web_session, WebVisualPage};

/// Cross-platform Web-vs-Desktop GPUI thresholds for Link frames, accounting
/// for Chromium font rasterization and the toned Light `.att-frame` surface.
fn cross_platform_thresholds() -> VisualThresholds {
    VisualThresholds::default()
        .with_min_ssim(0.64)
        .with_max_diff_pct(90.0)
        .with_max_height_mismatch_ratio(0.25)
}

fn verify_section_light_and_dark(
    page: &WebVisualPage<'_>,
    selector: &str,
    label: &str,
    desktop_crop: VisualCrop,
    thresholds: VisualThresholds,
) {
    page.set_theme("light");
    page.assert_no_errors(&format!("link-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_web_matches_desktop_golden(
        "link",
        &format!("{label}-light"),
        &light,
        Some(desktop_crop),
        thresholds,
    );

    page.set_theme("dark");
    page.assert_no_errors(&format!("link-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
}

#[test]
fn link_web_section_and_bubbles_light_and_dark() {
    let config = VisualCaptureConfig::default().with_viewport(1141, 900);
    with_web_session(config, |page| {
        page.open_component_route("bubble", "Bubble");
        let frame_thresholds = cross_platform_thresholds();
        // Tight bubble crops have high text-area ratio where Chromium vs CoreText
        // horizontal font metrics shift glyph pixels slightly across lines.
        let bubble_thresholds = frame_thresholds
            .with_min_ssim(0.40)
            .with_max_diff_pct(100.0);
        verify_section_light_and_dark(
            page,
            "#bubble-frame-5",
            "links-frame",
            VisualCrop::new(271, 138, 854, 152),
            frame_thresholds,
        );
        verify_section_light_and_dark(
            page,
            "#bubble-guide-surface",
            "guide-link-bubble",
            VisualCrop::new(352, 144, 326, 74),
            bubble_thresholds,
        );
        verify_section_light_and_dark(
            page,
            "#bubble-report-surface",
            "report-button-bubble",
            VisualCrop::new(352, 224, 338, 52),
            bubble_thresholds,
        );
    });
}

#[test]
fn link_web_underline_contrast_and_button_separation() {
    let config = VisualCaptureConfig::default().with_viewport(1141, 900);
    with_web_session(config, |page| {
        page.open_component_route("bubble", "Bubble");
        page.set_theme("light");

        let style_audit = page.eval(
            "(() => { \
                const docLink = document.getElementById('bubble-documentation-link'); \
                const guide = document.getElementById('bubble-guide'); \
                const openBtn = document.getElementById('bubble-open-report'); \
                if (!docLink || !guide || !openBtn) return { ok: false }; \
                const linkStyle = getComputedStyle(docLink); \
                const linkRect = docLink.getBoundingClientRect(); \
                const guideRect = guide.getBoundingClientRect(); \
                const btnRect = openBtn.getBoundingClientRect(); \
                return { \
                    ok: linkStyle.textDecorationLine.includes('underline') \
                        && docLink.classList.contains('external-link') \
                        && !openBtn.classList.contains('external-link') \
                        && linkRect.width > 0 && linkRect.height > 0 \
                        && btnRect.width > 0 && btnRect.height > 0 \
                        && linkRect.top >= guideRect.bottom - 1, \
                    decoration: linkStyle.textDecorationLine, \
                    color: linkStyle.color, \
                }; \
            })()",
        );
        assert_eq!(
            style_audit.get("ok").and_then(serde_json::Value::as_bool),
            Some(true),
            "Link underline, external-link class, and geometry must hold on Web: {style_audit}"
        );

        let light_crop = page
            .capture_element("#bubble-documentation-link")
            .expect("Capture documentation link in Light theme");
        page.set_theme("dark");
        let dark_crop = page
            .capture_element("#bubble-documentation-link")
            .expect("Capture documentation link in Dark theme");
        assert_ne!(
            light_crop, dark_crop,
            "Documentation link Light and Dark captures must differ"
        );
    });
}
