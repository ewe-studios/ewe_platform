//! Web visual acceptance tests for the `Message` component.
//!
//! Approved Portable Network Graphics (PNG) references live in
//! `tests/visuals/message/web/references/`.
//! Each test captures a focused element crop for one section in Light and Dark themes.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, StillVisualSpec, VisualCaptureConfig, VisualPlatform, VisualRenderMode,
};

use crate::harness::{
    visuals_root,
    web::{with_web_session, WebVisualPage},
};

fn server_spec(name: &str) -> StillVisualSpec {
    StillVisualSpec::new(visuals_root(), "message", name, VisualPlatform::Web)
        .with_render_mode(VisualRenderMode::ServerRendered)
}

fn assert_section_light_and_dark(
    page: &WebVisualPage<'_>,
    config: VisualCaptureConfig,
    selector: &str,
    section_slug: &str,
) -> (Vec<u8>, Vec<u8>) {
    page.set_theme("light");
    page.assert_no_errors(&format!("message-web-{section_slug}-light"));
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
    page.assert_no_errors(&format!("message-web-{section_slug}-dark"));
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
        "Message {section_slug} Light and Dark captures must differ"
    );
    (light_png, dark_png)
}

#[test]
fn message_web_core_sections() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Message");
        assert_section_light_and_dark(page, config, "#message-frame-1", "alignment");
        assert_section_light_and_dark(page, config, "#message-frame-2", "avatar");
        assert_section_light_and_dark(page, config, "#message-frame-3", "header-and-footer");
        assert_section_light_and_dark(page, config, "#message-frame-4", "actions");
    });
}

#[test]
fn message_web_rich_and_styled_sections() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Message");
        assert_section_light_and_dark(page, config, "#message-frame-5", "attachment");
        assert_section_light_and_dark(page, config, "#message-frame-6", "multiple-bubbles");
        assert_section_light_and_dark(page, config, "#message-frame-7", "group");
        assert_section_light_and_dark(page, config, "#message-frame-8", "custom-surface");
        assert_section_light_and_dark(page, config, "#message-frame-9", "ghost");
    });
}

#[test]
fn message_web_platform_bubble_variants() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Message");
        let (imessage_light, imessage_dark) =
            assert_section_light_and_dark(page, config, "#message-frame-10", "imessage");
        let (android_light, android_dark) =
            assert_section_light_and_dark(page, config, "#message-frame-11", "android-messages");

        assert_ne!(
            imessage_light, android_light,
            "iMessage and Android Messages Light captures must differ"
        );
        assert_ne!(
            imessage_dark, android_dark,
            "iMessage and Android Messages Dark captures must differ"
        );
    });
}
