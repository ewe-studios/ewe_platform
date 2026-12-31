//! Run the shared `Empty` acceptance scenarios against the live Web host.

use std::{
    future::{ready, Future},
    time::Duration,
};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    live_protocol::{Check, Input, LiveEmptyPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::browser::{click, read, run_browser, wait_until_ready, POLL, TIMEOUT};

struct WebEmpty<'a> {
    page: &'a Page<'a>,
}

impl WebEmpty<'_> {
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
        let _ = self.page.eval(&format!(
            "document.getElementById('{id}')?.scrollIntoView({{ block: 'center', inline: 'nearest', behavior: 'instant' }})"
        ));
    }

    fn click_id(&self, id: &str) {
        if id == "empty-refresh-notice-close" {
            self.wait_for_element("empty-refresh-notice");
            self.page
                .locator("#empty-refresh-notice")
                .hover()
                .unwrap_or_else(|error| panic!("Hover #empty-refresh-notice: {error}"));
            let _ = self
                .page
                .eval(&format!("document.getElementById('{id}')?.focus()"));
            block_on_future_scoped(self.page.wait_for_observation(
                &format!("revealed #{id}"),
                TIMEOUT,
                POLL,
                || {
                    self.page
                        .eval(&format!(
                            "(() => {{ \
                                const el = document.getElementById('{id}'); \
                                if (!el) return false; \
                                const cs = getComputedStyle(el); \
                                return parseFloat(cs.opacity) > 0.5 && cs.pointerEvents !== 'none'; \
                            }})()"
                        ))
                        .map(|value| (value.as_bool() == Some(true)).then_some(()))
                },
            ))
            .unwrap_or_else(|error| panic!("Wait for revealed #{id}: {error}"));
        } else {
            self.scroll_into_view(id);
        }
        let before = self.frame_seq();
        self.page
            .locator(&format!("#{id}"))
            .click()
            .unwrap_or_else(|error| panic!("Click #{id}: {error}"));
        self.wait_for_frame_after(before);
        self.settle();
    }

    fn type_into_id(&self, id: &str, text: &str) {
        self.scroll_into_view(id);
        let before_fill = self.frame_seq();
        let _ = self.page.eval(&format!(
            "(() => {{ \
                const el = document.getElementById('{id}'); \
                const target = el && (el.tagName === 'INPUT' || el.tagName === 'TEXTAREA' ? el : el.querySelector('input, textarea')); \
                if (target && 'value' in target) target.value = ''; \
            }})()"
        ));
        self.page
            .locator(&format!("#{id}"))
            .fill(text)
            .unwrap_or_else(|error| panic!("Fill #{id} with {text:?}: {error}"));
        let _ = block_on_future_scoped(self.page.wait_for_observation(
            &format!("fill frame seq > {before_fill}"),
            Duration::from_millis(1_500),
            POLL,
            || Ok((self.frame_seq() > before_fill).then_some(())),
        ));
        self.settle();
        self.scroll_into_view(id);
        let _ = self.page.eval(&format!(
            "(() => {{ \
                const el = document.getElementById('{id}'); \
                const target = el && (el.tagName === 'INPUT' || el.tagName === 'TEXTAREA' ? el : el.querySelector('input, textarea')); \
                if (target) target.focus(); \
            }})()"
        ));
        let before_submit = self.frame_seq();
        self.page
            .locator(&format!("#{id}"))
            .press("Enter")
            .unwrap_or_else(|error| panic!("Press Enter on #{id}: {error}"));
        self.wait_for_frame_after(before_submit);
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
                            return r.width > 0 && r.height > 0 && !el.hidden; \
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
        .unwrap_or_else(|error| panic!("Expected absent #{id}: {error}"));
    }

    fn verify_text(&self, id: &str, expected: &str) {
        self.wait_for_element(id);
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("#{id} text == {expected:?}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&format!(
                        "(document.getElementById('{id}')?.textContent ?? '').trim()"
                    ))
                    .map(|value| (value.as_str() == Some(expected)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected #{id} text {expected:?}: {error}"));
    }
}

impl LiveEmptyPanel for WebEmpty<'_> {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Click(id) => self.click_id(id),
            Input::TypeInto(id, text) => self.type_into_id(id, text),
            Input::ToggleTheme => self.click_id("catalog-theme"),
        }
        ready(())
    }

    fn verify(&mut self, check: Check) -> impl Future<Output = ()> {
        match check {
            Check::Visible(id) => self.verify_visible(id),
            Check::Absent(id) => self.verify_absent(id),
            Check::Text(id, expected) => self.verify_text(id, expected),
            Check::ThemeDark(expected) => {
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
        click(page, "Empty");
        read(page, "panel-title", "Empty");
        let mut driver = WebEmpty { page };
        block_on_future_scoped(run_scenario(&mut driver, scenario));
    });
}

#[test]
fn initial_sections_and_layout_render() {
    run_web_case(Scenario::InitialSectionsAndLayout);
}

#[test]
fn default_create_import_and_reset_work() {
    run_web_case(Scenario::DefaultCreateImportAndReset);
}

#[test]
fn dialogs_and_refresh_notification_work() {
    run_web_case(Scenario::DialogsAndRefreshNotification);
}

#[test]
fn search_filter_and_clear_work() {
    run_web_case(Scenario::SearchFilterAndClear);
}

#[test]
fn theme_toggle_works() {
    run_web_case(Scenario::ThemeToggle);
}
