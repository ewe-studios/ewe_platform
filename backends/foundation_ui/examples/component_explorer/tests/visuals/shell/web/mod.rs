//! Web visual acceptance tests for the Component Explorer shell.
//!
//! Approved reference stills live in `tests/visuals/shell/web/references/`.
//! Each test verifies the live home catalog, `"DatePicker"` search filtering,
//! and `"DatePicker"` detail shell in both Light and Dark themes.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, StillVisualSpec, VisualCaptureConfig, VisualPlatform, VisualRenderMode,
};

use crate::harness::{visuals_root, web::with_web_session};

fn server_spec(name: &str) -> StillVisualSpec {
    StillVisualSpec::new(visuals_root(), "shell", name, VisualPlatform::Web)
        .with_render_mode(VisualRenderMode::ServerRendered)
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
