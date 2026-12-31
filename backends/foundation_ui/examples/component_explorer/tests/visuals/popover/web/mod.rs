//! Web visual acceptance tests for the `Popover` component.
//!
//! Compares visible Light theme gallery sections and the default open popover
//! against the audited Desktop Graphical Processing Unit Interface (GPUI)
//! golden at `tests/visuals/popover/desktop_gpui/references/light.png` and
//! verifies Dark theme rendering and interactive popover variants on
//! `/components/popover`.

use foundation_ui_native::inspect::visual::{VisualCaptureConfig, VisualCrop, VisualThresholds};

use crate::harness::web::{assert_web_matches_desktop_golden, with_web_session, WebVisualPage};

const SECTION_FRAMES: [(&str, &str, Option<VisualCrop>); 8] = [
    (
        "#popover-frame-default",
        "default",
        Some(VisualCrop::new(271, 203, 854, 66)),
    ),
    (
        "#popover-frame-form",
        "form",
        Some(VisualCrop::new(271, 368, 854, 66)),
    ),
    (
        "#popover-frame-list",
        "list",
        Some(VisualCrop::new(271, 533, 854, 66)),
    ),
    (
        "#popover-frame-right",
        "right",
        Some(VisualCrop::new(271, 698, 854, 66)),
    ),
    (
        "#popover-frame-style",
        "style",
        Some(VisualCrop::new(271, 863, 854, 66)),
    ),
    (
        "#popover-frame-async",
        "async",
        Some(VisualCrop::new(271, 1028, 854, 66)),
    ),
    (
        "#popover-frame-boundary",
        "boundary",
        Some(VisualCrop::new(271, 1193, 854, 177)),
    ),
    ("#popover-frame-anchor", "anchor", None),
];

const DEFAULT_OPEN_POPOVER_CROP: VisualCrop = VisualCrop::new(685, 254, 412, 60);

fn capture_light_and_dark(
    page: &WebVisualPage<'_>,
    selector: &str,
    label: &str,
    golden_crop: Option<VisualCrop>,
    thresholds: VisualThresholds,
) -> (Vec<u8>, Vec<u8>) {
    page.set_theme("light");
    page.assert_no_errors(&format!("popover-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert!(!light.is_empty(), "{label} light capture must not be empty");
    if let Some(crop) = golden_crop {
        assert_web_matches_desktop_golden(
            "popover",
            &format!("{label}-light"),
            &light,
            Some(crop),
            thresholds,
        );
    }

    page.set_theme("dark");
    page.assert_no_errors(&format!("popover-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert!(!dark.is_empty(), "{label} dark capture must not be empty");

    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
    (light, dark)
}

/// Cross-platform Web-vs-Desktop GPUI thresholds for Popover section frames,
/// accounting for Chromium font rasterization and the toned Light gallery frame.
fn section_thresholds() -> VisualThresholds {
    VisualThresholds::default()
        .with_min_ssim(0.72)
        .with_max_diff_pct(100.0)
        .with_max_height_mismatch_ratio(0.25)
}

/// Cross-platform Web-vs-Desktop GPUI thresholds for the tight single-line
/// default-open popover surface.
fn popover_surface_thresholds() -> VisualThresholds {
    VisualThresholds::default()
        .with_min_ssim(0.42)
        .with_max_diff_pct(30.0)
        .with_max_height_mismatch_ratio(0.25)
}

#[test]
fn popover_web_sections_light_and_dark() {
    let config = VisualCaptureConfig::default();
    let thresholds = section_thresholds();
    with_web_session(config, |page| {
        page.open_component_route("popover", "Popover");
        // Dismiss the default open popover before capturing section frames.
        page.press_key("body", "Escape");
        page.wait_for_condition(
            "default popover closed",
            "!document.getElementById('popover-form')",
        );
        page.settle_reactive();

        for (selector, slug, golden_crop) in SECTION_FRAMES {
            capture_light_and_dark(page, selector, slug, golden_crop, thresholds);
        }
    });
}

#[test]
fn popover_web_interactive_popovers_and_arrows() {
    let config = VisualCaptureConfig::default();
    let thresholds = popover_surface_thresholds();
    with_web_session(config, |page| {
        page.open_component_route("popover", "Popover");

        // Capture initial Default Open popover and compare against Desktop GPUI golden.
        page.wait_for_condition(
            "default open popover visible",
            "Boolean(document.getElementById('popover-form'))",
        );
        page.settle_reactive();
        let (default_light, _) = capture_light_and_dark(
            page,
            "#popover-form",
            "default-open-popover",
            Some(DEFAULT_OPEN_POPOVER_CROP),
            thresholds,
        );

        // Open Form popover and verify distinct capture.
        page.set_theme("light");
        page.click_id("popover-edit");
        page.wait_for_condition(
            "form popover visible",
            "Boolean(document.getElementById('popover-input'))",
        );
        page.settle_reactive();
        let (form_light, _) =
            capture_light_and_dark(page, "#popover-form", "form-popover", None, thresholds);
        assert_ne!(
            default_light, form_light,
            "Default and Form popovers must render distinctly"
        );

        // Open List popover.
        page.set_theme("light");
        page.click_id("popover-list");
        page.wait_for_condition(
            "list popover visible",
            "Boolean(document.getElementById('popover-rows'))",
        );
        page.settle_reactive();
        capture_light_and_dark(page, "#popover-form", "list-popover", None, thresholds);

        // Open Custom Style popover.
        page.set_theme("light");
        page.click_id("popover-style");
        page.wait_for_condition(
            "styled popover visible",
            "Boolean(document.querySelector('#popover-form.popup-primary'))",
        );
        page.settle_reactive();
        let (style_light, _) =
            capture_light_and_dark(page, "#popover-form", "style-popover", None, thresholds);
        assert_ne!(
            default_light, style_light,
            "Default and Custom Style popovers must render distinctly"
        );

        // Open Async Menu popover.
        page.set_theme("light");
        page.click_id("popover-async");
        page.wait_for_condition(
            "async menu popover visible",
            "Boolean(document.getElementById('popover-async-menu'))",
        );
        page.settle_reactive();
        capture_light_and_dark(page, "#popover-form", "async-popover", None, thresholds);

        // Compare Anchor placement popover with arrow OFF vs ON.
        page.set_theme("light");
        page.click_id("popover-TopLeft");
        page.wait_for_condition(
            "anchor TopLeft popover without arrow visible",
            "Boolean(document.querySelector('#popover-form.popup-anchor-popover-TopLeft')) && !document.getElementById('popover-tip')",
        );
        page.settle_reactive();
        let (anchor_plain, _) =
            capture_light_and_dark(page, "#popover-form", "anchor-no-arrow", None, thresholds);

        page.set_theme("light");
        let before_arrow = page
            .eval("window.__primalFrames?.seq ?? 0")
            .as_u64()
            .unwrap_or(0);
        page.click_id("popover-arrow");
        page.wait_for_condition(
            "arrow checkbox enabled and frame settled",
            &format!(
                "Boolean(document.getElementById('popover-arrow')?.checked) && (window.__primalFrames?.seq ?? 0) > {before_arrow}"
            ),
        );
        page.settle_reactive();
        page.click_id("popover-TopLeft");
        page.wait_for_condition(
            "anchor TopLeft popover with arrow visible",
            "Boolean(document.querySelector('#popover-form.popup-anchor-popover-TopLeft') && document.getElementById('popover-tip'))",
        );
        page.settle_reactive();
        let (anchor_arrow, _) =
            capture_light_and_dark(page, "#popover-form", "anchor-with-arrow", None, thresholds);
        assert_ne!(
            anchor_plain, anchor_arrow,
            "Enabling arrow tip must change the Anchor popover visually"
        );
    });
}
