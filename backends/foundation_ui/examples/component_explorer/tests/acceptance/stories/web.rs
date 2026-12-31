//! Run the shared Explorer Stories acceptance scenarios against the live Web host.

use std::future::{ready, Future};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    live_protocol::{Check, Input, LiveStoriesPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::browser::{run_browser, wait_until_ready, POLL, TIMEOUT};

struct WebStories<'a> {
    page: &'a Page<'a>,
}

impl WebStories<'_> {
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

    fn fill_id(&self, id: &str, text: &str) {
        self.scroll_into_view(id);
        let before = self.frame_seq();
        let locator = self.page.locator(&format!("#{id}"));
        if text.is_empty() {
            self.page
                .eval(&format!("document.getElementById('{id}')?.select()"))
                .unwrap_or_else(|error| panic!("Select #{id}: {error}"));
            locator
                .press("Backspace")
                .unwrap_or_else(|error| panic!("Clear #{id}: {error}"));
        } else {
            locator
                .fill(text)
                .unwrap_or_else(|error| panic!("Fill #{id} with {text:?}: {error}"));
        }
        self.wait_for_frame_after(before);
        self.settle();
    }

    fn submit_id(&self, id: &str, text: &str) {
        self.scroll_into_view(id);
        let locator = self.page.locator(&format!("#{id}"));
        locator
            .fill(text)
            .unwrap_or_else(|error| panic!("Fill #{id} with {text:?}: {error}"));
        let before = self.frame_seq();
        locator
            .press("Enter")
            .unwrap_or_else(|error| panic!("Submit #{id}: {error}"));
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

impl LiveStoriesPanel for WebStories<'_> {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Click(id) => self.click_id(id),
            Input::FillText(id, text) => self.fill_id(id, text),
            Input::SubmitText(id, text) => self.submit_id(id, text),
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
        page.set_viewport(1280, 900).unwrap();
        page.goto(address).unwrap();
        wait_until_ready(page);
        let mut driver = WebStories { page };
        block_on_future_scoped(run_scenario(&mut driver, scenario));
    });
}

#[test]
fn switch_to_stories_and_filter_work() {
    run_web_case(Scenario::SwitchToStoriesAndFilter);
}

#[test]
fn order_and_settings_stories_work() {
    run_web_case(Scenario::OrderAndSettingsStories);
}

#[test]
fn workspace_and_collection_stories_work() {
    run_web_case(Scenario::WorkspaceAndCollectionStories);
}

#[test]
fn interrupt_and_message_stories_work() {
    run_web_case(Scenario::InterruptAndMessageStories);
}

#[test]
fn language_and_visuals_stories_work() {
    run_web_case(Scenario::LanguageAndVisualsStories);
}
