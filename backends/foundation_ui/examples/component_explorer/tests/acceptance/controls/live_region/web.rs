//! Run the shared `LiveRegion` acceptance scenarios against the live Web host.

use std::{
    future::{ready, Future},
    time::Duration,
};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    live_protocol::{Check, Input, LiveLiveRegionPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::browser::{
    assert_no_browser_errors, assert_rendered_control, click, open_component_route, read,
    run_browser, wait_until_ready, POLL, TIMEOUT,
};

struct WebLiveRegion<'a> {
    page: &'a Page<'a>,
}

impl WebLiveRegion<'_> {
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
                    return (el.tagName === 'BUTTON' && !el.disabled) \
                        || el.hasAttribute('ewe:on:tap') \
                        || el.closest('button:not(:disabled)') !== null; \
                }})()"
            ))
            .ok()
            .and_then(|value| value.as_bool())
            .unwrap_or(false)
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

    fn press_enter(&self) {
        let before = self.frame_seq();
        self.page
            .locator(":focus")
            .press("Enter")
            .expect("Press Enter on focused LiveRegion trigger");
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
        if !expected.is_empty() && self.is_interactive(id) {
            assert_rendered_control(self.page, &format!("#{id}"));
        }
    }

    fn has_class(&self, id: &str, class_name: &str) -> bool {
        self.page
            .eval(&format!(
                "document.getElementById('{id}')?.classList.contains('{class_name}') ?? false"
            ))
            .ok()
            .and_then(|value| value.as_bool())
            .unwrap_or(false)
    }

    fn active_element_id(&self) -> String {
        self.page
            .eval("document.activeElement?.id ?? ''")
            .ok()
            .and_then(|value| value.as_str().map(str::to_owned))
            .unwrap_or_default()
    }
}

impl LiveLiveRegionPanel for WebLiveRegion<'_> {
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
        click(page, "LiveRegion");
        read(page, "panel-title", "LiveRegion");
        let mut driver = WebLiveRegion { page };
        block_on_future_scoped(run_scenario(&mut driver, scenario));
        assert_no_browser_errors(page, &format!("live_region::{scenario:?}"));
    });
}

#[test]
fn initial_polite_and_assertive_sections_render() {
    run_web_case(Scenario::InitialPoliteAndAssertiveSectionsRender);
}

#[test]
fn polite_save_increments_announcement_count() {
    run_web_case(Scenario::PoliteSaveIncrementsAnnouncementCount);
}

#[test]
fn assertive_failure_announces_and_clears_silently_on_save() {
    run_web_case(Scenario::AssertiveFailureAnnouncesAndClearsSilentlyOnSave);
}

#[test]
fn theme_toggle_preserves_live_regions() {
    run_web_case(Scenario::ThemeTogglePreservesLiveRegions);
}

#[test]
fn direct_live_region_route_renders_controls_and_preserves_focus() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        open_component_route(page, address, "live-region", "LiveRegion");
        for selector in [
            "#live-region-polite-frame",
            "#live-region-assertive-frame",
            "#live-region-save",
            "#live-region-fail",
            "#live-region-save-status",
        ] {
            assert_rendered_control(page, selector);
        }

        let driver = WebLiveRegion { page };
        assert!(
            driver.has_class("live-region-save-status", "live-region-polite"),
            "Polite status must carry live-region-polite"
        );
        assert!(
            driver.has_class("live-region-error-status", "live-region-assertive"),
            "Assertive status must carry live-region-assertive"
        );
        driver.verify_text("live-region-save-status", "Not saved");
        driver.verify_text("live-region-error-status", "");

        driver.click_id("live-region-save");
        driver.verify_text("live-region-save-status", "Saved 1 time");
        assert_eq!(
            driver.active_element_id(),
            "live-region-save",
            "Focus must remain on Save button after polite update"
        );

        driver.press_enter();
        driver.verify_text("live-region-save-status", "Saved 2 times");
        assert_eq!(
            driver.active_element_id(),
            "live-region-save",
            "Keyboard activation must keep focus on Save button"
        );

        driver.click_id("live-region-fail");
        driver.verify_text("live-region-error-status", "Could not save: disk full");
        driver.verify_text("live-region-save-status", "Saved 2 times");
        assert_rendered_control(page, "#live-region-error-status");
        assert_eq!(
            driver.active_element_id(),
            "live-region-fail",
            "Focus must remain on Fail Save button after assertive update"
        );

        driver.click_id("live-region-save");
        driver.verify_text("live-region-save-status", "Saved 3 times");
        driver.verify_text("live-region-error-status", "");
        assert_no_browser_errors(page, "live_region::direct_route");
    });
}
