//! Web visual acceptance tests for the Editor component.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, StillVisualSpec, VisualCaptureConfig, VisualPlatform, VisualRenderMode,
};

use crate::harness::{
    visuals_root,
    web::{with_web_session, WebVisualPage},
};

fn assert_section_light_and_dark(page: &WebVisualPage<'_>, selector: &str, section_slug: &str) {
    let root = visuals_root();

    page.set_theme("light");
    page.assert_no_errors(&format!("editor-web-{section_slug}-light"));
    let light_png = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {selector}: {error}"));
    let light_spec = StillVisualSpec::new(
        &root,
        "editor",
        format!("{section_slug}-light"),
        VisualPlatform::Web,
    )
    .with_render_mode(VisualRenderMode::ServerRendered);
    let _ = assert_still_matches(&light_spec, &light_png);

    page.set_theme("dark");
    page.assert_no_errors(&format!("editor-web-{section_slug}-dark"));
    let dark_png = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {selector}: {error}"));
    let dark_spec = StillVisualSpec::new(
        &root,
        "editor",
        format!("{section_slug}-dark"),
        VisualPlatform::Web,
    )
    .with_render_mode(VisualRenderMode::ServerRendered);
    let _ = assert_still_matches(&dark_spec, &dark_png);

    assert_ne!(
        light_png, dark_png,
        "Editor {section_slug} Light and Dark captures must differ"
    );
}

#[test]
fn editor_web_code_and_decorations_sections() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Editor");
        assert_section_light_and_dark(page, "#editor-sample", "code");

        page.set_theme("light");
        page.click_id("editor-decorations");
        page.wait_for_condition(
            "decorations editor visible",
            "document.getElementById('editor-decoration-content') !== null",
        );
        assert_section_light_and_dark(page, "#editor-sample", "decorations");
    });
}
