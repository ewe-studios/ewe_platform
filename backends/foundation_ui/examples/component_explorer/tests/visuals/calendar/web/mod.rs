//! Web visual acceptance tests for the `Calendar` component.
//!
//! Captures live focused element crops for every Calendar section and interactive
//! state (single selection, multi-month paging, month/year picker grids, disabled
//! dates) in Light and Dark themes without self-bootstrapping references.

use std::io::Cursor;

use foundation_ui_native::inspect::visual::VisualCaptureConfig;
use image::ImageReader;

use crate::harness::web::with_web_session;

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

#[test]
fn calendar_web_sections_light_and_dark() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Calendar");

        for (selector, label) in [
            ("#calendar-single-frame", "Single month"),
            ("#calendar-multiple-frame", "Multiple months"),
            ("#calendar-disabled-frame", "Disabled dates"),
        ] {
            page.set_theme("light");
            page.assert_no_errors(&format!("calendar-web-{label}-light"));
            let light = page
                .capture_element(selector)
                .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
            assert_non_uniform_crop(&light, &format!("{label} light"), config);

            page.set_theme("dark");
            page.assert_no_errors(&format!("calendar-web-{label}-dark"));
            let dark = page
                .capture_element(selector)
                .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
            assert_non_uniform_crop(&dark, &format!("{label} dark"), config);

            assert_ne!(light, dark, "{label} Light and Dark crops must differ");
        }
    });
}

#[test]
fn calendar_web_interactive_selection_and_pickers() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Calendar");
        page.set_theme("light");

        let initial = page
            .capture_element("#calendar-single-frame")
            .expect("Capture initial Single month frame");
        assert_non_uniform_crop(&initial, "single initial", config);

        page.click_id("calendar-single-2026-12-15");
        page.wait_for_condition(
            "day 15 selected",
            "document.getElementById('calendar-single-2026-12-15')?.getAttribute('aria-pressed') === 'true'",
        );
        page.settle_reactive();
        let selected = page
            .capture_element("#calendar-single-frame")
            .expect("Capture Single month after selecting day 15");
        assert_ne!(
            initial, selected,
            "Day selection must update Single month crop"
        );

        page.click_id("calendar-single-month");
        page.wait_for_condition(
            "month picker grid visible",
            "document.getElementById('calendar-single-pick-month-1') !== null",
        );
        page.settle_reactive();
        let months_picker = page
            .capture_element("#calendar-single-frame")
            .expect("Capture 12-month picker grid");
        assert_non_uniform_crop(&months_picker, "months picker", config);
        assert_ne!(selected, months_picker);

        page.click_id("calendar-single-year");
        page.wait_for_condition(
            "year picker grid visible",
            "document.getElementById('calendar-single-pick-year-2026') !== null",
        );
        page.settle_reactive();
        let years_picker = page
            .capture_element("#calendar-single-frame")
            .expect("Capture 20-year picker grid");
        assert_non_uniform_crop(&years_picker, "years picker", config);
        assert_ne!(months_picker, years_picker);
    });
}
