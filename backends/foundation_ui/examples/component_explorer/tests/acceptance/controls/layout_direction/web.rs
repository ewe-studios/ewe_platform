//! Run the shared `LayoutDirection` acceptance scenarios against the live Web host.

use std::{
    future::{ready, Future},
    time::Duration,
};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    live_protocol::{Check, Input, LiveLayoutDirectionPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::browser::{
    assert_no_browser_errors, assert_rendered_control, click, open_component_route, read,
    run_browser, wait_until_ready, POLL, TIMEOUT,
};

struct WebLayoutDirection<'a> {
    page: &'a Page<'a>,
}

impl WebLayoutDirection<'_> {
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
                        || (el.tagName === 'INPUT' && !el.disabled) \
                        || el.hasAttribute('ewe:on:tap') \
                        || el.hasAttribute('ewe:on:change') \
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
        if self.is_interactive(id) {
            assert_rendered_control(self.page, &format!("#{id}"));
        }
    }

    fn horizontal_span(&self, id: &str) -> (f64, f64) {
        self.scroll_into_view(id);
        let value = self
            .page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{id}'); \
                    if (!el) return null; \
                    const r = el.getBoundingClientRect(); \
                    return [r.left, r.right]; \
                }})()"
            ))
            .unwrap_or_else(|error| panic!("Read bounds for #{id}: {error}"));
        let arr = value
            .as_array()
            .unwrap_or_else(|| panic!("Expected bounds array for #{id}, got {value:?}"));
        assert_eq!(arr.len(), 2, "Bounds array for #{id} must have 2 numbers");
        (
            arr[0].as_f64().expect("left"),
            arr[1].as_f64().expect("right"),
        )
    }

    fn attribute(&self, id: &str, name: &str) -> String {
        self.wait_for_element(id);
        self.page
            .eval(&format!(
                "document.getElementById('{id}')?.getAttribute('{name}') ?? ''"
            ))
            .unwrap_or_else(|error| panic!("Read {name} for #{id}: {error}"))
            .as_str()
            .unwrap_or_default()
            .to_owned()
    }
}

impl LiveLayoutDirectionPanel for WebLayoutDirection<'_> {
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
        click(page, "LayoutDirection");
        read(page, "panel-title", "Layout Direction");
        let mut driver = WebLayoutDirection { page };
        block_on_future_scoped(run_scenario(&mut driver, scenario));
        assert_no_browser_errors(page, &format!("layout_direction::{scenario:?}"));
    });
}

#[test]
fn initial_direction_and_arabic_form_render() {
    run_web_case(Scenario::InitialDirectionAndArabicFormRender);
}

#[test]
fn toggle_direction_to_rtl_and_back_to_ltr() {
    run_web_case(Scenario::ToggleDirectionToRtlAndBackToLtr);
}

#[test]
fn arabic_form_controls_work_across_direction_toggle() {
    run_web_case(Scenario::ArabicFormControlsWorkAcrossDirectionToggle);
}

#[test]
fn theme_toggle_preserves_layout_direction() {
    run_web_case(Scenario::ThemeTogglePreservesLayoutDirection);
}

#[test]
fn direct_layout_direction_route_renders_controls_and_mirrors_layout() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        open_component_route(page, address, "layout-direction", "Layout Direction");
        for selector in [
            "#layout-direction-direction-frame",
            "#layout-direction-form-frame",
            "#layout-direction-flip",
            "#layout-direction-tab-account",
            "#layout-direction-tab-profile",
            "#layout-direction-tab-settings",
            "#layout-direction-name",
            "#layout-direction-search",
            "#layout-direction-notifications",
            "#layout-direction-volume",
            "#layout-direction-remember",
            "#layout-direction-save",
            "#layout-direction-cancel",
            "#layout-direction-next",
        ] {
            assert_rendered_control(page, selector);
        }

        let driver = WebLayoutDirection { page };
        assert_eq!(driver.attribute("layout-direction-form-root", "dir"), "ltr");
        assert_eq!(driver.attribute("layout-direction-form-root", "lang"), "ar");

        let ltr_save = driver.horizontal_span("layout-direction-save");
        let ltr_cancel = driver.horizontal_span("layout-direction-cancel");
        let ltr_account = driver.horizontal_span("layout-direction-tab-account");
        let ltr_settings = driver.horizontal_span("layout-direction-tab-settings");
        assert!(
            ltr_save.1 < ltr_cancel.0,
            "LTR Save must sit left of Cancel"
        );
        assert!(
            ltr_account.1 < ltr_settings.0,
            "LTR Account tab must sit left of Settings tab"
        );

        driver.click_id("layout-direction-flip");
        driver.verify_text("layout-direction-status", "Right to left");
        driver.verify_text("layout-direction-flip", "Switch to Left to Right");
        assert_eq!(driver.attribute("layout-direction-form-root", "dir"), "rtl");

        let rtl_status = driver.horizontal_span("layout-direction-status");
        let rtl_flip = driver.horizontal_span("layout-direction-flip");
        let rtl_save = driver.horizontal_span("layout-direction-save");
        let rtl_cancel = driver.horizontal_span("layout-direction-cancel");
        let rtl_account = driver.horizontal_span("layout-direction-tab-account");
        let rtl_settings = driver.horizontal_span("layout-direction-tab-settings");
        assert!(
            rtl_flip.1 < rtl_status.0,
            "RTL flip button must sit left of status label"
        );
        assert!(
            rtl_cancel.1 < rtl_save.0,
            "RTL Cancel must sit left of Save"
        );
        assert!(
            rtl_settings.1 < rtl_account.0,
            "RTL Settings tab must sit left of Account tab"
        );

        driver.click_id("layout-direction-flip");
        driver.verify_text("layout-direction-status", "Left to right");
        assert_eq!(driver.attribute("layout-direction-form-root", "dir"), "ltr");
        assert_no_browser_errors(page, "layout_direction::direct_route");
    });
}
