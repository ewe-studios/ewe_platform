//! Web visual acceptance tests for the `StatusBar` component.
//!
//! Compares Light theme `StatusBar` tracks directly against their audited
//! Desktop Graphical Processing Unit Interface (GPUI) golden crops at
//! `tests/visuals/status_bar/desktop_gpui/references/light.png` and verifies
//! Dark theme rendering, open notice presentation, and theme contrast on
//! `/components/status-bar`.

use std::{fs, path::Path};

use foundation_ui_native::inspect::visual::{VisualCaptureConfig, VisualCrop, VisualThresholds};

use crate::harness::web::{assert_web_matches_desktop_golden, with_web_session, WebVisualPage};

const GOLDEN_BARS: [(&str, &str, VisualCrop); 7] = [
    (
        "#status-bar-editor",
        "editor-bar",
        VisualCrop::new(318, 220, 760, 29),
    ),
    (
        "#status-bar-app",
        "app-bar",
        VisualCrop::new(318, 382, 760, 29),
    ),
    (
        "#status-bar-align-1",
        "align-1-bar",
        VisualCrop::new(318, 544, 760, 28),
    ),
    (
        "#status-bar-align-2",
        "align-2-bar",
        VisualCrop::new(318, 596, 760, 28),
    ),
    (
        "#status-bar-align-3",
        "align-3-bar",
        VisualCrop::new(318, 648, 760, 28),
    ),
    (
        "#status-bar-align-4",
        "align-4-bar",
        VisualCrop::new(318, 700, 760, 28),
    ),
    (
        "#status-bar-align-5",
        "align-5-bar",
        VisualCrop::new(318, 752, 760, 28),
    ),
];

fn save_critic_artifact(file_name: &str, png_bytes: &[u8]) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(4)
        .expect("component_explorer sits 4 levels below workspace root")
        .join(".artefacts/status-bar-critic");
    fs::create_dir_all(&dir).expect("Create .artefacts/status-bar-critic directory");
    fs::write(dir.join(file_name), png_bytes).expect("Write StatusBar critic PNG");
}

fn capture_light_and_dark(
    page: &WebVisualPage<'_>,
    selector: &str,
    label: &str,
    golden_crop: VisualCrop,
    thresholds: VisualThresholds,
) -> (Vec<u8>, Vec<u8>) {
    page.set_theme("light");
    page.assert_no_errors(&format!("status-bar-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_web_matches_desktop_golden(
        "status_bar",
        &format!("{label}-light"),
        &light,
        Some(golden_crop),
        thresholds,
    );

    page.set_theme("dark");
    page.assert_no_errors(&format!("status-bar-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert!(!dark.is_empty(), "{label} dark capture must not be empty");

    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
    (light, dark)
}

/// Cross-platform Web-vs-Desktop GPUI thresholds for direct `StatusBar` track
/// crops without outer `.kit-alert-frame` margin tint.
fn cross_platform_thresholds() -> VisualThresholds {
    VisualThresholds::default()
        .with_min_ssim(0.75)
        .with_max_diff_pct(15.0)
        .with_max_height_mismatch_ratio(0.15)
}

#[test]
fn status_bar_web_all_section_frames_light_and_dark() {
    let config = VisualCaptureConfig::default().with_viewport(1141, 1000);
    let thresholds = cross_platform_thresholds();
    with_web_session(config, |page| {
        page.open_component_route("status-bar", "StatusBar");
        page.set_theme("light");
        save_critic_artifact("light.png", &page.capture_png_bytes());
        page.set_theme("dark");
        save_critic_artifact("dark.png", &page.capture_png_bytes());

        for (selector, label, golden_crop) in GOLDEN_BARS {
            capture_light_and_dark(page, selector, label, golden_crop, thresholds);
        }
    });
}

#[test]
fn status_bar_web_open_notice_renders_in_light_and_dark() {
    let config = VisualCaptureConfig::default().with_viewport(1141, 1000);
    with_web_session(config, |page| {
        page.open_component_route("status-bar", "StatusBar");
        page.set_theme("light");
        page.click_id("status-bar-branch");
        page.wait_for_text("status-bar-notice-title", "Switch branch");
        page.assert_no_errors("status-bar-web-notice-light");
        let overlaps_theme_toggle = page
            .eval(
                "(() => { \
                    const notice = document.getElementById('status-bar-notice')?.getBoundingClientRect(); \
                    const toggle = document.getElementById('catalog-theme')?.getBoundingClientRect(); \
                    if (!notice || !toggle) return true; \
                    return !(notice.right <= toggle.left || notice.left >= toggle.right \
                        || notice.bottom <= toggle.top || notice.top >= toggle.bottom); \
                })()",
            )
            .as_bool()
            .unwrap_or(true);
        assert!(
            !overlaps_theme_toggle,
            "Open StatusBar notice must not overlap the theme toggle button"
        );
        save_critic_artifact("open-notice-light.png", &page.capture_png_bytes());
        let light = page
            .capture_element("#status-bar-notice")
            .unwrap_or_else(|error| panic!("Capture Light status-bar-notice: {error}"));
        assert!(!light.is_empty(), "Light notice capture must not be empty");

        page.set_theme("dark");
        page.assert_no_errors("status-bar-web-notice-dark");
        save_critic_artifact("open-notice-dark.png", &page.capture_png_bytes());
        let dark = page
            .capture_element("#status-bar-notice")
            .unwrap_or_else(|error| panic!("Capture Dark status-bar-notice: {error}"));
        assert!(!dark.is_empty(), "Dark notice capture must not be empty");
        assert_ne!(light, dark, "Light and Dark notice captures must differ");
    });
}

#[test]
#[allow(clippy::too_many_lines)]
fn status_bar_web_surface_and_text_theme_contrast() {
    let config = VisualCaptureConfig::default().with_viewport(1141, 1000);
    with_web_session(config, |page| {
        page.open_component_route("status-bar", "StatusBar");
        page.set_theme("light");

        let light_editor_bg = page
            .eval("getComputedStyle(document.getElementById('status-bar-editor')).backgroundColor")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let light_app_bg = page
            .eval("getComputedStyle(document.getElementById('status-bar-app')).backgroundColor")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let light_text_color = page
            .eval("getComputedStyle(document.getElementById('status-bar-connected-text')).color")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let light_ok_icon_color = page
            .eval("getComputedStyle(document.getElementById('status-bar-ok-icon')).color")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let light_info_icon_color = page
            .eval("getComputedStyle(document.getElementById('status-bar-info-icon')).color")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let light_branch_icon_color = page
            .eval("getComputedStyle(document.getElementById('status-bar-branch-icon')).color")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let icons_tinted = page
            .eval(
                "['status-bar-branch-icon','status-bar-ok-icon','status-bar-info-icon','status-bar-connected-icon','status-bar-bell-icon'] \
                    .every(id => document.getElementById(id)?.classList.contains('icon-tint'))",
            )
            .as_bool()
            .unwrap_or(false);
        assert!(icons_tinted, "All StatusBar icons must carry icon-tint");
        assert_eq!(
            light_ok_icon_color, "rgb(22, 163, 74)",
            "Light Mode ok icon must use green semantic color"
        );
        assert_eq!(
            light_info_icon_color, "rgb(37, 99, 235)",
            "Light Mode info icon must use blue semantic color"
        );
        let ring_has_progress_classes = page
            .eval(
                "(() => { \
                    const el = document.getElementById('status-bar-sync-ring'); \
                    return Boolean(el && el.classList.contains('progress-track') && el.classList.contains('progress-radial')); \
                })()",
            )
            .as_bool()
            .unwrap_or(false);
        assert!(
            ring_has_progress_classes,
            "Syncing progress ring must preserve progress-track and progress-radial classes"
        );

        page.set_theme("dark");
        let dark_editor_bg = page
            .eval("getComputedStyle(document.getElementById('status-bar-editor')).backgroundColor")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let dark_app_bg = page
            .eval("getComputedStyle(document.getElementById('status-bar-app')).backgroundColor")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let dark_text_color = page
            .eval("getComputedStyle(document.getElementById('status-bar-connected-text')).color")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let dark_branch_icon_color = page
            .eval("getComputedStyle(document.getElementById('status-bar-branch-icon')).color")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let dark_ring_color = page
            .eval("getComputedStyle(document.getElementById('status-bar-sync-ring')).color")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let dark_ring_drawing_color = page
            .eval(
                "getComputedStyle(document.getElementById('status-bar-sync-ring')) \
                    .getPropertyValue('--ewe-drawing-color').trim()",
            )
            .as_str()
            .unwrap_or_default()
            .to_owned();

        assert_ne!(
            light_editor_bg, dark_editor_bg,
            "Editor StatusBar background must switch between Light and Dark themes"
        );
        assert_ne!(
            light_app_bg, dark_app_bg,
            "Application StatusBar background must switch between Light and Dark themes"
        );
        assert_ne!(
            light_text_color, dark_text_color,
            "StatusBar text color must switch between Light and Dark themes"
        );
        assert_ne!(
            light_branch_icon_color, dark_branch_icon_color,
            "StatusBar icon tint color must switch between Light and Dark themes"
        );
        assert_eq!(
            dark_ring_color, "rgb(250, 250, 250)",
            "Dark Mode syncing ring must use high-contrast foreground color"
        );
        assert_eq!(
            dark_ring_drawing_color, "#fafafa",
            "Dark Mode syncing ring must resolve --ewe-drawing-color to #fafafa for canvas stroke"
        );
    });
}
