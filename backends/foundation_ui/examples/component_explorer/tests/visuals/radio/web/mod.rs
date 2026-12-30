//! Web visual acceptance tests for the `Radio` component.
//!
//! Each `Radio` section and interactive state stores its cropped Portable
//! Network Graphics (PNG) reference in `tests/visuals/radio/web/references/`.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, StillVisualSpec, VisualCaptureConfig, VisualPlatform, VisualRenderMode,
};

use crate::harness::{
    visuals_root,
    web::{with_web_session, WebVisualPage},
};

fn server_spec(name: impl Into<String>) -> StillVisualSpec {
    StillVisualSpec::new(visuals_root(), "radio", name, VisualPlatform::Web)
        .with_render_mode(VisualRenderMode::ServerRendered)
}

fn assert_section_light_and_dark(
    page: &WebVisualPage<'_>,
    config: VisualCaptureConfig,
    selector: &str,
    section_slug: &str,
) {
    page.set_theme("light");
    page.assert_no_errors(&format!("radio-web-{section_slug}-light"));
    let light_png = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {selector}: {error}"));
    let light_spec = server_spec(format!("{section_slug}-light"));
    let light_report = assert_still_matches(&light_spec, &light_png);
    assert!(
        light_report.compared_width < config.viewport_width
            || light_report.compared_height < config.viewport_height,
        "Focused capture for {selector} must be smaller than the full viewport"
    );

    page.set_theme("dark");
    page.assert_no_errors(&format!("radio-web-{section_slug}-dark"));
    let dark_png = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {selector}: {error}"));
    let dark_spec = server_spec(format!("{section_slug}-dark"));
    let dark_report = assert_still_matches(&dark_spec, &dark_png);
    assert!(
        dark_report.compared_width < config.viewport_width
            || dark_report.compared_height < config.viewport_height,
        "Focused capture for {selector} must be smaller than the full viewport"
    );

    assert_ne!(
        light_png, dark_png,
        "Radio {section_slug} Light and Dark captures must differ"
    );
}

fn capture_size_variant(
    page: &WebVisualPage<'_>,
    choice_id: &str,
    expected_label: &str,
    artifact_slug: &str,
) -> Vec<u8> {
    page.click_id("radio-size");
    page.wait_for_condition(
        "radio size menu opened",
        "Boolean(document.getElementById('radio-size-choices'))",
    );
    page.click_id(choice_id);
    page.wait_for_text("radio-size", expected_label);
    page.settle_reactive();
    page.assert_no_errors(&format!("radio-web-{artifact_slug}"));

    let png = page
        .capture_element("#radio-delivery-sec-frame")
        .unwrap_or_else(|error| panic!("Capture Radio {artifact_slug}: {error}"));
    let spec = server_spec(artifact_slug);
    assert_still_matches(&spec, &png);
    png
}

#[test]
fn radio_web_delivery_section() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Radio");
        assert_section_light_and_dark(page, config, "#radio-delivery-sec-frame", "delivery");
    });
}

#[test]
fn radio_web_billing_section() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Radio");
        assert_section_light_and_dark(page, config, "#radio-billing-sec-frame", "billing");
    });
}

#[test]
fn radio_web_delivery_selection_interaction() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Radio");
        page.set_theme("light");
        page.wait_for_condition(
            "initial delivery selection",
            "document.getElementById('radio-standard')?.checked === true \
             && document.getElementById('radio-express')?.checked === false",
        );
        page.assert_no_errors("radio-web-delivery-before-select");

        let before_png = page
            .capture_element("#radio-delivery-sec-frame")
            .expect("Capture Radio Delivery section before selection");

        page.click_id("radio-express");
        page.wait_for_condition(
            "Express delivery selected",
            "document.getElementById('radio-express')?.checked === true \
             && document.getElementById('radio-standard')?.checked === false",
        );
        page.settle_reactive();
        page.assert_no_errors("radio-web-delivery-express-light");

        let selected_light = page
            .capture_element("#radio-delivery-sec-frame")
            .expect("Capture Radio Delivery section after selecting Express in Light mode");
        assert_ne!(
            before_png, selected_light,
            "Selecting Express delivery must change the Delivery section"
        );
        assert_still_matches(&server_spec("delivery-express-light"), &selected_light);

        page.set_theme("dark");
        page.assert_no_errors("radio-web-delivery-express-dark");
        let selected_dark = page
            .capture_element("#radio-delivery-sec-frame")
            .expect("Capture Radio Delivery section after selecting Express in Dark mode");
        assert_still_matches(&server_spec("delivery-express-dark"), &selected_dark);
        assert_ne!(
            selected_light, selected_dark,
            "Selected Radio Delivery Light and Dark captures must differ"
        );
    });
}

#[test]
fn radio_web_billing_selection_interaction() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Radio");
        page.set_theme("light");
        page.wait_for_condition(
            "initial billing selection",
            "document.getElementById('radio-yearly')?.checked === true \
             && document.getElementById('radio-monthly')?.checked === false",
        );
        page.assert_no_errors("radio-web-billing-before-select");

        let before_png = page
            .capture_element("#radio-billing-sec-frame")
            .expect("Capture Radio Billing section before selection");

        page.click_id("radio-monthly");
        page.wait_for_condition(
            "Monthly billing selected",
            "document.getElementById('radio-monthly')?.checked === true \
             && document.getElementById('radio-yearly')?.checked === false",
        );
        page.settle_reactive();
        page.assert_no_errors("radio-web-billing-monthly-light");

        let selected_light = page
            .capture_element("#radio-billing-sec-frame")
            .expect("Capture Radio Billing section after selecting Monthly in Light mode");
        assert_ne!(
            before_png, selected_light,
            "Selecting Monthly billing must change the Billing section"
        );
        assert_still_matches(&server_spec("billing-monthly-light"), &selected_light);

        page.set_theme("dark");
        page.assert_no_errors("radio-web-billing-monthly-dark");
        let selected_dark = page
            .capture_element("#radio-billing-sec-frame")
            .expect("Capture Radio Billing section after selecting Monthly in Dark mode");
        assert_still_matches(&server_spec("billing-monthly-dark"), &selected_dark);
        assert_ne!(
            selected_light, selected_dark,
            "Selected Radio Billing Light and Dark captures must differ"
        );
    });
}

#[test]
fn radio_web_size_menu_and_sizes() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Radio");
        page.set_theme("light");
        page.wait_for_text("radio-size", "Size: Medium");

        page.click_id("radio-size");
        page.wait_for_condition(
            "radio size menu opened",
            "Boolean(document.getElementById('radio-size-choices'))",
        );
        page.settle_reactive();
        page.assert_no_errors("radio-web-size-menu-light");

        let menu_light = page
            .capture_element("#radio-size-choices")
            .expect("Capture Radio size menu in Light mode");
        assert_still_matches(&server_spec("size-menu-light"), &menu_light);

        page.set_theme("dark");
        page.assert_no_errors("radio-web-size-menu-dark");
        let menu_dark = page
            .capture_element("#radio-size-choices")
            .expect("Capture Radio size menu in Dark mode");
        assert_still_matches(&server_spec("size-menu-dark"), &menu_dark);
        assert_ne!(
            menu_light, menu_dark,
            "Radio size menu Light and Dark captures must differ"
        );

        page.set_theme("light");
        page.click_id("radio-size-xsmall");
        page.wait_for_text("radio-size", "Size: XSmall");
        page.settle_reactive();
        page.assert_no_errors("radio-web-size-xsmall-light");
        let xsmall_png = page
            .capture_element("#radio-delivery-sec-frame")
            .expect("Capture Radio Delivery section at XSmall size");
        assert_still_matches(&server_spec("size-xsmall-light"), &xsmall_png);
        assert!(
            page.eval(
                "document.getElementById('radio-standard')?.classList.contains('radio-size-xsmall') === true"
            )
            .as_bool()
            .unwrap_or(false),
            "XSmall selection must apply radio-size-xsmall class"
        );

        let _small_png =
            capture_size_variant(page, "radio-size-small", "Size: Small", "size-small-light");
        assert!(
            page.eval(
                "document.getElementById('radio-standard')?.classList.contains('radio-size-small') === true"
            )
            .as_bool()
            .unwrap_or(false),
            "Small selection must apply radio-size-small class"
        );

        let _large_png =
            capture_size_variant(page, "radio-size-large", "Size: Large", "size-large-light");
        assert!(
            page.eval(
                "document.getElementById('radio-standard')?.classList.contains('radio-size-large') === true"
            )
            .as_bool()
            .unwrap_or(false),
            "Large selection must apply radio-size-large class"
        );
    });
}
