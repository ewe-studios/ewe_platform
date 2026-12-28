//! Web visual acceptance tests for the `Slider` component.
//!
//! Each `Slider` section and interactive state uses a cropped Portable Network
//! Graphics (PNG) reference in `tests/visuals/slider/web/references/`.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, StillVisualSpec, VisualCaptureConfig, VisualPlatform, VisualRenderMode,
};

use crate::harness::{
    visuals_root,
    web::{with_web_session, WebVisualPage},
};

fn server_spec(name: &str) -> StillVisualSpec {
    StillVisualSpec::new(visuals_root(), "slider", name, VisualPlatform::Web)
        .with_render_mode(VisualRenderMode::ServerRendered)
}

fn assert_section_light_and_dark(
    page: &WebVisualPage<'_>,
    config: VisualCaptureConfig,
    selector: &str,
    section_slug: &str,
) {
    page.set_theme("light");
    page.assert_no_errors(&format!("slider-web-{section_slug}-light"));
    let light_png = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {selector}: {error}"));
    let light_spec = server_spec(&format!("{section_slug}-light"));
    let light_report = assert_still_matches(&light_spec, &light_png);
    assert!(
        light_report.compared_width < config.viewport_width
            || light_report.compared_height < config.viewport_height,
        "Focused capture for {selector} must be smaller than the full viewport"
    );

    page.set_theme("dark");
    page.assert_no_errors(&format!("slider-web-{section_slug}-dark"));
    let dark_png = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {selector}: {error}"));
    let dark_spec = server_spec(&format!("{section_slug}-dark"));
    let dark_report = assert_still_matches(&dark_spec, &dark_png);
    assert!(
        dark_report.compared_width < config.viewport_width
            || dark_report.compared_height < config.viewport_height,
        "Focused capture for {selector} must be smaller than the full viewport"
    );

    assert_ne!(
        light_png, dark_png,
        "Slider {section_slug} Light and Dark captures must differ"
    );
}

#[test]
fn slider_web_default_section() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Slider");
        assert_section_light_and_dark(page, config, "#slider-default-frame", "default");
    });
}

#[test]
fn slider_web_range_section() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Slider");
        assert_section_light_and_dark(page, config, "#slider-range-frame", "range");
    });
}

#[test]
fn slider_web_reverse_section() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Slider");
        assert_section_light_and_dark(page, config, "#slider-reverse-frame", "reverse");
    });
}

#[test]
fn slider_web_duration_ticks_section() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Slider");
        assert_section_light_and_dark(page, config, "#slider-duration-sec-frame", "duration-ticks");
    });
}

#[test]
fn slider_web_color_temperature_section() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Slider");
        assert_section_light_and_dark(page, config, "#slider-temp-sec-frame", "color-temperature");
    });
}

#[test]
fn slider_web_vertical_color_picker_section() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Slider");
        assert_section_light_and_dark(
            page,
            config,
            "#slider-picker-frame",
            "vertical-color-picker",
        );
    });
}

#[test]
fn slider_web_playback_speed_section() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Slider");
        assert_section_light_and_dark(page, config, "#slider-speed-sec-frame", "playback-speed");
    });
}

#[test]
fn slider_web_output_level_section() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Slider");
        assert_section_light_and_dark(page, config, "#slider-level-sec-frame", "output-level");
    });
}

#[test]
fn slider_web_options_menu_and_disabled_state() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Slider");
        page.set_theme("light");
        page.assert_no_errors("slider-web-before-disable");

        let enabled_default = page
            .capture_element("#slider-default-frame")
            .expect("Capture enabled default slider frame in Light mode");

        page.click_id("slider-options");
        page.wait_for_condition(
            "slider options menu opened",
            "Boolean(document.getElementById('slider-options-choices'))",
        );
        page.settle_reactive();
        page.assert_no_errors("slider-web-options-menu-light");

        let menu_light = page
            .capture_element("#slider-options-choices")
            .expect("Capture Slider options popover in Light mode");
        assert_still_matches(&server_spec("options-menu-light"), &menu_light);

        page.set_theme("dark");
        page.assert_no_errors("slider-web-options-menu-dark");
        let menu_dark = page
            .capture_element("#slider-options-choices")
            .expect("Capture Slider options popover in Dark mode");
        assert_still_matches(&server_spec("options-menu-dark"), &menu_dark);
        assert_ne!(
            menu_light, menu_dark,
            "Slider options menu Light and Dark captures must differ"
        );

        page.set_theme("light");
        page.click_id("slider-disabled");
        page.wait_for_condition(
            "slider disabled state applied",
            "(() => { \
                if (document.getElementById('slider-options-choices')) return false; \
                const el = document.getElementById('slider-volume'); \
                return Boolean(el && (el.disabled || el.getAttribute('disabled') !== null || el.getAttribute('aria-disabled') === 'true')); \
            })()",
        );
        page.settle_reactive();
        page.assert_no_errors("slider-web-disabled-default-light");

        let disabled_default_light = page
            .capture_element("#slider-default-frame")
            .expect("Capture disabled default slider frame in Light mode");
        assert_ne!(
            enabled_default, disabled_default_light,
            "Enabling Disabled mode must change the default Slider frame visually"
        );
        assert_still_matches(
            &server_spec("disabled-default-light"),
            &disabled_default_light,
        );

        assert_section_light_and_dark(page, config, "#slider-range-frame", "disabled-range");
        assert_section_light_and_dark(page, config, "#slider-picker-frame", "disabled-vertical");

        page.set_theme("dark");
        page.assert_no_errors("slider-web-disabled-default-dark");
        let disabled_default_dark = page
            .capture_element("#slider-default-frame")
            .expect("Capture disabled default slider frame in Dark mode");
        assert_still_matches(
            &server_spec("disabled-default-dark"),
            &disabled_default_dark,
        );
        assert_ne!(
            disabled_default_light, disabled_default_dark,
            "Disabled default Slider Light and Dark captures must differ"
        );
    });
}
