//! Web visual acceptance tests for the `Select` component.
//!
//! Approved reference stills live in `tests/visuals/select/web/references/`.
//! Each test captures a focused element crop for one section or interactive state.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, StillVisualSpec, VisualCaptureConfig, VisualPlatform, VisualRenderMode,
};

use crate::harness::{visuals_root, web::with_web_session};

fn server_spec(name: &str) -> StillVisualSpec {
    StillVisualSpec::new(visuals_root(), "select", name, VisualPlatform::Web)
        .with_render_mode(VisualRenderMode::ServerRendered)
}

fn assert_section_light_and_dark(selector: &str, slug: &str, label: &str) {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Select");

        page.set_theme("light");
        page.assert_no_errors(&format!("select-web-{slug}-light"));
        let light_png = page.capture_element(selector).unwrap_or_else(|error| {
            panic!("Capture cropped {label} frame in Light theme: {error}")
        });
        let light_report = assert_still_matches(&server_spec(&format!("{slug}-light")), &light_png);
        assert!(
            light_report.compared_width < config.viewport_width
                || light_report.compared_height < config.viewport_height,
            "{label} crop must slice down from the full viewport"
        );

        page.set_theme("dark");
        page.assert_no_errors(&format!("select-web-{slug}-dark"));
        let dark_png = page
            .capture_element(selector)
            .unwrap_or_else(|error| panic!("Capture cropped {label} frame in Dark theme: {error}"));
        assert_still_matches(&server_spec(&format!("{slug}-dark")), &dark_png);

        assert_ne!(
            light_png, dark_png,
            "{label} Light and Dark crops must differ"
        );
    });
}

#[test]
fn select_web_search_and_clear_section() {
    assert_section_light_and_dark(
        "#select-country-frame",
        "search-and-clear",
        "Search and clear",
    );
}

#[test]
fn select_web_menu_width_section() {
    assert_section_light_and_dark("#select-fruit-frame", "menu-width", "Menu width");
}

#[test]
fn select_web_disabled_section() {
    assert_section_light_and_dark("#select-locked-frame", "disabled", "Disabled");
}

#[test]
fn select_web_title_prefix_section() {
    assert_section_light_and_dark("#select-interface-frame", "title-prefix", "Title prefix");
}

#[test]
fn select_web_menu_height_section() {
    assert_section_light_and_dark("#select-compact-frame", "menu-height", "Menu height");
}

#[test]
fn select_web_variable_item_height_section() {
    assert_section_light_and_dark(
        "#var-select-location-frame",
        "variable-height",
        "Variable item height",
    );
}

#[test]
fn select_web_variable_long_text_section() {
    assert_section_light_and_dark(
        "#var-select-channel-frame",
        "variable-long-text",
        "Variable item height with long text",
    );
}

#[test]
fn select_web_search_section() {
    assert_section_light_and_dark("#select-language-frame", "search", "Search");
}

#[test]
fn select_web_empty_section() {
    assert_section_light_and_dark("#select-empty-frame", "empty", "Empty");
}

#[test]
fn select_web_custom_appearance_section() {
    assert_section_light_and_dark(
        "#select-region-frame",
        "custom-appearance",
        "Custom appearance",
    );
}

#[test]
fn select_web_values_section() {
    assert_section_light_and_dark("#select-values-frame", "values", "Values");
}

#[test]
fn select_web_interactive_dropdown_open_and_selection() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Select");
        page.set_theme("light");

        let initial_frame = page
            .capture_element("#select-fruit-frame")
            .expect("Capture initial Menu width frame before opening dropdown");

        page.click_id("select-fruit-trigger");
        page.wait_for_condition(
            "fruit select dropdown visible",
            "Boolean(document.getElementById('select-fruit-menu') && document.getElementById('select-fruit-apple'))",
        );
        page.settle_reactive();
        page.assert_no_errors("select-web-dropdown-open-light");

        let popup_light = page
            .capture_element("#select-fruit-menu")
            .expect("Capture open Menu width dropdown popup in Light theme");
        assert_still_matches(&server_spec("dropdown-open-light"), &popup_light);

        page.set_theme("dark");
        page.assert_no_errors("select-web-dropdown-open-dark");
        let popup_dark = page
            .capture_element("#select-fruit-menu")
            .expect("Capture open Menu width dropdown popup in Dark theme");
        assert_still_matches(&server_spec("dropdown-open-dark"), &popup_dark);
        assert_ne!(
            popup_light, popup_dark,
            "Open dropdown Light and Dark crops must differ"
        );

        page.set_theme("light");
        page.click_id("select-fruit-apple");
        page.wait_for_text("select-fruit-summary", "fruit: Some(\"Apple\")");
        page.settle_reactive();
        page.assert_no_errors("select-web-fruit-selected-light");

        let selected_frame = page
            .capture_element("#select-fruit-frame")
            .expect("Capture Menu width frame after selecting Apple");
        assert_still_matches(&server_spec("fruit-selected-light"), &selected_frame);
        assert_ne!(
            initial_frame, selected_frame,
            "Selecting Apple must change the Menu width frame visually"
        );
    });
}

#[test]
fn select_web_interactive_searchable_and_clear() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Select");
        page.set_theme("light");

        let initial_frame = page
            .capture_element("#select-country-frame")
            .expect("Capture initial Search and clear frame");

        page.click_id("select-country-trigger");
        page.wait_for_condition(
            "country searchable popup visible",
            "Boolean(document.getElementById('select-country-menu') && document.getElementById('select-country-query'))",
        );
        page.settle_reactive();
        page.assert_no_errors("select-web-searchable-popup-light");

        let popup_light = page
            .capture_element("#select-country-menu")
            .expect("Capture open Search and clear popup in Light theme");
        assert_still_matches(&server_spec("searchable-popup-light"), &popup_light);

        page.click_id("select-clear-country");
        page.wait_for_text("select-country-summary", "Country: None");
        page.settle_reactive();
        page.assert_no_errors("select-web-country-cleared-light");

        let cleared_frame = page
            .capture_element("#select-country-frame")
            .expect("Capture Search and clear frame after clearing selection");
        assert_still_matches(
            &server_spec("search-and-clear-cleared-light"),
            &cleared_frame,
        );
        assert_ne!(
            initial_frame, cleared_frame,
            "Clearing Country must change the Search and clear frame visually"
        );
    });
}

#[test]
fn select_web_interactive_variable_height_and_empty_popups() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Select");
        page.set_theme("light");

        page.click_id("var-select-location-trigger");
        page.wait_for_condition(
            "variable height popup visible",
            "Boolean(document.getElementById('var-select-location-menu') && document.getElementById('var-select-location-server'))",
        );
        page.settle_reactive();
        page.assert_no_errors("select-web-variable-height-popup-light");

        let variable_popup = page
            .capture_element("#var-select-location-menu")
            .expect("Capture open Variable item height popup in Light theme");
        assert_still_matches(&server_spec("variable-height-popup-light"), &variable_popup);

        page.click_id("select-empty-trigger");
        page.wait_for_condition(
            "empty select popup visible",
            "Boolean(document.getElementById('select-empty-menu') && document.getElementById('select-empty-empty'))",
        );
        page.settle_reactive();
        page.assert_no_errors("select-web-empty-popup-light");

        let empty_popup = page
            .capture_element("#select-empty-menu")
            .expect("Capture open Empty select popup in Light theme");
        assert_still_matches(&server_spec("empty-popup-light"), &empty_popup);
        assert_ne!(
            variable_popup, empty_popup,
            "Variable item height and Empty popups must differ visually"
        );
    });
}

#[test]
fn select_web_size_variants() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Select");
        page.set_theme("light");

        page.click_id("select-size");
        page.wait_for_condition(
            "size menu popup visible",
            "Boolean(document.getElementById('select-size-menu') && document.getElementById('select-size-extra-small'))",
        );
        page.settle_reactive();
        page.assert_no_errors("select-web-size-menu-light");

        let menu_light = page
            .capture_element("#select-size-menu")
            .expect("Capture open Size menu popup in Light theme");
        assert_still_matches(&server_spec("size-menu-light"), &menu_light);

        page.click_id("select-size-extra-small");
        page.wait_for_text("select-size", "Size: XSmall");
        page.settle_reactive();
        page.assert_no_errors("select-web-size-xsmall");

        let xsmall_frame = page
            .capture_element("#select-country-frame")
            .expect("Capture XSmall Search and clear frame");
        assert_still_matches(&server_spec("size-xsmall-light"), &xsmall_frame);

        page.click_id("select-size");
        page.wait_for_condition(
            "Small size option visible",
            "Boolean(document.getElementById('select-size-small'))",
        );
        page.click_id("select-size-small");
        page.wait_for_text("select-size", "Size: Small");
        page.settle_reactive();
        page.assert_no_errors("select-web-size-small");

        let small_frame = page
            .capture_element("#select-country-frame")
            .expect("Capture Small Search and clear frame");
        assert_still_matches(&server_spec("size-small-light"), &small_frame);

        page.click_id("select-size");
        page.wait_for_condition(
            "Large size option visible",
            "Boolean(document.getElementById('select-size-large'))",
        );
        page.click_id("select-size-large");
        page.wait_for_text("select-size", "Size: Large");
        page.settle_reactive();
        page.assert_no_errors("select-web-size-large");

        let large_frame = page
            .capture_element("#select-country-frame")
            .expect("Capture Large Search and clear frame");
        assert_still_matches(&server_spec("size-large-light"), &large_frame);

        assert_ne!(
            xsmall_frame, large_frame,
            "XSmall and Large Select variants must differ visually"
        );
    });
}
