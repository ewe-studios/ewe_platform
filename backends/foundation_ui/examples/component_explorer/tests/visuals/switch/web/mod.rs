//! Web visual acceptance tests for the `Switch` component.
//!
//! Approved reference stills live in `tests/visuals/switch/web/references/`.
//! Each test captures a focused element crop for one section or interactive state.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, StillVisualSpec, VisualCaptureConfig, VisualPlatform, VisualRenderMode,
};

use crate::harness::{visuals_root, web::with_web_session};

fn server_spec(name: &str) -> StillVisualSpec {
    StillVisualSpec::new(visuals_root(), "switch", name, VisualPlatform::Web)
        .with_render_mode(VisualRenderMode::ServerRendered)
}

#[test]
fn switch_web_default_section() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Switch");

        page.set_theme("light");
        page.assert_no_errors("switch-web-default-light");
        let light_png = page
            .capture_element("#switch-default-frame")
            .expect("Capture cropped Default frame in Light theme");
        let light_report = assert_still_matches(&server_spec("default-light"), &light_png);
        assert!(
            light_report.compared_width < config.viewport_width
                || light_report.compared_height < config.viewport_height,
            "Default crop must slice down from the full viewport"
        );

        page.set_theme("dark");
        page.assert_no_errors("switch-web-default-dark");
        let dark_png = page
            .capture_element("#switch-default-frame")
            .expect("Capture cropped Default frame in Dark theme");
        assert_still_matches(&server_spec("default-dark"), &dark_png);

        assert_ne!(
            light_png, dark_png,
            "Default Light and Dark crops must differ"
        );
    });
}

#[test]
fn switch_web_long_labels_section() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Switch");

        page.set_theme("light");
        page.assert_no_errors("switch-web-long-labels-light");
        let light_png = page
            .capture_element("#switch-long-frame")
            .expect("Capture cropped Long labels frame in Light theme");
        let light_report = assert_still_matches(&server_spec("long-labels-light"), &light_png);
        assert!(
            light_report.compared_width < config.viewport_width
                || light_report.compared_height < config.viewport_height,
            "Long labels crop must slice down from the full viewport"
        );

        page.set_theme("dark");
        page.assert_no_errors("switch-web-long-labels-dark");
        let dark_png = page
            .capture_element("#switch-long-frame")
            .expect("Capture cropped Long labels frame in Dark theme");
        assert_still_matches(&server_spec("long-labels-dark"), &dark_png);

        assert_ne!(
            light_png, dark_png,
            "Long labels Light and Dark crops must differ"
        );
    });
}

#[test]
fn switch_web_disabled_section() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Switch");

        page.set_theme("light");
        page.assert_no_errors("switch-web-disabled-light");
        let light_png = page
            .capture_element("#switch-disabled-sec-frame")
            .expect("Capture cropped Disabled frame in Light theme");
        let light_report = assert_still_matches(&server_spec("disabled-light"), &light_png);
        assert!(
            light_report.compared_width < config.viewport_width
                || light_report.compared_height < config.viewport_height,
            "Disabled crop must slice down from the full viewport"
        );

        page.set_theme("dark");
        page.assert_no_errors("switch-web-disabled-dark");
        let dark_png = page
            .capture_element("#switch-disabled-sec-frame")
            .expect("Capture cropped Disabled frame in Dark theme");
        assert_still_matches(&server_spec("disabled-dark"), &dark_png);

        assert_ne!(
            light_png, dark_png,
            "Disabled Light and Dark crops must differ"
        );
    });
}

#[test]
fn switch_web_color_section() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Switch");

        page.set_theme("light");
        page.assert_no_errors("switch-web-color-light");
        let light_png = page
            .capture_element("#switch-color-frame")
            .expect("Capture cropped Color frame in Light theme");
        let light_report = assert_still_matches(&server_spec("color-light"), &light_png);
        assert!(
            light_report.compared_width < config.viewport_width
                || light_report.compared_height < config.viewport_height,
            "Color crop must slice down from the full viewport"
        );

        page.set_theme("dark");
        page.assert_no_errors("switch-web-color-dark");
        let dark_png = page
            .capture_element("#switch-color-frame")
            .expect("Capture cropped Color frame in Dark theme");
        assert_still_matches(&server_spec("color-dark"), &dark_png);

        assert_ne!(
            light_png, dark_png,
            "Color Light and Dark crops must differ"
        );
    });
}

#[test]
fn switch_web_interactive_toggle_transitions_off_to_on() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Switch");
        page.set_theme("light");

        let initial_light = page
            .capture_element("#switch-default-frame")
            .expect("Capture initial Default frame before toggling");

        page.click_id("switch-security");
        page.wait_for_text("switch-activation-count", "Accepted changes: 1");
        page.settle_reactive();
        page.assert_no_errors("switch-web-toggle-on-light");

        let toggled_light = page
            .capture_element("#switch-default-frame")
            .expect("Capture Default frame after toggling Security alerts on in Light theme");
        assert_still_matches(&server_spec("default-toggled-light"), &toggled_light);
        assert_ne!(
            initial_light, toggled_light,
            "Toggling Security alerts from Off to On must change the Default frame visually"
        );

        page.set_theme("dark");
        page.assert_no_errors("switch-web-toggle-on-dark");
        let toggled_dark = page
            .capture_element("#switch-default-frame")
            .expect("Capture Default frame after toggling Security alerts on in Dark theme");
        assert_still_matches(&server_spec("default-toggled-dark"), &toggled_dark);
        assert_ne!(
            toggled_light, toggled_dark,
            "Toggled Default Light and Dark crops must differ"
        );

        page.set_theme("light");
        page.click_id("switch-enabled");
        page.wait_for_text("switch-status", "Product updates are off");
        page.wait_for_text("switch-activation-count", "Accepted changes: 2");
        page.settle_reactive();
        page.assert_no_errors("switch-web-toggle-off-light");

        let updates_off_light = page
            .capture_element("#switch-default-frame")
            .expect("Capture Default frame after toggling Product updates off");
        assert_ne!(
            toggled_light, updates_off_light,
            "Toggling Product updates from On to Off must change the Default frame visually"
        );
    });
}

#[test]
fn switch_web_size_variants() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Switch");
        page.set_theme("light");

        page.click_id("switch-size");
        page.wait_for_condition(
            "size menu popup visible",
            "Boolean(document.getElementById('switch-size-choices') && document.getElementById('switch-size-xsmall'))",
        );
        page.settle_reactive();
        page.assert_no_errors("switch-web-size-menu-light");

        let menu_light = page
            .capture_element("#switch-size-choices")
            .expect("Capture open Size menu popup in Light theme");
        assert_still_matches(&server_spec("size-menu-light"), &menu_light);

        page.click_id("switch-size-xsmall");
        page.wait_for_text("switch-size", "Size: XSmall");
        page.settle_reactive();
        page.assert_no_errors("switch-web-size-xsmall");

        let xsmall_frame = page
            .capture_element("#switch-default-frame")
            .expect("Capture XSmall Default frame");
        assert_still_matches(&server_spec("size-xsmall-light"), &xsmall_frame);

        page.click_id("switch-size");
        page.wait_for_condition(
            "Small size option visible",
            "Boolean(document.getElementById('switch-size-small'))",
        );
        page.click_id("switch-size-small");
        page.wait_for_text("switch-size", "Size: Small");
        page.settle_reactive();
        page.assert_no_errors("switch-web-size-small");

        let small_frame = page
            .capture_element("#switch-default-frame")
            .expect("Capture Small Default frame");
        assert_still_matches(&server_spec("size-small-light"), &small_frame);

        page.click_id("switch-size");
        page.wait_for_condition(
            "Large size option visible",
            "Boolean(document.getElementById('switch-size-large'))",
        );
        page.click_id("switch-size-large");
        page.wait_for_text("switch-size", "Size: Large");
        page.settle_reactive();
        page.assert_no_errors("switch-web-size-large");

        let large_frame = page
            .capture_element("#switch-default-frame")
            .expect("Capture Large Default frame");
        assert_still_matches(&server_spec("size-large-light"), &large_frame);

        assert_ne!(
            xsmall_frame, large_frame,
            "XSmall and Large Switch variants must differ visually"
        );
    });
}
