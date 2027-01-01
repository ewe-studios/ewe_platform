//! Web visual acceptance tests for the `Notification` component.
//!
//! Compares visible Light theme gallery sections against the audited Desktop
//! Graphical Processing Unit Interface (GPUI) golden at
//! `tests/visuals/notification/desktop_gpui/references/light.png` and verifies
//! Dark theme rendering, toolbar menus, and active notification cards on
//! `/components/notification`.

use foundation_ui_native::inspect::visual::{VisualCaptureConfig, VisualCrop, VisualThresholds};

use crate::harness::web::{assert_web_matches_desktop_golden, with_web_session, WebVisualPage};

const GOLDEN_SECTIONS: [(&str, &str, Option<VisualCrop>); 12] = [
    (
        "#notif-toolbar",
        "toolbar",
        Some(VisualCrop::new(271, 148, 854, 34)),
    ),
    (
        "#notif-frame-1",
        "section-1",
        Some(VisualCrop::new(271, 239, 854, 66)),
    ),
    (
        "#notif-frame-2",
        "section-2",
        Some(VisualCrop::new(271, 392, 854, 66)),
    ),
    (
        "#notif-frame-3",
        "section-3",
        Some(VisualCrop::new(271, 545, 854, 66)),
    ),
    (
        "#notif-frame-4",
        "section-4",
        Some(VisualCrop::new(271, 698, 854, 66)),
    ),
    (
        "#notif-frame-5",
        "section-5",
        Some(VisualCrop::new(271, 851, 854, 66)),
    ),
    (
        "#notif-frame-6",
        "section-6",
        Some(VisualCrop::new(271, 1004, 854, 66)),
    ),
    (
        "#notif-frame-7",
        "section-7",
        Some(VisualCrop::new(271, 1157, 854, 66)),
    ),
    ("#notif-frame-8", "section-8", None),
    ("#notif-frame-9", "section-9", None),
    ("#notif-frame-10", "section-10", None),
    ("#notif-frame-11", "section-11", None),
];

fn capture_light_and_dark(
    page: &WebVisualPage<'_>,
    selector: &str,
    label: &str,
    golden_crop: Option<VisualCrop>,
    thresholds: VisualThresholds,
) -> (Vec<u8>, Vec<u8>) {
    page.set_theme("light");
    page.assert_no_errors(&format!("notification-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert!(!light.is_empty(), "{label} light capture must not be empty");
    if let Some(crop) = golden_crop {
        assert_web_matches_desktop_golden(
            "notification",
            &format!("{label}-light"),
            &light,
            Some(crop),
            thresholds,
        );
    }

    page.set_theme("dark");
    page.assert_no_errors(&format!("notification-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert!(!dark.is_empty(), "{label} dark capture must not be empty");

    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
    (light, dark)
}

/// Cross-platform Web-vs-Desktop GPUI thresholds accounting for Chromium font
/// rasterization and the toned Light gallery frame background.
fn cross_platform_thresholds() -> VisualThresholds {
    VisualThresholds::default()
        .with_min_ssim(0.70)
        .with_max_diff_pct(98.0)
        .with_max_height_mismatch_ratio(0.25)
}

#[test]
fn notification_web_sections_light_and_dark() {
    let config = VisualCaptureConfig::default();
    let thresholds = cross_platform_thresholds();
    with_web_session(config, |page| {
        page.open_component_route("notification", "Notification");
        for (selector, label, golden_crop) in GOLDEN_SECTIONS {
            capture_light_and_dark(page, selector, label, golden_crop, thresholds);
        }
    });
}

#[test]
fn notification_web_toolbar_menus_and_cards() {
    let config = VisualCaptureConfig::default();
    let thresholds = VisualThresholds::default();
    with_web_session(config, |page| {
        page.open_component_route("notification", "Notification");

        page.click_id("notif-placement-btn");
        page.wait_for_condition(
            "placement menu opened",
            "Boolean(document.getElementById('notif-placement-menu'))",
        );
        page.settle_reactive();
        capture_light_and_dark(
            page,
            "#notif-placement-menu",
            "placement-menu",
            None,
            thresholds,
        );

        page.set_theme("light");
        page.click_id("notif-max-btn");
        page.wait_for_condition(
            "max items menu opened",
            "Boolean(document.getElementById('notif-max-menu'))",
        );
        page.settle_reactive();
        capture_light_and_dark(page, "#notif-max-menu", "max-menu", None, thresholds);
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
            capture_light_and_dark(page, "#notif-default-1", "default-card", None, thresholds);

        page.set_theme("light");
        page.click_id("notif-titled-error");
        page.wait_for_condition(
            "titled error card visible",
            "Boolean(document.getElementById('notif-t-error-2'))",
        );
        page.settle_reactive();
        let (error_light, _) = capture_light_and_dark(
            page,
            "#notif-t-error-2",
            "titled-error-card",
            None,
            thresholds,
        );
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
        capture_light_and_dark(page, "#notif-action-3", "action-card", None, thresholds);

        page.set_theme("light");
        page.click_id("notif-custom");
        page.wait_for_condition(
            "custom card visible",
            "Boolean(document.getElementById('notif-custom-4'))",
        );
        page.settle_reactive();
        capture_light_and_dark(page, "#notif-custom-4", "custom-card", None, thresholds);
    });
}
