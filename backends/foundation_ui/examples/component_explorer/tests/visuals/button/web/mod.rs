//! Web visual acceptance tests for the `Button` component.
//!
//! Approved Portable Network Graphics (PNG) references live in
//! `tests/visuals/button/web/references/`.
//! Each test captures a focused element crop for one section or interactive state.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, StillVisualSpec, VisualCaptureConfig, VisualPlatform, VisualRenderMode,
    VisualThresholds,
};

use crate::harness::{
    visuals_root,
    web::{with_web_session, WebVisualPage},
};

fn server_spec(name: &str) -> StillVisualSpec {
    StillVisualSpec::new(visuals_root(), "button", name, VisualPlatform::Web)
        .with_render_mode(VisualRenderMode::ServerRendered)
}

fn assert_section_light_and_dark(
    page: &WebVisualPage<'_>,
    config: VisualCaptureConfig,
    selector: &str,
    section_slug: &str,
) {
    page.set_theme("light");
    page.assert_no_errors(&format!("button-web-{section_slug}-light"));
    let light_png = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {selector}: {error}"));
    let light_report =
        assert_still_matches(&server_spec(&format!("{section_slug}-light")), &light_png);
    assert!(
        light_report.compared_width < config.viewport_width
            || light_report.compared_height < config.viewport_height,
        "Focused capture for {selector} must be smaller than the full viewport"
    );

    page.set_theme("dark");
    page.assert_no_errors(&format!("button-web-{section_slug}-dark"));
    let dark_png = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {selector}: {error}"));
    let dark_report =
        assert_still_matches(&server_spec(&format!("{section_slug}-dark")), &dark_png);
    assert!(
        dark_report.compared_width < config.viewport_width
            || dark_report.compared_height < config.viewport_height,
        "Focused capture for {selector} must be smaller than the full viewport"
    );

    assert_ne!(
        light_png, dark_png,
        "Button {section_slug} Light and Dark captures must differ"
    );
}

#[test]
fn button_web_core_sections() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Button");
        assert_section_light_and_dark(page, config, "#button-section-pressed-frame", "pressed");
        assert_section_light_and_dark(page, config, "#button-section-variants-frame", "variants");
        assert_section_light_and_dark(page, config, "#button-section-outline-frame", "outline");
    });
}

#[test]
fn button_web_icon_and_progress_sections() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Button");
        assert_section_light_and_dark(page, config, "#button-section-icons-frame", "icons");
        assert_section_light_and_dark(page, config, "#button-section-progress-frame", "progress");
        assert_section_light_and_dark(page, config, "#button-section-icon-only-frame", "icon-only");
    });
}

#[test]
fn button_web_dropdown_and_group_sections() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Button");
        assert_section_light_and_dark(page, config, "#button-section-dropdown-frame", "dropdown");
        assert_section_light_and_dark(
            page,
            config,
            "#button-section-horizontal-frame",
            "horizontal-group",
        );
        assert_section_light_and_dark(
            page,
            config,
            "#button-section-vertical-frame",
            "vertical-group",
        );
        assert_section_light_and_dark(
            page,
            config,
            "#button-section-selection-frame",
            "selection-group",
        );
    });
}

#[test]
fn button_web_custom_sections() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Button");
        assert_section_light_and_dark(
            page,
            config,
            "#button-section-custom-size-frame",
            "custom-size",
        );
        assert_section_light_and_dark(
            page,
            config,
            "#button-section-custom-color-frame",
            "custom-color",
        );
    });
}

#[test]
fn button_web_size_menu_and_variants() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Button");
        page.set_theme("light");
        page.wait_for_text("story-size", "Size: Medium");

        page.click_id("story-size");
        page.wait_for_condition(
            "button size menu opened",
            "Boolean(document.getElementById('story-size-choices'))",
        );
        page.settle_reactive();
        page.assert_no_errors("button-web-size-menu-light");

        let menu_light = page
            .capture_element("#story-size-choices")
            .expect("Capture Button size menu in Light theme");
        assert_still_matches(&server_spec("size-menu-light"), &menu_light);

        page.set_theme("dark");
        page.assert_no_errors("button-web-size-menu-dark");
        let menu_dark = page
            .capture_element("#story-size-choices")
            .expect("Capture Button size menu in Dark theme");
        assert_still_matches(&server_spec("size-menu-dark"), &menu_dark);
        assert_ne!(
            menu_light, menu_dark,
            "Button size menu Light and Dark captures must differ"
        );

        page.set_theme("light");
        page.click_id("button-size-xs");
        page.wait_for_text("story-size", "Size: XSmall");
        page.settle_reactive();
        page.assert_no_errors("button-web-size-xs");
        let xs_png = page
            .capture_element("#button-section-variants-frame")
            .expect("Capture Variants frame at XSmall size");
        assert_still_matches(&server_spec("size-xs-light"), &xs_png);

        page.click_id("story-size");
        page.wait_for_condition(
            "button size menu reopened for Large",
            "Boolean(document.getElementById('story-size-choices'))",
        );
        page.click_id("button-size-large");
        page.wait_for_text("story-size", "Size: Large");
        page.settle_reactive();
        page.assert_no_errors("button-web-size-large");
        let large_png = page
            .capture_element("#button-section-variants-frame")
            .expect("Capture Variants frame at Large size");
        assert_still_matches(&server_spec("size-large-light"), &large_png);

        assert_ne!(
            xs_png, large_png,
            "XSmall and Large Button variants must differ visually"
        );
    });
}

#[test]
fn button_web_options_and_interactive_states() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Button");
        page.set_theme("light");
        page.assert_no_errors("button-web-states-initial");

        let default_variants = page
            .capture_element("#button-section-variants-frame")
            .expect("Capture default Variants frame");

        page.click_id("button-options");
        page.wait_for_condition(
            "button options menu opened",
            "Boolean(document.getElementById('button-options-choices'))",
        );
        page.settle_reactive();
        page.assert_no_errors("button-web-options-menu-light");

        let options_light = page
            .capture_element("#button-options-choices")
            .expect("Capture Button options menu in Light theme");
        assert_still_matches(&server_spec("options-menu-light"), &options_light);

        page.set_theme("dark");
        page.assert_no_errors("button-web-options-menu-dark");
        let options_dark = page
            .capture_element("#button-options-choices")
            .expect("Capture Button options menu in Dark theme");
        assert_still_matches(&server_spec("options-menu-dark"), &options_dark);
        assert_ne!(
            options_light, options_dark,
            "Button options menu Light and Dark captures must differ"
        );

        page.set_theme("light");
        page.click_id("button-option-disabled");
        page.wait_for_condition(
            "button disabled state applied",
            "!document.getElementById('button-options-choices') && Boolean(document.querySelector('#button-section-variants-frame .button-demo-disabled'))",
        );
        page.settle_reactive();
        page.assert_no_errors("button-web-state-disabled");
        let disabled_variants = page
            .capture_element("#button-section-variants-frame")
            .expect("Capture Disabled Variants frame");
        assert_still_matches(&server_spec("state-disabled-light"), &disabled_variants);
        assert_ne!(
            default_variants, disabled_variants,
            "Disabled state must change Variants visually"
        );

        page.click_id("loading-toggle-button");
        page.wait_for_condition(
            "button loading state applied",
            "Boolean(document.querySelector('#button-section-variants-frame .loading-face'))",
        );
        page.settle_reactive();
        page.assert_no_errors("button-web-state-loading");
        let loading_variants = page
            .capture_element("#button-section-variants-frame")
            .expect("Capture Loading Variants frame");
        assert_still_matches(
            &server_spec("state-loading-light").with_thresholds(
                VisualThresholds::default()
                    .with_min_ssim(0.96)
                    .with_max_diff_pct(2.0),
            ),
            &loading_variants,
        );
        assert_ne!(
            disabled_variants, loading_variants,
            "Loading state must differ from Disabled state"
        );

        page.click_id("selected-toggle-button");
        page.wait_for_condition(
            "button selected state applied",
            "Boolean(document.querySelector('#button-section-variants-frame .button-demo-selected'))",
        );
        page.settle_reactive();
        page.assert_no_errors("button-web-state-selected");
        let selected_group = page
            .capture_element("#button-section-selection-frame")
            .expect("Capture Selected toggle group frame");
        assert_still_matches(&server_spec("state-selected-light"), &selected_group);

        page.click_id("compact-toggle-button");
        page.wait_for_condition(
            "button compact class applied",
            "Boolean(document.querySelector('#button-section-variants-frame .button-compact'))",
        );
        page.settle_reactive();
        page.assert_no_errors("button-web-state-compact");
        let compact_variants = page
            .capture_element("#button-section-variants-frame")
            .expect("Capture Compact Variants frame");
        assert_still_matches(&server_spec("state-compact-light"), &compact_variants);
        assert_ne!(
            default_variants, compact_variants,
            "Compact state must change Variants visually"
        );
    });
}
