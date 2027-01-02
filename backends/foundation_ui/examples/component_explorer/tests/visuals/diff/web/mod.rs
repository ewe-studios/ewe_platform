//! Web visual acceptance tests for the Diff component.

use std::path::PathBuf;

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

fn capture_hovered_diff_audit(
    page: &WebVisualPage<'_>,
    out_dir: &std::path::Path,
    theme: &str,
    row_id: &str,
    filename: &str,
) {
    page.set_theme(theme);
    let center = page.eval(&format!(
        "(() => {{ \
            const el = document.getElementById('{row_id}'); \
            if (!el) return null; \
            el.scrollIntoView({{ block: 'center' }}); \
            const r = el.getBoundingClientRect(); \
            return [r.left + r.width / 2, r.top + r.height / 2]; \
        }})()"
    ));
    let coords = center
        .as_array()
        .unwrap_or_else(|| panic!("Missing row #{row_id} for hover capture"));
    let x = coords[0].as_f64().expect("row center x");
    let y = coords[1].as_f64().expect("row center y");
    page.mouse_move(x, y);
    page.wait_for_condition(
        "hovered plus button fully opaque",
        "getComputedStyle(document.getElementById('diff-add-comment-0-new-12')?.parentElement?.parentElement).opacity === '1'",
    );
    page.settle_reactive();
    let png = page.capture_png_bytes();
    std::fs::write(out_dir.join(filename), &png)
        .unwrap_or_else(|error| panic!("Write {filename}: {error}"));
    page.mouse_move(2.0, 2.0);
    page.settle_reactive();
}

#[test]
fn diff_web_unified_and_split_sections() {
    let config = VisualCaptureConfig::default();
    let critic_dir = std::env::var_os("EWE_DIFF_CRITIC_DIR").map(PathBuf::from);
    if let Some(dir) = &critic_dir {
        std::fs::create_dir_all(dir).expect("Create EWE_DIFF_CRITIC_DIR artifact directory");
    }

    with_web_session(config, |page| {
        page.open_component_route("diff", "Diff");
        assert_section_light_and_dark(page, "#diff-frame", "unified");
        if let Some(dir) = &critic_dir {
            capture_hovered_diff_audit(
                page,
                dir,
                "light",
                "diff-row-0-0-3-new",
                "unified-light.png",
            );
            capture_hovered_diff_audit(page, dir, "dark", "diff-row-0-0-3-new", "unified-dark.png");
        }

        page.set_theme("light");
        page.click_id("diff-mode-split");
        page.wait_for_condition(
            "split diff rendered",
            "document.getElementById('diff-split-0-0-0') !== null",
        );
        assert_section_light_and_dark(page, "#diff-frame", "split");
        if let Some(dir) = &critic_dir {
            capture_hovered_diff_audit(
                page,
                dir,
                "light",
                "diff-split-right-0-0-3",
                "split-light.png",
            );
            capture_hovered_diff_audit(
                page,
                dir,
                "dark",
                "diff-split-right-0-0-3",
                "split-dark.png",
            );
            capture_composer_and_submitted_audit(page, dir);
        }
    });
}

fn capture_composer_and_submitted_audit(page: &WebVisualPage<'_>, out_dir: &std::path::Path) {
    page.set_theme("light");
    page.click_id("diff-mode-unified");
    page.wait_for_condition(
        "unified diff restored",
        "document.getElementById('diff-row-0-0-3-new') !== null",
    );
    let center = page.eval(
        "(() => { \
            const el = document.getElementById('diff-row-0-0-3-new'); \
            if (!el) return null; \
            el.scrollIntoView({ block: 'center' }); \
            const r = el.getBoundingClientRect(); \
            return [r.left + r.width / 2, r.top + r.height / 2]; \
        })()",
    );
    let coords = center.as_array().expect("row center array");
    page.mouse_move(
        coords[0].as_f64().expect("row x"),
        coords[1].as_f64().expect("row y"),
    );
    page.wait_for_condition(
        "plus button revealed for composer capture",
        "getComputedStyle(document.getElementById('diff-add-comment-0-new-12')?.parentElement?.parentElement).opacity === '1'",
    );
    page.click_id("diff-add-comment-0-new-12");
    page.wait_for_condition(
        "comment composer opened",
        "document.getElementById('diff-comment-input') !== null",
    );
    page.settle_reactive();
    std::fs::write(out_dir.join("composer-light.png"), page.capture_png_bytes())
        .expect("Write composer-light.png");
    page.set_theme("dark");
    std::fs::write(out_dir.join("composer-dark.png"), page.capture_png_bytes())
        .expect("Write composer-dark.png");

    page.set_theme("light");
    page.click_id("diff-comment-input");
    for ch in "Retry cap looks good.".chars() {
        let key = ch.to_string();
        page.press_key("#diff-comment-input", &key);
    }
    page.settle_reactive();
    page.click_id("diff-comment-submit");
    page.wait_for_condition(
        "submitted comment card visible",
        "document.getElementById('diff-review-1-body') !== null",
    );
    page.settle_reactive();
    std::fs::write(
        out_dir.join("submitted-light.png"),
        page.capture_png_bytes(),
    )
    .expect("Write submitted-light.png");
    page.set_theme("dark");
    std::fs::write(out_dir.join("submitted-dark.png"), page.capture_png_bytes())
        .expect("Write submitted-dark.png");
}
