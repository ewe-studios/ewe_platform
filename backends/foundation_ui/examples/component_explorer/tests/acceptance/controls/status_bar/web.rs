//! Run the shared `StatusBar` acceptance scenarios against the live Web host.

use std::{
    future::{ready, Future},
    time::Duration,
};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    live_protocol::{Check, Input, LiveStatusBarPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::browser::{
    assert_no_browser_errors, assert_rendered_control, click, open_component_route, read,
    run_browser, wait_until_ready, POLL, TIMEOUT,
};

struct WebStatusBar<'a> {
    page: &'a Page<'a>,
}

impl WebStatusBar<'_> {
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
                        || el.closest('button:not(:disabled)') !== null; \
                }})()"
            ))
            .ok()
            .and_then(|value| value.as_bool())
            .unwrap_or(false)
    }

    fn dismiss_notice(&self) {
        self.wait_for_element("status-bar-notice");
        self.page
            .locator("#status-bar-notice")
            .hover()
            .unwrap_or_else(|error| panic!("Hover #status-bar-notice: {error}"));
        self.wait_for_element("status-bar-notice-close");
        block_on_future_scoped(self.page.wait_for_observation(
            "revealed #status-bar-notice-close",
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(
                        "(() => { \
                            const el = document.getElementById('status-bar-notice-close'); \
                            if (!el) return false; \
                            const cs = getComputedStyle(el); \
                            return parseFloat(cs.opacity) > 0.5 && cs.pointerEvents !== 'none'; \
                        })()",
                    )
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Wait for revealed #status-bar-notice-close: {error}"));
        let before = self.frame_seq();
        self.page
            .locator("#status-bar-notice-close")
            .click()
            .unwrap_or_else(|error| panic!("Click #status-bar-notice-close: {error}"));
        self.wait_for_frame_after(before, TIMEOUT);
        self.settle();
    }

    fn click_id(&self, id: &str) {
        if id == "status-bar-notice-close" {
            self.dismiss_notice();
            return;
        }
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
        .unwrap_or_else(|error| panic!("Expected #{id} text {expected:?}: {error}"));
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

    fn verify_two_ends(&self, bar_id: &str, start_id: &str, end_id: &str, label: &str) {
        let bar = self.horizontal_span(bar_id);
        let start = self.horizontal_span(start_id);
        let end = self.horizontal_span(end_id);
        assert!(start.0 <= bar.0 + 24.0, "{label} start must sit on left");
        assert!(end.1 >= bar.1 - 24.0, "{label} end must sit on right");
        assert!(start.1 < end.0, "{label} start and end must not overlap");
    }

    fn verify_three_slots(
        &self,
        bar_id: &str,
        start_id: &str,
        center_id: &str,
        end_id: &str,
        check_midpoint: bool,
        label: &str,
    ) {
        let bar = self.horizontal_span(bar_id);
        let start = self.horizontal_span(start_id);
        let center = self.horizontal_span(center_id);
        let end = self.horizontal_span(end_id);
        assert!(start.0 <= bar.0 + 24.0, "{label} start must sit on left");
        assert!(end.1 >= bar.1 - 24.0, "{label} end must sit on right");
        assert!(
            start.1 < center.0 && center.1 < end.0,
            "{label} center must sit between start and end"
        );
        if check_midpoint {
            let container_midpoint = f64::midpoint(bar.0, bar.1);
            let slot_midpoint = f64::midpoint(center.0, center.1);
            assert!(
                (slot_midpoint - container_midpoint).abs() <= 40.0,
                "{label} center must sit near horizontal midpoint"
            );
        }
    }

    fn verify_spatial_alignment(&self) {
        self.verify_two_ends(
            "status-bar-editor",
            "status-bar-editor-start",
            "status-bar-editor-end",
            "Editor",
        );
        self.verify_three_slots(
            "status-bar-app",
            "status-bar-connected",
            "status-bar-syncing",
            "status-bar-app-end",
            false,
            "Application",
        );

        let row_one = self.horizontal_span("status-bar-align-1");
        let row_one_center = self.horizontal_span("status-bar-align-1-center");
        assert!(
            row_one_center.0 <= row_one.0 + 24.0,
            "Row 1 lone center must start on left"
        );

        self.verify_two_ends(
            "status-bar-align-2",
            "status-bar-align-2-start",
            "status-bar-align-2-center",
            "Row 2",
        );
        self.verify_two_ends(
            "status-bar-align-3",
            "status-bar-align-3-center",
            "status-bar-align-3-end",
            "Row 3",
        );
        self.verify_three_slots(
            "status-bar-align-4",
            "status-bar-align-4-start",
            "status-bar-align-4-center",
            "status-bar-align-4-end",
            true,
            "Row 4",
        );
        self.verify_two_ends(
            "status-bar-align-5",
            "status-bar-align-5-start",
            "status-bar-align-5-end",
            "Row 5",
        );
    }
}

impl LiveStatusBarPanel for WebStatusBar<'_> {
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
        click(page, "StatusBar");
        read(page, "panel-title", "StatusBar");
        let mut driver = WebStatusBar { page };
        block_on_future_scoped(run_scenario(&mut driver, scenario));
        assert_no_browser_errors(page, &format!("status_bar::{scenario:?}"));
    });
}

#[test]
fn initial_gallery_sections_render() {
    run_web_case(Scenario::InitialGallerySectionsRender);
}

#[test]
fn command_clicks_show_and_dismiss_notices() {
    run_web_case(Scenario::CommandClicksShowAndDismissNotices);
}

#[test]
fn passive_items_remain_inactive() {
    run_web_case(Scenario::PassiveItemsRemainInactive);
}

#[test]
fn theme_toggle_preserves_status_bars() {
    run_web_case(Scenario::ThemeTogglePreservesStatusBars);
}

#[test]
fn direct_status_bar_route_renders_controls_and_commands() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        open_component_route(page, address, "status-bar", "StatusBar");
        for selector in [
            "#status-bar-editor",
            "#status-bar-app",
            "#status-bar-align-1",
            "#status-bar-align-2",
            "#status-bar-align-3",
            "#status-bar-align-4",
            "#status-bar-align-5",
            "#status-bar-branch",
            "#status-bar-position",
            "#status-bar-encoding",
            "#status-bar-language",
            "#status-bar-notifications",
        ] {
            assert_rendered_control(page, selector);
        }

        let driver = WebStatusBar { page };
        driver.verify_spatial_alignment();
        driver.verify_absent("status-bar-notice-title");
        driver.click_id("status-bar-branch");
        driver.verify_text("status-bar-notice-title", "Switch branch");
        assert_rendered_control(page, "#status-bar-notice");
        assert_rendered_control(page, "#status-bar-notice-title");
        driver.click_id("status-bar-notifications");
        driver.verify_text("status-bar-notice-title", "3 notifications");
        page.locator("#status-bar-notice")
            .hover()
            .expect("Hover #status-bar-notice to reveal close button");
        driver.verify_visible("status-bar-notice-close");
        assert_rendered_control(page, "#status-bar-notice-close");
        driver.click_id("status-bar-notice-close");
        driver.verify_absent("status-bar-notice-title");
        assert_no_browser_errors(page, "status_bar::direct_route");
    });
}
