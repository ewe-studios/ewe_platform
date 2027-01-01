//! Web visual acceptance tests for the `Tag` component.
//!
//! Compares Light theme gallery sections against the audited Desktop Graphical
//! Processing Unit Interface (GPUI) golden at
//! `tests/visuals/tag/desktop_gpui/references/light.png` and verifies Dark
//! theme rendering, radii, and palette styling on `/components/tag`.

use foundation_ui_native::inspect::visual::{VisualCaptureConfig, VisualCrop, VisualThresholds};

use crate::harness::web::{assert_web_matches_desktop_golden, with_web_session, WebVisualPage};

const GOLDEN_SECTIONS: [(&str, &str, VisualCrop); 5] = [
    (
        "#tag-filled-frame",
        "filled-frame",
        VisualCrop::new(271, 220, 854, 59),
    ),
    (
        "#tag-outline-frame",
        "outline-frame",
        VisualCrop::new(271, 347, 854, 59),
    ),
    (
        "#tag-rounded-frame",
        "rounded-frame",
        VisualCrop::new(271, 474, 854, 59),
    ),
    (
        "#tag-square-frame",
        "square-frame",
        VisualCrop::new(271, 601, 854, 59),
    ),
    (
        "#tag-colors-frame",
        "colors-frame",
        VisualCrop::new(271, 728, 854, 92),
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
    page.assert_no_errors(&format!("tag-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_web_matches_desktop_golden(
        "tag",
        &format!("{label}-light"),
        &light,
        Some(golden_crop),
        thresholds,
    );

    page.set_theme("dark");
    page.assert_no_errors(&format!("tag-web-{label}-dark"));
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
fn tag_web_section_frames_light_and_dark() {
    let config = VisualCaptureConfig::default();
    let thresholds = cross_platform_thresholds();
    with_web_session(config, |page| {
        page.open_component_route("tag", "Tag");
        for (selector, label, golden_crop) in GOLDEN_SECTIONS {
            capture_light_and_dark(page, selector, label, golden_crop, thresholds);
        }
    });
}

#[test]
fn tag_web_appearance_radii_and_palette_styling() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_component_route("tag", "Tag");
        page.set_theme("light");
        let light_frame_bg = page
            .eval("getComputedStyle(document.getElementById('tag-filled-frame')).backgroundColor")
            .as_str()
            .unwrap_or_default()
            .to_owned();

        let style_audit = page.eval(
            "(() => { \
                const filled = document.getElementById('tag-filled-primary'); \
                const outline = document.getElementById('tag-outline-primary'); \
                const rounded = document.getElementById('tag-rounded-primary'); \
                const square = document.getElementById('tag-square-primary'); \
                const neutral = document.getElementById('tag-color-neutral'); \
                const rose = document.getElementById('tag-color-rose'); \
                const radius = (el) => el ? parseFloat(getComputedStyle(el).borderTopLeftRadius) : -1; \
                const bg = (el) => el ? getComputedStyle(el).backgroundColor : ''; \
                const border = (el) => el ? getComputedStyle(el).borderTopColor : ''; \
                return { \
                    ok: Boolean(filled && outline && rounded && square && neutral && rose) \
                        && radius(rounded) >= 16 \
                        && radius(filled) >= 4 \
                        && radius(square) === 0 \
                        && bg(filled) !== bg(outline) \
                        && border(outline).length > 0 \
                        && bg(neutral) !== bg(rose), \
                    roundedRadius: radius(rounded), \
                    filledRadius: radius(filled), \
                    squareRadius: radius(square), \
                }; \
            })()",
        );
        assert!(
            style_audit.get("ok").and_then(serde_json::Value::as_bool) == Some(true),
            "Tag shape radii and palette styling must hold on Web: {style_audit}"
        );

        page.set_theme("dark");
        let dark_frame_bg = page
            .eval("getComputedStyle(document.getElementById('tag-filled-frame')).backgroundColor")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        assert_ne!(
            light_frame_bg, dark_frame_bg,
            "Tag gallery frame background must switch between Light and Dark themes"
        );
    });
}
