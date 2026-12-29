//! Web visual acceptance tests for the Diff component.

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
    page.assert_no_errors(&format!("diff-web-{section_slug}-light"));
    let light_png = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {selector}: {error}"));
    let light_spec = StillVisualSpec::new(
        &root,
        "diff",
        format!("{section_slug}-light"),
        VisualPlatform::Web,
    )
    .with_render_mode(VisualRenderMode::ServerRendered);
    let _ = assert_still_matches(&light_spec, &light_png);

    page.set_theme("dark");
    page.assert_no_errors(&format!("diff-web-{section_slug}-dark"));
    let dark_png = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {selector}: {error}"));
    let dark_spec = StillVisualSpec::new(
        &root,
        "diff",
        format!("{section_slug}-dark"),
        VisualPlatform::Web,
    )
    .with_render_mode(VisualRenderMode::ServerRendered);
    let _ = assert_still_matches(&dark_spec, &dark_png);

    assert_ne!(
        light_png, dark_png,
        "Diff {section_slug} Light and Dark captures must differ"
    );
}

#[test]
fn diff_web_unified_and_split_sections() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Diff");
        assert_section_light_and_dark(page, "#diff-frame", "unified");

        page.set_theme("light");
        page.click_id("diff-mode-split");
        page.wait_for_condition(
            "split diff rendered",
            "document.getElementById('diff-split-0-0-0') !== null",
        );
        assert_section_light_and_dark(page, "#diff-frame", "split");
    });
}
