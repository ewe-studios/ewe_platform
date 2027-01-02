//! Web visual acceptance tests for the `NativeMenu` component.
//!
//! Compares Light theme `NativeMenu` section frames directly against their audited
//! Desktop Graphical Processing Unit Interface (GPUI) golden crops at
//! `tests/visuals/native_menu/desktop_gpui/references/light.png` and verifies
//! Dark theme rendering, open popup and nested submenu states, and theme contrast
//! on `/components/native-menu`.

use std::{fs, path::Path};

use foundation_ui_native::inspect::visual::{VisualCaptureConfig, VisualCrop, VisualThresholds};

use crate::harness::web::{assert_web_matches_desktop_golden, with_web_session, WebVisualPage};

const GOLDEN_FRAMES: [(&str, &str, VisualCrop); 3] = [
    (
        "#nm-builder-frame",
        "builder-frame",
        VisualCrop::new(271, 203, 854, 130),
    ),
    (
        "#nm-items-frame",
        "items-frame",
        VisualCrop::new(271, 432, 854, 130),
    ),
    (
        "#nm-dropdown-frame",
        "dropdown-frame",
        VisualCrop::new(271, 661, 854, 66),
    ),
];

fn save_critic_artifact(file_name: &str, png_bytes: &[u8]) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(4)
        .expect("component_explorer sits 4 levels below workspace root")
        .join(".artefacts/native-menu-marker-critic");
    fs::create_dir_all(&dir).expect("Create .artefacts/native-menu-marker-critic directory");
    fs::write(dir.join(file_name), png_bytes).expect("Write NativeMenu critic PNG");
}

fn capture_light_and_dark(
    page: &WebVisualPage<'_>,
    selector: &str,
    label: &str,
    golden_crop: VisualCrop,
    thresholds: VisualThresholds,
) -> (Vec<u8>, Vec<u8>) {
    page.set_theme("light");
    page.assert_no_errors(&format!("native-menu-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_web_matches_desktop_golden(
        "native_menu",
        &format!("{label}-light"),
        &light,
        Some(golden_crop),
        thresholds,
    );

    page.set_theme("dark");
    page.assert_no_errors(&format!("native-menu-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert!(!dark.is_empty(), "{label} dark capture must not be empty");
    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
    (light, dark)
}

fn cross_platform_thresholds() -> VisualThresholds {
    VisualThresholds::default()
        .with_min_ssim(0.75)
        .with_max_diff_pct(15.0)
        .with_max_height_mismatch_ratio(0.18)
}

#[test]
fn native_menu_web_all_section_frames_light_and_dark() {
    let config = VisualCaptureConfig::default().with_viewport(1141, 1000);
    let thresholds = cross_platform_thresholds();
    with_web_session(config, |page| {
        page.open_component_route("native-menu", "NativeMenu");
        page.set_theme("light");
        save_critic_artifact("native-menu-light.png", &page.capture_png_bytes());
        page.set_theme("dark");
        save_critic_artifact("native-menu-dark.png", &page.capture_png_bytes());

        for (selector, label, golden_crop) in GOLDEN_FRAMES {
            capture_light_and_dark(page, selector, label, golden_crop, thresholds);
        }
    });
}

#[test]
fn native_menu_web_open_dropdown_and_submenu_light_and_dark() {
    let config = VisualCaptureConfig::default().with_viewport(1141, 1000);
    with_web_session(config, |page| {
        page.open_component_route("native-menu", "NativeMenu");
        page.set_theme("light");
        page.click_id("nm-dropdown-trigger");
        page.wait_for_text("nm-item-word-wrap", "Word Wrap");
        page.assert_no_errors("native-menu-web-dropdown-light");
        let popup_anchored_and_in_viewport = page
            .eval(
                "(() => { \
                    const trigger = document.getElementById('nm-dropdown-trigger')?.getBoundingClientRect(); \
                    const popup = document.getElementById('nm-popup')?.getBoundingClientRect(); \
                    if (!trigger || !popup) return false; \
                    const inViewport = popup.top >= 0 && popup.left >= 0 \
                        && popup.bottom <= window.innerHeight && popup.right <= window.innerWidth; \
                    const nearTriggerX = Math.abs(popup.left - trigger.left) <= 24 \
                        || Math.abs(popup.right - trigger.right) <= 24; \
                    const nearTriggerY = (popup.top >= trigger.bottom - 2 && popup.top <= trigger.bottom + 24) \
                        || (popup.bottom <= trigger.top + 2 && popup.bottom >= trigger.top - 24); \
                    return inViewport && nearTriggerX && nearTriggerY; \
                })()",
            )
            .as_bool()
            .unwrap_or(false);
        assert!(
            popup_anchored_and_in_viewport,
            "Open #nm-popup must anchor to #nm-dropdown-trigger without viewport clipping"
        );
        save_critic_artifact(
            "native-menu-open-dropdown-light.png",
            &page.capture_png_bytes(),
        );
        let light_popup = page
            .capture_element("#nm-popup")
            .unwrap_or_else(|error| panic!("Capture Light nm-popup: {error}"));
        assert!(
            !light_popup.is_empty(),
            "Light popup capture must not be empty"
        );

        page.set_theme("dark");
        page.assert_no_errors("native-menu-web-dropdown-dark");
        save_critic_artifact(
            "native-menu-open-dropdown-dark.png",
            &page.capture_png_bytes(),
        );
        let dark_popup = page
            .capture_element("#nm-popup")
            .unwrap_or_else(|error| panic!("Capture Dark nm-popup: {error}"));
        assert!(
            !dark_popup.is_empty(),
            "Dark popup capture must not be empty"
        );
        assert_ne!(
            light_popup, dark_popup,
            "Open NativeMenu popup must differ between Light and Dark themes"
        );

        page.set_theme("light");
        page.click_id("nm-item-open-recent");
        page.wait_for_text("nm-item-project-a", "project-a");
        page.assert_no_errors("native-menu-web-submenu-light");
        let submenu_beside_without_overlap = page
            .eval(
                "(() => { \
                    const popup = document.getElementById('nm-popup')?.getBoundingClientRect(); \
                    const sub = document.getElementById('nm-popup-1')?.getBoundingClientRect(); \
                    const row = document.getElementById('nm-item-open-recent')?.getBoundingClientRect(); \
                    if (!popup || !sub || !row) return false; \
                    const inViewport = sub.top >= 0 && sub.left >= 0 \
                        && sub.bottom <= window.innerHeight && sub.right <= window.innerWidth; \
                    const noHorizontalOverlap = sub.left >= popup.right - 2 || sub.right <= popup.left + 2; \
                    const alignedToRow = Math.abs(sub.top - row.top) <= 48; \
                    return inViewport && noHorizontalOverlap && alignedToRow; \
                })()",
            )
            .as_bool()
            .unwrap_or(false);
        assert!(
            submenu_beside_without_overlap,
            "Open #nm-popup-1 submenu must sit beside #nm-popup aligned with Open Recent without overlapping"
        );
        save_critic_artifact(
            "native-menu-open-submenu-light.png",
            &page.capture_png_bytes(),
        );
        let light_sub = page
            .capture_element("#nm-popup-1")
            .unwrap_or_else(|error| panic!("Capture Light nm-popup-1: {error}"));
        assert!(
            !light_sub.is_empty(),
            "Light submenu capture must not be empty"
        );

        page.set_theme("dark");
        page.assert_no_errors("native-menu-web-submenu-dark");
        save_critic_artifact(
            "native-menu-open-submenu-dark.png",
            &page.capture_png_bytes(),
        );
        let dark_sub = page
            .capture_element("#nm-popup-1")
            .unwrap_or_else(|error| panic!("Capture Dark nm-popup-1: {error}"));
        assert!(
            !dark_sub.is_empty(),
            "Dark submenu capture must not be empty"
        );
        assert_ne!(
            light_sub, dark_sub,
            "Open NativeMenu submenu must differ between Light and Dark themes"
        );
    });
}

#[test]
fn native_menu_web_surface_and_text_theme_contrast() {
    let config = VisualCaptureConfig::default().with_viewport(1141, 1000);
    with_web_session(config, |page| {
        page.open_component_route("native-menu", "NativeMenu");
        page.set_theme("light");
        let light_trigger_bg = page
            .eval(
                "getComputedStyle(document.getElementById('nm-dropdown-trigger')).backgroundColor",
            )
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let light_label_color = page
            .eval("getComputedStyle(document.getElementById('nm-builder-label')).color")
            .as_str()
            .unwrap_or_default()
            .to_owned();

        page.set_theme("dark");
        let dark_trigger_bg = page
            .eval(
                "getComputedStyle(document.getElementById('nm-dropdown-trigger')).backgroundColor",
            )
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let dark_label_color = page
            .eval("getComputedStyle(document.getElementById('nm-builder-label')).color")
            .as_str()
            .unwrap_or_default()
            .to_owned();

        assert_ne!(
            light_trigger_bg, dark_trigger_bg,
            "NativeMenu dropdown trigger background must switch between Light and Dark themes"
        );
        assert_ne!(
            light_label_color, dark_label_color,
            "NativeMenu context prompt color must switch between Light and Dark themes"
        );
    });
}
