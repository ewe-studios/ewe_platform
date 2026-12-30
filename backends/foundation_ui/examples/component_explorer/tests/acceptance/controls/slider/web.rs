//! Run the shared `Slider` acceptance scenarios against the live Web host.

use std::future::{ready, Future};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    live_protocol::{Check, Input, LiveSliderPanel, SliderKey},
    live_spec::{run_scenario, Scenario},
};
use crate::browser::{click, read, run_browser, wait_until_ready, POLL, TIMEOUT};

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

    fn set_slider_value(&self, id: &str, value: u32) {
        self.scroll_into_view(id);
        let before = self.frame_seq();
        let script = format!(
            "(() => {{ \
                const el = document.getElementById('{id}'); \
                if (!el || el.disabled) return false; \
                const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set; \
                setter.call(el, '{value}'); \
                el.dispatchEvent(new Event('input', {{ bubbles: true }})); \
                el.dispatchEvent(new Event('change', {{ bubbles: true }})); \
                return true; \
            }})()"
        );
        let updated = self
            .page
            .eval(&script)
            .ok()
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        assert!(updated, "Expected enabled range input #{id}");
        self.wait_for_frame_after(before);
        self.settle();
    }

    fn set_disabled_slider(&self, id: &str, value: u32) {
        self.scroll_into_view(id);
        let _ = self.page.eval(&format!(
            "(() => {{ \
                const el = document.getElementById('{id}'); \
                if (!el) return; \
                const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set; \
                setter.call(el, '{value}'); \
                el.dispatchEvent(new Event('change', {{ bubbles: true }})); \
            }})()"
        ));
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
            Input::SetSlider { id, value, .. } => self.set_slider_value(id, value),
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
