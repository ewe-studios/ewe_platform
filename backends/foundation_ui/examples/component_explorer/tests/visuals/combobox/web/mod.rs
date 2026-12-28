//! Web visual acceptance tests for the `Combobox` component.
//!
//! Approved reference stills live in `tests/visuals/combobox/web/references/`.
//! Each test captures a focused element crop for one section or interactive state.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, StillVisualSpec, VisualCaptureConfig, VisualPlatform, VisualRenderMode,
};

use crate::harness::{visuals_root, web::with_web_session};

fn server_spec(name: &str) -> StillVisualSpec {
    StillVisualSpec::new(visuals_root(), "combobox", name, VisualPlatform::Web)
        .with_render_mode(VisualRenderMode::ServerRendered)
}

fn assert_section_light_and_dark(selector: &str, slug: &str, label: &str) {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Combobox");

        page.set_theme("light");
        page.assert_no_errors(&format!("combobox-web-{slug}-light"));
        let light_png = page.capture_element(selector).unwrap_or_else(|error| {
            panic!("Capture cropped {label} frame in Light theme: {error}")
        });
        let light_report = assert_still_matches(&server_spec(&format!("{slug}-light")), &light_png);
        assert!(
            light_report.compared_width < config.viewport_width
                || light_report.compared_height < config.viewport_height,
            "{label} crop must slice down from the full viewport"
        );

        page.set_theme("dark");
        page.assert_no_errors(&format!("combobox-web-{slug}-dark"));
        let dark_png = page
            .capture_element(selector)
            .unwrap_or_else(|error| panic!("Capture cropped {label} frame in Dark theme: {error}"));
        assert_still_matches(&server_spec(&format!("{slug}-dark")), &dark_png);

        assert_ne!(
            light_png, dark_png,
            "{label} Light and Dark crops must differ"
        );
    });
}

#[test]
fn combobox_web_default_section() {
    assert_section_light_and_dark("#combobox-default-frame", "default", "Default");
}

#[test]
fn combobox_web_multiple_section() {
    assert_section_light_and_dark("#combobox-multiple-frame", "multiple", "Multiple");
}

#[test]
fn combobox_web_groups_section() {
    assert_section_light_and_dark("#combobox-groups-frame", "groups", "Groups");
}

#[test]
fn combobox_web_disabled_section() {
    assert_section_light_and_dark("#combobox-disabled-frame", "disabled", "Disabled items");
}

#[test]
fn combobox_web_icons_section() {
    assert_section_light_and_dark("#combobox-icons-frame", "icons", "Icons");
}

#[test]
fn combobox_web_check_section() {
    assert_section_light_and_dark("#combobox-check-frame", "check", "Check icon");
}

#[test]
fn combobox_web_footer_section() {
    assert_section_light_and_dark("#combobox-footer-frame", "footer", "Footer");
}

#[test]
fn combobox_web_custom_section() {
    assert_section_light_and_dark("#combobox-custom-frame", "custom", "Custom trigger");
}

#[test]
fn combobox_web_badges_section() {
    assert_section_light_and_dark("#combobox-badges-frame", "badges", "Badges");
}

#[test]
fn combobox_web_maximum_section() {
    assert_section_light_and_dark("#combobox-maximum-frame", "maximum", "Maximum selections");
}

#[test]
fn combobox_web_pinned_section() {
    assert_section_light_and_dark("#combobox-pinned-frame", "pinned", "Pinned items");
}

#[test]
fn combobox_web_rich_section() {
    assert_section_light_and_dark("#combobox-rich-frame", "rich", "Rich items");
}

#[test]
fn combobox_web_overflow_section() {
    assert_section_light_and_dark("#combobox-overflow-frame", "overflow", "Overflow");
}

#[test]
fn combobox_web_count_section() {
    assert_section_light_and_dark("#combobox-count-frame", "count", "Count");
}

#[test]
fn combobox_web_values_section() {
    assert_section_light_and_dark("#combobox-values-frame", "values", "Values");
}

fn assert_popup_matches_trigger(
    page: &crate::harness::web::WebVisualPage<'_>,
    prefix: &str,
    label: &str,
) {
    let script = format!(
        r"(() => {{
            const trigger = document.getElementById('{prefix}-trigger');
            const popup = document.getElementById('{prefix}-popup');
            if (!trigger || !popup) return {{ ok: false, reason: 'missing trigger or popup' }};
            const t = trigger.getBoundingClientRect();
            const p = popup.getBoundingClientRect();
            return {{
                ok: p.width > 0 && p.width <= t.width + 32 && Math.abs(p.left - t.left) <= 16,
                triggerWidth: Math.round(t.width),
                popupWidth: Math.round(p.width),
                triggerLeft: Math.round(t.left),
                popupLeft: Math.round(p.left)
            }};
        }})()"
    );
    let result = page.eval(&script);
    assert_eq!(
        result.get("ok").and_then(serde_json::Value::as_bool),
        Some(true),
        "{label} popup width/alignment mismatch: {result}"
    );
}

#[test]
fn combobox_web_interactive_open_and_selection() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Combobox");
        page.set_theme("light");

        let initial_frame = page
            .capture_element("#combobox-default-frame")
            .expect("Capture initial Default combobox frame before opening popup");

        page.click_id("combobox-default-trigger");
        page.wait_for_condition(
            "default combobox popup visible",
            "Boolean(document.getElementById('combobox-default-popup') && document.getElementById('combobox-default-query'))",
        );
        page.settle_reactive();
        page.assert_no_errors("combobox-web-popup-open-light");
        assert_popup_matches_trigger(page, "combobox-default", "Default");

        let popup_light = page
            .capture_element("#combobox-default-popup")
            .expect("Capture open Default combobox popup in Light theme");
        assert_still_matches(&server_spec("popup-open-light"), &popup_light);

        page.set_theme("dark");
        page.assert_no_errors("combobox-web-popup-open-dark");
        let popup_dark = page
            .capture_element("#combobox-default-popup")
            .expect("Capture open Default combobox popup in Dark theme");
        assert_still_matches(&server_spec("popup-open-dark"), &popup_dark);
        assert_ne!(
            popup_light, popup_dark,
            "Open combobox popup Light and Dark crops must differ"
        );

        page.set_theme("light");
        page.click_id("combobox-default-row-1");
        page.wait_for_text("combobox-default-label", "SvelteKit");
        page.settle_reactive();
        page.assert_no_errors("combobox-web-selected-light");

        let selected_frame = page
            .capture_element("#combobox-default-frame")
            .expect("Capture Default combobox frame after selecting SvelteKit");
        assert_still_matches(&server_spec("default-selected-light"), &selected_frame);
        assert_ne!(
            initial_frame, selected_frame,
            "Selecting SvelteKit must change the Default combobox frame visually"
        );
    });
}

fn capture_open_popup(
    page: &crate::harness::web::WebVisualPage<'_>,
    prefix: &str,
    label: &str,
    ready_id: &str,
    slug: &str,
) {
    let trigger_id = format!("{prefix}-trigger");
    let popup_id = format!("{prefix}-popup");
    page.click_id(&trigger_id);
    page.wait_for_condition(
        &format!("{label} combobox popup visible"),
        &format!(
            "Boolean(document.getElementById('{popup_id}') && document.getElementById('{ready_id}'))"
        ),
    );
    page.settle_reactive();
    page.assert_no_errors(&format!("combobox-web-{slug}"));
    assert_popup_matches_trigger(page, prefix, label);
    let popup_png = page
        .capture_element(&format!("#{popup_id}"))
        .unwrap_or_else(|error| panic!("Capture {label} combobox popup: {error}"));
    assert_still_matches(&server_spec(slug), &popup_png);
    page.click_id(&trigger_id);
    page.wait_for_condition(
        &format!("{label} combobox popup closed"),
        &format!("!document.getElementById('{popup_id}')"),
    );
}

#[test]
fn combobox_web_interactive_composed_popups_and_empty_state() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Combobox");
        page.set_theme("light");

        capture_open_popup(
            page,
            "combobox-groups",
            "Groups",
            "combobox-groups-heading-0",
            "groups-popup-light",
        );
        capture_open_popup(
            page,
            "combobox-disabled",
            "Disabled",
            "combobox-disabled-row-1",
            "disabled-popup-light",
        );
        capture_open_popup(
            page,
            "combobox-icons",
            "Icons",
            "combobox-icons-row-0-icon",
            "icons-popup-light",
        );

        page.click_id("combobox-check-trigger");
        page.wait_for_condition(
            "check combobox popup visible",
            "Boolean(document.getElementById('combobox-check-row-3'))",
        );
        page.click_id("combobox-check-row-3");
        page.wait_for_text("combobox-check-label", "Remix");
        capture_open_popup(
            page,
            "combobox-check",
            "Check",
            "combobox-check-row-3-mark",
            "check-popup-light",
        );

        capture_open_popup(
            page,
            "combobox-footer",
            "Footer",
            "combobox-footer-add",
            "footer-popup-light",
        );
        capture_open_popup(
            page,
            "combobox-rich",
            "Rich",
            "combobox-rich-row-0-badge",
            "rich-popup-light",
        );

        page.click_id("combobox-badges-close");
        page.wait_for_text("combobox-badges-label", "Angular");
        page.settle_reactive();
        page.assert_no_errors("combobox-web-badges-removed-light");
        let badges_removed = page
            .capture_element("#combobox-badges-frame")
            .expect("Capture Badges frame after removing first chip");
        assert_still_matches(&server_spec("badges-removed-light"), &badges_removed);

        page.click_id("combobox-default-trigger");
        page.wait_for_condition(
            "default combobox query visible",
            "Boolean(document.getElementById('combobox-default-query'))",
        );
        let _ = page.eval(
            "(() => { const el = document.getElementById('combobox-default-query'); el.value = 'zzzz-no-match'; el.dispatchEvent(new Event('input', { bubbles: true })); return true; })()",
        );
        page.wait_for_condition(
            "empty search state icon visible",
            "Boolean(document.getElementById('combobox-default-empty-icon') && !document.getElementById('combobox-default-row-0'))",
        );
        page.settle_reactive();
        page.assert_no_errors("combobox-web-empty-search-light");
        assert_popup_matches_trigger(page, "combobox-default", "Default empty search");
        let empty_popup = page
            .capture_element("#combobox-default-popup")
            .expect("Capture Empty search state combobox popup");
        assert_still_matches(&server_spec("empty-search-light"), &empty_popup);
    });
}
