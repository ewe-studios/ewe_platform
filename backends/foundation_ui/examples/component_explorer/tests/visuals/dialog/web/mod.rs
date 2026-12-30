//! Web visual acceptance tests for the `Dialog` component.
//!
//! Each `Dialog` section, open modal variant, and interactive state compares a
//! live Document Object Model (DOM) element crop against its co-located
//! Portable Network Graphics (PNG) reference in
//! `tests/visuals/dialog/web/references/`.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, StillVisualSpec, VisualCaptureConfig, VisualPlatform, VisualRenderMode,
};

use crate::harness::{
    visuals_root,
    web::{with_web_session, WebVisualPage},
};

const TRIGGER_SECTIONS: [(&str, &str); 9] = [
    ("dialog-open", "section-default"),
    ("dialog-custom", "section-custom-actions"),
    ("dialog-scroll", "section-scrollable"),
    ("dialog-table", "section-data-table"),
    ("dialog-untitled", "section-without-title"),
    ("dialog-padding", "section-padding"),
    ("dialog-style", "section-custom-style"),
    ("dialog-width", "section-custom-content"),
    ("dialog-text", "section-selectable-text"),
];

const CORE_MODALS: [(&str, &str); 5] = [
    ("dialog-open", "modal-default"),
    ("dialog-custom", "modal-custom-actions"),
    ("dialog-scroll", "modal-scrollable"),
    ("dialog-table", "modal-data-table"),
    ("dialog-untitled", "modal-without-title"),
];

const STYLED_MODALS: [(&str, &str); 4] = [
    ("dialog-padding", "modal-padding"),
    ("dialog-style", "modal-custom-style"),
    ("dialog-width", "modal-custom-content"),
    ("dialog-text", "modal-selectable-text"),
];

fn assert_element_light_and_dark(
    page: &WebVisualPage<'_>,
    config: VisualCaptureConfig,
    selector: &str,
    slug: &str,
) {
    let root = visuals_root();

    page.set_theme("light");
    page.assert_no_errors(&format!("dialog-web-{slug}-light"));
    let light_png = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {selector}: {error}"));
    let light_spec = StillVisualSpec::new(
        &root,
        "dialog",
        format!("{slug}-light"),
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
    page.assert_no_errors(&format!("dialog-web-{slug}-dark"));
    let dark_png = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {selector}: {error}"));
    let dark_spec =
        StillVisualSpec::new(&root, "dialog", format!("{slug}-dark"), VisualPlatform::Web)
            .with_render_mode(VisualRenderMode::ServerRendered);
    let dark_report = assert_still_matches(&dark_spec, &dark_png);
    assert!(
        dark_report.compared_width < config.viewport_width
            || dark_report.compared_height < config.viewport_height,
        "Focused capture for {selector} must be smaller than the full viewport"
    );

    assert_ne!(
        light_png, dark_png,
        "Dialog {slug} Light and Dark captures must differ"
    );
}

fn open_modal(page: &WebVisualPage<'_>, trigger_id: &str) {
    page.click_id(trigger_id);
    page.wait_for_condition(
        &format!("dialog modal opened for {trigger_id}"),
        "Boolean(document.getElementById('dialog-modal'))",
    );
    page.settle_reactive();
}

fn close_modal(page: &WebVisualPage<'_>, button_id: &str) {
    page.click_id(button_id);
    page.wait_for_condition(
        &format!("dialog modal closed via {button_id}"),
        "!document.getElementById('dialog-modal')",
    );
    page.settle_reactive();
}

fn toggle_dialog_option(page: &WebVisualPage<'_>, option_id: &str) {
    page.click_id("dialog-options");
    page.wait_for_condition(
        "dialog options menu opened",
        "Boolean(document.getElementById('dialog-options-menu'))",
    );
    page.settle_reactive();
    page.click_id(option_id);
    page.wait_for_condition(
        &format!("dialog options menu closed after {option_id}"),
        "!document.getElementById('dialog-options-menu')",
    );
    page.settle_reactive();
}

#[test]
fn dialog_web_trigger_sections_and_focus_card() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Dialog");
        for (button_id, slug) in TRIGGER_SECTIONS {
            let selector = format!("#{button_id}-frame");
            assert_element_light_and_dark(page, config, &selector, slug);
        }
        assert_element_light_and_dark(
            page,
            config,
            ".kit-dialog-focus-card",
            "section-focus-return",
        );

        page.set_theme("light");
        page.click_id("dialog-run-action");
        page.wait_for_condition(
            "run action notice shown",
            "Boolean(document.getElementById('dialog-action-ran'))",
        );
        page.settle_reactive();
        assert_element_light_and_dark(page, config, "#dialog-action-ran", "notice-run-action");
    });
}

#[test]
fn dialog_web_core_modals() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Dialog");
        for (trigger_id, slug) in CORE_MODALS {
            page.set_theme("light");
            open_modal(page, trigger_id);
            assert_element_light_and_dark(page, config, "#dialog-modal", slug);
            page.set_theme("light");
            close_modal(page, "dialog-close");
        }
    });
}

#[test]
fn dialog_web_styled_modals() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Dialog");
        for (trigger_id, slug) in STYLED_MODALS {
            page.set_theme("light");
            open_modal(page, trigger_id);
            assert_element_light_and_dark(page, config, "#dialog-modal", slug);
            page.set_theme("light");
            close_modal(page, "dialog-close");
        }
    });
}

#[test]
fn dialog_web_nested_data_and_share_modals() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Dialog");
        page.set_theme("light");

        open_modal(page, "dialog-open");
        page.click_id("dialog-other-open");
        page.wait_for_condition(
            "nested dialog opened",
            "Boolean(document.getElementById('dialog-other'))",
        );
        page.settle_reactive();
        assert_element_light_and_dark(page, config, "#dialog-other", "modal-nested");
        page.set_theme("light");
        page.click_id("dialog-other-close");
        page.wait_for_condition(
            "nested dialog closed",
            "!document.getElementById('dialog-other')",
        );
        page.settle_reactive();
        close_modal(page, "dialog-close");

        open_modal(page, "dialog-table");
        page.click_id("dialog-brief");
        page.settle_reactive();
        assert_element_light_and_dark(page, config, "#dialog-modal", "modal-data-table-selected");
        page.set_theme("light");
        close_modal(page, "dialog-close");

        page.click_id("dialog-share-open");
        page.wait_for_condition(
            "share dialog modal opened",
            "Boolean(document.getElementById('dialog-share-modal'))",
        );
        page.settle_reactive();
        assert_element_light_and_dark(page, config, "#dialog-share-modal", "modal-share-form");
        page.set_theme("light");
        page.click_id("dialog-share-cancel");
        page.wait_for_condition(
            "share dialog modal closed",
            "!document.getElementById('dialog-share-modal')",
        );
        page.settle_reactive();
    });
}

#[test]
fn dialog_web_non_dismissible_modal_and_options_menu() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Dialog");
        page.set_theme("light");

        page.click_id("dialog-options");
        page.wait_for_condition(
            "dialog options menu opened",
            "Boolean(document.getElementById('dialog-options-menu'))",
        );
        page.settle_reactive();
        assert_element_light_and_dark(page, config, "#dialog-options-menu", "options-menu");

        page.set_theme("light");
        page.click_id("dialog-option-closable");
        page.wait_for_condition(
            "dialog options menu closed after closable toggle",
            "!document.getElementById('dialog-options-menu')",
        );
        page.settle_reactive();

        toggle_dialog_option(page, "dialog-option-close-button");
        toggle_dialog_option(page, "dialog-option-keyboard");

        open_modal(page, "dialog-open");
        page.wait_for_condition(
            "non-dismissible dialog hides header close and locks overlay",
            "!document.getElementById('dialog-header-close') \
             && document.getElementById('dialog-modal')?.className.includes('sheet-overlay-locked')",
        );
        assert_element_light_and_dark(page, config, "#dialog-modal", "modal-non-dismissible");

        page.set_theme("light");
        close_modal(page, "dialog-close");
    });
}

#[test]
fn dialog_web_dismiss_interactions_light_and_dark() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Dialog");

        // Header close button dismisses default dialog.
        page.set_theme("light");
        open_modal(page, "dialog-open");
        assert_element_light_and_dark(page, config, "#dialog-modal", "modal-default");
        page.set_theme("light");
        close_modal(page, "dialog-header-close");

        // Escape key dismisses default dialog.
        open_modal(page, "dialog-open");
        page.press_key("#dialog-form-input", "Escape");
        page.wait_for_condition(
            "dialog modal closed via Escape key",
            "!document.getElementById('dialog-modal')",
        );
        page.settle_reactive();

        // Backdrop click dismisses default dialog.
        open_modal(page, "dialog-open");
        let _ = page.eval("document.getElementById('dialog-modal')?.click()");
        page.wait_for_condition(
            "dialog modal closed via outside backdrop click",
            "!document.getElementById('dialog-modal')",
        );
        page.settle_reactive();
    });
}
