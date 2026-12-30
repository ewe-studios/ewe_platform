//! Web visual acceptance tests for the `Sheet` component.
//!
//! Each `Sheet` section, open edge placement, overlay mode, and custom size
//! variant has a cropped Portable Network Graphics (PNG) reference in
//! `tests/visuals/sheet/web/references/`.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, StillVisualSpec, VisualCaptureConfig, VisualPlatform, VisualRenderMode,
};

use crate::harness::{
    visuals_root,
    web::{with_web_session, WebVisualPage},
};

const PAGE_SECTIONS: [(&str, &str); 3] = [
    ("#sheet-placement-frame", "section-placement"),
    ("#sheet-scrollable-frame", "section-scrollable"),
    ("#sheet-focus-back-frame", "section-focus-back"),
];

const PLACEMENT_SHEETS: [(&str, &str, &str); 4] = [
    ("sheet-open-left", "sheet-left", "kit-sheet-edge-left"),
    ("sheet-open-right", "sheet-right", "kit-sheet-edge-right"),
    ("sheet-open-top", "sheet-top", "kit-sheet-edge-top"),
    ("sheet-open-bottom", "sheet-bottom", "kit-sheet-edge-bottom"),
];

fn assert_element_light_and_dark(
    page: &WebVisualPage<'_>,
    config: VisualCaptureConfig,
    selector: &str,
    slug: &str,
) {
    let root = visuals_root();

    page.set_theme("light");
    page.assert_no_errors(&format!("sheet-web-{slug}-light"));
    let light_png = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {selector}: {error}"));
    let light_spec =
        StillVisualSpec::new(&root, "sheet", format!("{slug}-light"), VisualPlatform::Web)
            .with_render_mode(VisualRenderMode::ServerRendered);
    let light_report = assert_still_matches(&light_spec, &light_png);
    assert!(
        light_report.compared_width < config.viewport_width
            || light_report.compared_height < config.viewport_height,
        "Focused capture for {selector} must be smaller than the full viewport"
    );

    page.set_theme("dark");
    page.assert_no_errors(&format!("sheet-web-{slug}-dark"));
    let dark_png = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {selector}: {error}"));
    let dark_spec =
        StillVisualSpec::new(&root, "sheet", format!("{slug}-dark"), VisualPlatform::Web)
            .with_render_mode(VisualRenderMode::ServerRendered);
    let dark_report = assert_still_matches(&dark_spec, &dark_png);
    assert!(
        dark_report.compared_width < config.viewport_width
            || dark_report.compared_height < config.viewport_height,
        "Focused capture for {selector} must be smaller than the full viewport"
    );

    assert_ne!(
        light_png, dark_png,
        "Sheet {slug} Light and Dark captures must differ"
    );
}

fn open_sheet(page: &WebVisualPage<'_>, trigger_id: &str, required_class: &str) {
    page.click_id(trigger_id);
    page.wait_for_condition(
        &format!("sheet opened with {required_class}"),
        &format!(
            "Boolean(document.getElementById('sheet-panel')?.classList.contains('{required_class}'))"
        ),
    );
    page.settle_reactive();
}

fn close_sheet(page: &WebVisualPage<'_>) {
    page.click_id("sheet-header-close");
    page.wait_for_condition(
        "sheet panel closed",
        "!document.getElementById('sheet-panel')",
    );
    page.settle_reactive();
}

#[test]
fn sheet_web_sections_and_options_menu() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Sheet");
        for (selector, slug) in PAGE_SECTIONS {
            assert_element_light_and_dark(page, config, selector, slug);
        }

        page.set_theme("light");
        page.click_id("sheet-options");
        page.wait_for_condition(
            "sheet options menu opened",
            "Boolean(document.getElementById('sheet-options-menu'))",
        );
        page.settle_reactive();
        assert_element_light_and_dark(page, config, "#sheet-options-menu", "options-menu");

        page.set_theme("light");
        page.click_id("sheet-options");
        page.wait_for_condition(
            "sheet options menu closed",
            "!document.getElementById('sheet-options-menu')",
        );
        page.settle_reactive();
    });
}

#[test]
fn sheet_web_edge_placements() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Sheet");
        for (trigger_id, slug, edge_class) in PLACEMENT_SHEETS {
            page.set_theme("light");
            open_sheet(page, trigger_id, edge_class);
            assert_element_light_and_dark(page, config, "#sheet-panel", slug);
            close_sheet(page);
        }
    });
}

#[test]
fn sheet_web_scrollable_custom_size_and_no_overlay() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Sheet");

        page.set_theme("light");
        open_sheet(page, "sheet-open-scrollable", "kit-sheet-scrollable-panel");
        assert_element_light_and_dark(page, config, "#sheet-panel", "sheet-scrollable-custom-size");
        close_sheet(page);

        page.set_theme("light");
        page.click_id("sheet-options");
        page.wait_for_condition(
            "sheet options menu opened for overlay toggle",
            "Boolean(document.getElementById('sheet-options-menu'))",
        );
        page.settle_reactive();
        page.click_id("sheet-option-overlay");
        page.wait_for_condition(
            "overlay option unchecked",
            "!document.getElementById('sheet-option-overlay-check')",
        );
        page.settle_reactive();

        open_sheet(page, "sheet-open-right", "sheet-no-overlay");
        assert_element_light_and_dark(page, config, "#sheet-panel", "sheet-no-overlay");
        close_sheet(page);
    });
}
