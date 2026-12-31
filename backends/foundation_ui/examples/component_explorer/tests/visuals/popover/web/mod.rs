//! Web visual acceptance tests for the `Popover` component.
//!
//! Captures focused element crops in Light and Dark themes for all eight
//! gallery sections and interactive popovers without self-bootstrapping
//! unverified Web baselines.

use std::io::Cursor;

use foundation_ui_native::inspect::visual::VisualCaptureConfig;
use image::ImageReader;

use crate::harness::web::{with_web_session, WebVisualPage};

const SECTION_FRAMES: [(&str, &str); 8] = [
    ("#popover-frame-default", "default"),
    ("#popover-frame-form", "form"),
    ("#popover-frame-list", "list"),
    ("#popover-frame-right", "right"),
    ("#popover-frame-style", "style"),
    ("#popover-frame-async", "async"),
    ("#popover-frame-boundary", "boundary"),
    ("#popover-frame-anchor", "anchor"),
];

fn assert_non_uniform_crop(png: &[u8], label: &str, config: VisualCaptureConfig) {
    assert!(!png.is_empty(), "{label} capture must not be empty");
    let img = ImageReader::new(Cursor::new(png))
        .with_guessed_format()
        .expect("Detect Web PNG format")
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
    page.assert_no_errors(&format!("popover-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_non_uniform_crop(&light, &format!("{label} light"), config);

    page.set_theme("dark");
    page.assert_no_errors(&format!("popover-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert_non_uniform_crop(&dark, &format!("{label} dark"), config);

    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
    (light, dark)
}

#[test]
fn popover_web_sections_light_and_dark() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Popover");
        // Dismiss the default open popover before capturing section frames.
        page.press_key("body", "Escape");
        page.wait_for_condition(
            "default popover closed",
            "!document.getElementById('popover-form')",
        );
        page.settle_reactive();

        for (selector, slug) in SECTION_FRAMES {
            capture_light_and_dark(page, config, selector, slug);
        }
    });
}

#[test]
fn popover_web_interactive_popovers_and_arrows() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Popover");

        // Capture initial Default Open popover.
        page.wait_for_condition(
            "default open popover visible",
            "Boolean(document.getElementById('popover-form'))",
        );
        page.settle_reactive();
        let (default_light, _) =
            capture_light_and_dark(page, config, "#popover-form", "default-open-popover");

        // Open Form popover and verify distinct capture.
        page.set_theme("light");
        page.click_id("popover-edit");
        page.wait_for_condition(
            "form popover visible",
            "Boolean(document.getElementById('popover-input'))",
        );
        page.settle_reactive();
        let (form_light, _) = capture_light_and_dark(page, config, "#popover-form", "form-popover");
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
        capture_light_and_dark(page, config, "#popover-form", "list-popover");

        // Open Custom Style popover.
        page.set_theme("light");
        page.click_id("popover-style");
        page.wait_for_condition(
            "styled popover visible",
            "Boolean(document.querySelector('#popover-form.popup-primary'))",
        );
        page.settle_reactive();
        let (style_light, _) =
            capture_light_and_dark(page, config, "#popover-form", "style-popover");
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
        capture_light_and_dark(page, config, "#popover-form", "async-popover");

        // Compare Anchor placement popover with arrow OFF vs ON.
        page.set_theme("light");
        page.click_id("popover-TopLeft");
        page.wait_for_condition(
            "anchor TopLeft popover without arrow visible",
            "Boolean(document.querySelector('#popover-form.popup-anchor-popover-TopLeft')) && !document.getElementById('popover-tip')",
        );
        page.settle_reactive();
        let (anchor_plain, _) =
            capture_light_and_dark(page, config, "#popover-form", "anchor-no-arrow");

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
            capture_light_and_dark(page, config, "#popover-form", "anchor-with-arrow");
        assert_ne!(
            anchor_plain, anchor_arrow,
            "Enabling arrow tip must change the Anchor popover visually"
        );
    });
}
