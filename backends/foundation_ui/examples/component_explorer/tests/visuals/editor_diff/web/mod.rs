//! Web visual acceptance tests for the `EditorDiff` component.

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
    page.assert_no_errors(&format!("editor-diff-web-{section_slug}-light"));
    let light_png = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {selector}: {error}"));
    let light_spec = StillVisualSpec::new(
        &root,
        "editor_diff",
        format!("{section_slug}-light"),
        VisualPlatform::Web,
    )
    .with_render_mode(VisualRenderMode::ServerRendered);
    let _ = assert_still_matches(&light_spec, &light_png);

    page.set_theme("dark");
    page.assert_no_errors(&format!("editor-diff-web-{section_slug}-dark"));
    let dark_png = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {selector}: {error}"));
    let dark_spec = StillVisualSpec::new(
        &root,
        "editor_diff",
        format!("{section_slug}-dark"),
        VisualPlatform::Web,
    )
    .with_render_mode(VisualRenderMode::ServerRendered);
    let _ = assert_still_matches(&dark_spec, &dark_png);

    assert_ne!(
        light_png, dark_png,
        "EditorDiff {section_slug} Light and Dark captures must differ"
    );
}

#[test]
fn editor_diff_web_center_and_left_gutter_sections() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.click_id("EditorDiff");
        page.wait_for_condition(
            "editor diff comparison mounted",
            "document.getElementById('editor-diff-revision-comparison') !== null",
        );
        assert_section_light_and_dark(page, "#editor-diff-sample", "center");

        page.set_theme("light");
        page.click_id("editor-diff-options");
        page.wait_for_condition(
            "options menu visible",
            "document.getElementById('editor-diff-gutters-left') !== null",
        );
        page.click_id("editor-diff-gutters-left");
        page.wait_for_condition(
            "left gutters applied",
            "(() => { \
                const code = document.getElementById('editor-diff-revision-before-9')?.getBoundingClientRect(); \
                const num = document.getElementById('editor-diff-revision-line-number-9')?.getBoundingClientRect(); \
                return Boolean(code && num && num.right <= code.left + 2); \
            })()",
        );
        assert_section_light_and_dark(page, "#editor-diff-sample", "left");
    });
}
