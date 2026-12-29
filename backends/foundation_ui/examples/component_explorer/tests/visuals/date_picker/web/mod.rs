//! Web visual acceptance tests for the `DatePicker` component.
//!
//! Approved reference stills live in `tests/visuals/date_picker/web/references/`.
//! Each test captures a focused element crop for one section or interactive state.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, StillVisualSpec, VisualCaptureConfig, VisualPlatform, VisualRenderMode,
};

use crate::harness::{visuals_root, web::with_web_session};

fn server_spec(name: &str) -> StillVisualSpec {
    StillVisualSpec::new(visuals_root(), "date_picker", name, VisualPlatform::Web)
        .with_render_mode(VisualRenderMode::ServerRendered)
}

fn assert_section_light_and_dark(selector: &str, slug: &str, label: &str) {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("DatePicker");

        page.set_theme("light");
        page.assert_no_errors(&format!("date-picker-web-{slug}-light"));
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
        page.assert_no_errors(&format!("date-picker-web-{slug}-dark"));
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
fn date_picker_web_default_section() {
    assert_section_light_and_dark("#date-picker-sec-default-frame", "default", "Default");
}

#[test]
fn date_picker_web_datetime_section() {
    assert_section_light_and_dark(
        "#date-picker-sec-datetime-frame",
        "datetime",
        "Date and time",
    );
}

#[test]
fn date_picker_web_disabled_section() {
    assert_section_light_and_dark(
        "#date-picker-sec-disabled-frame",
        "disabled",
        "Disabled dates",
    );
}

#[test]
fn date_picker_web_range_section() {
    assert_section_light_and_dark("#date-picker-sec-range-frame", "range", "Date range");
}

#[test]
fn date_picker_web_empty_range_section() {
    assert_section_light_and_dark(
        "#date-picker-sec-empty-range-frame",
        "empty-range",
        "Empty range",
    );
}

#[test]
fn date_picker_web_year_range_section() {
    assert_section_light_and_dark(
        "#date-picker-sec-year-range-frame",
        "year-range",
        "Year range",
    );
}

#[test]
fn date_picker_web_custom_style_section() {
    assert_section_light_and_dark(
        "#date-picker-sec-custom-frame",
        "custom-style",
        "Custom style",
    );
}

#[test]
fn date_picker_web_interactive_default_popover_and_selection() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("DatePicker");
        page.set_theme("light");

        let initial_frame = page
            .capture_element("#date-picker-sec-default-frame")
            .expect("Capture initial Default frame before opening popover");

        page.click_id("date-picker-default-open");
        page.wait_for_condition(
            "default date picker calendar popover visible",
            "Boolean(document.getElementById('date-picker-default-popup') && document.getElementById('date-picker-default-presets'))",
        );
        page.settle_reactive();
        page.assert_no_errors("date-picker-web-popover-default-light");

        let popup_light = page
            .capture_element("#date-picker-default-popup")
            .expect("Capture open Default calendar popover in Light theme");
        assert_still_matches(&server_spec("popover-default-light"), &popup_light);

        page.set_theme("dark");
        page.assert_no_errors("date-picker-web-popover-default-dark");
        let popup_dark = page
            .capture_element("#date-picker-default-popup")
            .expect("Capture open Default calendar popover in Dark theme");
        assert_still_matches(&server_spec("popover-default-dark"), &popup_dark);
        assert_ne!(
            popup_light, popup_dark,
            "Open Default calendar popover Light and Dark crops must differ"
        );

        page.set_theme("light");
        page.click_id("date-picker-default-prev");
        page.wait_for_condition(
            "default date picker navigated to previous month",
            "Boolean(document.getElementById('date-picker-default-popup') && document.getElementById('date-picker-default-month')?.textContent?.trim() === 'November')",
        );
        page.settle_reactive();
        page.assert_no_errors("date-picker-web-popover-month-nav-light");

        let nav_popup_light = page
            .capture_element("#date-picker-default-popup")
            .expect("Capture Default calendar popover after previous-month navigation");
        assert_still_matches(&server_spec("popover-month-nav-light"), &nav_popup_light);
        assert_ne!(
            popup_light, nav_popup_light,
            "Navigating to the previous month must change the calendar popover visually"
        );

        page.click_id("date-picker-default-last-7");
        page.wait_for_condition(
            "date picker value updated from preset",
            "Boolean(document.getElementById('date-picker-value') && document.getElementById('date-picker-value').textContent.includes('Some('))",
        );
        page.settle_reactive();
        page.assert_no_errors("date-picker-web-preset-selected-light");

        let selected_frame = page
            .capture_element("#date-picker-sec-default-frame")
            .expect("Capture Default frame after selecting Last Week preset");
        assert_still_matches(&server_spec("default-selected-light"), &selected_frame);
        assert_ne!(
            initial_frame, selected_frame,
            "Selecting a preset must change the Default frame visually"
        );

        page.click_id("date-picker-default-clear");
        page.wait_for_text("date-picker-default-value", "Choose a date");
        page.settle_reactive();
        page.assert_no_errors("date-picker-web-default-cleared-light");

        let cleared_frame = page
            .capture_element("#date-picker-sec-default-frame")
            .expect("Capture Default frame after clearing date");
        assert_still_matches(&server_spec("default-cleared-light"), &cleared_frame);
        assert_ne!(
            selected_frame, cleared_frame,
            "Clearing the date must change the Default frame visually"
        );
    });
}

#[test]
fn date_picker_web_interactive_datetime_and_range_popovers() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("DatePicker");
        page.set_theme("light");

        page.click_id("date-picker-minute-open");
        page.wait_for_condition(
            "date and time popover visible",
            "Boolean(document.getElementById('date-picker-minute-popup') && document.getElementById('date-picker-minute-time-row'))",
        );
        page.settle_reactive();
        page.assert_no_errors("date-picker-web-popover-datetime-light");

        let datetime_popup_light = page
            .capture_element("#date-picker-minute-popup")
            .expect("Capture open Date and time popover in Light theme");
        assert_still_matches(
            &server_spec("popover-datetime-light"),
            &datetime_popup_light,
        );

        page.set_theme("dark");
        page.assert_no_errors("date-picker-web-popover-datetime-dark");
        let datetime_popup_dark = page
            .capture_element("#date-picker-minute-popup")
            .expect("Capture open Date and time popover in Dark theme");
        assert_still_matches(&server_spec("popover-datetime-dark"), &datetime_popup_dark);
        assert_ne!(
            datetime_popup_light, datetime_popup_dark,
            "Date and time popover Light and Dark crops must differ"
        );

        page.set_theme("light");
        page.click_id("date-picker-minute-open");
        page.wait_for_condition(
            "date and time popover closed",
            "document.getElementById('date-picker-minute-popup') === null",
        );
        page.click_id("date-picker-filled-open");
        page.wait_for_condition(
            "date range two-month popover visible",
            "Boolean(document.getElementById('date-picker-filled-popup') && document.getElementById('date-picker-filled-presets'))",
        );
        page.settle_reactive();
        page.assert_no_errors("date-picker-web-popover-range-light");

        let range_popup_light = page
            .capture_element("#date-picker-filled-popup")
            .expect("Capture open Date range popover in Light theme");
        assert_still_matches(&server_spec("popover-range-light"), &range_popup_light);

        page.set_theme("dark");
        page.assert_no_errors("date-picker-web-popover-range-dark");
        let range_popup_dark = page
            .capture_element("#date-picker-filled-popup")
            .expect("Capture open Date range popover in Dark theme");
        assert_still_matches(&server_spec("popover-range-dark"), &range_popup_dark);
        assert_ne!(
            range_popup_light, range_popup_dark,
            "Date range popover Light and Dark crops must differ"
        );

        page.set_theme("light");
        page.click_id("date-picker-filled-open");
        page.wait_for_condition(
            "date range two-month popover closed",
            "document.getElementById('date-picker-filled-popup') === null",
        );
        let empty_range_before = page
            .capture_element("#date-picker-sec-empty-range-frame")
            .expect("Capture Empty range frame before selection");
        page.click_id("date-picker-range-open");
        page.wait_for_condition(
            "empty range calendar popover visible",
            "Boolean(document.getElementById('date-picker-range-popup'))",
        );
        page.click_id("date-picker-range-calendar-2026-12-10");
        page.wait_for_condition(
            "first range endpoint selected",
            "document.getElementById('date-picker-range-calendar-2026-12-10')?.getAttribute('aria-pressed') === 'true'",
        );
        page.settle_reactive();
        page.click_id("date-picker-range-calendar-2026-12-14");
        page.wait_for_condition(
            "empty range selection committed",
            "Boolean(document.getElementById('date-picker-range-popup') === null && document.getElementById('date-picker-range-value')?.textContent?.includes(' - '))",
        );
        page.settle_reactive();
        page.assert_no_errors("date-picker-web-range-selected-light");

        let range_selected_light = page
            .capture_element("#date-picker-sec-empty-range-frame")
            .expect("Capture Empty range frame after selecting range");
        assert_still_matches(&server_spec("range-selected-light"), &range_selected_light);
        assert_ne!(
            empty_range_before, range_selected_light,
            "Selecting a date range must change the Empty range frame visually"
        );
    });
}

#[test]
fn date_picker_web_interactive_disabled_dates_popover() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("DatePicker");
        page.set_theme("light");

        page.click_id("date-picker-interval-open");
        page.wait_for_condition(
            "disabled dates popover visible",
            "Boolean(document.getElementById('date-picker-interval-popup'))",
        );
        page.settle_reactive();
        page.assert_no_errors("date-picker-web-popover-disabled-light");

        let disabled_popup_light = page
            .capture_element("#date-picker-interval-popup")
            .expect("Capture open Disabled dates popover in Light theme");
        assert_still_matches(
            &server_spec("popover-disabled-light"),
            &disabled_popup_light,
        );

        page.set_theme("dark");
        page.assert_no_errors("date-picker-web-popover-disabled-dark");
        let disabled_popup_dark = page
            .capture_element("#date-picker-interval-popup")
            .expect("Capture open Disabled dates popover in Dark theme");
        assert_still_matches(&server_spec("popover-disabled-dark"), &disabled_popup_dark);
        assert_ne!(
            disabled_popup_light, disabled_popup_dark,
            "Disabled dates popover Light and Dark crops must differ"
        );
    });
}

#[test]
fn date_picker_web_size_variants() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("DatePicker");
        page.set_theme("light");

        page.click_id("date-picker-size");
        page.wait_for_condition(
            "date picker size menu visible",
            "Boolean(document.getElementById('date-picker-size-menu') && document.getElementById('date-picker-size-xsmall'))",
        );
        page.settle_reactive();
        page.assert_no_errors("date-picker-web-size-menu-light");

        let menu_light = page
            .capture_element("#date-picker-size-menu")
            .expect("Capture open Size menu popover in Light theme");
        assert_still_matches(&server_spec("size-menu-light"), &menu_light);

        page.click_id("date-picker-size-xsmall");
        page.wait_for_text("date-picker-size", "Size: XSmall");
        page.settle_reactive();
        page.assert_no_errors("date-picker-web-size-xsmall");

        let xsmall_frame = page
            .capture_element("#date-picker-sec-default-frame")
            .expect("Capture XSmall Default frame");
        assert_still_matches(&server_spec("size-xsmall-light"), &xsmall_frame);

        page.click_id("date-picker-size");
        page.wait_for_condition(
            "Small size option visible",
            "Boolean(document.getElementById('date-picker-size-small'))",
        );
        page.click_id("date-picker-size-small");
        page.wait_for_text("date-picker-size", "Size: Small");
        page.settle_reactive();
        page.assert_no_errors("date-picker-web-size-small");

        let small_frame = page
            .capture_element("#date-picker-sec-default-frame")
            .expect("Capture Small Default frame");
        assert_still_matches(&server_spec("size-small-light"), &small_frame);

        page.click_id("date-picker-size");
        page.wait_for_condition(
            "Large size option visible",
            "Boolean(document.getElementById('date-picker-size-large'))",
        );
        page.click_id("date-picker-size-large");
        page.wait_for_text("date-picker-size", "Size: Large");
        page.settle_reactive();
        page.assert_no_errors("date-picker-web-size-large");

        let large_frame = page
            .capture_element("#date-picker-sec-default-frame")
            .expect("Capture Large Default frame");
        assert_still_matches(&server_spec("size-large-light"), &large_frame);

        assert_ne!(
            xsmall_frame, large_frame,
            "XSmall and Large DatePicker variants must differ visually"
        );
    });
}
