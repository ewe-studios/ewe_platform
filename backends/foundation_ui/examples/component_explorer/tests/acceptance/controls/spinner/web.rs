//! Run the shared `Spinner` acceptance scenarios against the live Web host.

use std::{
    future::{ready, Future},
    time::Duration,
};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    live_protocol::{Check, Input, LiveSpinnerPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::browser::{click, read, run_browser, wait_until_ready, POLL, TIMEOUT};

struct WebSpinner<'a> {
    page: &'a Page<'a>,
}

impl WebSpinner<'_> {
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

    fn is_interactive(&self, id: &str) -> bool {
        self.page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{id}'); \
                    if (!el) return false; \
                    return el.tagName === 'BUTTON' || el.hasAttribute('ewe:on:tap') || el.closest('button') !== null; \
                }})()"
            ))
            .ok()
            .and_then(|value| value.as_bool())
            .unwrap_or(false)
    }

    fn click_id(&self, id: &str) {
        self.scroll_into_view(id);
        let interactive = self.is_interactive(id);
        let before = self.frame_seq();
        self.page
            .locator(&format!("#{id}"))
            .click()
            .unwrap_or_else(|error| panic!("Click #{id}: {error}"));
        let wait_limit = if interactive {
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
        .unwrap_or_else(|error| panic!("Expected #{id} text {expected:?}: {error}"));
    }
}

impl LiveSpinnerPanel for WebSpinner<'_> {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Click(id) => self.click_id(id),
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
        click(page, "Spinner");
        read(page, "panel-title", "Spinner");
        let mut driver = WebSpinner { page };
        block_on_future_scoped(run_scenario(&mut driver, scenario));
    });
}

#[test]
fn initial_gallery_sections_render() {
    run_web_case(Scenario::InitialGallerySectionsRender);
}

#[test]
fn select_xsmall_and_small_sizes() {
    run_web_case(Scenario::SelectXSmallAndSmallSizes);
}

#[test]
fn select_large_and_restore_medium() {
    run_web_case(Scenario::SelectLargeAndRestoreMedium);
}

#[test]
fn theme_toggle_preserves_spinners() {
    run_web_case(Scenario::ThemeTogglePreservesSpinners);
}

#[test]
fn spinner_geometry_sizing_and_colors_hold_on_web() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        page.goto(address).unwrap();
        wait_until_ready(page);
        click(page, "Spinner");
        read(page, "panel-title", "Spinner");

        let driver = WebSpinner { page };
        for (choice_id, expected_px) in [
            ("spinner-size-xsmall", 12_u32),
            ("spinner-size-small", 14_u32),
            ("spinner-size-large", 24_u32),
            ("spinner-size-medium", 16_u32),
        ] {
            driver.click_id("spinner-size");
            driver.click_id(choice_id);

            let audit = page
                .eval(&format!(
                    "(() => {{ \
                        const adjustable = [ \
                            'spinner-default-0', 'spinner-color-0', 'spinner-color-1', \
                            'spinner-icon-0', 'spinner-icon-1', \
                            'spinner-easing-0', 'spinner-easing-1', 'spinner-easing-2' \
                        ]; \
                        const sizeOk = adjustable.every(id => {{ \
                            const el = document.getElementById(id); \
                            if (!el) return false; \
                            const cs = getComputedStyle(el); \
                            const w = parseFloat(cs.width) || 0; \
                            const h = parseFloat(cs.height) || 0; \
                            return Math.abs(w - {expected_px}) <= 1 && Math.abs(h - {expected_px}) <= 1; \
                        }}); \
                        const custom = document.getElementById('spinner-custom-0'); \
                        const customStyle = custom ? getComputedStyle(custom) : null; \
                        const customOk = Boolean(customStyle && Math.abs(parseFloat(customStyle.width) - 64) <= 1 && Math.abs(parseFloat(customStyle.height) - 64) <= 1); \
                        const blue = document.getElementById('spinner-color-0'); \
                        const green = document.getElementById('spinner-color-1'); \
                        const cyan = document.getElementById('spinner-icon-1'); \
                        const colorsOk = Boolean( \
                            blue?.classList.contains('kit-spinner-blue') && \
                            green?.classList.contains('kit-spinner-green') && \
                            cyan?.classList.contains('kit-spinner-cyan') \
                        ); \
                        const ringOk = adjustable.every(id => document.getElementById(id)?.classList.contains('spinner-ring')); \
                        return {{ sizeOk, customOk, colorsOk, ringOk }}; \
                    }})()"
                ))
                .expect("Audit Web spinner sizing, colors, and classes");

            for key in ["sizeOk", "customOk", "colorsOk", "ringOk"] {
                assert_eq!(
                    audit.get(key).and_then(serde_json::Value::as_bool),
                    Some(true),
                    "Web spinner check {key} failed for {choice_id}: {audit}"
                );
            }
        }
    });
}
