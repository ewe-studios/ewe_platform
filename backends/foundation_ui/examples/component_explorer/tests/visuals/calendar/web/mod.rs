//! Web visual acceptance tests for the `Calendar` component.
//!
//! Opens the direct `/components/calendar` route, compares Light theme
//! Calendar sections against the audited Desktop GPUI golden crops, and
//! verifies Dark theme rendering and interactive day/month/year pickers.

use foundation_ui_native::inspect::visual::{VisualCaptureConfig, VisualCrop, VisualThresholds};

use crate::harness::web::{assert_web_matches_desktop_golden, with_web_session};

/// Cross-platform Web-vs-Desktop GPUI thresholds for Calendar sections
/// (accounts for wider 3-month horizontal column spacing and Chromium font metrics).
fn cross_platform_thresholds() -> VisualThresholds {
    VisualThresholds::default()
        .with_min_ssim(0.60)
        .with_max_diff_pct(18.0)
        .with_max_height_mismatch_ratio(0.25)
}

#[test]
fn calendar_web_sections_light_and_dark() {
    let config = VisualCaptureConfig::default().with_viewport(1141, 900);
    with_web_session(config, |page| {
        page.open_component_route("calendar", "Calendar");

        for (selector, label, desktop_crop) in [
            (
                "#calendar-single-frame",
                "single-month",
                VisualCrop::new(260, 195, 865, 315),
            ),
            (
                "#calendar-multiple-frame",
                "multiple-months",
                VisualCrop::new(260, 565, 865, 360),
            ),
            (
                "#calendar-disabled-frame",
                "disabled-dates",
                VisualCrop::new(260, 980, 865, 315),
            ),
        ] {
            page.set_theme("light");
            page.assert_no_errors(&format!("calendar-web-{label}-light"));
            let light = page
                .capture_element(selector)
                .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
            assert_web_matches_desktop_golden(
                "calendar",
                &format!("{label}-light"),
                &light,
                Some(desktop_crop),
                cross_platform_thresholds(),
            );

            page.set_theme("dark");
            page.assert_no_errors(&format!("calendar-web-{label}-dark"));
            let dark = page
                .capture_element(selector)
                .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
            assert_ne!(light, dark, "{label} Light and Dark crops must differ");
        }
    });
}

#[test]
fn calendar_web_interactive_selection_and_pickers() {
    let config = VisualCaptureConfig::default().with_viewport(1141, 900);
    with_web_session(config, |page| {
        page.open_component_route("calendar", "Calendar");
        page.set_theme("light");

        let initial = page
            .capture_element("#calendar-single-frame")
            .expect("Capture initial Single month frame");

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
        assert_ne!(months_picker, years_picker);
    });
}
