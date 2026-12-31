//! Web visual acceptance tests for the `Input` component.
//!
//! Approved reference stills live in `tests/visuals/input/web/references/`.
//! Each test captures a focused element crop for one section or interactive state.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, StillVisualSpec, VisualCaptureConfig, VisualPlatform, VisualRenderMode,
};

use crate::harness::{
    visuals_root,
    web::{with_web_session, WebVisualPage},
};

fn server_spec(name: &str) -> StillVisualSpec {
    StillVisualSpec::new(visuals_root(), "input", name, VisualPlatform::Web)
        .with_render_mode(VisualRenderMode::ServerRendered)
}

fn capture_section_light_and_dark(section_key: &str, selector: &str) {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Input");

        page.set_theme("light");
        page.assert_no_errors(&format!("input-web-{section_key}-light"));
        let light_png = page
            .capture_element(selector)
            .unwrap_or_else(|error| panic!("Capture cropped {section_key} in Light: {error}"));
        let light_report =
            assert_still_matches(&server_spec(&format!("{section_key}-light")), &light_png);
        assert!(
            light_report.compared_width < config.viewport_width
                || light_report.compared_height < config.viewport_height,
            "{section_key} crop must slice down from the full viewport"
        );

        page.set_theme("dark");
        page.assert_no_errors(&format!("input-web-{section_key}-dark"));
        let dark_png = page
            .capture_element(selector)
            .unwrap_or_else(|error| panic!("Capture cropped {section_key} in Dark: {error}"));
        assert_still_matches(&server_spec(&format!("{section_key}-dark")), &dark_png);

        assert_ne!(
            light_png, dark_png,
            "{section_key} Light and Dark crops must differ"
        );
    });
}

fn set_input_value(page: &WebVisualPage<'_>, element_id: &str, value: &str) {
    let quoted_id = serde_json::to_string(element_id).expect("Serialize element id");
    let quoted_value = serde_json::to_string(value).expect("Serialize input value");
    let script = format!(
        "(() => {{ \
            const host = document.getElementById({quoted_id}); \
            if (!host) throw new Error('Missing input element ' + {quoted_id}); \
            const el = host.tagName === 'INPUT' || host.tagName === 'TEXTAREA' \
                ? host : host.querySelector('input, textarea'); \
            if (!el) throw new Error('Missing inner input inside ' + {quoted_id}); \
            el.focus(); \
            el.value = {quoted_value}; \
            el.dispatchEvent(new Event('input', {{ bubbles: true }})); \
            el.dispatchEvent(new Event('change', {{ bubbles: true }})); \
        }})()"
    );
    page.eval(&script);
}

#[test]
fn input_web_default_section() {
    capture_section_light_and_dark("default", "#input-default-frame");
}

#[test]
fn input_web_states_section() {
    capture_section_light_and_dark("states", "#input-states-frame");
}

#[test]
fn input_web_content_type_section() {
    capture_section_light_and_dark("content-type", "#input-content-type-frame");
}

#[test]
fn input_web_alignment_section() {
    capture_section_light_and_dark("alignment", "#input-alignment-frame");
}

#[test]
fn input_web_prefix_suffix_section() {
    capture_section_light_and_dark("prefix-suffix", "#input-prefix-suffix-frame");
}

#[test]
fn input_web_composed_states_section() {
    capture_section_light_and_dark("composed-states", "#input-composed-states-frame");
}

#[test]
fn input_web_currency_section() {
    capture_section_light_and_dark("currency", "#input-currency-sec-frame");
}

#[test]
fn input_web_phone_mask_section() {
    capture_section_light_and_dark("phone-mask", "#input-phone-sec-frame");
}

#[test]
fn input_web_mask_pattern_section() {
    capture_section_light_and_dark("mask-pattern", "#input-pattern-sec-frame");
}

#[test]
fn input_web_validation_section() {
    capture_section_light_and_dark("validation", "#input-validation-sec-frame");
}

#[test]
fn input_web_clear_on_escape_section() {
    capture_section_light_and_dark("clear-on-escape", "#input-escape-sec-frame");
}

#[test]
fn input_web_focused_value_section() {
    capture_section_light_and_dark("focused-value", "#input-focused-sec-frame");
}

#[test]
fn input_web_custom_appearance_section() {
    capture_section_light_and_dark("custom-appearance", "#input-custom-sec-frame");
}

#[test]
fn input_web_context_menu_section() {
    capture_section_light_and_dark("context-menu", "#input-context-sec-frame");
}

#[test]
fn input_web_text_color_section() {
    capture_section_light_and_dark("text-color", "#input-color-sec-frame");
}

#[test]
fn input_web_atomic_inline_tokens_section() {
    capture_section_light_and_dark("atomic-inline-tokens", "#input-tokens-sec-frame");
}

#[test]
fn input_web_list_section() {
    capture_section_light_and_dark("list", "#input-list-sec-frame");
}

#[test]
fn input_web_completion_section() {
    capture_section_light_and_dark("completion", "#input-completion-sec-frame");
}

#[test]
fn input_web_interactive_typing_and_clear() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Input");
        page.set_theme("light");

        let initial_light = page
            .capture_element("#input-default-frame")
            .expect("Capture initial Default frame before clearing");

        page.click_id("input-default-1-clear");
        page.wait_for_condition(
            "default input cleared and clear button removed",
            "(() => { \
                const clearBtn = document.getElementById('input-default-1-clear'); \
                const host = document.getElementById('input-default-1'); \
                const el = host && (host.tagName === 'INPUT' ? host : host.querySelector('input')); \
                return !clearBtn && Boolean(el) && el.value === ''; \
            })()",
        );
        page.settle_reactive();
        page.assert_no_errors("input-web-cleared-light");

        let cleared_light = page
            .capture_element("#input-default-frame")
            .expect("Capture cleared Default frame in Light theme");
        assert_still_matches(&server_spec("default-cleared-light"), &cleared_light);
        assert_ne!(
            initial_light, cleared_light,
            "Clearing the Default input must change the frame visually"
        );

        page.set_theme("dark");
        page.assert_no_errors("input-web-cleared-dark");
        let cleared_dark = page
            .capture_element("#input-default-frame")
            .expect("Capture cleared Default frame in Dark theme");
        assert_still_matches(&server_spec("default-cleared-dark"), &cleared_dark);
        assert_ne!(
            cleared_light, cleared_dark,
            "Cleared Default Light and Dark crops must differ"
        );

        page.set_theme("light");
        set_input_value(page, "input-default-1", "Typed visual text");
        page.wait_for_condition(
            "clear button visible after typing",
            "Boolean(document.getElementById('input-default-1-clear'))",
        );
        page.settle_reactive();
        page.assert_no_errors("input-web-typed-light");

        let typed_light = page
            .capture_element("#input-default-frame")
            .expect("Capture typed Default frame in Light theme");
        assert_still_matches(&server_spec("default-typed-light"), &typed_light);
        assert_ne!(
            cleared_light, typed_light,
            "Typing into the Default input must change the frame visually"
        );

        page.set_theme("dark");
        page.assert_no_errors("input-web-typed-dark");
        let typed_dark = page
            .capture_element("#input-default-frame")
            .expect("Capture typed Default frame in Dark theme");
        assert_still_matches(&server_spec("default-typed-dark"), &typed_dark);
        assert_ne!(
            typed_light, typed_dark,
            "Typed Default Light and Dark crops must differ"
        );
    });
}

#[test]
fn input_web_interactive_password_reveal() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Input");
        page.set_theme("light");

        let masked_light = page
            .capture_element("#input-states-frame")
            .expect("Capture initial masked States frame");

        page.click_id("input-state-password-toggle");
        page.wait_for_condition(
            "password input revealed as text",
            "(() => { \
                const host = document.getElementById('input-state-password'); \
                const el = host && (host.tagName === 'INPUT' ? host : host.querySelector('input')); \
                if (!el) return false; \
                const security = (getComputedStyle(el).webkitTextSecurity || '').trim(); \
                return !el.classList.contains('masked-input') && el.type === 'text' && security !== 'disc'; \
            })()",
        );
        page.settle_reactive();
        page.assert_no_errors("input-web-password-revealed-light");

        let revealed_light = page
            .capture_element("#input-states-frame")
            .expect("Capture revealed States frame in Light theme");
        assert_still_matches(
            &server_spec("states-password-revealed-light"),
            &revealed_light,
        );
        assert_ne!(
            masked_light, revealed_light,
            "Revealing the password must change the States frame visually"
        );

        page.set_theme("dark");
        page.assert_no_errors("input-web-password-revealed-dark");
        let revealed_dark = page
            .capture_element("#input-states-frame")
            .expect("Capture revealed States frame in Dark theme");
        assert_still_matches(
            &server_spec("states-password-revealed-dark"),
            &revealed_dark,
        );
        assert_ne!(
            revealed_light, revealed_dark,
            "Revealed States Light and Dark crops must differ"
        );
    });
}

#[test]
fn input_web_size_variants() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Input");
        page.set_theme("light");

        page.click_id("input-story-size");
        page.wait_for_condition(
            "size menu popup visible",
            "Boolean(document.getElementById('input-story-size-menu') && document.getElementById('input-story-size-xsmall'))",
        );
        page.settle_reactive();
        page.assert_no_errors("input-web-size-menu-light");

        let menu_light = page
            .capture_element("#input-story-size-menu")
            .expect("Capture open Size menu popup in Light theme");
        assert_still_matches(&server_spec("size-menu-light"), &menu_light);

        page.click_id("input-story-size-xsmall");
        page.wait_for_text("input-story-size", "Size: XSmall");
        page.settle_reactive();
        page.assert_no_errors("input-web-size-xsmall");

        let xsmall_frame = page
            .capture_element("#input-default-frame")
            .expect("Capture XSmall Default frame");
        assert_still_matches(&server_spec("size-xsmall-light"), &xsmall_frame);

        page.click_id("input-story-size");
        page.wait_for_condition(
            "Small size option visible",
            "Boolean(document.getElementById('input-story-size-small'))",
        );
        page.click_id("input-story-size-small");
        page.wait_for_text("input-story-size", "Size: Small");
        page.settle_reactive();
        page.assert_no_errors("input-web-size-small");

        let small_frame = page
            .capture_element("#input-default-frame")
            .expect("Capture Small Default frame");
        assert_still_matches(&server_spec("size-small-light"), &small_frame);

        page.click_id("input-story-size");
        page.wait_for_condition(
            "Large size option visible",
            "Boolean(document.getElementById('input-story-size-large'))",
        );
        page.click_id("input-story-size-large");
        page.wait_for_text("input-story-size", "Size: Large");
        page.settle_reactive();
        page.assert_no_errors("input-web-size-large");

        let large_frame = page
            .capture_element("#input-default-frame")
            .expect("Capture Large Default frame");
        assert_still_matches(&server_spec("size-large-light"), &large_frame);

        assert_ne!(
            xsmall_frame, large_frame,
            "XSmall and Large Input variants must differ visually"
        );
    });
}
