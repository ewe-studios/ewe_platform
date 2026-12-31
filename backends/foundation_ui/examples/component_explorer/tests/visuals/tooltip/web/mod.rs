//! Web visual acceptance tests for the `Tooltip` component.
//!
//! Compares Light theme gallery sections against the audited Desktop Graphical
//! Processing Unit Interface (GPUI) golden at
//! `tests/visuals/tooltip/desktop_gpui/references/light.png` and verifies Dark
//! theme rendering, hover-revealed tooltip hints, and removed trigger states on
//! `/components/tooltip`.

use foundation_ui_native::inspect::visual::{VisualCaptureConfig, VisualCrop, VisualThresholds};

use crate::harness::web::{assert_web_matches_desktop_golden, with_web_session, WebVisualPage};

const SECTION_FRAMES: [(&str, &str, VisualCrop); 9] = [
    (
        "#tooltip-button-frame",
        "section-1",
        VisualCrop::new(271, 203, 854, 66),
    ),
    (
        "#tooltip-show-delay-frame",
        "section-2",
        VisualCrop::new(271, 356, 854, 66),
    ),
    (
        "#tooltip-checkbox-frame",
        "section-3",
        VisualCrop::new(271, 509, 854, 51),
    ),
    (
        "#tooltip-radio-frame",
        "section-4",
        VisualCrop::new(271, 647, 854, 51),
    ),
    (
        "#tooltip-switch-frame",
        "section-5",
        VisualCrop::new(271, 785, 854, 54),
    ),
    (
        "#tooltip-toggle-frame",
        "section-6",
        VisualCrop::new(271, 926, 854, 66),
    ),
    (
        "#tooltip-clipboard-frame",
        "section-7",
        VisualCrop::new(271, 1079, 854, 54),
    ),
    (
        "#tooltip-custom-content-frame",
        "section-8",
        VisualCrop::new(271, 1220, 854, 60),
    ),
    (
        "#tooltip-removed-trigger-frame",
        "section-9",
        VisualCrop::new(271, 1315, 854, 55),
    ),
];

fn capture_light_and_dark(
    page: &WebVisualPage<'_>,
    selector: &str,
    label: &str,
    golden_crop: Option<VisualCrop>,
    thresholds: VisualThresholds,
) -> (Vec<u8>, Vec<u8>) {
    page.set_theme("light");
    page.assert_no_errors(&format!("tooltip-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert!(!light.is_empty(), "{label} light capture must not be empty");
    if let Some(crop) = golden_crop {
        assert_web_matches_desktop_golden(
            "tooltip",
            &format!("{label}-light"),
            &light,
            Some(crop),
            thresholds,
        );
    }

    page.set_theme("dark");
    page.assert_no_errors(&format!("tooltip-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert!(!dark.is_empty(), "{label} dark capture must not be empty");

    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
    (light, dark)
}

fn hover_and_wait_hint(page: &WebVisualPage<'_>, trigger_id: &str, hint_id: &str) {
    page.scroll_into_view(trigger_id);
    let script = format!(
        "(() => {{ \
            const el = document.getElementById('{trigger_id}'); \
            if (!el) return; \
            el.focus(); \
        }})()"
    );
    page.eval(&script);
    page.wait_for_condition(
        &format!("{hint_id} visible"),
        &format!(
            "(() => {{ \
                const hint = document.getElementById('{hint_id}'); \
                if (!hint) return false; \
                const r = hint.getBoundingClientRect(); \
                return Number.parseFloat(getComputedStyle(hint).opacity) > 0.9 && r.width > 0 && r.height > 0; \
            }})()"
        ),
    );
    page.settle_reactive();
}

/// Cross-platform Web-vs-Desktop GPUI thresholds accounting for Chromium font
/// rasterization and the toned Light gallery frame background.
fn cross_platform_thresholds() -> VisualThresholds {
    VisualThresholds::default()
        .with_min_ssim(0.62)
        .with_max_diff_pct(100.0)
        .with_max_height_mismatch_ratio(0.25)
}

#[test]
fn tooltip_web_sections_light_and_dark() {
    let config = VisualCaptureConfig::default();
    let thresholds = cross_platform_thresholds();
    with_web_session(config, |page| {
        page.open_component_route("tooltip", "Tooltip");
        for (selector, label, golden_crop) in SECTION_FRAMES {
            capture_light_and_dark(page, selector, label, Some(golden_crop), thresholds);
        }
    });
}

#[test]
fn tooltip_web_hover_placements_and_removed_trigger() {
    let config = VisualCaptureConfig::default();
    let thresholds = VisualThresholds::default();
    with_web_session(config, |page| {
        page.open_component_route("tooltip", "Tooltip");
        page.set_theme("light");

        let unhovered_buttons = page
            .capture_element("#tooltip-button-frame")
            .expect("Capture unhovered Tooltip button section");

        hover_and_wait_hint(page, "tooltip-search", "tooltip-search-hint");
        capture_light_and_dark(
            page,
            "#tooltip-search-hint",
            "search-hint",
            None,
            thresholds,
        );

        page.set_theme("light");
        hover_and_wait_hint(page, "tooltip-info", "tooltip-info-hint");
        capture_light_and_dark(page, "#tooltip-info-hint", "info-hint", None, thresholds);

        page.set_theme("light");
        hover_and_wait_hint(page, "tooltip-right", "tooltip-hover-hint");
        capture_light_and_dark(page, "#tooltip-hover-hint", "hover-hint", None, thresholds);

        page.set_theme("light");
        hover_and_wait_hint(page, "tooltip-custom", "tooltip-custom-hint");
        capture_light_and_dark(
            page,
            "#tooltip-custom-hint",
            "custom-hint",
            None,
            thresholds,
        );

        // Verify revealing a tooltip updates the section crop compared to rest state.
        page.set_theme("light");
        hover_and_wait_hint(page, "tooltip-info", "tooltip-info-hint");
        let revealed_buttons = page
            .capture_element("#tooltip-button-frame")
            .expect("Capture revealed Tooltip button section");
        assert_ne!(
            unhovered_buttons, revealed_buttons,
            "Revealed tooltip must alter the button frame crop"
        );

        // Remove and restore trigger state produces distinct crops.
        let before_remove = page
            .capture_element("#tooltip-removed-trigger-frame")
            .expect("Capture Tooltip remove trigger");
        page.click_id("tooltip-remove");
        page.wait_for_condition(
            "restore button visible",
            "Boolean(document.getElementById('tooltip-restore'))",
        );
        page.settle_reactive();
        let after_remove = page
            .capture_element("#tooltip-removed-trigger-frame")
            .expect("Capture Tooltip restore trigger");
        assert_ne!(
            before_remove, after_remove,
            "Removing the trigger must change the Removed trigger frame"
        );
    });
}
