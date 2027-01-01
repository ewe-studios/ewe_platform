//! Run the shared `Slider` acceptance scenarios against the live Web host.

use std::future::{ready, Future};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    live_protocol::{Check, Input, LiveSliderPanel, SliderKey},
    live_spec::{run_scenario, Scenario},
};
use crate::browser::{
    assert_rendered_control, click, open_component_route, read, run_browser, wait_until_ready,
    POLL, TIMEOUT,
};

const OPTION_IDS: [&str; 1] = ["slider-disabled"];

struct WebSlider<'a> {
    page: &'a Page<'a>,
}

impl WebSlider<'_> {
    fn frame_seq(&self) -> u64 {
        self.page
            .eval("window.__primalFrames?.seq ?? 0")
            .ok()
            .and_then(|value| value.as_u64())
            .unwrap_or(0)
    }

    fn wait_for_frame_after(&self, before: u64) {
        let _ = block_on_future_scoped(self.page.wait_for_observation(
            &format!("frame seq > {before}"),
            TIMEOUT,
            POLL,
            || Ok((self.frame_seq() > before).then_some(())),
        ));
    }

    fn settle(&self) {
        let _ = self.page.wait_for_reactive(25, 2_000);
    }

    fn wait_for_element(&self, id: &str) {
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("element #{id}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&format!("document.getElementById('{id}') !== null"))
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected element #{id}: {error}"));
    }

    fn scroll_into_view(&self, id: &str) {
        self.wait_for_element(id);
        self.page
            .locator(&format!("#{id}"))
            .scroll_into_view()
            .unwrap_or_else(|error| panic!("Scroll #{id} into view: {error}"));
    }

    fn click_id(&self, id: &str) {
        self.scroll_into_view(id);
        let before = self.frame_seq();
        self.page
            .locator(&format!("#{id}"))
            .click()
            .unwrap_or_else(|error| panic!("Click #{id}: {error}"));
        self.wait_for_frame_after(before);
        self.settle();
    }

    fn slider_meta(&self, id: &str) -> (f64, f64, f64, f64, f64, f64, f64, bool) {
        self.scroll_into_view(id);
        let val = self
            .page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{id}'); \
                    if (!el) return null; \
                    el.scrollIntoView({{ block: 'center', inline: 'center' }}); \
                    const r = el.getBoundingClientRect(); \
                    return {{ \
                        left: r.left, \
                        top: r.top, \
                        width: r.width, \
                        height: r.height, \
                        min: el.min === '' ? 0 : Number(el.min), \
                        max: el.max === '' ? 100 : Number(el.max), \
                        value: Number(el.value), \
                        disabled: Boolean(el.disabled) \
                    }}; \
                }})()"
            ))
            .expect("Read slider geometry and range");
        let obj = val
            .as_object()
            .unwrap_or_else(|| panic!("Missing slider #{id}"));
        (
            obj["left"].as_f64().expect("slider left"),
            obj["top"].as_f64().expect("slider top"),
            obj["width"].as_f64().expect("slider width"),
            obj["height"].as_f64().expect("slider height"),
            obj["min"].as_f64().expect("slider min"),
            obj["max"].as_f64().expect("slider max"),
            obj["value"].as_f64().expect("slider value"),
            obj["disabled"].as_bool().expect("slider disabled"),
        )
    }

    fn slider_number(&self, id: &str) -> i32 {
        self.page
            .eval(&format!(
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

    fn set_slider_value(&self, id: &str, value: u32, vertical: bool) {
        let (left, top, width, height, min, max, current, disabled) = self.slider_meta(id);
        assert!(!disabled, "Expected enabled range input #{id}");
        let target = i32::try_from(value).expect("Slider target fits in i32");
        #[allow(clippy::cast_possible_truncation)]
        if current.round() as i32 == target {
            return;
        }
        let before = self.frame_seq();
        let span = (max - min).max(1.0);
        let frac_for = |v: f64| ((v - min) / span).clamp(0.0, 1.0);

        if vertical {
            let mid_x = left + width * 0.5;
            let thumb_half = 8.0_f64.min(height * 0.25);
            let usable = (height - 2.0 * thumb_half).max(1.0);
            let y_for = |v: f64| top + height - thumb_half - usable * frac_for(v);
            let start_y = y_for(current);
            let mut target_y = y_for(f64::from(value));

            self.page
                .mouse_move(mid_x, start_y)
                .expect("Move pointer to vertical slider thumb");
            self.page
                .mouse_down(mid_x, start_y)
                .expect("Press pointer on vertical slider thumb");
            for step in 1..=6 {
                let t = f64::from(step) / 6.0;
                self.page
                    .mouse_move_at(mid_x, start_y + (target_y - start_y) * t, 1)
                    .expect("Drag vertical slider");
            }
            for _ in 0..20 {
                let now = self.slider_number(id);
                if now == target {
                    break;
                }
                let diff = target - now;
                let delta_px = (f64::from(diff) / span) * usable;
                let nudge = if delta_px.abs() < 1.0 {
                    delta_px.signum()
                } else {
                    delta_px * 0.75
                };
                target_y = (target_y - nudge).clamp(top - 4.0, top + height + 4.0);
                self.page
                    .mouse_move_at(mid_x, target_y, 1)
                    .expect("Fine-tune vertical slider drag");
            }
            self.page
                .mouse_up(mid_x, target_y)
                .expect("Release vertical slider");
        } else {
            let mid_y = top + height * 0.5;
            let thumb_half = 8.0_f64.min(width * 0.25);
            let usable = (width - 2.0 * thumb_half).max(1.0);
            let x_for = |v: f64| left + thumb_half + usable * frac_for(v);
            let start_x = x_for(current);
            let mut target_x = x_for(f64::from(value));

            self.page
                .mouse_move(start_x, mid_y)
                .expect("Move pointer to horizontal slider thumb");
            self.page
                .mouse_down(start_x, mid_y)
                .expect("Press pointer on horizontal slider thumb");
            for step in 1..=6 {
                let t = f64::from(step) / 6.0;
                self.page
                    .mouse_move_at(start_x + (target_x - start_x) * t, mid_y, 1)
                    .expect("Drag horizontal slider");
            }
            for _ in 0..20 {
                let now = self.slider_number(id);
                if now == target {
                    break;
                }
                let diff = target - now;
                let delta_px = (f64::from(diff) / span) * usable;
                let nudge = if delta_px.abs() < 1.0 {
                    delta_px.signum()
                } else {
                    delta_px * 0.75
                };
                target_x = (target_x + nudge).clamp(left - 4.0, left + width + 4.0);
                self.page
                    .mouse_move_at(target_x, mid_y, 1)
                    .expect("Fine-tune horizontal slider drag");
            }
            self.page
                .mouse_up(target_x, mid_y)
                .expect("Release horizontal slider");
        }

        assert_eq!(
            self.slider_number(id),
            target,
            "Expected real pointer drag on #{id} to reach {target}"
        );
        self.wait_for_frame_after(before);
        self.settle();
    }

    fn set_disabled_slider(&self, id: &str, value: u32) {
        let (left, top, width, height, min, max, current, _) = self.slider_meta(id);
        let mid_y = top + height * 0.5;
        let thumb_half = 8.0_f64.min(width * 0.25);
        let usable = (width - 2.0 * thumb_half).max(1.0);
        let span = (max - min).max(1.0);
        let start_x = left + thumb_half + usable * ((current - min) / span).clamp(0.0, 1.0);
        let target_x =
            left + thumb_half + usable * ((f64::from(value) - min) / span).clamp(0.0, 1.0);
        self.page
            .mouse_drag(start_x, mid_y, target_x, mid_y, 4)
            .expect("Attempt real pointer drag on disabled slider");
        self.settle();
    }

    fn press_slider_key(&self, id: &str, key: SliderKey) {
        self.scroll_into_view(id);
        let focused = self
            .page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{id}'); \
                    if (!el || el.disabled) return false; \
                    el.focus(); \
                    return document.activeElement === el; \
                }})()"
            ))
            .ok()
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        assert!(focused, "Expected #{id} to accept focus before key press");
        let mapped = match key {
            SliderKey::Left => "ArrowLeft",
            SliderKey::Right => "ArrowRight",
            SliderKey::Up => "ArrowUp",
            SliderKey::Home => "Home",
            SliderKey::End => "End",
        };
        self.page
            .locator(&format!("#{id}"))
            .press(mapped)
            .unwrap_or_else(|error| panic!("Press {mapped} on #{id}: {error}"));
        self.settle();
    }

    fn verify_visible(&self, id: &str) {
        self.scroll_into_view(id);
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("visible #{id}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&format!(
                        "(() => {{ \
                            const el = document.getElementById('{id}'); \
                            if (!el) return false; \
                            const r = el.getBoundingClientRect(); \
                            return r.width > 0 && r.height > 0; \
                        }})()"
                    ))
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected visible #{id}: {error}"));
    }

    fn verify_present(&self, id: &str, expected: bool) {
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("#{id} present == {expected}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&format!(
                        "(document.getElementById('{id}') !== null) === {expected}"
                    ))
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected #{id} present={expected}: {error}"));
    }

    fn verify_checkable_menu(&self, menu_id: &str, item_ids: &[&str], expected: &[(&str, bool)]) {
        let ids_json = serde_json::to_string(item_ids).unwrap();
        let expected_json = serde_json::to_string(expected).unwrap();
        let script = format!(
            r"(() => {{
                if (!document.getElementById('{menu_id}')) return false;
                const ids = {ids_json};
                const expected = {expected_json};
                if (ids.length !== expected.length) return false;
                for (let i = 0; i < ids.length; i++) {{
                    const el = document.getElementById(ids[i]);
                    if (!el) return false;
                    const text = el.textContent.replace('✓', '').trim();
                    const checked = el.getAttribute('aria-pressed') === 'true'
                        || el.getAttribute('aria-checked') === 'true'
                        || el.dataset.checked === 'true';
                    if (text !== expected[i][0] || checked !== expected[i][1]) return false;
                }}
                return true;
            }})()"
        );
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("{menu_id} entries {expected:?}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&script)
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected {menu_id} {expected:?}: {error}"));
    }
}

impl LiveSliderPanel for WebSlider<'_> {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Observe => {}
            Input::OpenOptions => self.click_id("slider-options"),
            Input::ToggleDisabled => self.click_id("slider-disabled"),
            Input::Tap(id) => self.click_id(id),
            Input::SetSlider {
                id,
                value,
                vertical,
                ..
            } => self.set_slider_value(id, value, vertical),
            Input::SetDisabledSlider { id, value } => self.set_disabled_slider(id, value),
            Input::KeySlider { id, key } => self.press_slider_key(id, key),
            Input::ToggleTheme => self.click_id("catalog-theme"),
        }
        ready(())
    }

    fn verify(&mut self, check: Check) -> impl Future<Output = ()> {
        match check {
            Check::Title(expected) => read(self.page, "panel-title", expected),
            Check::ElementVisible(id) => self.verify_visible(id),
            Check::ElementPresent(id, expected) => self.verify_present(id, expected),
            Check::OptionsMenu(expected) => {
                self.verify_checkable_menu("slider-options-choices", &OPTION_IDS, expected);
            }
            Check::TextEquals(id, expected) => {
                self.scroll_into_view(id);
                read(self.page, id, expected);
            }
            Check::SliderValue(id, expected) => {
                self.scroll_into_view(id);
                block_on_future_scoped(self.page.wait_for_observation(
                    &format!("#{id} value == {expected}"),
                    TIMEOUT,
                    POLL,
                    || {
                        self.page
                            .eval(&format!("document.getElementById('{id}')?.value ?? null"))
                            .map(|value| (value.as_str() == Some(expected)).then_some(()))
                    },
                ))
                .unwrap_or_else(|error| panic!("Expected #{id} value={expected}: {error}"));
            }
            Check::SliderEnabled(id, expected) => {
                self.scroll_into_view(id);
                let script = format!(
                    "(() => {{ \
                        const el = document.getElementById('{id}'); \
                        if (!el) return false; \
                        const enabled = !el.disabled \
                            && el.getAttribute('aria-disabled') !== 'true'; \
                        return enabled === {expected}; \
                    }})()"
                );
                block_on_future_scoped(self.page.wait_for_observation(
                    &format!("#{id} enabled == {expected}"),
                    TIMEOUT,
                    POLL,
                    || {
                        self.page
                            .eval(&script)
                            .map(|value| (value.as_bool() == Some(true)).then_some(()))
                    },
                ))
                .unwrap_or_else(|error| panic!("Expected #{id} enabled={expected}: {error}"));
            }
            Check::SliderVertical(id, expected) => {
                self.scroll_into_view(id);
                let has_vertical = self
                    .page
                    .eval(&format!(
                        "document.getElementById('{id}')?.classList.contains('slider-vertical') ?? false"
                    ))
                    .ok()
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                assert_eq!(has_vertical, expected, "Slider #{id} vertical={expected}");
            }
            Check::SliderScale(id, expected) => {
                self.scroll_into_view(id);
                let scale = self
                    .page
                    .eval(&format!(
                        "document.getElementById('{id}')?.getAttribute('data-slider-scale') ?? null"
                    ))
                    .ok()
                    .and_then(|v| v.as_str().map(ToOwned::to_owned));
                assert_eq!(scale.as_deref(), Some(expected), "Slider #{id} scale");
            }
            Check::IsDark(expected) => {
                let script = format!(
                    "(() => {{ \
                        const htmlTheme = document.documentElement.dataset.theme; \
                        const baseDark = htmlTheme === 'dark' || document.documentElement.classList.contains('dark'); \
                        const opposite = document.getElementById('component-catalog')?.classList.contains('gallery-opposite') ?? false; \
                        return (baseDark !== opposite) === {expected}; \
                    }})()"
                );
                block_on_future_scoped(self.page.wait_for_observation(
                    &format!("theme dark == {expected}"),
                    TIMEOUT,
                    POLL,
                    || {
                        self.page
                            .eval(&script)
                            .map(|value| (value.as_bool() == Some(true)).then_some(()))
                    },
                ))
                .unwrap_or_else(|error| panic!("Expected theme dark={expected}: {error}"));
            }
        }
        ready(())
    }
}

fn run_web_case(scenario: Scenario) {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        page.goto(address).unwrap();
        wait_until_ready(page);
        click(page, "Slider");
        read(page, "panel-title", "Slider");
        let mut driver = WebSlider { page };
        block_on_future_scoped(run_scenario(&mut driver, scenario));
    });
}

#[test]
fn all_cards_and_variants_render() {
    run_web_case(Scenario::AllCardsAndVariants);
}

#[test]
fn single_range_and_reverse_slider_interactions() {
    run_web_case(Scenario::SingleRangeAndReverse);
}

#[test]
fn temperature_color_picker_speed_and_level_interactions() {
    run_web_case(Scenario::TemperatureColorSpeedAndLevel);
}

#[test]
fn options_menu_and_disabled_state_lock_all_tracks() {
    run_web_case(Scenario::OptionsAndDisabled);
}

#[test]
fn theme_toggle_switches_appearance_and_restores() {
    run_web_case(Scenario::ThemeToggle);
}

#[test]
fn direct_slider_route_renders_controls() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        open_component_route(page, address, "slider", "Slider");
        assert_rendered_control(page, "#slider-options");
        assert_rendered_control(page, "#slider-volume");
    });
}
