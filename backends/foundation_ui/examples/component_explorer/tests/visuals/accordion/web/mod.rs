//! Web visual acceptance tests for the `Accordion` component.
//!
//! Approved Portable Network Graphics (PNG) references live in
//! `tests/visuals/accordion/web/references/`.
//! Each test captures a focused element crop for one section or interactive state.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, StillVisualSpec, VisualCaptureConfig, VisualPlatform, VisualRenderMode,
};

use crate::harness::{
    visuals_root,
    web::{with_web_session, WebVisualPage},
};

fn server_spec(name: &str) -> StillVisualSpec {
    StillVisualSpec::new(visuals_root(), "accordion", name, VisualPlatform::Web)
        .with_render_mode(VisualRenderMode::ServerRendered)
}

fn click_and_wait_mutation(page: &WebVisualPage<'_>, id: &str) {
    page.eval(
        "(() => { \
            window.__eweAccordionVisualMutated = false; \
            if (window.__eweAccordionVisualObserver) { \
                window.__eweAccordionVisualObserver.disconnect(); \
            } \
            const root = document.getElementById('application') || document.body; \
            const obs = new MutationObserver(() => { window.__eweAccordionVisualMutated = true; }); \
            obs.observe(root, { childList: true, subtree: true, attributes: true, characterData: true }); \
            window.__eweAccordionVisualObserver = obs; \
        })()",
    );
    page.click_id(id);
    page.wait_for_condition(
        &format!("DOM mutation after clicking #{id}"),
        "window.__eweAccordionVisualMutated === true",
    );
    page.eval(
        "(() => { \
            if (window.__eweAccordionVisualObserver) { \
                window.__eweAccordionVisualObserver.disconnect(); \
                window.__eweAccordionVisualObserver = null; \
            } \
        })()",
    );
    page.settle_reactive();
}

fn assert_section_light_and_dark(
    page: &WebVisualPage<'_>,
    config: VisualCaptureConfig,
    selector: &str,
    section_slug: &str,
) {
    page.set_theme("light");
    page.assert_no_errors(&format!("accordion-web-{section_slug}-light"));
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
    page.assert_no_errors(&format!("accordion-web-{section_slug}-dark"));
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
        "Accordion {section_slug} Light and Dark captures must differ"
    );
}

#[test]
fn accordion_web_core_sections() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Accordion");
        assert_section_light_and_dark(page, config, "#accordion-default-section", "default");
        assert_section_light_and_dark(page, config, "#accordion-custom-section", "custom");
    });
}

#[test]
fn accordion_web_expand_content_and_controls() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Accordion");
        page.set_theme("light");
        page.assert_no_errors("accordion-web-content-initial");

        let initial_default = page
            .capture_element("#accordion-default-section")
            .expect("Capture initial Default Accordion section");

        page.click_id("accordion-content");
        page.wait_for_condition(
            "accordion content controls visible",
            "Boolean(document.getElementById('accordion-switch')) && Boolean(document.getElementById('accordion-checkbox'))",
        );
        page.settle_reactive();
        page.assert_no_errors("accordion-web-content-open-light");

        let open_light = page
            .capture_element("#accordion-default-section")
            .expect("Capture Default Accordion with Content expanded in Light theme");
        assert_still_matches(&server_spec("content-open-light"), &open_light);
        assert_ne!(
            initial_default, open_light,
            "Expanding the Content item must change the Default Accordion visually"
        );

        page.set_theme("dark");
        page.assert_no_errors("accordion-web-content-open-dark");
        let open_dark = page
            .capture_element("#accordion-default-section")
            .expect("Capture Default Accordion with Content expanded in Dark theme");
        assert_still_matches(&server_spec("content-open-dark"), &open_dark);
        assert_ne!(
            open_light, open_dark,
            "Expanded Content Light and Dark captures must differ"
        );

        page.set_theme("light");
        click_and_wait_mutation(page, "accordion-switch");
        page.wait_for_condition(
            "accordion switch checked",
            "Boolean(document.getElementById('accordion-switch')?.checked)",
        );
        click_and_wait_mutation(page, "accordion-checkbox");
        page.wait_for_condition(
            "accordion checkbox checked",
            "Boolean(document.getElementById('accordion-checkbox')?.checked)",
        );
        std::thread::sleep(std::time::Duration::from_millis(250));
        page.assert_no_errors("accordion-web-content-controls-active");

        let active_controls = page
            .capture_element("#accordion-default-section")
            .expect("Capture Default Accordion after toggling Switch and Checkbox");
        assert_still_matches(
            &server_spec("content-controls-active-light"),
            &active_controls,
        );
        assert_ne!(
            open_light, active_controls,
            "Toggling Switch and Checkbox must change the expanded Content section visually"
        );
    });
}

#[test]
fn accordion_web_size_and_options_menus() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Accordion");
        page.set_theme("light");
        page.wait_for_text("accordion-size", "Size: Medium");

        page.click_id("accordion-size");
        page.wait_for_condition(
            "accordion size menu opened",
            "Boolean(document.getElementById('accordion-size-choices'))",
        );
        page.settle_reactive();
        std::thread::sleep(std::time::Duration::from_millis(250));
        page.assert_no_errors("accordion-web-size-menu-light");

        let size_menu_light = page
            .capture_element("#accordion-size-choices")
            .expect("Capture Accordion size menu in Light theme");
        assert_still_matches(&server_spec("size-menu-light"), &size_menu_light);

        page.set_theme("dark");
        std::thread::sleep(std::time::Duration::from_millis(250));
        page.assert_no_errors("accordion-web-size-menu-dark");
        let size_menu_dark = page
            .capture_element("#accordion-size-choices")
            .expect("Capture Accordion size menu in Dark theme");
        assert_still_matches(&server_spec("size-menu-dark"), &size_menu_dark);
        assert_ne!(
            size_menu_light, size_menu_dark,
            "Accordion size menu Light and Dark captures must differ"
        );

        page.set_theme("light");
        page.click_id("accordion-size-xsmall");
        page.wait_for_text("accordion-size", "Size: XSmall");
        page.wait_for_condition(
            "accordion size menu closed after XSmall",
            "!document.getElementById('accordion-size-choices')",
        );
        page.settle_reactive();
        let xsmall_png = page
            .capture_element("#accordion-default-section")
            .expect("Capture Default Accordion at XSmall size");
        assert_still_matches(&server_spec("size-xsmall-light"), &xsmall_png);

        page.click_id("accordion-size");
        page.wait_for_condition(
            "accordion size menu reopened for Large",
            "Boolean(document.getElementById('accordion-size-choices'))",
        );
        page.click_id("accordion-size-large");
        page.wait_for_text("accordion-size", "Size: Large");
        page.wait_for_condition(
            "accordion size menu closed after Large",
            "!document.getElementById('accordion-size-choices')",
        );
        page.settle_reactive();
        let large_png = page
            .capture_element("#accordion-default-section")
            .expect("Capture Default Accordion at Large size");
        assert_still_matches(&server_spec("size-large-light"), &large_png);
        assert_ne!(
            xsmall_png, large_png,
            "XSmall and Large Accordion variants must differ visually"
        );

        page.click_id("accordion-options");
        page.wait_for_condition(
            "accordion options menu opened",
            "Boolean(document.getElementById('accordion-options-choices'))",
        );
        page.settle_reactive();
        std::thread::sleep(std::time::Duration::from_millis(250));
        page.assert_no_errors("accordion-web-options-menu-light");

        let options_menu = page
            .capture_element("#accordion-options-choices")
            .expect("Capture Accordion options menu in Light theme");
        assert_still_matches(&server_spec("options-menu-light"), &options_menu);

        page.click_id("accordion-option-icons");
        page.wait_for_condition(
            "accordion options menu closed after Icons",
            "!document.getElementById('accordion-options-choices') && Boolean(document.getElementById('accordion-accessible-icon'))",
        );
        page.settle_reactive();
        page.click_id("accordion-options");
        page.wait_for_condition(
            "accordion options menu reopened for Bordered",
            "Boolean(document.getElementById('accordion-options-choices'))",
        );
        page.click_id("accordion-option-bordered");
        page.wait_for_condition(
            "accordion options menu closed after Bordered",
            "!document.getElementById('accordion-options-choices')",
        );
        page.settle_reactive();
        page.assert_no_errors("accordion-web-icons-bordered-light");

        let icons_bordered = page
            .capture_element("#accordion-default-section")
            .expect("Capture Default Accordion with Icons and Bordered enabled");
        assert_still_matches(&server_spec("icons-bordered-light"), &icons_bordered);
        assert_ne!(
            large_png, icons_bordered,
            "Enabling Icons and Bordered must change the Default Accordion visually"
        );
    });
}
