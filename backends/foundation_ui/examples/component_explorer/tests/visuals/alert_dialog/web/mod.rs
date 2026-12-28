//! Web visual acceptance tests for the `AlertDialog` component.
//!
//! Each `AlertDialog` section, open modal variant, and interactive state has a
//! cropped Portable Network Graphics (PNG) reference in
//! `tests/visuals/alert_dialog/web/references/`.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, StillVisualSpec, VisualCaptureConfig, VisualPlatform, VisualRenderMode,
};

use crate::harness::{
    visuals_root,
    web::{with_web_session, WebVisualPage},
};

const TRIGGER_SECTIONS: [(&str, &str); 10] = [
    ("draft", "section-default"),
    ("file", "section-imperative-api"),
    ("permission", "section-icon"),
    ("account", "section-destructive"),
    ("untitled", "section-without-title"),
    ("session", "section-custom-footer"),
    ("update", "section-custom-content"),
    ("notice", "section-keyboard"),
    ("confirmation", "section-confirm-mode"),
    ("sync", "section-prevent-close"),
];

const BASIC_AND_ICON_MODALS: [(&str, &str, &str); 5] = [
    ("draft", "modal-default", "alert-dialog-cancel"),
    ("file", "modal-imperative-api", "alert-dialog-cancel"),
    ("permission", "modal-icon", "alert-dialog-cancel"),
    ("account", "modal-destructive", "alert-dialog-cancel"),
    ("untitled", "modal-without-title", "alert-dialog-cancel"),
];

const CUSTOM_AND_CONFIRM_MODALS: [(&str, &str, &str); 4] = [
    ("session", "modal-custom-footer", "alert-dialog-confirm"),
    ("update", "modal-custom-content", "alert-dialog-cancel"),
    ("notice", "modal-keyboard", "alert-dialog-confirm"),
    ("confirmation", "modal-confirm-mode", "alert-dialog-cancel"),
];

fn assert_element_light_and_dark(
    page: &WebVisualPage<'_>,
    config: VisualCaptureConfig,
    selector: &str,
    slug: &str,
) {
    let root = visuals_root();

    page.set_theme("light");
    page.assert_no_errors(&format!("alert-dialog-web-{slug}-light"));
    let light_png = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {selector}: {error}"));
    let light_spec = StillVisualSpec::new(
        &root,
        "alert_dialog",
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
    page.assert_no_errors(&format!("alert-dialog-web-{slug}-dark"));
    let dark_png = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {selector}: {error}"));
    let dark_spec = StillVisualSpec::new(
        &root,
        "alert_dialog",
        format!("{slug}-dark"),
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
        "AlertDialog {slug} Light and Dark captures must differ"
    );
}

fn open_modal(page: &WebVisualPage<'_>, key: &str) {
    let trigger_id = format!("alert-dialog-{key}");
    page.click_id(&trigger_id);
    page.wait_for_condition(
        &format!("alert dialog modal opened for {key}"),
        "Boolean(document.getElementById('alert-dialog-modal'))",
    );
    page.settle_reactive();
}

fn close_modal(page: &WebVisualPage<'_>, button_id: &str) {
    page.click_id(button_id);
    page.wait_for_condition(
        &format!("alert dialog modal closed via {button_id}"),
        "!document.getElementById('alert-dialog-modal')",
    );
    page.settle_reactive();
}

#[test]
fn alert_dialog_web_trigger_sections() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("AlertDialog");
        for (key, slug) in TRIGGER_SECTIONS {
            let selector = format!("#alert-dialog-{key}-frame");
            assert_element_light_and_dark(page, config, &selector, slug);
        }
    });
}

#[test]
fn alert_dialog_web_basic_and_icon_modals() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("AlertDialog");
        for (key, slug, close_id) in BASIC_AND_ICON_MODALS {
            page.set_theme("light");
            open_modal(page, key);
            assert_element_light_and_dark(page, config, "#alert-dialog-modal", slug);
            close_modal(page, close_id);
        }
    });
}

#[test]
fn alert_dialog_web_custom_and_confirm_modals() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("AlertDialog");
        for (key, slug, close_id) in CUSTOM_AND_CONFIRM_MODALS {
            page.set_theme("light");
            open_modal(page, key);
            assert_element_light_and_dark(page, config, "#alert-dialog-modal", slug);
            close_modal(page, close_id);
        }
    });
}

#[test]
fn alert_dialog_web_prevent_close_sync_interaction() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("AlertDialog");
        page.set_theme("light");

        open_modal(page, "sync");
        assert_element_light_and_dark(page, config, "#alert-dialog-modal", "modal-prevent-close");

        page.set_theme("light");
        page.click_id("alert-dialog-cancel");
        page.wait_for_text("alert-dialog-result", "Waiting...");
        page.wait_for_condition(
            "sync dialog remains open after Wait",
            "Boolean(document.getElementById('alert-dialog-modal'))",
        );
        page.settle_reactive();
        assert_element_light_and_dark(
            page,
            config,
            "#alert-dialog-notification",
            "toast-sync-wait",
        );

        page.set_theme("light");
        close_modal(page, "alert-dialog-confirm");
        page.wait_for_text("alert-dialog-result", "Sync cancelled");
        assert_element_light_and_dark(
            page,
            config,
            "#alert-dialog-notification",
            "toast-sync-closed",
        );

        open_modal(page, "sync");
        close_modal(page, "alert-dialog-cross");
        page.wait_for_text("alert-dialog-result", "Sync cancelled");
        page.assert_no_errors("alert-dialog-web-sync-cross-close");
    });
}

#[test]
fn alert_dialog_web_draft_cancel_and_confirm_toasts() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("AlertDialog");
        page.set_theme("light");

        open_modal(page, "draft");
        close_modal(page, "alert-dialog-cancel");
        page.wait_for_text("alert-dialog-result", "Continuing to edit");
        assert_element_light_and_dark(
            page,
            config,
            "#alert-dialog-notification",
            "toast-draft-cancel",
        );

        page.set_theme("light");
        open_modal(page, "draft");
        close_modal(page, "alert-dialog-confirm");
        page.wait_for_text("alert-dialog-result", "Draft discarded");
        assert_element_light_and_dark(
            page,
            config,
            "#alert-dialog-notification",
            "toast-draft-discard",
        );
    });
}
