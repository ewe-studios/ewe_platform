//! Web visual acceptance tests for the `DropdownButton` component.
//!
//! Each `DropdownButton` section, toolbar menu, option state, and open split
//! menu stores its cropped Portable Network Graphics (PNG) reference in
//! `tests/visuals/dropdown_button/web/references/`.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, StillVisualSpec, VisualCaptureConfig, VisualPlatform, VisualRenderMode,
    VisualThresholds,
};

use crate::harness::{
    visuals_root,
    web::{with_web_session, WebVisualPage},
};

fn server_spec(name: impl Into<String>) -> StillVisualSpec {
    StillVisualSpec::new(visuals_root(), "dropdown_button", name, VisualPlatform::Web)
        .with_render_mode(VisualRenderMode::ServerRendered)
}

fn assert_element_light_and_dark_with_thresholds(
    page: &WebVisualPage<'_>,
    config: VisualCaptureConfig,
    selector: &str,
    slug: &str,
    thresholds: VisualThresholds,
) -> (Vec<u8>, Vec<u8>) {
    page.set_theme("light");
    page.assert_no_errors(&format!("dropdown-button-web-{slug}-light"));
    let light_png = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {selector}: {error}"));
    let light_spec = server_spec(format!("{slug}-light")).with_thresholds(thresholds);
    let light_report = assert_still_matches(&light_spec, &light_png);
    assert!(
        light_report.compared_width < config.viewport_width
            || light_report.compared_height < config.viewport_height,
        "Focused capture for {selector} must be smaller than the full viewport"
    );

    page.set_theme("dark");
    page.assert_no_errors(&format!("dropdown-button-web-{slug}-dark"));
    let dark_png = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {selector}: {error}"));
    let dark_spec = server_spec(format!("{slug}-dark")).with_thresholds(thresholds);
    let dark_report = assert_still_matches(&dark_spec, &dark_png);
    assert!(
        dark_report.compared_width < config.viewport_width
            || dark_report.compared_height < config.viewport_height,
        "Focused capture for {selector} must be smaller than the full viewport"
    );

    assert_ne!(
        light_png, dark_png,
        "DropdownButton {slug} Light and Dark captures must differ"
    );
    (light_png, dark_png)
}

fn assert_element_light_and_dark(
    page: &WebVisualPage<'_>,
    config: VisualCaptureConfig,
    selector: &str,
    slug: &str,
) -> (Vec<u8>, Vec<u8>) {
    assert_element_light_and_dark_with_thresholds(
        page,
        config,
        selector,
        slug,
        VisualThresholds::default(),
    )
}

fn open_menu(page: &WebVisualPage<'_>, trigger_id: &str, menu_id: &str) {
    page.click_id(trigger_id);
    page.wait_for_condition(
        &format!("dropdown menu {menu_id} opened by {trigger_id}"),
        &format!("Boolean(document.getElementById('{menu_id}'))"),
    );
    page.settle_reactive();
}

#[test]
fn dropdown_button_web_basic_split_section() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("DropdownButton");
        assert_element_light_and_dark(page, config, "#dropdown-export-frame", "basic-split");
    });
}

#[test]
fn dropdown_button_web_inner_button_options_section() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("DropdownButton");
        assert_element_light_and_dark(page, config, "#dropdown-save-frame", "inner-button-options");
    });
}

#[test]
fn dropdown_button_web_inherited_styling_section() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("DropdownButton");
        assert_element_light_and_dark(page, config, "#dropdown-recent-frame", "inherited-styling");
    });
}

fn assert_toolbar_disabled_and_loading_options(
    page: &WebVisualPage<'_>,
    config: VisualCaptureConfig,
    large_basic_light: &[u8],
) {
    page.set_theme("light");
    open_menu(page, "dropdown-options", "dropdown-options-menu");
    assert_element_light_and_dark(
        page,
        config,
        "#dropdown-options-menu",
        "toolbar-options-menu",
    );

    page.set_theme("light");
    page.click_id("dropdown-option-disabled");
    page.wait_for_condition(
        "dropdown disabled state applied",
        "!document.getElementById('dropdown-options-menu') && Boolean(document.querySelector('#dropdown-export-frame .button-demo-disabled'))",
    );
    page.settle_reactive();

    let (disabled_basic_light, _) = assert_element_light_and_dark(
        page,
        config,
        "#dropdown-export-frame",
        "basic-split-disabled",
    );
    assert_ne!(
        large_basic_light,
        disabled_basic_light.as_slice(),
        "Enabling Disabled must change the Basic split frame"
    );

    page.set_theme("light");
    open_menu(page, "dropdown-options", "dropdown-options-menu");
    page.click_id("dropdown-option-disabled");
    page.wait_for_condition(
        "dropdown disabled state cleared",
        "!document.getElementById('dropdown-options-menu') && !document.querySelector('#dropdown-export-frame .button-demo-disabled')",
    );
    page.settle_reactive();

    open_menu(page, "dropdown-options", "dropdown-options-menu");
    page.click_id("dropdown-option-loading");
    page.wait_for_condition(
        "dropdown loading spinner applied",
        "!document.getElementById('dropdown-options-menu') && Boolean(document.getElementById('dropdown-save-loader'))",
    );
    page.settle_reactive();

    assert_element_light_and_dark_with_thresholds(
        page,
        config,
        "#dropdown-save-frame",
        "inner-button-options-loading",
        VisualThresholds::default()
            .with_min_ssim(0.96)
            .with_max_diff_pct(2.0),
    );

    page.set_theme("light");
    open_menu(page, "dropdown-options", "dropdown-options-menu");
    page.click_id("dropdown-option-loading");
    page.wait_for_condition(
        "dropdown loading state cleared",
        "!document.getElementById('dropdown-options-menu') && !document.getElementById('dropdown-save-loader')",
    );
    page.settle_reactive();
}

fn assert_toolbar_selected_and_compact_options(page: &WebVisualPage<'_>, large_basic_light: &[u8]) {
    open_menu(page, "dropdown-options", "dropdown-options-menu");
    page.click_id("dropdown-option-selected");
    page.wait_for_condition(
        "dropdown selected state applied",
        "!document.getElementById('dropdown-options-menu') && Boolean(document.querySelector('#dropdown-export-frame .button-demo-selected'))",
    );
    page.settle_reactive();
    let selected_basic_light = page
        .capture_element("#dropdown-export-frame")
        .expect("Capture Selected Basic split frame in Light theme");
    assert_ne!(
        large_basic_light,
        selected_basic_light.as_slice(),
        "Enabling Selected must change the Basic split frame"
    );

    open_menu(page, "dropdown-options", "dropdown-options-menu");
    page.click_id("dropdown-option-selected");
    page.wait_for_condition(
        "dropdown selected state cleared",
        "!document.getElementById('dropdown-options-menu') && !document.querySelector('#dropdown-export-frame .button-demo-selected')",
    );
    page.settle_reactive();

    open_menu(page, "dropdown-options", "dropdown-options-menu");
    page.click_id("dropdown-option-compact");
    page.wait_for_condition(
        "dropdown compact state applied",
        "!document.getElementById('dropdown-options-menu') && Boolean(document.querySelector('#dropdown-export-frame .button-compact'))",
    );
    page.settle_reactive();
    let compact_basic_light = page
        .capture_element("#dropdown-export-frame")
        .expect("Capture Compact Basic split frame in Light theme");
    assert_ne!(
        large_basic_light,
        compact_basic_light.as_slice(),
        "Enabling Compact must change the Basic split frame"
    );
}

#[test]
#[allow(clippy::too_many_lines)]
fn dropdown_button_web_toolbar_size_and_options_menus() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("DropdownButton");
        page.set_theme("light");
        page.wait_for_text("dropdown-size", "Size: Medium");

        let default_basic_light = page
            .capture_element("#dropdown-export-frame")
            .expect("Capture default Basic split frame in Light theme");

        open_menu(page, "dropdown-size", "dropdown-size-menu");
        assert_element_light_and_dark(page, config, "#dropdown-size-menu", "toolbar-size-menu");

        page.set_theme("light");
        page.click_id("dropdown-size-large");
        page.wait_for_text("dropdown-size", "Size: Large");
        page.wait_for_condition(
            "dropdown size menu closed after Large selection",
            "!document.getElementById('dropdown-size-menu')",
        );
        page.settle_reactive();

        let (large_basic_light, _) = assert_element_light_and_dark(
            page,
            config,
            "#dropdown-export-frame",
            "basic-split-large",
        );
        assert_ne!(
            default_basic_light, large_basic_light,
            "Switching size to Large must change the Basic split frame"
        );

        assert_toolbar_disabled_and_loading_options(page, config, &large_basic_light);
        assert_toolbar_selected_and_compact_options(page, &large_basic_light);
    });
}

#[test]
fn dropdown_button_web_open_dropdown_menus() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("DropdownButton");
        page.set_theme("light");

        open_menu(page, "dropdown-export-arrow", "dropdown-export-menu");
        let (export_light, _) = assert_element_light_and_dark(
            page,
            config,
            "#dropdown-export-menu",
            "basic-split-menu",
        );

        page.set_theme("light");
        page.click_id("dropdown-export-item-0");
        page.wait_for_text("dropdown-last", "Exported as CSV");
        page.wait_for_condition(
            "basic split menu closed after item selection",
            "!document.getElementById('dropdown-export-menu')",
        );
        page.settle_reactive();

        open_menu(page, "dropdown-save-arrow", "dropdown-save-menu");
        let (save_light, _) = assert_element_light_and_dark(
            page,
            config,
            "#dropdown-save-menu",
            "inner-button-options-menu",
        );

        page.set_theme("light");
        open_menu(page, "dropdown-recent-arrow", "dropdown-recent-menu");
        let (recent_light, _) = assert_element_light_and_dark(
            page,
            config,
            "#dropdown-recent-menu",
            "inherited-styling-menu",
        );

        assert_ne!(
            export_light, save_light,
            "Basic split and Inner button options dropdown menus must differ"
        );
        assert_ne!(
            export_light, recent_light,
            "Basic split and Inherited styling dropdown menus must differ"
        );
        assert_ne!(
            save_light, recent_light,
            "Inner button options and Inherited styling dropdown menus must differ"
        );
    });
}
