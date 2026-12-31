//! Web visual acceptance tests for the `Notification` component.
//!
//! Captures focused element crops in Light and Dark themes for all eleven
//! gallery sections, toolbar menus, and active notification cards without
//! self-bootstrapping unverified Web baselines.

use std::io::Cursor;

use foundation_ui_native::inspect::visual::VisualCaptureConfig;
use image::ImageReader;

use crate::harness::web::{with_web_session, WebVisualPage};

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
    page.assert_no_errors(&format!("notification-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_non_uniform_crop(&light, &format!("{label} light"), config);

    page.set_theme("dark");
    page.assert_no_errors(&format!("notification-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert_non_uniform_crop(&dark, &format!("{label} dark"), config);

    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
    (light, dark)
}

#[test]
fn notification_web_sections_light_and_dark() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Notification");
        capture_light_and_dark(page, config, "#notif-toolbar", "toolbar");
        for index in 1..=11 {
            let selector = format!("#notif-frame-{index}");
            capture_light_and_dark(page, config, &selector, &format!("section-{index}"));
        }
    });
}

#[test]
fn notification_web_toolbar_menus_and_cards() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Notification");

        page.click_id("notif-placement-btn");
        page.wait_for_condition(
            "placement menu opened",
            "Boolean(document.getElementById('notif-placement-menu'))",
        );
        page.settle_reactive();
        capture_light_and_dark(page, config, "#notif-placement-menu", "placement-menu");

        page.set_theme("light");
        page.click_id("notif-max-btn");
        page.wait_for_condition(
            "max items menu opened",
            "Boolean(document.getElementById('notif-max-menu'))",
        );
        page.settle_reactive();
        capture_light_and_dark(page, config, "#notif-max-menu", "max-menu");
        page.click_id("notif-menu-max-10");
        page.wait_for_condition(
            "max items menu closed",
            "!document.getElementById('notif-max-menu')",
        );
        page.settle_reactive();

        // Trigger plain and semantic notification cards and verify distinct crops.
        page.set_theme("light");
        page.click_id("notif-default");
        page.wait_for_condition(
            "default card visible",
            "Boolean(document.getElementById('notif-default-1'))",
        );
        page.settle_reactive();
        let (default_light, _) =
            capture_light_and_dark(page, config, "#notif-default-1", "default-card");

        page.set_theme("light");
        page.click_id("notif-titled-error");
        page.wait_for_condition(
            "titled error card visible",
            "Boolean(document.getElementById('notif-t-error-2'))",
        );
        page.settle_reactive();
        let (error_light, _) =
            capture_light_and_dark(page, config, "#notif-t-error-2", "titled-error-card");
        assert_ne!(
            default_light, error_light,
            "Plain and titled error notification cards must render distinctly"
        );

        page.set_theme("light");
        page.click_id("notif-action");
        page.wait_for_condition(
            "action card visible",
            "Boolean(document.getElementById('notif-action-3'))",
        );
        page.settle_reactive();
        capture_light_and_dark(page, config, "#notif-action-3", "action-card");

        page.set_theme("light");
        page.click_id("notif-custom");
        page.wait_for_condition(
            "custom card visible",
            "Boolean(document.getElementById('notif-custom-4'))",
        );
        page.settle_reactive();
        capture_light_and_dark(page, config, "#notif-custom-4", "custom-card");
    });
}
