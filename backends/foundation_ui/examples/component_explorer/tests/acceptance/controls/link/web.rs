//! Run the shared `Link` acceptance scenarios against the live Web host.

use std::{
    future::{ready, Future},
    time::Duration,
};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    live_protocol::{Check, Input, LiveLinkPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::browser::{click, read, run_browser, wait_until_ready, POLL, TIMEOUT};

struct WebLink<'a> {
    page: &'a Page<'a>,
}

impl WebLink<'_> {
    fn frame_seq(&self) -> u64 {
        self.page
            .eval("window.__primalFrames?.seq ?? 0")
            .ok()
            .and_then(|value| value.as_u64())
            .unwrap_or(0)
    }

    fn wait_for_frame_after(&self, before: u64, timeout: Duration) {
        let _ = block_on_future_scoped(self.page.wait_for_observation(
            &format!("frame seq > {before}"),
            timeout,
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

    fn click_id(&self, id: &str, expect_frame: bool) {
        self.scroll_into_view(id);
        let before = self.frame_seq();
        self.page
            .locator(&format!("#{id}"))
            .click()
            .unwrap_or_else(|error| panic!("Click #{id}: {error}"));
        let wait_limit = if expect_frame {
            TIMEOUT
        } else {
            Duration::from_millis(150)
        };
        self.wait_for_frame_after(before, wait_limit);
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

impl LiveLinkPanel for WebLink<'_> {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Click(id) => self.click_id(id, false),
            Input::ToggleTheme => self.click_id("catalog-theme", true),
        }
        ready(())
    }

    fn verify(&mut self, check: Check) -> impl Future<Output = ()> {
        match check {
            Check::Visible(id) => self.verify_visible(id),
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
        click(page, "Bubble");
        read(page, "panel-title", "Bubble");
        let mut driver = WebLink { page };
        block_on_future_scoped(run_scenario(&mut driver, scenario));
    });
}

#[test]
fn initial_links_and_buttons_section_renders() {
    run_web_case(Scenario::InitialLinksAndButtonsSectionRenders);
}

#[test]
fn documentation_link_activation_keeps_bubble_text_intact() {
    run_web_case(Scenario::DocumentationLinkActivationKeepsBubbleTextIntact);
}

#[test]
fn report_button_action_stays_separate_from_documentation_link() {
    run_web_case(Scenario::ReportButtonActionStaysSeparateFromDocumentationLink);
}

#[test]
fn theme_toggle_preserves_links_and_buttons_section() {
    run_web_case(Scenario::ThemeTogglePreservesLinksAndButtonsSection);
}

#[test]
fn documentation_link_underline_layout_and_button_separation_hold_on_web() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        page.goto(address).unwrap();
        wait_until_ready(page);
        click(page, "Bubble");
        read(page, "panel-title", "Bubble");
        page.locator("#bubble-frame-5")
            .scroll_into_view()
            .expect("Scroll #bubble-frame-5 into view");

        let audit = page
            .eval(
                "(() => { \
                    const guide = document.getElementById('bubble-guide'); \
                    const docLink = document.getElementById('bubble-documentation-link'); \
                    const report = document.getElementById('bubble-report'); \
                    const openBtn = document.getElementById('bubble-open-report'); \
                    if (!guide || !docLink || !report || !openBtn) return { ok: false }; \
                    const guideRect = guide.getBoundingClientRect(); \
                    const linkRect = docLink.getBoundingClientRect(); \
                    const reportRect = report.getBoundingClientRect(); \
                    const btnRect = openBtn.getBoundingClientRect(); \
                    const linkStyle = getComputedStyle(docLink); \
                    return { \
                        ok: true, \
                        hasExternalLinkClass: docLink.classList.contains('external-link'), \
                        hasBubbleLinkClass: docLink.classList.contains('bubble-link'), \
                        reportNotExternalLink: !openBtn.classList.contains('external-link'), \
                        underlined: linkStyle.textDecorationLine.includes('underline'), \
                        pointerCursor: linkStyle.cursor === 'pointer', \
                        linkBelowGuide: linkRect.top >= guideRect.bottom - 1, \
                        reportRowAligned: Math.abs(reportRect.top - btnRect.top) < 20 && btnRect.left > reportRect.left, \
                        nonEmptyLink: linkRect.width > 0 && linkRect.height > 0, \
                    }; \
                })()",
            )
            .expect("Audit Web link styling and geometry");

        for field in [
            "ok",
            "hasExternalLinkClass",
            "hasBubbleLinkClass",
            "reportNotExternalLink",
            "underlined",
            "pointerCursor",
            "linkBelowGuide",
            "reportRowAligned",
            "nonEmptyLink",
        ] {
            assert_eq!(
                audit.get(field).and_then(serde_json::Value::as_bool),
                Some(true),
                "Web Link audit field `{field}` failed: {audit}"
            );
        }
    });
}
