//! Run the shared `Button` acceptance scenarios against the live Web host.

use std::future::{ready, Future};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    live_protocol::{Check, Input, LiveButtonPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::browser::{click, read, run_browser, wait_until_ready, POLL, TIMEOUT};

const SIZE_IDS: [&str; 4] = [
    "button-size-xs",
    "button-size-small",
    "button-size-medium",
    "button-size-large",
];

const OPTION_IDS: [&str; 6] = [
    "button-option-disabled",
    "button-option-loading",
    "button-option-selected",
    "button-option-compact",
    "button-option-shadow",
    "button-option-multiple",
];

struct WebButton<'a> {
    page: &'a Page<'a>,
}

impl WebButton<'_> {
    fn frame_seq(&self) -> u64 {
        self.page
            .eval("window.__primalFrames?.seq ?? 0")
            .ok()
            .and_then(|value| value.as_u64())
            .unwrap_or(0)
    }

    fn wait_for_frame_after(&self, before: u64, label: &str) {
        block_on_future_scoped(self.page.wait_for_observation(label, TIMEOUT, POLL, || {
            Ok((self.frame_seq() > before).then_some(()))
        }))
        .unwrap_or_else(|error| panic!("Expected frame update for {label}: {error}"));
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
        self.wait_for_frame_after(before, &format!("click #{id}"));
        self.settle();
    }

    fn verify_menus_closed(&self) {
        block_on_future_scoped(self.page.wait_for_observation(
            "Button toolbar menus closed",
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(
                        "document.getElementById('story-size-choices') === null \
                         && document.getElementById('button-options-choices') === null",
                    )
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected Button menus closed: {error}"));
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
}

impl LiveButtonPanel for WebButton<'_> {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Observe => {}
            Input::OpenSizes => self.click_id("story-size"),
            Input::ChooseSize(size) => self.click_id(size.id()),
            Input::OpenOptions => self.click_id("button-options"),
            Input::ToggleMenuOption(option) => self.click_id(option.menu_id()),
            Input::ToggleSelectionChip(option) => self.click_id(option.chip_id()),
            Input::ActivateButton(id) => self.click_id(id),
            Input::ToggleTheme => self.click_id("catalog-theme"),
        }
        ready(())
    }

    #[allow(clippy::too_many_lines)]
    fn verify(&mut self, check: Check) -> impl Future<Output = ()> {
        match check {
            Check::Title(expected) => read(self.page, "panel-title", expected),
            Check::SizeLabel(expected) => {
                self.scroll_into_view("story-size");
                read(self.page, "story-size", expected);
            }
            Check::ElementVisible(id) => self.verify_visible(id),
            Check::SizesMenu(expected) => {
                self.verify_checkable_menu("story-size-choices", &SIZE_IDS, expected);
            }
            Check::OptionsMenu(expected) => {
                self.verify_checkable_menu("button-options-choices", &OPTION_IDS, expected);
            }
            Check::MenusClosed => self.verify_menus_closed(),
            Check::ButtonLabel(id, expected) => self.verify_button_label(id, expected),
            Check::ButtonEnabled(id, expected) => self.verify_button_enabled(id, expected),
            Check::ButtonSelected(id, expected) => self.verify_button_selected(id, expected),
            Check::SpinnerVisible(id, expected) => self.verify_spinner_visible(id, expected),
            Check::IsDark(expected) => self.verify_is_dark(expected),
        }
        ready(())
    }
}

impl WebButton<'_> {
    fn verify_button_label(&self, id: &str, expected: &str) {
        self.scroll_into_view(id);
        let script = format!(
            "(() => {{ \
                const el = document.getElementById('{id}'); \
                if (!el) return null; \
                const text = (el.textContent || '').trim(); \
                if (text.length > 0) return text; \
                return el.getAttribute('aria-label'); \
            }})()"
        );
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("#{id} label == {expected:?}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&script)
                    .map(|value| (value.as_str() == Some(expected)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected #{id} label {expected:?}: {error}"));
    }

    fn verify_button_enabled(&self, id: &str, expected: bool) {
        self.scroll_into_view(id);
        let script = format!(
            "(() => {{ \
                const el = document.getElementById('{id}'); \
                if (!el) return false; \
                const enabled = !el.disabled \
                    && el.getAttribute('aria-disabled') !== 'true' \
                    && !el.classList.contains('button-demo-disabled'); \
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

    fn verify_button_selected(&self, id: &str, expected: bool) {
        self.scroll_into_view(id);
        let script = format!(
            "(() => {{ \
                const el = document.getElementById('{id}'); \
                if (!el) return false; \
                const selected = el.getAttribute('aria-pressed') === 'true' \
                    || el.classList.contains('button-demo-selected'); \
                return selected === {expected}; \
            }})()"
        );
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("#{id} selected == {expected}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&script)
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected #{id} selected={expected}: {error}"));
    }

    fn verify_spinner_visible(&self, id: &str, expected: bool) {
        if expected {
            self.verify_visible(id);
        } else {
            block_on_future_scoped(self.page.wait_for_observation(
                &format!("#{id} absent"),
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
    }

    fn verify_is_dark(&self, expected: bool) {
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

fn run_web_case(scenario: Scenario) {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        page.goto(address).unwrap();
        wait_until_ready(page);
        click(page, "Button");
        read(page, "panel-title", "Button");
        let mut driver = WebButton { page };
        block_on_future_scoped(run_scenario(&mut driver, scenario));
    });
}

#[test]
fn all_cards_and_variants_render_and_activate() {
    run_web_case(Scenario::AllCardsAndVariants);
}

#[test]
fn toolbar_size_menu_switches_every_size() {
    run_web_case(Scenario::ToolbarSizes);
}

#[test]
fn options_menu_disabled_and_loading_states_apply_across_variants() {
    run_web_case(Scenario::OptionsDisabledAndLoading);
}

#[test]
fn selection_group_shadow_and_multiple_mode_combine_cleanly() {
    run_web_case(Scenario::SelectionShadowAndMultiple);
}

#[test]
fn theme_toggle_switches_appearance_and_restores() {
    run_web_case(Scenario::ThemeToggle);
}
