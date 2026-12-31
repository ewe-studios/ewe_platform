//! Web visual acceptance tests for the `Picker` component.
//!
//! Captures focused element crops in Light and Dark themes for all nine
//! gallery cards plus interactive Native Dropdown open/selected states
//! without self-bootstrapping unverified Web baselines.

use std::io::Cursor;

use foundation_ui_native::inspect::visual::VisualCaptureConfig;
use image::ImageReader;

use crate::harness::web::{with_web_session, WebVisualPage};

const PICKER_CARDS: [&str; 9] = [
    "#picker-card-open-file",
    "#picker-card-open-files",
    "#picker-card-open-folder",
    "#picker-card-save-file",
    "#picker-card-open-image",
    "#picker-card-color",
    "#picker-card-font",
    "#picker-card-dropdown",
    "#picker-card-notifications",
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
    page.assert_no_errors(&format!("picker-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_non_uniform_crop(&light, &format!("{label} light"), config);

    page.set_theme("dark");
    page.assert_no_errors(&format!("picker-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert_non_uniform_crop(&dark, &format!("{label} dark"), config);

    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
    (light, dark)
}

#[test]
fn picker_web_all_nine_cards_light_and_dark() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Picker");
        for (index, selector) in PICKER_CARDS.iter().enumerate() {
            capture_light_and_dark(page, config, selector, &format!("card-{}", index + 1));
        }
    });
}

#[test]
fn picker_web_dropdown_and_notifications_state_transitions() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Picker");
        page.set_theme("light");

        let dropdown_closed = page
            .capture_element("#picker-card-dropdown")
            .expect("Capture closed Picker dropdown card");
        assert_non_uniform_crop(&dropdown_closed, "dropdown-closed", config);

        page.click_id("picker-dropdown-trigger");
        page.wait_for_condition(
            "picker-dropdown-linux visible",
            "Boolean(document.getElementById('picker-dropdown-linux'))",
        );
        page.settle_reactive();

        let dropdown_open = page
            .capture_element("#picker-card-dropdown")
            .expect("Capture open Picker dropdown card");
        assert_non_uniform_crop(&dropdown_open, "dropdown-open", config);
        assert_ne!(
            dropdown_closed, dropdown_open,
            "Opening Picker native dropdown must change card crop"
        );

        page.eval(
            "(() => { \
                const el = document.getElementById('picker-dropdown-linux'); \
                if (!el) return; \
                const label = document.querySelector(`label[for='${el.id}']`) || el.closest('label'); \
                (label || el).click(); \
            })()",
        );
        page.wait_for_condition(
            "picker-dropdown-value updated to Linux Desktop",
            "document.getElementById('picker-dropdown-value')?.textContent?.trim() === 'Selected: Linux Desktop'",
        );
        page.settle_reactive();

        let dropdown_selected = page
            .capture_element("#picker-card-dropdown")
            .expect("Capture Picker dropdown card after Linux selection");
        assert_ne!(
            dropdown_closed, dropdown_selected,
            "Selecting Linux Desktop must change the dropdown card crop"
        );

        let notif_before = page
            .capture_element("#picker-card-notifications")
            .expect("Capture initial notifications card");
        page.click_id("picker-notif-permission");
        page.wait_for_condition(
            "picker-notif-permission-value updated",
            "document.getElementById('picker-notif-permission-value')?.textContent?.trim() === 'Permission: Requested'",
        );
        page.settle_reactive();
        let notif_after = page
            .capture_element("#picker-card-notifications")
            .expect("Capture notifications card after permission click");
        assert_ne!(
            notif_before, notif_after,
            "Requesting permission must update the notifications card crop"
        );
    });
}
