//! Web visual acceptance tests for the `Form` component.
//!
//! Approved reference stills live in `tests/visuals/form/web/references/`.
//! Each test captures a focused element crop for one section or interactive state.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, StillVisualSpec, VisualCaptureConfig, VisualPlatform, VisualRenderMode,
};

use crate::harness::{visuals_root, web::with_web_session};

fn server_spec(name: &str) -> StillVisualSpec {
    StillVisualSpec::new(visuals_root(), "form", name, VisualPlatform::Web)
        .with_render_mode(VisualRenderMode::ServerRendered)
}

fn capture_section_light_and_dark(section_key: &str, selector: &str) {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Form");

        page.set_theme("light");
        page.assert_no_errors(&format!("form-web-{section_key}-light"));
        let light_png = page
            .capture_element(selector)
            .unwrap_or_else(|error| panic!("Capture cropped {section_key} in Light: {error}"));
        let light_report =
            assert_still_matches(&server_spec(&format!("{section_key}-light")), &light_png);
        assert!(
            light_report.compared_width < config.viewport_width
                || light_report.compared_height < config.viewport_height,
            "{section_key} crop must slice down from the full viewport"
        );

        page.set_theme("dark");
        std::thread::sleep(std::time::Duration::from_millis(250));
        page.assert_no_errors(&format!("form-web-{section_key}-dark"));
        let dark_png = page
            .capture_element(selector)
            .unwrap_or_else(|error| panic!("Capture cropped {section_key} in Dark: {error}"));
        assert_still_matches(&server_spec(&format!("{section_key}-dark")), &dark_png);

        assert_ne!(
            light_png, dark_png,
            "{section_key} Light and Dark crops must differ"
        );
    });
}

#[test]
fn form_web_default_vertical_layout() {
    capture_section_light_and_dark("default-vertical", "#form-sample");
}

#[test]
fn form_web_name_field_section() {
    capture_section_light_and_dark("name-field", "#form-name-field");
}

#[test]
fn form_web_email_field_section() {
    capture_section_light_and_dark("email-field", "#form-email-field");
}

#[test]
fn form_web_bio_field_section() {
    capture_section_light_and_dark("bio-field", "#form-bio-field");
}

#[test]
fn form_web_full_width_field_section() {
    capture_section_light_and_dark("full-width-field", "#form-full-width-field");
}

#[test]
fn form_web_birthday_field_section() {
    capture_section_light_and_dark("birthday-field", "#form-birthday-field");
}

#[test]
fn form_web_newsletter_field_section() {
    capture_section_light_and_dark("newsletter-field", "#form-newsletter-field");
}

#[test]
fn form_web_color_field_section() {
    capture_section_light_and_dark("color-field", "#form-color-field");
}

#[test]
fn form_web_future_events_field_section() {
    capture_section_light_and_dark("future-events-field", "#form-future-events-field");
}

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "Single session walks every layout combination sequentially to verify cross-layout visual differences"
)]
fn form_web_options_menu_and_layouts() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Form");
        page.set_theme("light");

        let vertical_light = page
            .capture_element("#form-sample")
            .expect("Capture default vertical form in Light theme");

        page.click_id("form-options");
        page.wait_for_condition(
            "options menu popup visible",
            "Boolean(document.getElementById('form-options-menu') && document.getElementById('form-option-horizontal'))",
        );
        page.settle_reactive();
        page.assert_no_errors("form-web-options-menu-light");

        let options_menu_light = page
            .capture_element("#form-options-menu")
            .expect("Capture open Options menu in Light theme");
        assert_still_matches(&server_spec("options-menu-light"), &options_menu_light);

        page.set_theme("dark");
        page.assert_no_errors("form-web-options-menu-dark");
        let options_menu_dark = page
            .capture_element("#form-options-menu")
            .expect("Capture open Options menu in Dark theme");
        assert_still_matches(&server_spec("options-menu-dark"), &options_menu_dark);
        assert_ne!(
            options_menu_light, options_menu_dark,
            "Options menu Light and Dark crops must differ"
        );

        page.set_theme("light");
        page.click_id("form-option-horizontal");
        page.wait_for_condition(
            "options menu closed after toggling horizontal layout",
            "!document.getElementById('form-options-menu')",
        );
        page.settle_reactive();
        page.assert_no_errors("form-web-horizontal-light");

        let horizontal_light = page
            .capture_element("#form-sample")
            .expect("Capture horizontal form in Light theme");
        assert_still_matches(&server_spec("horizontal-light"), &horizontal_light);
        assert_ne!(
            vertical_light, horizontal_light,
            "Horizontal layout must differ visually from default vertical layout"
        );

        page.set_theme("dark");
        page.assert_no_errors("form-web-horizontal-dark");
        let horizontal_dark = page
            .capture_element("#form-sample")
            .expect("Capture horizontal form in Dark theme");
        assert_still_matches(&server_spec("horizontal-dark"), &horizontal_dark);
        assert_ne!(
            horizontal_light, horizontal_dark,
            "Horizontal layout Light and Dark crops must differ"
        );

        page.set_theme("light");
        page.click_id("form-options");
        page.wait_for_condition(
            "options menu reopened for columns toggle",
            "Boolean(document.getElementById('form-option-columns'))",
        );
        page.click_id("form-option-columns");
        page.wait_for_condition(
            "options menu closed after toggling multiple columns",
            "!document.getElementById('form-options-menu')",
        );
        page.settle_reactive();
        page.assert_no_errors("form-web-horizontal-multicolumn-light");

        let horiz_multi_light = page
            .capture_element("#form-sample")
            .expect("Capture horizontal multi-column form in Light theme");
        assert_still_matches(
            &server_spec("horizontal-multicolumn-light"),
            &horiz_multi_light,
        );
        assert_ne!(
            horizontal_light, horiz_multi_light,
            "Horizontal multi-column layout must differ from single-column horizontal layout"
        );

        page.click_id("form-options");
        page.wait_for_condition(
            "options menu reopened to turn off horizontal layout",
            "Boolean(document.getElementById('form-option-horizontal'))",
        );
        page.click_id("form-option-horizontal");
        page.wait_for_condition(
            "options menu closed for vertical multi-column layout",
            "!document.getElementById('form-options-menu')",
        );
        page.settle_reactive();
        page.assert_no_errors("form-web-multicolumn-light");

        let multi_light = page
            .capture_element("#form-sample")
            .expect("Capture vertical multi-column form in Light theme");
        assert_still_matches(&server_spec("multicolumn-light"), &multi_light);
        assert_ne!(
            vertical_light, multi_light,
            "Multi-column layout must differ visually from default single-column layout"
        );

        page.set_theme("dark");
        page.assert_no_errors("form-web-multicolumn-dark");
        let multi_dark = page
            .capture_element("#form-sample")
            .expect("Capture vertical multi-column form in Dark theme");
        assert_still_matches(&server_spec("multicolumn-dark"), &multi_dark);
        assert_ne!(
            multi_light, multi_dark,
            "Multi-column layout Light and Dark crops must differ"
        );
    });
}

#[test]
fn form_web_size_variants() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Form");
        page.set_theme("light");

        page.click_id("form-size");
        page.wait_for_condition(
            "size menu popup visible",
            "Boolean(document.getElementById('form-size-menu') && document.getElementById('form-size-xsmall'))",
        );
        page.settle_reactive();
        page.assert_no_errors("form-web-size-menu-light");

        let size_menu_light = page
            .capture_element("#form-size-menu")
            .expect("Capture open Size menu in Light theme");
        assert_still_matches(&server_spec("size-menu-light"), &size_menu_light);

        page.click_id("form-size-xsmall");
        page.wait_for_text("form-size", "Size: XSmall");
        page.settle_reactive();
        page.assert_no_errors("form-web-size-xsmall-light");

        let xsmall_light = page
            .capture_element("#form-sample")
            .expect("Capture XSmall form in Light theme");
        assert_still_matches(&server_spec("size-xsmall-light"), &xsmall_light);

        page.set_theme("dark");
        page.assert_no_errors("form-web-size-xsmall-dark");
        let xsmall_dark = page
            .capture_element("#form-sample")
            .expect("Capture XSmall form in Dark theme");
        assert_still_matches(&server_spec("size-xsmall-dark"), &xsmall_dark);
        assert_ne!(
            xsmall_light, xsmall_dark,
            "XSmall form Light and Dark crops must differ"
        );

        page.set_theme("light");
        page.click_id("form-size");
        page.wait_for_condition(
            "Large size option visible",
            "Boolean(document.getElementById('form-size-large'))",
        );
        page.click_id("form-size-large");
        page.wait_for_text("form-size", "Size: Large");
        page.settle_reactive();
        page.assert_no_errors("form-web-size-large-light");

        let large_light = page
            .capture_element("#form-sample")
            .expect("Capture Large form in Light theme");
        assert_still_matches(&server_spec("size-large-light"), &large_light);
        assert_ne!(
            xsmall_light, large_light,
            "XSmall and Large form variants must differ visually"
        );

        page.set_theme("dark");
        page.assert_no_errors("form-web-size-large-dark");
        let large_dark = page
            .capture_element("#form-sample")
            .expect("Capture Large form in Dark theme");
        assert_still_matches(&server_spec("size-large-dark"), &large_dark);
        assert_ne!(
            large_light, large_dark,
            "Large form Light and Dark crops must differ"
        );
    });
}

#[test]
fn form_web_birthday_picker_interaction() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Form");
        page.set_theme("light");

        let closed_light = page
            .capture_element("#form-birthday-field")
            .expect("Capture initial closed Birthday field");

        page.click_id("form-birthday-open");
        page.wait_for_condition(
            "birthday calendar dropdown visible",
            "Boolean(document.getElementById('form-birthday-popup') && document.getElementById('form-birthday-month-label') && document.getElementById('form-birthday-year-label'))",
        );
        page.settle_reactive();
        page.assert_no_errors("form-web-birthday-open-light");

        let open_light = page
            .capture_element("#form-birthday-popup")
            .expect("Capture open Birthday picker popup in Light theme");
        assert_still_matches(&server_spec("birthday-open-light"), &open_light);
        assert_ne!(
            closed_light, open_light,
            "Opening the Birthday picker must change the field visually"
        );

        page.set_theme("dark");
        page.assert_no_errors("form-web-birthday-open-dark");
        let open_dark = page
            .capture_element("#form-birthday-popup")
            .expect("Capture open Birthday picker popup in Dark theme");
        assert_still_matches(&server_spec("birthday-open-dark"), &open_dark);
        assert_ne!(
            open_light, open_dark,
            "Open Birthday picker Light and Dark crops must differ"
        );

        page.set_theme("light");
        page.eval(
            "(() => { \
                const btn = document.querySelector('[id^=\"form-birthday-\"][id$=\"-15\"]'); \
                if (!btn) throw new Error('Missing day 15 button in birthday calendar'); \
                btn.click(); \
            })()",
        );
        page.wait_for_condition(
            "birthday value updated after selecting day 15",
            "(() => { \
                const val = document.getElementById('form-birthday-value'); \
                return Boolean(val) && val.textContent.trim().endsWith('/15'); \
            })()",
        );
        page.settle_reactive();
        page.assert_no_errors("form-web-birthday-selected-light");

        let selected_light = page
            .capture_element("#form-birthday-field")
            .expect("Capture selected Birthday field in Light theme");
        assert_still_matches(&server_spec("birthday-selected-light"), &selected_light);
        assert_ne!(
            closed_light, selected_light,
            "Selecting a birthday date must update the field visually"
        );
    });
}

#[test]
fn form_web_theme_color_interaction() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Form");
        page.set_theme("light");

        let initial_light = page
            .capture_element("#form-color-field")
            .expect("Capture initial Theme color field");

        page.click_id("form-theme-color");
        page.wait_for_condition(
            "theme color popup visible",
            "Boolean(document.getElementById('form-color-popup') && document.getElementById('form-color-shade-ef4444'))",
        );
        page.settle_reactive();
        page.assert_no_errors("form-web-color-open-light");

        let popup_light = page
            .capture_element("#form-color-popup")
            .expect("Capture open Theme color popup in Light theme");
        assert_still_matches(&server_spec("color-popup-light"), &popup_light);

        page.set_theme("dark");
        page.assert_no_errors("form-web-color-open-dark");
        let popup_dark = page
            .capture_element("#form-color-popup")
            .expect("Capture open Theme color popup in Dark theme");
        assert_still_matches(&server_spec("color-popup-dark"), &popup_dark);
        assert_ne!(
            popup_light, popup_dark,
            "Theme color popup Light and Dark crops must differ"
        );

        page.set_theme("light");
        page.click_id("form-color-shade-ef4444");
        page.wait_for_text("form-theme-color-value", "#EF4444");
        page.settle_reactive();
        page.assert_no_errors("form-web-color-selected-light");

        let selected_light = page
            .capture_element("#form-color-field")
            .expect("Capture updated Theme color field in Light theme");
        assert_still_matches(&server_spec("color-selected-light"), &selected_light);
        assert_ne!(
            initial_light, selected_light,
            "Selecting a new Theme color swatch must change the field visually"
        );

        page.set_theme("dark");
        page.assert_no_errors("form-web-color-selected-dark");
        let selected_dark = page
            .capture_element("#form-color-field")
            .expect("Capture updated Theme color field in Dark theme");
        assert_still_matches(&server_spec("color-selected-dark"), &selected_dark);
        assert_ne!(
            selected_light, selected_dark,
            "Updated Theme color Light and Dark crops must differ"
        );
    });
}

#[test]
fn form_web_linked_newsletter_and_future_events() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Form");
        page.set_theme("light");

        let initial_switch = page
            .capture_element("#form-newsletter-field")
            .expect("Capture initial Newsletter switch field");
        let initial_checkbox = page
            .capture_element("#form-future-events-field")
            .expect("Capture initial Future events checkbox field");

        page.click_id("form-newsletter");
        page.wait_for_condition(
            "newsletter and future events checked",
            "Boolean(document.getElementById('form-newsletter')?.checked && document.getElementById('form-future-events')?.checked)",
        );
        page.settle_reactive();
        // Wait for any CSS switch transition to finish so the checked still is deterministic.
        std::thread::sleep(std::time::Duration::from_millis(250));
        page.assert_no_errors("form-web-newsletter-checked-light");

        let checked_switch = page
            .capture_element("#form-newsletter-field")
            .expect("Capture checked Newsletter switch field in Light theme");
        let checked_checkbox = page
            .capture_element("#form-future-events-field")
            .expect("Capture linked Future events checkbox field in Light theme");

        assert_still_matches(&server_spec("newsletter-checked-light"), &checked_switch);
        assert_still_matches(
            &server_spec("future-events-checked-light"),
            &checked_checkbox,
        );
        assert_ne!(
            initial_switch, checked_switch,
            "Toggling Newsletter switch must change it visually"
        );
        assert_ne!(
            initial_checkbox, checked_checkbox,
            "Toggling Newsletter switch must also check Future events checkbox visually"
        );

        page.set_theme("dark");
        std::thread::sleep(std::time::Duration::from_millis(250));
        page.assert_no_errors("form-web-newsletter-checked-dark");
        let checked_switch_dark = page
            .capture_element("#form-newsletter-field")
            .expect("Capture checked Newsletter switch field in Dark theme");
        let checked_checkbox_dark = page
            .capture_element("#form-future-events-field")
            .expect("Capture linked Future events checkbox field in Dark theme");
        assert_still_matches(
            &server_spec("newsletter-checked-dark"),
            &checked_switch_dark,
        );
        assert_still_matches(
            &server_spec("future-events-checked-dark"),
            &checked_checkbox_dark,
        );
    });
}
