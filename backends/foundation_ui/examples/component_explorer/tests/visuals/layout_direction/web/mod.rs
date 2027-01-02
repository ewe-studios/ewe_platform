//! Web visual acceptance tests for the `LayoutDirection` component.
//!
//! Compares Light theme `LayoutDirection` frames directly against their audited
//! Desktop Graphical Processing Unit Interface (GPUI) golden crops at
//! `tests/visuals/layout_direction/desktop_gpui/references/light.png` and verifies
//! Dark theme rendering, Right-to-Left mirroring, and theme contrast on
//! `/components/layout-direction`.

use std::{env, fs, path::PathBuf};

use foundation_ui_native::inspect::visual::{VisualCaptureConfig, VisualCrop, VisualThresholds};

use crate::harness::web::{assert_web_matches_desktop_golden, with_web_session, WebVisualPage};

const GOLDEN_FRAMES: [(&str, &str, VisualCrop); 2] = [
    (
        "#layout-direction-direction-frame",
        "direction-frame",
        VisualCrop::new(271, 203, 854, 66),
    ),
    (
        "#layout-direction-form-frame",
        "form-frame",
        VisualCrop::new(271, 349, 854, 420),
    ),
];

fn save_critic_artifact(file_name: &str, png_bytes: &[u8]) {
    let Some(dir) = env::var_os("EWE_LAYOUT_LIVE_CRITIC_DIR").filter(|value| !value.is_empty())
    else {
        return;
    };
    let dir = PathBuf::from(dir);
    fs::create_dir_all(&dir).expect("Create EWE_LAYOUT_LIVE_CRITIC_DIR directory");
    fs::write(dir.join(file_name), png_bytes).expect("Write LayoutDirection critic PNG");
}

fn assert_switch_thumb_contained(page: &WebVisualPage<'_>, context: &str) {
    let ok = page
        .eval(
            "(() => { \
                const el = document.getElementById('layout-direction-notifications'); \
                if (!el) return false; \
                const track = el.getBoundingClientRect(); \
                const after = getComputedStyle(el, '::after'); \
                const left = parseFloat(after.left); \
                const width = parseFloat(after.width); \
                return track.width > 0 && Number.isFinite(left) && Number.isFinite(width) \
                    && left >= 0 && (left + width) <= (track.width + 0.5); \
            })()",
        )
        .as_bool()
        .unwrap_or(false);
    assert!(
        ok,
        "Switch thumb must remain strictly inside its track ({context})"
    );
}

fn assert_search_icon_rendered(page: &WebVisualPage<'_>, context: &str) {
    let ok = page
        .eval(
            "(() => { \
                const el = document.getElementById('layout-direction-search'); \
                if (!el) return false; \
                const cs = getComputedStyle(el); \
                return cs.backgroundImage && cs.backgroundImage !== 'none' \
                    && parseFloat(cs.paddingInlineStart) >= 28; \
            })()",
        )
        .as_bool()
        .unwrap_or(false);
    assert!(
        ok,
        "Search input must render leading magnifying glass icon with inline-start padding ({context})"
    );
}

fn capture_light_and_dark(
    page: &WebVisualPage<'_>,
    selector: &str,
    label: &str,
    golden_crop: VisualCrop,
    thresholds: VisualThresholds,
) -> (Vec<u8>, Vec<u8>) {
    page.set_theme("light");
    page.assert_no_errors(&format!("layout-direction-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_web_matches_desktop_golden(
        "layout_direction",
        &format!("{label}-light"),
        &light,
        Some(golden_crop),
        thresholds,
    );

    page.set_theme("dark");
    page.assert_no_errors(&format!("layout-direction-web-{label}-dark"));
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
        .with_max_height_mismatch_ratio(0.15)
}

#[test]
fn layout_direction_web_all_section_frames_light_and_dark() {
    let config = VisualCaptureConfig::default().with_viewport(1141, 1000);
    let thresholds = cross_platform_thresholds();
    with_web_session(config, |page| {
        page.open_component_route("layout-direction", "Layout Direction");
        page.set_theme("light");
        save_critic_artifact("layout-direction-light.png", &page.capture_png_bytes());
        page.set_theme("dark");
        save_critic_artifact("layout-direction-dark.png", &page.capture_png_bytes());

        for (selector, label, golden_crop) in GOLDEN_FRAMES {
            capture_light_and_dark(page, selector, label, golden_crop, thresholds);
        }
    });
}

#[test]
fn layout_direction_web_rtl_mirrors_in_light_and_dark() {
    let config = VisualCaptureConfig::default().with_viewport(1141, 1000);
    with_web_session(config, |page| {
        page.open_component_route("layout-direction", "Layout Direction");
        page.set_theme("light");
        assert_switch_thumb_contained(page, "LTR Light");
        assert_search_icon_rendered(page, "LTR Light");
        let ltr_switch_right_of_row_mid = page
            .eval(
                "(() => { \
                    const sw = document.getElementById('layout-direction-notifications')?.getBoundingClientRect(); \
                    const row = document.getElementById('layout-direction-notifications-row')?.getBoundingClientRect(); \
                    return Boolean(sw && row && (sw.left + sw.right) / 2 > (row.left + row.right) / 2); \
                })()",
            )
            .as_bool()
            .unwrap_or(false);
        assert!(
            ltr_switch_right_of_row_mid,
            "LTR notifications switch must sit on the right half of its row"
        );
        let ltr_form = page
            .capture_element("#layout-direction-form-frame")
            .expect("Capture Light LTR form frame");

        page.click_id("layout-direction-flip");
        page.wait_for_text("layout-direction-status", "Right to left");
        page.assert_no_errors("layout-direction-web-rtl-light");
        assert_switch_thumb_contained(page, "RTL Light");
        assert_search_icon_rendered(page, "RTL Light");
        let rtl_switch_left_of_row_mid = page
            .eval(
                "(() => { \
                    const sw = document.getElementById('layout-direction-notifications')?.getBoundingClientRect(); \
                    const row = document.getElementById('layout-direction-notifications-row')?.getBoundingClientRect(); \
                    return Boolean(sw && row && (sw.left + sw.right) / 2 < (row.left + row.right) / 2); \
                })()",
            )
            .as_bool()
            .unwrap_or(false);
        assert!(
            rtl_switch_left_of_row_mid,
            "RTL notifications switch must sit on the left half of its row"
        );
        save_critic_artifact("layout-direction-rtl-light.png", &page.capture_png_bytes());
        let rtl_light = page
            .capture_element("#layout-direction-form-frame")
            .expect("Capture Light RTL form frame");
        assert_ne!(
            ltr_form, rtl_light,
            "LTR and RTL form frames must render distinctly"
        );

        page.set_theme("dark");
        page.assert_no_errors("layout-direction-web-rtl-dark");
        assert_switch_thumb_contained(page, "RTL Dark");
        assert_search_icon_rendered(page, "RTL Dark");
        save_critic_artifact("layout-direction-rtl-dark.png", &page.capture_png_bytes());
        let rtl_dark = page
            .capture_element("#layout-direction-form-frame")
            .expect("Capture Dark RTL form frame");
        assert_ne!(
            rtl_light, rtl_dark,
            "Light and Dark RTL form frames must render distinctly"
        );
    });
}

#[test]
fn layout_direction_web_surface_and_text_theme_contrast() {
    let config = VisualCaptureConfig::default().with_viewport(1141, 1000);
    with_web_session(config, |page| {
        page.open_component_route("layout-direction", "Layout Direction");
        page.set_theme("light");

        let light_btn_bg = page
            .eval("getComputedStyle(document.getElementById('layout-direction-flip')).backgroundColor")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let light_btn_color = page
            .eval("getComputedStyle(document.getElementById('layout-direction-flip')).color")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let light_label_color = page
            .eval("getComputedStyle(document.getElementById('layout-direction-name-label')).color")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let light_frame_border = page
            .eval(
                "getComputedStyle(document.getElementById('layout-direction-direction-frame')).borderColor",
            )
            .as_str()
            .unwrap_or_default()
            .to_owned();

        page.set_theme("dark");
        let dark_btn_bg = page
            .eval("getComputedStyle(document.getElementById('layout-direction-flip')).backgroundColor")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let dark_btn_color = page
            .eval("getComputedStyle(document.getElementById('layout-direction-flip')).color")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let dark_label_color = page
            .eval("getComputedStyle(document.getElementById('layout-direction-name-label')).color")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let dark_frame_border = page
            .eval(
                "getComputedStyle(document.getElementById('layout-direction-direction-frame')).borderColor",
            )
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let dark_neutral_switch_bg = page
            .eval("getComputedStyle(document.getElementById('layout-direction-notifications')).backgroundColor")
            .as_str()
            .unwrap_or_default()
            .to_owned();

        assert_eq!(
            dark_neutral_switch_bg, "rgb(115, 115, 115)",
            "Dark Mode SwitchColor::Neutral must stay neutral gray (#737373), not blue"
        );

        assert_ne!(
            light_btn_bg, dark_btn_bg,
            "LayoutDirection flip button background must switch between Light and Dark themes"
        );
        assert_ne!(
            light_btn_color, dark_btn_color,
            "LayoutDirection flip button text must switch between Light and Dark themes"
        );
        assert_ne!(
            light_label_color, dark_label_color,
            "LayoutDirection field label color must switch between Light and Dark themes"
        );
        assert_ne!(
            light_frame_border, dark_frame_border,
            "LayoutDirection frame border must switch between Light and Dark themes"
        );
    });
}
