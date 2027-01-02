//! Run the shared `Switch` acceptance scenarios against the live Web host.

use std::future::{ready, Future};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    live_protocol::{Check, Input, LiveSwitchPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::browser::{click, read, run_browser, wait_until_ready, POLL, TIMEOUT};

const SIZE_IDS: [&str; 4] = [
    "switch-size-xsmall",
    "switch-size-small",
    "switch-size-medium",
    "switch-size-large",
];

struct WebSwitch<'a> {
    page: &'a Page<'a>,
}

impl WebSwitch<'_> {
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
        let locator = self.page.locator(&format!("#{id}"));
        locator
            .scroll_into_view()
            .unwrap_or_else(|error| panic!("Scroll #{id} into view: {error}"));
    }

    fn click_id(&self, id: &str) {
        self.scroll_into_view(id);
        let before = self.frame_seq();
        let locator = self.page.locator(&format!("#{id}"));
        locator
            .click()
            .unwrap_or_else(|error| panic!("Click #{id}: {error}"));
        self.wait_for_frame_after(before);
        self.settle();
    }

    fn click_disabled_id(&self, id: &str) {
        self.scroll_into_view(id);
        let _ = self
            .page
            .eval(&format!("document.getElementById('{id}')?.click()"));
        self.settle();
    }

    fn press_space_id(&self, id: &str) {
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
        assert!(focused, "Expected #{id} to accept focus before Space key");
        let before = self.frame_seq();
        self.page
            .locator(&format!("#{id}"))
            .press(" ")
            .unwrap_or_else(|error| panic!("Press Space on #{id}: {error}"));
        self.wait_for_frame_after(before);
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

    fn verify_absent(&self, id: &str) {
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("absent #{id}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&format!("document.getElementById('{id}') === null"))
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected #{id} absent: {error}"));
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

impl LiveSwitchPanel for WebSwitch<'_> {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Observe => {}
            Input::OpenSizes => self.click_id("switch-size"),
            Input::ChooseSize(size) => self.click_id(size.id()),
            Input::Tap(id) => self.click_id(id),
            Input::TapDisabled(id) => self.click_disabled_id(id),
            Input::PressSpace(id) => self.press_space_id(id),
            Input::ToggleTheme => self.click_id("catalog-theme"),
        }
        ready(())
    }

    fn verify(&mut self, check: Check) -> impl Future<Output = ()> {
        match check {
            Check::Title(expected) => read(self.page, "panel-title", expected),
            Check::Description(expected) => {
                self.scroll_into_view("panel-description");
                read(self.page, "panel-description", expected);
            }
            Check::SizeLabel(expected) => {
                self.scroll_into_view("switch-size");
                read(self.page, "switch-size", expected);
            }
            Check::ElementVisible(id) => self.verify_visible(id),
            Check::SizesMenu(expected) => {
                self.verify_checkable_menu("switch-size-choices", &SIZE_IDS, expected);
            }
            Check::SizeMenuClosed => self.verify_absent("switch-size-choices"),
            Check::TextEquals(id, expected) => {
                self.scroll_into_view(id);
                read(self.page, id, expected);
            }
            Check::SwitchState(id, expected) => {
                self.scroll_into_view(id);
                let script = format!(
                    "(() => {{ \
                        const el = document.getElementById('{id}'); \
                        if (!el) return false; \
                        if (el.tagName === 'INPUT') return Boolean(el.checked) === {expected}; \
                        const aria = el.getAttribute('aria-checked'); \
                        if (aria === 'true' || aria === 'false') return (aria === 'true') === {expected}; \
                        const inner = el.querySelector('input[type=checkbox], [role=switch]'); \
                        if (!inner) return false; \
                        return inner.tagName === 'INPUT' \
                            ? Boolean(inner.checked) === {expected} \
                            : (inner.getAttribute('aria-checked') === 'true') === {expected}; \
                    }})()"
                );
                block_on_future_scoped(self.page.wait_for_observation(
                    &format!("#{id} checked == {expected}"),
                    TIMEOUT,
                    POLL,
                    || {
                        self.page
                            .eval(&script)
                            .map(|value| (value.as_bool() == Some(true)).then_some(()))
                    },
                ))
                .unwrap_or_else(|error| panic!("Expected #{id} checked={expected}: {error}"));
            }
            Check::SwitchEnabled(id, expected) => {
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
        click(page, "Switch");
        read(page, "panel-title", "Switch");
        let mut driver = WebSwitch { page };
        block_on_future_scoped(run_scenario(&mut driver, scenario));
    });
}

#[test]
fn all_cards_and_variants_render() {
    run_web_case(Scenario::AllCardsAndVariants);
}

#[test]
fn toolbar_size_menu_switches_every_size() {
    run_web_case(Scenario::ToolbarSizes);
}

#[test]
fn default_and_long_label_toggle_interactions() {
    run_web_case(Scenario::DefaultAndLongLabels);
}

#[test]
fn disabled_and_color_variants_behave_as_configured() {
    run_web_case(Scenario::DisabledAndColor);
}

#[test]
fn theme_toggle_switches_appearance_and_restores() {
    run_web_case(Scenario::ThemeToggle);
}
