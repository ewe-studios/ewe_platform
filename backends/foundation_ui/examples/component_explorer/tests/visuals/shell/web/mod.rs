//! Web visual acceptance tests for the Component Explorer shell and `Shell` gallery.
//!
//! Approved reference stills for the Explorer application shell live in
//! `tests/visuals/shell/web/references/`. Focused `Shell` gallery captures
//! verify Light and Dark themes and interactive state transitions without
//! self-bootstrapping unverified Web baselines.

use std::io::Cursor;

use foundation_ui_native::inspect::visual::{
    assert_still_matches, StillVisualSpec, VisualCaptureConfig, VisualPlatform, VisualRenderMode,
};
use image::ImageReader;

use crate::harness::{
    visuals_root,
    web::{with_web_session, WebVisualPage},
};

const PANEL_SECTION_SELECTORS: [(&str, &str); 4] = [
    ("#shell-boards-row", "boards-row"),
    ("#shell-freq-section", "freq-section"),
    ("#shell-motion-section", "motion-section"),
    ("#shell-boundary-section", "boundary-section"),
];

fn server_spec(name: &str) -> StillVisualSpec {
    StillVisualSpec::new(visuals_root(), "shell", name, VisualPlatform::Web)
        .with_render_mode(VisualRenderMode::ServerRendered)
}

fn assert_non_uniform_crop(png: &[u8], label: &str, config: VisualCaptureConfig) {
    assert!(!png.is_empty(), "{label} capture must not be empty");
    let img = ImageReader::new(Cursor::new(png))
        .with_guessed_format()
        .expect("Detect Web Portable Network Graphics (PNG) format")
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

fn capture_light_and_dark(
    page: &WebVisualPage<'_>,
    config: VisualCaptureConfig,
    selector: &str,
    label: &str,
) -> (Vec<u8>, Vec<u8>) {
    page.set_theme("light");
    page.assert_no_errors(&format!("shell-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_non_uniform_crop(&light, &format!("{label} light"), config);

    page.set_theme("dark");
    page.assert_no_errors(&format!("shell-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert_non_uniform_crop(&dark, &format!("{label} dark"), config);

    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
    (light, dark)
}

#[test]
fn shell_web_home_catalog_light_and_dark() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.set_theme("light");
        page.assert_no_errors("shell-web-home-light");
        let has_shell = page.eval(
            "Boolean(document.getElementById('catalog-header') && document.getElementById('component-section'))",
        );
        assert_eq!(
            has_shell.as_bool(),
            Some(true),
            "Web Component Explorer home must render header and component section"
        );
        let light_png = page.capture_png_bytes();
        assert_still_matches(&server_spec("home-light"), &light_png);

        page.set_theme("dark");
        page.assert_no_errors("shell-web-home-dark");
        let dark_png = page.capture_png_bytes();
        assert_still_matches(&server_spec("home-dark"), &dark_png);

        assert_ne!(
            light_png, dark_png,
            "Web Component Explorer home Light and Dark captures must differ"
        );
    });
}

#[test]
fn shell_web_search_datepicker_light_and_dark() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.set_theme("light");
        let typed = page.eval(
            r"(() => {
                const input = document.getElementById('component-search');
                if (!input) return false;
                input.focus();
                input.value = 'DatePicker';
                input.dispatchEvent(new Event('input', { bubbles: true }));
                return input.value === 'DatePicker';
            })()",
        );
        assert_eq!(
            typed.as_bool(),
            Some(true),
            "Catalog search input must accept 'DatePicker'"
        );
        page.wait_for_condition(
            "filtered DatePicker catalog card visible",
            "Boolean(document.getElementById('gallery-card-DatePicker')) && document.querySelectorAll('[id^=\"gallery-card-\"]').length === 1",
        );
        page.settle_reactive();
        page.assert_no_errors("shell-web-search-datepicker-light");

        let light_png = page.capture_png_bytes();
        assert_still_matches(&server_spec("search-datepicker-light"), &light_png);

        page.set_theme("dark");
        page.assert_no_errors("shell-web-search-datepicker-dark");
        let dark_png = page.capture_png_bytes();
        assert_still_matches(&server_spec("search-datepicker-dark"), &dark_png);

        assert_ne!(
            light_png, dark_png,
            "Web search Light and Dark captures must differ"
        );
    });
}

#[test]
fn shell_web_detail_datepicker_light_and_dark() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("DatePicker");

        page.set_theme("light");
        page.assert_no_errors("shell-web-detail-datepicker-light");
        let light_png = page.capture_png_bytes();
        assert_still_matches(&server_spec("detail-datepicker-light"), &light_png);

        page.set_theme("dark");
        page.assert_no_errors("shell-web-detail-datepicker-dark");
        let dark_png = page.capture_png_bytes();
        assert_still_matches(&server_spec("detail-datepicker-dark"), &dark_png);

        assert_ne!(
            light_png, dark_png,
            "Web DatePicker detail Light and Dark captures must differ"
        );
    });
}

#[test]
fn shell_web_panel_sections_light_and_dark() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Shell");
        page.click_id("shell-feed-off");
        page.wait_for_text("shell-metric-feed-value", "Off");
        page.settle_reactive();

        for (selector, label) in PANEL_SECTION_SELECTORS {
            capture_light_and_dark(page, config, selector, label);
        }
    });
}

#[test]
fn shell_web_motion_and_watchlist_visual_states() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Shell");
        page.set_theme("light");
        page.click_id("shell-feed-off");
        page.wait_for_text("shell-metric-feed-value", "Off");
        page.settle_reactive();

        let resting_motion = page
            .capture_element("#shell-motion-section")
            .expect("Capture resting motion section");
        assert_non_uniform_crop(&resting_motion, "motion resting", config);

        page.click_id("shell-motion-spring");
        page.wait_for_text("shell-motion-spring", "Spring ✓");
        page.click_id("shell-motion-run");
        page.wait_for_text("shell-motion-run", "Send back");
        page.settle_reactive();

        let active_motion = page
            .capture_element("#shell-motion-section")
            .expect("Capture active spring motion section");
        assert_non_uniform_crop(&active_motion, "motion active", config);
        assert_ne!(
            resting_motion, active_motion,
            "Active Spring motion section must render distinctly from resting Transition state"
        );
    });
}
