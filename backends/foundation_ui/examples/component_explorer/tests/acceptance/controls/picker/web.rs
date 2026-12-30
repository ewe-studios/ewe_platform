//! Run the shared `Picker` acceptance scenarios against the live Web host.

use std::future::{ready, Future};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    live_protocol::{Check, Input, LivePickerPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::browser::{click, read, run_browser, wait_until_ready, POLL, TIMEOUT};

struct WebPicker<'a> {
    page: &'a Page<'a>,
}

impl WebPicker<'_> {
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

    fn select_option(&self, id: &str) {
        self.wait_for_element(id);
        let before = self.frame_seq();
        self.page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{id}'); \
                    if (!el) return false; \
                    const label = document.querySelector(`label[for='${{el.id}}']`) || el.closest('label'); \
                    (label || el).click(); \
                    return true; \
                }})()"
            ))
            .unwrap_or_else(|error| panic!("Click option #{id}: {error}"));
        self.wait_for_frame_after(before);
        self.settle();
    }

    fn dismiss_dropdown(&self) {
        let before = self.frame_seq();
        let dismissed = self
            .page
            .eval(
                "(() => { \
                    const btn = document.getElementById('picker-dropdown-dismiss'); \
                    if (btn) { btn.click(); return true; } \
                    document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true })); \
                    return true; \
                })()",
            )
            .ok()
            .and_then(|value| value.as_bool())
            .unwrap_or(false);
        assert!(dismissed, "Dismiss Picker dropdown on Web");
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

    fn verify_text(&self, id: &str, expected: &str) {
        self.scroll_into_view(id);
        let expected_json = serde_json::to_string(expected).expect("Serialize expected text");
        let script = format!(
            "(() => {{ \
                const el = document.getElementById('{id}'); \
                if (!el) return false; \
                return (el.textContent || '').trim() === {expected_json}; \
            }})()"
        );
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("#{id} text == {expected:?}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&script)
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected #{id} text == {expected:?}: {error}"));
    }
}

impl LivePickerPanel for WebPicker<'_> {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Observe => {}
            Input::Tap(id) => self.click_id(id),
            Input::SelectOption(id) => self.select_option(id),
            Input::DismissDropdown => self.dismiss_dropdown(),
            Input::ToggleTheme => self.click_id("catalog-theme"),
        }
        ready(())
    }

    fn verify(&mut self, check: Check) -> impl Future<Output = ()> {
        match check {
            Check::Title(expected) => self.verify_text("panel-title", expected),
            Check::Description(expected) => self.verify_text("panel-description", expected),
            Check::ElementVisible(id) => self.verify_visible(id),
            Check::ElementPresent(id, expected) => self.verify_present(id, expected),
            Check::TextEquals(id, expected) => self.verify_text(id, expected),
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
        click(page, "Picker");
        read(page, "panel-title", "Picker");
        let mut panel = WebPicker { page };
        block_on_future_scoped(run_scenario(&mut panel, scenario));
    });
}

#[test]
fn picker_web_all_nine_cards_and_defaults() {
    run_web_case(Scenario::AllNineCardsAndDefaults);
}

#[test]
fn picker_web_native_dropdown_selection_and_dismiss() {
    run_web_case(Scenario::NativeDropdownSelectionAndDismiss);
}

#[test]
fn picker_web_notifications_and_triggers() {
    run_web_case(Scenario::NotificationsAndTriggers);
}

#[test]
fn picker_web_theme_toggle() {
    run_web_case(Scenario::ThemeToggle);
}
