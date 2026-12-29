//! Web visual acceptance tests for the `Tabs` component.
//!
//! Approved Portable Network Graphics (PNG) references live in
//! `tests/visuals/tabs/web/references/`.
//! Each test captures a focused element crop for one section or interactive state.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, StillVisualSpec, VisualCaptureConfig, VisualPlatform, VisualRenderMode,
};

use crate::harness::{
    visuals_root,
    web::{with_web_session, WebVisualPage},
};

fn server_spec(name: &str) -> StillVisualSpec {
    StillVisualSpec::new(visuals_root(), "tabs", name, VisualPlatform::Web)
        .with_render_mode(VisualRenderMode::ServerRendered)
}

fn assert_section_light_and_dark(
    page: &WebVisualPage<'_>,
    config: VisualCaptureConfig,
    selector: &str,
    section_slug: &str,
) {
    page.set_theme("light");
    page.assert_no_errors(&format!("tabs-web-{section_slug}-light"));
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
    page.assert_no_errors(&format!("tabs-web-{section_slug}-dark"));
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
        "Tabs {section_slug} Light and Dark captures must differ"
    );
}

#[test]
fn tabs_web_core_sections() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Tabs");
        assert_section_light_and_dark(page, config, "#tabs-standard-frame", "standard");
        assert_section_light_and_dark(page, config, "#tabs-underline-frame", "underline");
        assert_section_light_and_dark(page, config, "#tabs-pill-frame", "pill");
        assert_section_light_and_dark(page, config, "#tabs-outline-frame", "outline");
    });
}

#[test]
fn tabs_web_segmented_folder_and_fill_sections() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Tabs");
        assert_section_light_and_dark(page, config, "#tabs-segmented-frame", "segmented");
        assert_section_light_and_dark(page, config, "#tabs-folder-frame", "folder");
        assert_section_light_and_dark(page, config, "#tabs-dynamic-frame", "dynamic");
        assert_section_light_and_dark(page, config, "#tabs-fill-frame", "fill");
    });
}

#[test]
fn tabs_web_active_tab_switch() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Tabs");
        page.set_theme("light");
        page.assert_no_errors("tabs-web-active-switch-initial");

        let initial_underline = page
            .capture_element("#tabs-underline-frame")
            .expect("Capture initial Underline Tabs frame");
        let initial_sample = page
            .capture_element("#tabs-strip-sample")
            .expect("Capture initial responsive sample strip");

        page.click_id("tabs-underline-documents");
        page.wait_for_condition(
            "underline Documents tab selected",
            "(() => { \
                const el = document.getElementById('tabs-underline-documents'); \
                if (!el) return false; \
                return el.getAttribute('aria-pressed') === 'true' \
                    || el.getAttribute('aria-selected') === 'true' \
                    || el.getAttribute('data-checked') === 'true' \
                    || el.hasAttribute('data-checked') \
                    || el.getAttribute('checked') === 'true'; \
            })()",
        );
        page.settle_reactive();
        page.assert_no_errors("tabs-web-active-switch-light");

        let switched_light = page
            .capture_element("#tabs-underline-frame")
            .expect("Capture Underline Tabs frame after active-tab switch in Light theme");
        assert_still_matches(
            &server_spec("underline-active-switch-light"),
            &switched_light,
        );
        assert_ne!(
            initial_underline, switched_light,
            "Switching active tab to Documents must change Underline Tabs visually"
        );

        page.set_theme("dark");
        page.assert_no_errors("tabs-web-active-switch-dark");
        let switched_dark = page
            .capture_element("#tabs-underline-frame")
            .expect("Capture Underline Tabs frame after active-tab switch in Dark theme");
        assert_still_matches(&server_spec("underline-active-switch-dark"), &switched_dark);
        assert_ne!(
            switched_light, switched_dark,
            "Active-tab switch Light and Dark captures must differ"
        );

        page.set_theme("light");
        page.wait_for_text("tabs-selected", "Overview is selected");
        page.click_id("tabs-details");
        page.wait_for_text("tabs-selected", "Details is selected");
        page.wait_for_text("tabs-selection-count", "Tab changes: 1");
        page.settle_reactive();
        page.assert_no_errors("tabs-web-sample-details-selected");

        let switched_sample = page
            .capture_element("#tabs-strip-sample")
            .expect("Capture responsive sample strip after selecting Details");
        assert_still_matches(&server_spec("sample-details-light"), &switched_sample);
        assert_ne!(
            initial_sample, switched_sample,
            "Selecting Details must change the responsive sample strip visually"
        );
    });
}

#[test]
fn tabs_web_size_and_width_menus() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Tabs");
        page.set_theme("light");
        page.wait_for_text("tabs-size", "Size: Medium");

        page.click_id("tabs-size");
        page.wait_for_condition(
            "tabs size menu opened",
            "Boolean(document.getElementById('tabs-size-menu'))",
        );
        page.settle_reactive();
        page.assert_no_errors("tabs-web-size-menu-light");

        let menu_light = page
            .capture_element("#tabs-size-menu")
            .expect("Capture Tabs size menu in Light theme");
        assert_still_matches(&server_spec("size-menu-light"), &menu_light);

        page.set_theme("dark");
        page.assert_no_errors("tabs-web-size-menu-dark");
        let menu_dark = page
            .capture_element("#tabs-size-menu")
            .expect("Capture Tabs size menu in Dark theme");
        assert_still_matches(&server_spec("size-menu-dark"), &menu_dark);
        assert_ne!(
            menu_light, menu_dark,
            "Tabs size menu Light and Dark captures must differ"
        );

        page.set_theme("light");
        page.click_id("tabs-size-xsmall");
        page.wait_for_text("tabs-size", "Size: XSmall");
        page.settle_reactive();
        page.assert_no_errors("tabs-web-size-xsmall");
        let xsmall_png = page
            .capture_element("#tabs-underline-frame")
            .expect("Capture Underline Tabs frame at XSmall size");
        assert_still_matches(&server_spec("size-xsmall-light"), &xsmall_png);

        page.click_id("tabs-size");
        page.wait_for_condition(
            "tabs size menu reopened for Large",
            "Boolean(document.getElementById('tabs-size-menu'))",
        );
        page.click_id("tabs-size-large");
        page.wait_for_text("tabs-size", "Size: Large");
        page.settle_reactive();
        page.assert_no_errors("tabs-web-size-large");
        let large_png = page
            .capture_element("#tabs-underline-frame")
            .expect("Capture Underline Tabs frame at Large size");
        assert_still_matches(&server_spec("size-large-light"), &large_png);

        assert_ne!(
            xsmall_png, large_png,
            "XSmall and Large Tabs variants must differ visually"
        );

        page.click_id("tabs-max-width");
        page.wait_for_condition(
            "tabs max width menu opened",
            "Boolean(document.getElementById('tabs-width-menu'))",
        );
        page.click_id("tabs-width-90");
        page.wait_for_text("tabs-max-width", "Max width: 90px");
        page.settle_reactive();
        page.assert_no_errors("tabs-web-max-width-90");
        let narrow_png = page
            .capture_element("#tabs-underline-frame")
            .expect("Capture Underline Tabs frame at 90px max width");
        assert_still_matches(&server_spec("max-width-90-light"), &narrow_png);
        assert_ne!(
            large_png, narrow_png,
            "Applying a 90px max width must change Underline Tabs visually"
        );
    });
}

#[test]
fn tabs_web_options_and_dynamic_tabs() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Tabs");
        page.set_theme("light");
        page.assert_no_errors("tabs-web-options-initial");

        let initial_dynamic = page
            .capture_element("#tabs-dynamic-frame")
            .expect("Capture initial Dynamic Tabs frame");
        let initial_standard = page
            .capture_element("#tabs-standard-frame")
            .expect("Capture initial Standard Tabs frame");

        page.click_id("tabs-dynamic-add");
        page.wait_for_condition(
            "dynamic tab 3 added",
            "Boolean(document.getElementById('tabs-dynamic-3'))",
        );
        page.settle_reactive();
        page.assert_no_errors("tabs-web-dynamic-added");

        let added_dynamic = page
            .capture_element("#tabs-dynamic-frame")
            .expect("Capture Dynamic Tabs frame after adding a tab");
        assert_still_matches(&server_spec("dynamic-added-light"), &added_dynamic);
        assert_ne!(
            initial_dynamic, added_dynamic,
            "Adding a tab must change Dynamic Tabs visually"
        );

        page.click_id("tabs-options");
        page.wait_for_condition(
            "tabs options menu opened",
            "Boolean(document.getElementById('tabs-options-menu'))",
        );
        page.click_id("tabs-show-more");
        page.wait_for_condition(
            "tabs overflow more button rendered",
            "Boolean(document.getElementById('tabs-standard-more'))",
        );
        page.settle_reactive();
        page.assert_no_errors("tabs-web-show-more");

        let overflow_standard = page
            .capture_element("#tabs-standard-frame")
            .expect("Capture Standard Tabs frame with Show More enabled");
        assert_still_matches(&server_spec("show-more-light"), &overflow_standard);
        assert_ne!(
            initial_standard, overflow_standard,
            "Enabling Show More must change Standard Tabs visually"
        );
    });
}
