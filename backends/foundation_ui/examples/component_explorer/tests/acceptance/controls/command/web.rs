//! Run the shared `Command` acceptance scenarios against the live Web host.

use std::{
    future::{ready, Future},
    time::Duration,
};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    live_protocol::{Check, Input, LiveCommandPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::browser::{
    assert_no_browser_errors, assert_rendered_control, click, open_component_route, read,
    run_browser, wait_until_ready, POLL, TIMEOUT,
};

struct WebCommand<'a> {
    page: &'a Page<'a>,
}

impl WebCommand<'_> {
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
        self.wait_for_frame_after(before, TIMEOUT);
        self.settle();
    }

    fn type_into(&self, id: &str, value: &str) {
        self.scroll_into_view(id);
        let selector = format!("#{id}");
        let locator = self.page.locator(&selector);
        locator
            .click()
            .unwrap_or_else(|error| panic!("Focus #{id}: {error}"));
        let before = self.frame_seq();
        locator
            .fill(value)
            .unwrap_or_else(|error| panic!("Fill #{id} with {value:?}: {error}"));
        self.wait_for_frame_after(before, TIMEOUT);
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
                            const style = getComputedStyle(el); \
                            const r = el.getBoundingClientRect(); \
                            return !el.hidden \
                                && style.display !== 'none' \
                                && style.visibility === 'visible' \
                                && parseFloat(style.opacity) > 0 \
                                && r.width > 0 && r.height > 0; \
                        }})()"
                    ))
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected visible #{id}: {error}"));
        assert_rendered_control(self.page, &format!("#{id}"));
    }

    fn verify_absent(&self, id: &str) {
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("absent #{id}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&format!(
                        "(() => {{ \
                            const el = document.getElementById('{id}'); \
                            if (!el) return true; \
                            const r = el.getBoundingClientRect(); \
                            return el.hidden || (r.width === 0 && r.height === 0); \
                        }})()"
                    ))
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
        .unwrap_or_else(|error| {
            let observed = self
                .page
                .eval(&format!(
                    "(document.getElementById('{id}')?.textContent ?? '').trim()"
                ))
                .ok();
            panic!("Expected #{id} text {expected:?} (observed {observed:?}): {error}");
        });
        let visible = self
            .page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{id}'); \
                    if (!el) return false; \
                    const cs = getComputedStyle(el); \
                    const r = el.getBoundingClientRect(); \
                    return !el.hidden && cs.display !== 'none' && cs.visibility === 'visible' \
                        && parseFloat(cs.opacity || '1') > 0 && r.width > 0 && r.height > 0; \
                }})()"
            ))
            .ok()
            .and_then(|value| value.as_bool())
            .unwrap_or(false);
        assert!(visible, "Expected #{id} text to be rendered and visible");
    }
}

impl LiveCommandPanel for WebCommand<'_> {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Click(id) => self.click_id(id),
            Input::Type(id, text) => self.type_into(id, text),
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
        click(page, "Command");
        read(page, "panel-title", "Command");
        let mut driver = WebCommand { page };
        block_on_future_scoped(run_scenario(&mut driver, scenario));
        assert_no_browser_errors(page, &format!("command::{scenario:?}"));
    });
}

#[test]
fn initial_gallery_sections_render() {
    run_web_case(Scenario::InitialGallerySectionsRender);
}

#[test]
fn inline_search_filter_and_confirm() {
    run_web_case(Scenario::InlineSearchFilterAndConfirm);
}

#[test]
fn dialog_palette_open_filter_and_confirm() {
    run_web_case(Scenario::DialogPaletteOpenFilterAndConfirm);
}

#[test]
fn theme_toggle_preserves_command_palettes() {
    run_web_case(Scenario::ThemeTogglePreservesCommandPalettes);
}

#[test]
fn direct_command_route_renders_controls_dialog_and_async_stock_search() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        open_component_route(page, address, "command", "Command");
        for selector in [
            "#command-inline-palette",
            "#command-inline-query",
            "#command-dialog-trigger",
            "#command-quick-palette",
            "#command-scrollable-palette",
            "#command-variable-palette",
            "#command-stock-trigger",
        ] {
            assert_rendered_control(page, selector);
        }

        let driver = WebCommand { page };
        driver.click_id("command-quick-row-1");
        driver.verify_text("command-last-confirmed", "section 0, row 1");

        // Open dialog palette and dismiss it with Escape.
        driver.click_id("command-dialog-trigger");
        driver.verify_visible("command-dialog-modal");
        let before = driver.frame_seq();
        page.locator("#command-dialog-query")
            .press("Escape")
            .expect("Press Escape on command-dialog-query");
        driver.wait_for_frame_after(before, TIMEOUT);
        driver.settle();
        driver.verify_absent("command-dialog-modal");

        // Open stock search panel, verify popular quotes render, and confirm TSLA.US.
        driver.click_id("command-stock-trigger");
        driver.verify_visible("command-stock-modal");
        driver.verify_text("command-stock-row-0-symbol", "AAPL.US");
        driver.verify_text("command-stock-row-2-symbol", "TSLA.US");
        driver.click_id("command-stock-row-2");
        driver.verify_absent("command-stock-modal");
        driver.verify_text("command-last-confirmed", "TSLA.US");

        assert_no_browser_errors(page, "command::direct_route");
    });
}
