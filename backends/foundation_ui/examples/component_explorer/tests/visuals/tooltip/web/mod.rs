//! Web visual acceptance tests for the `Tooltip` component.
//!
//! Captures focused element crops in Light and Dark themes for all nine
//! gallery sections, hover-revealed tooltip hints, and removed trigger states
//! without self-bootstrapping unverified Web baselines.

use std::io::Cursor;

use foundation_ui_native::inspect::visual::VisualCaptureConfig;
use image::ImageReader;

use crate::harness::web::{with_web_session, WebVisualPage};

const SECTION_FRAMES: [&str; 9] = [
    "#tooltip-button-frame",
    "#tooltip-show-delay-frame",
    "#tooltip-checkbox-frame",
    "#tooltip-radio-frame",
    "#tooltip-switch-frame",
    "#tooltip-toggle-frame",
    "#tooltip-clipboard-frame",
    "#tooltip-custom-content-frame",
    "#tooltip-removed-trigger-frame",
];

fn assert_non_uniform_crop(png: &[u8], label: &str, config: VisualCaptureConfig) {
    assert!(!png.is_empty(), "{label} capture must not be empty");
    let img = ImageReader::new(Cursor::new(png))
        .with_guessed_format()
        .expect("Detect Web Portable Network Graphics (PNG) format")
        .decode()
        .expect("Decode Web PNG")
        .to_rgba8();
    assert!(
        img.width() < config.viewport_width || img.height() < config.viewport_height,
        "{label} crop {}x{} must be focused below viewport {}x{}",
        img.width(),
        img.height(),
        config.viewport_width,
        config.viewport_height
    );
    let first = img.get_pixel(0, 0);
    assert!(
        img.pixels().any(|px| px != first),
        "{label} capture must contain non-uniform visual content"
    );
}

fn capture_light_and_dark(
    page: &WebVisualPage<'_>,
    config: VisualCaptureConfig,
    selector: &str,
    label: &str,
) -> (Vec<u8>, Vec<u8>) {
    page.set_theme("light");
    page.assert_no_errors(&format!("tooltip-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_non_uniform_crop(&light, &format!("{label} light"), config);

    page.set_theme("dark");
    page.assert_no_errors(&format!("tooltip-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert_non_uniform_crop(&dark, &format!("{label} dark"), config);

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

#[test]
fn tooltip_web_sections_light_and_dark() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Tooltip");
        for (index, selector) in SECTION_FRAMES.iter().enumerate() {
            capture_light_and_dark(page, config, selector, &format!("section-{}", index + 1));
        }
    });
}

#[test]
fn tooltip_web_hover_placements_and_removed_trigger() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Tooltip");
        page.set_theme("light");

        let unhovered_buttons = page
            .capture_element("#tooltip-button-frame")
            .expect("Capture unhovered Tooltip button section");

        hover_and_wait_hint(page, "tooltip-search", "tooltip-search-hint");
        capture_light_and_dark(page, config, "#tooltip-search-hint", "search-hint");

        page.set_theme("light");
        hover_and_wait_hint(page, "tooltip-info", "tooltip-info-hint");
        capture_light_and_dark(page, config, "#tooltip-info-hint", "info-hint");

        page.set_theme("light");
        hover_and_wait_hint(page, "tooltip-right", "tooltip-hover-hint");
        capture_light_and_dark(page, config, "#tooltip-hover-hint", "hover-hint");

        page.set_theme("light");
        hover_and_wait_hint(page, "tooltip-custom", "tooltip-custom-hint");
        capture_light_and_dark(page, config, "#tooltip-custom-hint", "custom-hint");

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
