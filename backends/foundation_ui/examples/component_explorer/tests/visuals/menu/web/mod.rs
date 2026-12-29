//! Web visual acceptance tests for the `Menu` component.
//!
//! Each `Menu` section, open popup menu, submenu, and check-side state stores
//! its cropped Portable Network Graphics (PNG) reference in
//! `tests/visuals/menu/web/references/`.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, StillVisualSpec, VisualCaptureConfig, VisualPlatform, VisualRenderMode,
};

use crate::harness::{
    visuals_root,
    web::{with_web_session, WebVisualPage},
};

fn server_spec(name: impl Into<String>) -> StillVisualSpec {
    StillVisualSpec::new(visuals_root(), "menu", name, VisualPlatform::Web)
        .with_render_mode(VisualRenderMode::ServerRendered)
}

fn assert_element_light_and_dark(
    page: &WebVisualPage<'_>,
    config: VisualCaptureConfig,
    selector: &str,
    slug: &str,
) -> (Vec<u8>, Vec<u8>) {
    page.set_theme("light");
    page.assert_no_errors(&format!("menu-web-{slug}-light"));
    let light_png = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {selector}: {error}"));
    let light_spec = server_spec(format!("{slug}-light"));
    let light_report = assert_still_matches(&light_spec, &light_png);
    assert!(
        light_report.compared_width < config.viewport_width
            || light_report.compared_height < config.viewport_height,
        "Focused capture for {selector} must be smaller than the full viewport"
    );

    page.set_theme("dark");
    page.assert_no_errors(&format!("menu-web-{slug}-dark"));
    let dark_png = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {selector}: {error}"));
    let dark_spec = server_spec(format!("{slug}-dark"));
    let dark_report = assert_still_matches(&dark_spec, &dark_png);
    assert!(
        dark_report.compared_width < config.viewport_width
            || dark_report.compared_height < config.viewport_height,
        "Focused capture for {selector} must be smaller than the full viewport"
    );

    assert_ne!(
        light_png, dark_png,
        "Menu {slug} Light and Dark captures must differ"
    );
    (light_png, dark_png)
}

fn open_root_popup(page: &WebVisualPage<'_>, trigger_id: &str) {
    page.click_id(trigger_id);
    page.wait_for_condition(
        &format!("menu popup opened by {trigger_id}"),
        "Boolean(document.getElementById('menu-popup'))",
    );
    page.settle_reactive();
}

#[test]
fn menu_web_popup_section() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Menu");
        assert_element_light_and_dark(page, config, "#menu-popup-frame", "popup-section");
    });
}

#[test]
fn menu_web_context_section() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Menu");
        assert_element_light_and_dark(page, config, "#menu-context-frame", "context-section");
    });
}

#[test]
fn menu_web_scrollable_section() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Menu");
        assert_element_light_and_dark(page, config, "#menu-scrollable-frame", "scrollable-section");
    });
}

#[test]
fn menu_web_edit_popup_and_check_toggle() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Menu");
        page.set_theme("light");

        open_root_popup(page, "menu-edit");
        let (initial_light, _) =
            assert_element_light_and_dark(page, config, "#menu-popup", "popup-edit");

        page.set_theme("light");
        page.click_id("menu-item-check-side");
        page.wait_for_text("menu-result", "You have used check at side: Some(Left)");
        page.wait_for_condition(
            "edit popup closed after check side toggle",
            "!document.getElementById('menu-popup')",
        );
        page.settle_reactive();

        open_root_popup(page, "menu-edit");
        let (left_light, _) =
            assert_element_light_and_dark(page, config, "#menu-popup", "popup-edit-check-left");
        assert_ne!(
            initial_light, left_light,
            "Enabling Left check side must change the Edit popup menu"
        );

        page.set_theme("light");
        page.click_id("menu-item-check-side");
        page.wait_for_text("menu-result", "You have used check at side: Some(Right)");
        page.wait_for_condition(
            "edit popup closed after second check side toggle",
            "!document.getElementById('menu-popup')",
        );
        page.settle_reactive();

        open_root_popup(page, "menu-edit");
        let (right_light, _) =
            assert_element_light_and_dark(page, config, "#menu-popup", "popup-edit-check-right");
        assert_ne!(
            left_light, right_light,
            "Switching check side from Left to Right must change the Edit popup menu"
        );
    });
}

#[test]
fn menu_web_edit_submenus() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Menu");
        page.set_theme("light");

        open_root_popup(page, "menu-edit");
        page.click_id("menu-item-links");
        page.wait_for_condition(
            "links submenu opened",
            "Boolean(document.getElementById('menu-popup-1'))",
        );
        page.settle_reactive();
        assert_element_light_and_dark(page, config, "#menu-popup-1", "submenu-links");

        page.set_theme("light");
        page.click_id("menu-item-other-links");
        page.wait_for_condition(
            "other links submenu opened",
            "Boolean(document.getElementById('menu-item-nested'))",
        );
        page.click_id("menu-item-nested");
        page.wait_for_condition(
            "nested submenu opened",
            "Boolean(document.getElementById('menu-popup-2'))",
        );
        page.settle_reactive();
        assert_element_light_and_dark(page, config, "#menu-popup-2", "submenu-nested");
    });
}

#[test]
fn menu_web_destructive_popup() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Menu");
        page.set_theme("light");

        open_root_popup(page, "menu-destructive");
        assert_element_light_and_dark(page, config, "#menu-popup", "popup-destructive");
    });
}

#[test]
fn menu_web_context_menu_popup() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Menu");
        page.set_theme("light");

        open_root_popup(page, "menu-context-1");
        assert_element_light_and_dark(page, config, "#menu-popup", "popup-context-1");
    });
}

#[test]
fn menu_web_scrollable_popups() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Menu");
        page.set_theme("light");

        open_root_popup(page, "menu-long");
        let (long_light, _) =
            assert_element_light_and_dark(page, config, "#menu-popup", "popup-scrollable-long");

        page.set_theme("light");
        open_root_popup(page, "menu-short");
        let (short_light, _) =
            assert_element_light_and_dark(page, config, "#menu-popup", "popup-scrollable-short");

        assert_ne!(
            long_light, short_light,
            "Long and short scrollable menu popups must differ"
        );
    });
}
