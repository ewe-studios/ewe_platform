//! Run the shared `Label` acceptance scenarios against the live Web host.

use std::future::{ready, Future};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    live_protocol::{Check, Input, LiveLabelPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::browser::{click, read, run_browser, wait_until_ready, POLL, TIMEOUT};

struct WebLabel<'a> {
    page: &'a Page<'a>,
}

impl WebLabel<'_> {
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

    fn type_query(&self, query: &str) {
        self.scroll_into_view("label-query");
        let before_fill = self.frame_seq();
        let _ = self.page.eval(
            "(() => { \
                const el = document.getElementById('label-query'); \
                const target = el && (el.tagName === 'INPUT' || el.tagName === 'TEXTAREA' ? el : el.querySelector('input, textarea')); \
                if (target && 'value' in target) target.value = ''; \
            })()",
        );
        self.page
            .locator("#label-query")
            .fill(query)
            .unwrap_or_else(|error| panic!("Fill #label-query with {query:?}: {error}"));
        let _ = self.page.eval(
            "(() => { \
                const el = document.getElementById('label-query'); \
                const target = el && (el.tagName === 'INPUT' || el.tagName === 'TEXTAREA' ? el : el.querySelector('input, textarea')); \
                if (target) target.blur(); \
            })()",
        );
        let _ = block_on_future_scoped(self.page.wait_for_observation(
            &format!("fill frame seq > {before_fill}"),
            std::time::Duration::from_millis(1_500),
            POLL,
            || Ok((self.frame_seq() > before_fill).then_some(())),
        ));
        self.settle();
        self.scroll_into_view("label-query");
        let _ = self.page.eval(
            "(() => { \
                const el = document.getElementById('label-query'); \
                const target = el && (el.tagName === 'INPUT' || el.tagName === 'TEXTAREA' ? el : el.querySelector('input, textarea')); \
                if (target) target.focus(); \
            })()",
        );
        let before_submit = self.frame_seq();
        self.page
            .locator("#label-query")
            .press("Enter")
            .unwrap_or_else(|error| panic!("Press Enter on #label-query: {error}"));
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

    fn verify_highlights(&self, id: &str, expected: &[&str]) {
        self.wait_for_element(id);
        let expected_json =
            serde_json::to_string(expected).expect("Serialize expected highlight spans");
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("#{id} highlights == {expected:?}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&format!(
                        "JSON.stringify(Array.from(document.querySelectorAll('#{id} .label-match')).map((node) => node.textContent ?? ''))"
                    ))
                    .map(|value| (value.as_str() == Some(expected_json.as_str())).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected #{id} highlights {expected:?}: {error}"));
    }
}

impl LiveLabelPanel for WebLabel<'_> {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Click(id) => self.click_id(id),
            Input::TypeQuery(query) => self.type_query(query),
            Input::ToggleTheme => self.click_id("catalog-theme"),
        }
        ready(())
    }

    fn verify(&mut self, check: Check) -> impl Future<Output = ()> {
        match check {
            Check::Visible(id) => self.verify_visible(id),
            Check::Absent(id) => self.verify_absent(id),
            Check::Text(id, expected) => self.verify_text(id, expected),
            Check::Highlights(id, expected) => self.verify_highlights(id, expected),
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
        click(page, "Label");
        read(page, "panel-title", "Label");
        let mut driver = WebLabel { page };
        block_on_future_scoped(run_scenario(&mut driver, scenario));
    });
}

#[test]
fn initial_gallery_sections_render() {
    run_web_case(Scenario::InitialGallerySections);
}

#[test]
fn search_and_prefix_match_work() {
    run_web_case(Scenario::SearchAndPrefixMatch);
}

#[test]
fn mask_and_reveal_controls_work() {
    run_web_case(Scenario::MaskAndRevealControls);
}

#[test]
fn theme_toggle_preserves_gallery() {
    run_web_case(Scenario::ThemeTogglePreservesGallery);
}
