//! Web visual acceptance tests for the `Settings` component.
//!
//! Compares Light theme `Settings` group boxes directly against their audited
//! Desktop Graphical Processing Unit Interface (GPUI) golden crops at
//! `tests/visuals/settings/desktop_gpui/references/light.png`, verifies Dark
//! theme rendering, Software Update and About section navigation, and saves
//! critic artifacts in `.artefacts/command-settings-critic/`.

use std::{fs, path::Path};

use foundation_ui_native::inspect::visual::{
    assert_still_matches, StillVisualSpec, VisualCaptureConfig, VisualCrop, VisualPlatform,
    VisualThresholds,
};

use crate::harness::{
    visuals_root,
    web::{assert_web_matches_desktop_golden, with_web_session, WebVisualPage},
};

const GOLDEN_GROUPS: [(&str, &str, VisualCrop); 2] = [
    (
        "#settings-group-appearance-box",
        "appearance-box",
        VisualCrop::new(521, 288, 604, 336),
    ),
    (
        "#settings-group-font-box",
        "font-box",
        VisualCrop::new(521, 692, 604, 241),
    ),
];

fn save_critic_artifact(file_name: &str, png_bytes: &[u8]) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(4)
        .expect("component_explorer sits 4 levels below workspace root")
        .join(".artefacts/command-settings-critic");
    fs::create_dir_all(&dir).expect("Create .artefacts/command-settings-critic directory");
    fs::write(dir.join(file_name), png_bytes).expect("Write Settings critic PNG");
}

fn capture_light_and_dark(
    page: &WebVisualPage<'_>,
    selector: &str,
    label: &str,
    golden_crop: VisualCrop,
    thresholds: VisualThresholds,
) -> (Vec<u8>, Vec<u8>) {
    page.set_theme("light");
    page.assert_no_errors(&format!("settings-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_web_matches_desktop_golden(
        "settings",
        &format!("{label}-light"),
        &light,
        Some(golden_crop),
        thresholds,
    );

    page.set_theme("dark");
    page.assert_no_errors(&format!("settings-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    let root = visuals_root();
    let dark_spec = StillVisualSpec::new(
        &root,
        "settings",
        &format!("{label}-dark"),
        VisualPlatform::Web,
    )
    .against_desktop_gpui_golden(&root, "dark")
    .with_reference_crop(golden_crop)
    .with_thresholds(thresholds);
    assert_still_matches(&dark_spec, &dark);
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
fn settings_web_general_groups_match_desktop_golden_light_and_dark() {
    let config = VisualCaptureConfig::default().with_viewport(1141, 1000);
    let thresholds = cross_platform_thresholds();
    with_web_session(config, |page| {
        page.open_component_route("settings", "Settings");
        page.set_theme("light");
        save_critic_artifact("settings-light.png", &page.capture_full_page_png_bytes());
        page.set_theme("dark");
        save_critic_artifact("settings-dark.png", &page.capture_full_page_png_bytes());

        for (selector, label, golden_crop) in GOLDEN_GROUPS {
            capture_light_and_dark(page, selector, label, golden_crop, thresholds);
        }

        // Scroll to the Other group and verify Light and Dark rendering.
        page.scroll_into_view("settings-row-cli-path");
        page.set_theme("light");
        page.assert_no_errors("settings-web-other-light");
        save_critic_artifact("settings-other-light.png", &page.capture_png_bytes());
        let other_light = page
            .capture_element("#settings-group-other-box")
            .unwrap_or_else(|error| panic!("Capture Light settings-group-other-box: {error}"));

        page.set_theme("dark");
        page.scroll_into_view("settings-row-cli-path");
        page.assert_no_errors("settings-web-other-dark");
        save_critic_artifact("settings-other-dark.png", &page.capture_png_bytes());
        let other_dark = page
            .capture_element("#settings-group-other-box")
            .unwrap_or_else(|error| panic!("Capture Dark settings-group-other-box: {error}"));
        assert_ne!(
            other_light, other_dark,
            "Settings Other group box must differ between Light and Dark themes"
        );
    });
}

#[test]
fn settings_web_updates_and_about_sections_render_in_light_and_dark() {
    let config = VisualCaptureConfig::default().with_viewport(1141, 1000);
    with_web_session(config, |page| {
        page.open_component_route("settings", "Settings");

        // Software Update page in Light and Dark.
        page.set_theme("light");
        page.click_id("settings-nav-software-update");
        page.wait_for_text("settings-page-title", "Software Update");
        page.assert_no_errors("settings-web-updates-light");
        save_critic_artifact(
            "settings-updates-light.png",
            &page.capture_full_page_png_bytes(),
        );
        let updates_light = page
            .capture_element("#settings-group-updates-box")
            .unwrap_or_else(|error| panic!("Capture Light settings-group-updates-box: {error}"));

        page.set_theme("dark");
        page.assert_no_errors("settings-web-updates-dark");
        save_critic_artifact(
            "settings-updates-dark.png",
            &page.capture_full_page_png_bytes(),
        );
        let updates_dark = page
            .capture_element("#settings-group-updates-box")
            .unwrap_or_else(|error| panic!("Capture Dark settings-group-updates-box: {error}"));
        assert_ne!(
            updates_light, updates_dark,
            "Settings Software Update group must differ between Light and Dark themes"
        );

        // About page in Light and Dark.
        page.set_theme("light");
        page.click_id("settings-nav-about");
        page.wait_for_text("settings-page-title", "About");
        page.assert_no_errors("settings-web-about-light");
        save_critic_artifact(
            "settings-about-light.png",
            &page.capture_full_page_png_bytes(),
        );
        let about_light = page
            .capture_element("#settings-group-links-box")
            .unwrap_or_else(|error| panic!("Capture Light settings-group-links-box: {error}"));

        page.set_theme("dark");
        page.assert_no_errors("settings-web-about-dark");
        save_critic_artifact(
            "settings-about-dark.png",
            &page.capture_full_page_png_bytes(),
        );
        let about_dark = page
            .capture_element("#settings-group-links-box")
            .unwrap_or_else(|error| panic!("Capture Dark settings-group-links-box: {error}"));
        assert_ne!(
            about_light, about_dark,
            "Settings About links group must differ between Light and Dark themes"
        );
    });
}

#[test]
fn settings_web_surface_and_text_theme_contrast() {
    let config = VisualCaptureConfig::default().with_viewport(1141, 1000);
    with_web_session(config, |page| {
        page.open_component_route("settings", "Settings");
        page.set_theme("light");

        let light_bg = page
            .eval("getComputedStyle(document.getElementById('settings-group-appearance-box')).backgroundColor")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let light_title = page
            .eval("getComputedStyle(document.getElementById('settings-page-title')).color")
            .as_str()
            .unwrap_or_default()
            .to_owned();

        page.set_theme("dark");
        let dark_bg = page
            .eval("getComputedStyle(document.getElementById('settings-group-appearance-box')).backgroundColor")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let dark_title = page
            .eval("getComputedStyle(document.getElementById('settings-page-title')).color")
            .as_str()
            .unwrap_or_default()
            .to_owned();

        assert_ne!(
            light_bg, dark_bg,
            "Settings group box background must switch between Light and Dark themes"
        );
        assert_ne!(
            light_title, dark_title,
            "Settings page title color must switch between Light and Dark themes"
        );
    });
}
