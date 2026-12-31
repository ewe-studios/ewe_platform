//! Web visual acceptance tests for the Component Explorer shell and `Shell` gallery.
//!
//! Approved reference stills for the Explorer application shell live in
//! `tests/visuals/shell/web/references/`. Focused `Shell` gallery captures open
//! `/components/shell` directly to verify rendered visibility, Light and Dark
//! theme rendering, and interactive motion states; Desktop Graphical Processing
//! Unit Interface (GPUI) golden comparison waits for
//! `tests/visuals/shell/desktop_gpui/references/light.png`.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, StillVisualSpec, VisualCaptureConfig, VisualPlatform, VisualRenderMode,
};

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

fn capture_light_and_dark(
    page: &WebVisualPage<'_>,
    selector: &str,
    label: &str,
) -> (Vec<u8>, Vec<u8>) {
    page.set_theme("light");
    page.assert_no_errors(&format!("shell-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert!(!light.is_empty(), "{label} light capture must not be empty");

    page.set_theme("dark");
    page.assert_no_errors(&format!("shell-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert!(!dark.is_empty(), "{label} dark capture must not be empty");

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
        page.open_component_route("shell", "Shell");
        page.click_id("shell-feed-off");
        page.wait_for_text("shell-metric-feed-value", "Off");
        page.settle_reactive();

        for (selector, label) in PANEL_SECTION_SELECTORS {
            capture_light_and_dark(page, selector, label);
        }
    });
}

#[test]
fn shell_web_motion_and_watchlist_visual_states() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_component_route("shell", "Shell");
        page.set_theme("light");
        page.click_id("shell-feed-off");
        page.wait_for_text("shell-metric-feed-value", "Off");
        page.settle_reactive();

        let resting_motion = page
            .capture_element("#shell-motion-section")
            .expect("Capture resting motion section");
        assert!(
            !resting_motion.is_empty(),
            "Resting motion section capture must not be empty"
        );

        page.click_id("shell-motion-spring");
        page.wait_for_text("shell-motion-spring", "Spring ✓");
        page.click_id("shell-motion-run");
        page.wait_for_text("shell-motion-run", "Send back");
        page.settle_reactive();

        let active_motion = page
            .capture_element("#shell-motion-section")
            .expect("Capture active spring motion section");
        assert!(
            !active_motion.is_empty(),
            "Active motion section capture must not be empty"
        );
        assert_ne!(
            resting_motion, active_motion,
            "Active Spring motion section must render distinctly from resting Transition state"
        );
    });
}
