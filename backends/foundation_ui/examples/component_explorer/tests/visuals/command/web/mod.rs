//! Web visual acceptance tests for the `Command` component.
//!
//! Compares Light theme `Command` palettes directly against their audited
//! Desktop Graphical Processing Unit Interface (GPUI) golden crops at
//! `tests/visuals/command/desktop_gpui/references/light.png`, verifies Dark
//! theme rendering, open dialog palette, filtered search results, and saves
//! critic artifacts in `.artefacts/command-settings-critic/`.

use std::{fs, path::Path};

use foundation_ui_native::inspect::visual::{VisualCaptureConfig, VisualCrop, VisualThresholds};

use crate::harness::web::{assert_web_matches_desktop_golden, with_web_session, WebVisualPage};

const GOLDEN_PALETTES: [(&str, &str, VisualCrop); 3] = [
    (
        "#command-inline-palette",
        "inline-palette",
        VisualCrop::new(508, 220, 380, 324),
    ),
    (
        "#command-quick-palette",
        "quick-palette",
        VisualCrop::new(508, 842, 380, 115),
    ),
    (
        "#command-scrollable-palette",
        "scrollable-palette",
        VisualCrop::new(508, 1090, 380, 255),
    ),
];

fn save_critic_artifact(file_name: &str, png_bytes: &[u8]) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(4)
        .expect("component_explorer sits 4 levels below workspace root")
        .join(".artefacts/command-settings-critic");
    fs::create_dir_all(&dir).expect("Create .artefacts/command-settings-critic directory");
    fs::write(dir.join(file_name), png_bytes).expect("Write Command critic PNG");
}

fn capture_light_and_dark(
    page: &WebVisualPage<'_>,
    selector: &str,
    label: &str,
    golden_crop: VisualCrop,
    thresholds: VisualThresholds,
) -> (Vec<u8>, Vec<u8>) {
    page.set_theme("light");
    page.assert_no_errors(&format!("command-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_web_matches_desktop_golden(
        "command",
        &format!("{label}-light"),
        &light,
        Some(golden_crop),
        thresholds,
    );

    page.set_theme("dark");
    page.assert_no_errors(&format!("command-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert!(!dark.is_empty(), "{label} dark capture must not be empty");
    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
    (light, dark)
}

fn cross_platform_thresholds() -> VisualThresholds {
    VisualThresholds::default()
        .with_min_ssim(0.70)
        .with_max_diff_pct(15.0)
        .with_max_height_mismatch_ratio(0.15)
}

#[test]
fn command_web_all_palettes_match_desktop_golden_light_and_dark() {
    let config = VisualCaptureConfig::default().with_viewport(1141, 1000);
    let thresholds = cross_platform_thresholds();
    with_web_session(config, |page| {
        page.open_component_route("command", "Command");
        page.set_theme("light");
        save_critic_artifact("command-light.png", &page.capture_full_page_png_bytes());
        page.set_theme("dark");
        save_critic_artifact("command-dark.png", &page.capture_full_page_png_bytes());

        for (selector, label, golden_crop) in GOLDEN_PALETTES {
            capture_light_and_dark(page, selector, label, golden_crop, thresholds);
        }

        // Verify lower sections (Variable-height rows and Search panel) and capture scrolled bottom view.
        page.scroll_into_view("command-stock-trigger");
        page.set_theme("light");
        page.assert_no_errors("command-web-bottom-light");
        save_critic_artifact("command-bottom-light.png", &page.capture_png_bytes());
        let variable_light = page
            .capture_element("#command-variable-palette")
            .unwrap_or_else(|error| panic!("Capture Light command-variable-palette: {error}"));
        let stock_trigger_light = page
            .capture_element("#command-stock-trigger")
            .unwrap_or_else(|error| panic!("Capture Light command-stock-trigger: {error}"));

        page.set_theme("dark");
        page.scroll_into_view("command-stock-trigger");
        page.assert_no_errors("command-web-bottom-dark");
        save_critic_artifact("command-bottom-dark.png", &page.capture_png_bytes());
        let variable_dark = page
            .capture_element("#command-variable-palette")
            .unwrap_or_else(|error| panic!("Capture Dark command-variable-palette: {error}"));
        let stock_trigger_dark = page
            .capture_element("#command-stock-trigger")
            .unwrap_or_else(|error| panic!("Capture Dark command-stock-trigger: {error}"));
        assert_ne!(
            variable_light, variable_dark,
            "Variable-height rows palette must differ between Light and Dark themes"
        );
        assert_ne!(
            stock_trigger_light, stock_trigger_dark,
            "Search panel trigger must differ between Light and Dark themes"
        );
    });
}

#[test]
fn command_web_open_dialog_and_filtered_results_light_and_dark() {
    let config = VisualCaptureConfig::default().with_viewport(1141, 1000);
    with_web_session(config, |page| {
        page.open_component_route("command", "Command");
        page.set_theme("light");
        page.click_id("command-dialog-trigger");
        page.wait_for_text("command-dialog-title", "Commands");
        page.wait_for_text("command-dialog-count", "6 matches");
        page.assert_no_errors("command-web-dialog-light");
        save_critic_artifact("command-dialog-light.png", &page.capture_png_bytes());
        let dialog_light = page
            .capture_element("#command-dialog-palette")
            .unwrap_or_else(|error| panic!("Capture Light command-dialog-palette: {error}"));

        page.set_theme("dark");
        page.assert_no_errors("command-web-dialog-dark");
        save_critic_artifact("command-dialog-dark.png", &page.capture_png_bytes());
        let dialog_dark = page
            .capture_element("#command-dialog-palette")
            .unwrap_or_else(|error| panic!("Capture Dark command-dialog-palette: {error}"));
        assert_ne!(
            dialog_light, dialog_dark,
            "Open Command dialog palette must differ between Light and Dark themes"
        );

        // Type real keyboard characters into the focused dialog search input to filter results.
        page.set_theme("light");
        page.click_id("command-dialog-query");
        for key in ["p", "r", "o"] {
            page.press_key("#command-dialog-query", key);
        }
        page.wait_for_text("command-dialog-count", "1 match");
        page.assert_no_errors("command-web-filtered-light");
        save_critic_artifact("command-filtered-light.png", &page.capture_png_bytes());
        let filtered_light = page
            .capture_element("#command-dialog-palette")
            .unwrap_or_else(|error| {
                panic!("Capture Light filtered command-dialog-palette: {error}")
            });

        page.set_theme("dark");
        page.assert_no_errors("command-web-filtered-dark");
        save_critic_artifact("command-filtered-dark.png", &page.capture_png_bytes());
        let filtered_dark = page
            .capture_element("#command-dialog-palette")
            .unwrap_or_else(|error| {
                panic!("Capture Dark filtered command-dialog-palette: {error}")
            });
        assert_ne!(
            filtered_light, filtered_dark,
            "Filtered Command dialog palette must differ between Light and Dark themes"
        );
    });
}

#[test]
fn command_web_surface_and_text_theme_contrast() {
    let config = VisualCaptureConfig::default().with_viewport(1141, 1000);
    with_web_session(config, |page| {
        page.open_component_route("command", "Command");
        page.set_theme("light");

        let light_bg = page
            .eval("getComputedStyle(document.getElementById('command-inline-palette')).backgroundColor")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let light_text = page
            .eval("getComputedStyle(document.getElementById('command-inline-row-0-label')).color")
            .as_str()
            .unwrap_or_default()
            .to_owned();

        page.set_theme("dark");
        let dark_bg = page
            .eval("getComputedStyle(document.getElementById('command-inline-palette')).backgroundColor")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let dark_text = page
            .eval("getComputedStyle(document.getElementById('command-inline-row-0-label')).color")
            .as_str()
            .unwrap_or_default()
            .to_owned();

        assert_ne!(
            light_bg, dark_bg,
            "Command palette surface background must switch between Light and Dark themes"
        );
        assert_ne!(
            light_text, dark_text,
            "Command row text color must switch between Light and Dark themes"
        );
    });
}
