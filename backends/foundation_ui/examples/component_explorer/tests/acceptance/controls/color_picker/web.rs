//! Exercise `ColorPicker` HSLA continuous `input` events and `#RRGGBBAA` round-tripping on Web.

use std::time::Duration;

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use crate::browser::{click, read, run_browser, wait_until_ready, POLL, TIMEOUT};

const VIEWPORT_WIDTH: u32 = 1280;
const VIEWPORT_HEIGHT: u32 = 1400;
const SETTLE_MS: u64 = 60;
const REACTIVE_TIMEOUT_MS: u64 = 4_000;

fn settle(page: &Page<'_>) {
    page.wait_for_reactive(SETTLE_MS, REACTIVE_TIMEOUT_MS)
        .expect("Wait for reactive frame to settle");
}

fn input_value(page: &Page<'_>, id: &str) -> String {
    page.eval(&format!(
        "(() => {{ const el = document.getElementById('{id}'); return el ? el.value : null; }})()"
    ))
    .ok()
    .and_then(|v| v.as_str().map(str::to_owned))
    .unwrap_or_else(|| panic!("Missing input #{id}"))
}

fn text_of(page: &Page<'_>, id: &str) -> String {
    page.eval(&format!(
        "(() => {{ const el = document.getElementById('{id}'); return el ? (el.textContent || '').trim() : null; }})()"
    ))
    .ok()
    .and_then(|v| v.as_str().map(str::to_owned))
    .unwrap_or_else(|| panic!("Missing text #{id}"))
}

fn preview_fill(page: &Page<'_>) -> String {
    page.eval(
        "(() => { const el = document.getElementById('color-picker-preview'); return el ? el.style.getPropertyValue('--ewe-color-fill-light').trim() : null; })()",
    )
    .ok()
    .and_then(|v| v.as_str().map(str::to_owned))
    .unwrap_or_else(|| panic!("Missing #color-picker-preview"))
}

fn dispatch_input_only(page: &Page<'_>, id: &str, value: &str) {
    let script = format!(
        "(() => {{ \
            const el = document.getElementById('{id}'); \
            if (!el) throw new Error('Missing #{id}'); \
            const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set; \
            setter.call(el, '{value}'); \
            el.dispatchEvent(new Event('input', {{ bubbles: true }})); \
        }})()"
    );
    page.eval(&script).expect("Dispatch input event");
}

fn wait_for_text(page: &Page<'_>, id: &str, expected: &str) {
    block_on_future_scoped(page.wait_for_observation(
        &format!("#{id} == {expected}"),
        Duration::from_secs(3),
        POLL,
        || {
            page.eval(&format!(
                "(() => {{ const el = document.getElementById('{id}'); return el ? (el.textContent || '').trim() : null; }})()"
            ))
            .map(|v| (v.as_str() == Some(expected)).then_some(()))
        },
    ))
    .unwrap_or_else(|e| panic!("Wait for #{id} text {expected:?}: {e}; actual={:?}", text_of(page, id)));
    settle(page);
}

fn wait_for_input_value(page: &Page<'_>, id: &str, expected: &str) {
    block_on_future_scoped(page.wait_for_observation(
        &format!("#{id}.value == {expected}"),
        Duration::from_secs(3),
        POLL,
        || {
            page.eval(&format!(
                "(() => {{ const el = document.getElementById('{id}'); return el ? el.value : null; }})()"
            ))
            .map(|v| (v.as_str() == Some(expected)).then_some(()))
        },
    ))
    .unwrap_or_else(|e| panic!("Wait for #{id} value {expected:?}: {e}; actual={:?}", input_value(page, id)));
    settle(page);
}

fn wait_for_input_value_changed(page: &Page<'_>, id: &str, previous: &str) -> String {
    let mut latest = String::new();
    block_on_future_scoped(page.wait_for_observation(
        &format!("#{id}.value changed from {previous}"),
        TIMEOUT,
        POLL,
        || {
            let val = page.eval(&format!(
                "(() => {{ const el = document.getElementById('{id}'); return el ? el.value : null; }})()"
            ))?;
            if let Some(s) = val.as_str() {
                s.clone_into(&mut latest);
                Ok((s != previous).then_some(()))
            } else {
                Ok(None)
            }
        },
    ))
    .unwrap_or_else(|e| panic!("Wait for #{id} value to change from {previous:?}: {e}; actual={latest:?}"));
    settle(page);
    input_value(page, id)
}

fn assert_no_errors(page: &Page<'_>, context: &str) {
    let errors = page
        .eval("JSON.stringify(window.__eweErrors || [])")
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_else(|| String::from("[]"));
    assert_eq!(errors, "[]", "Unexpected errors during {context}: {errors}");
}

fn wait_for_element(page: &Page<'_>, id: &str) {
    block_on_future_scoped(page.wait_for_observation(
        &format!("element #{id}"),
        TIMEOUT,
        POLL,
        || {
            page.eval(&format!("document.getElementById('{id}') !== null"))
                .map(|v| (v.as_bool() == Some(true)).then_some(()))
        },
    ))
    .unwrap_or_else(|e| panic!("Wait for element #{id}: {e}"));
}

#[test]
fn hsla_sliders_continuous_input_updates_hex_and_swatch_without_change() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        page.set_viewport(VIEWPORT_WIDTH, VIEWPORT_HEIGHT).unwrap();
        page.goto(address).unwrap();
        wait_until_ready(page);
        let _ = page.eval(
            "(() => { \
                window.__eweErrors = []; \
                document.addEventListener('ewe:error', (e) => window.__eweErrors.push(e.detail)); \
            })()",
        );

        click(page, "ColorPicker");
        read(page, "panel-title", "ColorPicker");
        wait_for_element(page, "color-picker-first");
        click(page, "color-picker-first");
        wait_for_element(page, "color-picker-hsla");
        click(page, "color-picker-hsla");
        wait_for_element(page, "color-picker-alpha");
        settle(page);

        assert_eq!(input_value(page, "color-picker-hex"), "#6366F1");

        // Move Alpha to 50% using `input` only (no `change` / pointer-up).
        dispatch_input_only(page, "color-picker-alpha", "50");
        wait_for_input_value(page, "color-picker-hex", "#6366F180");
        assert_eq!(text_of(page, "color-picker-alpha-value"), "50");
        assert_eq!(text_of(page, "color-picker-first-value"), "#6366F180");
        assert_eq!(preview_fill(page).to_ascii_lowercase(), "#6366f180");

        // Move Alpha to 25% using `input` only.
        dispatch_input_only(page, "color-picker-alpha", "25");
        wait_for_input_value(page, "color-picker-hex", "#6366F140");
        assert_eq!(text_of(page, "color-picker-alpha-value"), "25");

        // Move Alpha back to 100% using `input` only.
        dispatch_input_only(page, "color-picker-alpha", "100");
        wait_for_input_value(page, "color-picker-hex", "#6366F1");
        assert_eq!(text_of(page, "color-picker-alpha-value"), "100");

        // Move Hue, Saturation, Lightness via continuous `input` only (no `change`).
        let mut hex = input_value(page, "color-picker-hex");
        dispatch_input_only(page, "color-picker-hue", "120");
        hex = wait_for_input_value_changed(page, "color-picker-hex", &hex);
        assert_eq!(text_of(page, "color-picker-hue-value"), "120");

        dispatch_input_only(page, "color-picker-saturation", "75");
        hex = wait_for_input_value_changed(page, "color-picker-hex", &hex);
        assert_eq!(text_of(page, "color-picker-saturation-value"), "75");

        dispatch_input_only(page, "color-picker-lightness", "45");
        let after_l = wait_for_input_value_changed(page, "color-picker-hex", &hex);
        assert_eq!(text_of(page, "color-picker-lightness-value"), "45");
        assert_ne!(after_l, hex);

        // Typing #RRGGBB80 into hex input updates Alpha slider and readout to 50.
        dispatch_input_only(page, "color-picker-hex", "#33669980");
        wait_for_text(page, "color-picker-alpha-value", "50");
        assert_eq!(input_value(page, "color-picker-alpha"), "50");
        assert_eq!(preview_fill(page).to_ascii_lowercase(), "#33669980");

        assert_no_errors(page, "hsla-continuous-input");
    });
}
