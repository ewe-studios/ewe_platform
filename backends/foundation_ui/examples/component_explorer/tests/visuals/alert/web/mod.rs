//! Web visual acceptance tests for the Alert component.
//!
//! Each Alert section and interactive state has its own cropped Portable Network
//! Graphics (PNG) reference in `tests/visuals/alert/web/references/`.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, StillVisualSpec, VisualCaptureConfig, VisualPlatform, VisualRenderMode,
};

use crate::harness::{
    visuals_root,
    web::{with_web_session, WebVisualPage},
};

fn assert_section_light_and_dark(
    page: &WebVisualPage<'_>,
    config: VisualCaptureConfig,
    selector: &str,
    section_slug: &str,
) {
    let root = visuals_root();

    page.set_theme("light");
    page.assert_no_errors(&format!("alert-web-{section_slug}-light"));
    let light_png = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {selector}: {error}"));
    let light_spec = StillVisualSpec::new(
        &root,
        "alert",
        format!("{section_slug}-light"),
        VisualPlatform::Web,
    )
    .with_render_mode(VisualRenderMode::ServerRendered);
    let light_report = assert_still_matches(&light_spec, &light_png);
    assert!(
        light_report.compared_width < config.viewport_width
            || light_report.compared_height < config.viewport_height,
        "Focused capture for {selector} must be smaller than the full viewport"
    );

    page.set_theme("dark");
    page.assert_no_errors(&format!("alert-web-{section_slug}-dark"));
    let dark_png = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {selector}: {error}"));
    let dark_spec = StillVisualSpec::new(
        &root,
        "alert",
        format!("{section_slug}-dark"),
        VisualPlatform::Web,
    )
    .with_render_mode(VisualRenderMode::ServerRendered);
    let dark_report = assert_still_matches(&dark_spec, &dark_png);
    assert!(
        dark_report.compared_width < config.viewport_width
            || dark_report.compared_height < config.viewport_height,
        "Focused capture for {selector} must be smaller than the full viewport"
    );

    assert_ne!(
        light_png, dark_png,
        "Alert {section_slug} Light and Dark captures must differ"
    );
}

#[test]
fn alert_web_default_section() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Alert");
        assert_section_light_and_dark(page, config, "#alert-default-frame", "default");
    });
}

#[test]
fn alert_web_variants_section() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Alert");
        assert_section_light_and_dark(page, config, "#alert-variants-frame", "variants");
    });
}

#[test]
fn alert_web_banner_section() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Alert");
        assert_section_light_and_dark(page, config, "#alert-banner-frame", "banner");
    });
}

#[test]
fn alert_web_custom_icon_section() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Alert");
        assert_section_light_and_dark(page, config, "#alert-custom-frame", "custom-icon");
    });
}

#[test]
fn alert_web_banner_dismiss_interaction() {
    let config = VisualCaptureConfig::default();
    let root = visuals_root();
    with_web_session(config, |page| {
        page.open_panel("Alert");
        page.set_theme("light");
        page.assert_no_errors("alert-web-banner-before-dismiss");

        let before_png = page
            .capture_element("#alert-banner-frame")
            .expect("Capture Alert banner section before dismiss");

        page.click_id("alert-reporting-dismiss");
        page.wait_for_condition(
            "closable reporting banner removed",
            "!document.getElementById('alert-reporting')",
        );
        page.settle_reactive();
        page.assert_no_errors("alert-web-banner-dismissed-light");

        let dismissed_light = page
            .capture_element("#alert-banner-frame")
            .expect("Capture Alert banner section after dismiss in Light mode");
        assert_ne!(
            before_png, dismissed_light,
            "Dismissing the closable banner must change the Banner section"
        );
        let light_spec = StillVisualSpec::new(
            &root,
            "alert",
            "banner-dismissed-light",
            VisualPlatform::Web,
        )
        .with_render_mode(VisualRenderMode::ServerRendered);
        assert_still_matches(&light_spec, &dismissed_light);

        page.set_theme("dark");
        page.assert_no_errors("alert-web-banner-dismissed-dark");
        let dismissed_dark = page
            .capture_element("#alert-banner-frame")
            .expect("Capture Alert banner section after dismiss in Dark mode");
        let dark_spec = StillVisualSpec::new(
            &root,
            "alert",
            "banner-dismissed-dark",
            VisualPlatform::Web,
        )
        .with_render_mode(VisualRenderMode::ServerRendered);
        assert_still_matches(&dark_spec, &dismissed_dark);

        assert_ne!(
            dismissed_light, dismissed_dark,
            "Dismissed Alert banner Light and Dark captures must differ"
        );
    });
}

#[test]
fn alert_web_density_menu_and_sizes() {
    let config = VisualCaptureConfig::default();
    let root = visuals_root();
    with_web_session(config, |page| {
        page.open_panel("Alert");
        page.set_theme("light");
        page.wait_for_text("alert-size", "Size: Medium");

        page.click_id("alert-size");
        page.wait_for_condition(
            "alert size menu opened",
            "Boolean(document.getElementById('alert-size-choices'))",
        );
        page.settle_reactive();
        page.assert_no_errors("alert-web-size-menu-light");

        let menu_light = page
            .capture_element("#alert-size-choices")
            .expect("Capture Alert size popover in Light mode");
        let menu_light_spec =
            StillVisualSpec::new(&root, "alert", "size-menu-light", VisualPlatform::Web)
                .with_render_mode(VisualRenderMode::ServerRendered);
        assert_still_matches(&menu_light_spec, &menu_light);

        page.set_theme("dark");
        page.assert_no_errors("alert-web-size-menu-dark");
        let menu_dark = page
            .capture_element("#alert-size-choices")
            .expect("Capture Alert size popover in Dark mode");
        let menu_dark_spec =
            StillVisualSpec::new(&root, "alert", "size-menu-dark", VisualPlatform::Web)
                .with_render_mode(VisualRenderMode::ServerRendered);
        assert_still_matches(&menu_dark_spec, &menu_dark);
        assert_ne!(
            menu_light, menu_dark,
            "Alert size menu Light and Dark captures must differ"
        );

        page.set_theme("light");
        page.click_id("alert-size-xsmall");
        page.wait_for_text("alert-size", "Size: XSmall");
        page.settle_reactive();
        page.assert_no_errors("alert-web-density-xsmall");
        let xsmall_png = page
            .capture_element("#alert-default-frame")
            .expect("Capture Alert default frame at XSmall density");
        let xsmall_spec = StillVisualSpec::new(
            &root,
            "alert",
            "density-xsmall-light",
            VisualPlatform::Web,
        )
        .with_render_mode(VisualRenderMode::ServerRendered);
        assert_still_matches(&xsmall_spec, &xsmall_png);

        page.click_id("alert-size");
        page.wait_for_condition(
            "alert size menu reopened for Small",
            "Boolean(document.getElementById('alert-size-choices'))",
        );
        page.click_id("alert-size-small");
        page.wait_for_text("alert-size", "Size: Small");
        page.settle_reactive();
        page.assert_no_errors("alert-web-density-small");
        let small_png = page
            .capture_element("#alert-default-frame")
            .expect("Capture Alert default frame at Small density");
        let small_spec = StillVisualSpec::new(
            &root,
            "alert",
            "density-small-light",
            VisualPlatform::Web,
        )
        .with_render_mode(VisualRenderMode::ServerRendered);
        assert_still_matches(&small_spec, &small_png);

        page.click_id("alert-size");
        page.wait_for_condition(
            "alert size menu reopened for Large",
            "Boolean(document.getElementById('alert-size-choices'))",
        );
        page.click_id("alert-size-large");
        page.wait_for_text("alert-size", "Size: Large");
        page.settle_reactive();
        page.assert_no_errors("alert-web-density-large");
        let large_png = page
            .capture_element("#alert-default-frame")
            .expect("Capture Alert default frame at Large density");
        let large_spec = StillVisualSpec::new(
            &root,
            "alert",
            "density-large-light",
            VisualPlatform::Web,
        )
        .with_render_mode(VisualRenderMode::ServerRendered);
        assert_still_matches(&large_spec, &large_png);

        assert_ne!(xsmall_png, small_png, "XSmall and Small densities must differ");
        assert_ne!(small_png, large_png, "Small and Large densities must differ");
        assert_ne!(xsmall_png, large_png, "XSmall and Large densities must differ");
    });
}
