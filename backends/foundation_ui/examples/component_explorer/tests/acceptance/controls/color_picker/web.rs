//! Exercise `ColorPicker` HSLA continuous `input` events and `#RRGGBBAA` round-tripping on Web.

use std::time::Duration;

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use crate::browser::{
    assert_rendered_control, click, open_component_route, read, run_browser, wait_until_ready,
    POLL, TIMEOUT,
};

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

struct SliderMeta {
    left: f64,
    top: f64,
    width: f64,
    height: f64,
    min: f64,
    max: f64,
    value: f64,
}

fn slider_meta(page: &Page<'_>, id: &str, scroll: bool) -> SliderMeta {
    let scroll_stmt = if scroll {
        "el.scrollIntoView({ block: 'center', inline: 'center' });"
    } else {
        ""
    };
    let val = page
        .eval(&format!(
            "(() => {{ \
                const el = document.getElementById('{id}'); \
                if (!el) return null; \
                {scroll_stmt} \
                const r = el.getBoundingClientRect(); \
                return {{ \
                    left: r.left, \
                    top: r.top, \
                    width: r.width, \
                    height: r.height, \
                    min: el.min === '' ? 0 : Number(el.min), \
                    max: el.max === '' ? 100 : Number(el.max), \
                    value: Number(el.value) \
                }}; \
            }})()"
        ))
        .expect("Read slider geometry and range");
    let obj = val
        .as_object()
        .unwrap_or_else(|| panic!("Missing slider #{id}"));
    SliderMeta {
        left: obj["left"].as_f64().expect("slider left"),
        top: obj["top"].as_f64().expect("slider top"),
        width: obj["width"].as_f64().expect("slider width"),
        height: obj["height"].as_f64().expect("slider height"),
        min: obj["min"].as_f64().expect("slider min"),
        max: obj["max"].as_f64().expect("slider max"),
        value: obj["value"].as_f64().expect("slider value"),
    }
}

fn slider_number(page: &Page<'_>, id: &str) -> i32 {
    page.eval(&format!(
        "(() => {{ const el = document.getElementById('{id}'); return el ? Number(el.value) : null; }})()"
    ))
    .ok()
    .and_then(|v| v.as_f64())
    .map_or_else(
        || panic!("Missing slider value for #{id}"),
        |v| {
            #[allow(clippy::cast_possible_truncation)]
            {
                v.round() as i32
            }
        },
    )
}

fn drag_horizontal_slider_holding(
    page: &Page<'_>,
    id: &str,
    target: i32,
    already_down: bool,
) -> (f64, f64, i32) {
    let meta = slider_meta(page, id, !already_down);
    let mid_y = meta.top + meta.height * 0.5;
    let thumb_half = 8.0_f64.min(meta.width * 0.25);
    let usable = (meta.width - 2.0 * thumb_half).max(1.0);
    let span = (meta.max - meta.min).max(1.0);
    let x_for = |v: f64| -> f64 {
        let frac = ((v - meta.min) / span).clamp(0.0, 1.0);
        meta.left + thumb_half + usable * frac
    };

    let start_x = x_for(meta.value);
    let mut target_x = x_for(f64::from(target));

    if !already_down {
        page.mouse_move(start_x, mid_y)
            .expect("Move pointer to slider thumb");
        page.mouse_down(start_x, mid_y)
            .expect("Press pointer on slider thumb");
    }

    for step in 1..=4 {
        let t = f64::from(step) / 4.0;
        let x = if already_down {
            target_x
        } else {
            start_x + (target_x - start_x) * t
        };
        page.mouse_move_at(x, mid_y, 1)
            .expect("Drag pointer along slider");
    }

    let mut lo = meta.left - 4.0;
    let mut hi = meta.left + meta.width + 4.0;
    let mut best_x = target_x;
    let mut best_val = slider_number(page, id);
    for _ in 0..20 {
        let current = slider_number(page, id);
        if (current - target).abs() < (best_val - target).abs() {
            best_val = current;
            best_x = target_x;
        }
        if current == target {
            break;
        }
        if current < target {
            lo = target_x;
        } else {
            hi = target_x;
        }
        let diff = target - current;
        let delta_px = (f64::from(diff) / span) * usable;
        let next_x = if (hi - lo) < 4.0 {
            lo.midpoint(hi)
        } else if delta_px.abs() < 1.0 {
            target_x + 0.5 * delta_px.signum()
        } else {
            target_x + delta_px * 0.75
        };
        target_x = next_x.clamp(meta.left - 4.0, meta.left + meta.width + 4.0);
        page.mouse_move_at(target_x, mid_y, 1)
            .expect("Fine-tune pointer position on slider");
    }

    if slider_number(page, id) != best_val {
        target_x = best_x;
        page.mouse_move_at(target_x, mid_y, 1)
            .expect("Restore closest pointer position on slider");
    }
    let actual = slider_number(page, id);
    #[allow(clippy::cast_possible_truncation)]
    let max_step_per_px = if span > usable {
        (span / usable).ceil() as i32
    } else {
        0
    };
    assert!(
        (actual - target).abs() <= max_step_per_px,
        "Expected real pointer drag on #{id} to reach {target} (tolerance {max_step_per_px}), got {actual}"
    );
    (target_x, mid_y, actual)
}

fn type_hex_input(page: &Page<'_>, id: &str, value: &str) {
    let locator = page.locator(&format!("#{id}"));
    locator.scroll_into_view().expect("Scroll hex input");
    locator.click().expect("Focus hex input");
    let current_len = input_value(page, id).chars().count();
    locator
        .press("End")
        .expect("Move caret to end of hex input");
    for _ in 0..current_len {
        locator
            .press("Backspace")
            .expect("Delete character from hex input");
    }
    locator.fill(value).expect("Type hex input value");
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

        // Move Alpha to 50% using real pointer drag (no `change` / pointer-up yet).
        drag_horizontal_slider_holding(page, "color-picker-alpha", 50, false);
        wait_for_input_value(page, "color-picker-hex", "#6366F180");
        assert_eq!(text_of(page, "color-picker-alpha-value"), "50");
        assert_eq!(text_of(page, "color-picker-first-value"), "#6366F180");
        assert_eq!(preview_fill(page).to_ascii_lowercase(), "#6366f180");

        // Move Alpha to 25% while pointer remains held down.
        drag_horizontal_slider_holding(page, "color-picker-alpha", 25, true);
        wait_for_input_value(page, "color-picker-hex", "#6366F140");
        assert_eq!(text_of(page, "color-picker-alpha-value"), "25");

        // Move Alpha back to 100% while pointer remains held down, then release.
        let (ax, ay, _) = drag_horizontal_slider_holding(page, "color-picker-alpha", 100, true);
        wait_for_input_value(page, "color-picker-hex", "#6366F1");
        assert_eq!(text_of(page, "color-picker-alpha-value"), "100");
        page.mouse_up(ax, ay).expect("Release alpha slider");
        settle(page);

        // Move Hue, Saturation, Lightness via continuous pointer drag before release.
        let mut hex = input_value(page, "color-picker-hex");
        let (hx, hy, actual_hue) =
            drag_horizontal_slider_holding(page, "color-picker-hue", 120, false);
        wait_for_text(page, "color-picker-hue-value", &actual_hue.to_string());
        hex = wait_for_input_value_changed(page, "color-picker-hex", &hex);
        page.mouse_up(hx, hy).expect("Release hue slider");
        settle(page);

        let (sx, sy, actual_sat) =
            drag_horizontal_slider_holding(page, "color-picker-saturation", 75, false);
        wait_for_text(
            page,
            "color-picker-saturation-value",
            &actual_sat.to_string(),
        );
        hex = wait_for_input_value_changed(page, "color-picker-hex", &hex);
        page.mouse_up(sx, sy).expect("Release saturation slider");
        settle(page);

        let (lx, ly, actual_light) =
            drag_horizontal_slider_holding(page, "color-picker-lightness", 45, false);
        wait_for_text(
            page,
            "color-picker-lightness-value",
            &actual_light.to_string(),
        );
        let after_l = wait_for_input_value_changed(page, "color-picker-hex", &hex);
        assert_ne!(after_l, hex);
        page.mouse_up(lx, ly).expect("Release lightness slider");
        settle(page);

        // Typing #RRGGBB80 into hex input updates Alpha slider and readout to 50.
        type_hex_input(page, "color-picker-hex", "#33669980");
        wait_for_text(page, "color-picker-alpha-value", "50");
        assert_eq!(input_value(page, "color-picker-alpha"), "50");
        assert_eq!(preview_fill(page).to_ascii_lowercase(), "#33669980");

        assert_no_errors(page, "hsla-continuous-input");
    });
}

#[test]
fn direct_color_picker_route_renders_controls() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        page.set_viewport(VIEWPORT_WIDTH, VIEWPORT_HEIGHT).unwrap();
        open_component_route(page, address, "color-picker", "ColorPicker");
        wait_for_element(page, "color-picker-first");
        assert_rendered_control(page, "#color-picker-first");
        assert_rendered_control(page, "#color-picker-second");
    });
}
