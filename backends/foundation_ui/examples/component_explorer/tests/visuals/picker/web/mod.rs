//! Web visual acceptance tests for the `Picker` component.
//!
//! Verifies rendered visibility, Light and Dark theme rendering, and
//! interactive dropdown and notification state transitions on
//! `/components/picker`. `tests/visuals/picker/desktop_gpui/references/light.png`
//! does not exist yet, so Desktop Graphical Processing Unit Interface (GPUI)
//! golden comparison waits for an audited Desktop GPUI reference.

use foundation_ui_native::inspect::visual::VisualCaptureConfig;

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

fn capture_light_and_dark(
    page: &WebVisualPage<'_>,
    selector: &str,
    label: &str,
) -> (Vec<u8>, Vec<u8>) {
    page.set_theme("light");
    page.assert_no_errors(&format!("picker-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert!(!light.is_empty(), "{label} light capture must not be empty");

    page.set_theme("dark");
    page.assert_no_errors(&format!("picker-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert!(!dark.is_empty(), "{label} dark capture must not be empty");

    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
    (light, dark)
}

#[test]
fn picker_web_all_nine_cards_light_and_dark() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_component_route("picker", "Picker");
        for (index, selector) in PICKER_CARDS.iter().enumerate() {
            capture_light_and_dark(page, selector, &format!("card-{}", index + 1));
        }
    });
}

#[test]
fn picker_web_dropdown_and_notifications_state_transitions() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_component_route("picker", "Picker");
        page.set_theme("light");

        let dropdown_closed = page
            .capture_element("#picker-card-dropdown")
            .expect("Capture closed Picker dropdown card");
        assert!(
            !dropdown_closed.is_empty(),
            "Closed dropdown card capture must not be empty"
        );

        page.click_id("picker-dropdown-trigger");
        page.wait_for_condition(
            "picker-dropdown-linux visible",
            "Boolean(document.getElementById('picker-dropdown-linux'))",
        );
        page.settle_reactive();

        let dropdown_open = page
            .capture_element("#picker-card-dropdown")
            .expect("Capture open Picker dropdown card");
        assert!(
            !dropdown_open.is_empty(),
            "Open dropdown card capture must not be empty"
        );
        assert_ne!(
            dropdown_closed, dropdown_open,
            "Opening Picker native dropdown must change card crop"
        );

        page.click_id("picker-dropdown-linux");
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
