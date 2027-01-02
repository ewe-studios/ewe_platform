//! Run the shared `Marker` acceptance scenarios against the live Web host.

use std::{
    future::{ready, Future},
    time::Duration,
};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    live_protocol::{Check, Input, LiveMarkerPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::browser::{
    assert_no_browser_errors, assert_rendered_control, click, open_component_route, read,
    run_browser, wait_until_ready, POLL, TIMEOUT,
};

struct WebMarker<'a> {
    page: &'a Page<'a>,
}

impl WebMarker<'_> {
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
        let wait_limit = if id == "catalog-theme" {
            TIMEOUT
        } else {
            Duration::from_millis(200)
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

    fn verify_text(&self, id: &str, expected: &str) {
        self.verify_visible(id);
        read(self.page, id, expected);
    }

    fn verify_theme_dark(&self, expected: bool) {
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

impl LiveMarkerPanel for WebMarker<'_> {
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
            Check::ThemeDark(expected) => self.verify_theme_dark(expected),
        }
        ready(())
    }
}

fn open_marker_via_catalog(page: &Page<'_>, address: &str) {
    page.goto(address).unwrap();
    wait_until_ready(page);
    click(page, "Marker");
    read(page, "panel-title", "Marker");
    assert_rendered_control(page, "#marker-retry-send");
}

fn run_web_case(scenario: Scenario) {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        open_marker_via_catalog(page, address);
        let mut driver = WebMarker { page };
        block_on_future_scoped(run_scenario(&mut driver, scenario));
        assert_no_browser_errors(page, "marker web acceptance");
    });
}

#[test]
fn web_marker_variants_and_alignment() {
    run_web_case(Scenario::VariantsAndAlignment);
}

#[test]
fn web_marker_status_and_icons() {
    run_web_case(Scenario::StatusAndIcons);
}

#[test]
fn web_marker_loading_and_shimmer_settings() {
    run_web_case(Scenario::LoadingAndShimmerSettings);
}

#[test]
fn web_marker_separator_border_links_custom_and_theme() {
    run_web_case(Scenario::SeparatorBorderLinksCustomAndTheme);
}

#[test]
fn web_marker_direct_route_deep_link() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        open_component_route(page, address, "marker", "Marker");
        assert_rendered_control(page, "#marker-retry-send");
        let mut driver = WebMarker { page };
        block_on_future_scoped(run_scenario(&mut driver, Scenario::VariantsAndAlignment));
        assert_rendered_control(page, "#marker-open-draft");
        assert_rendered_control(page, "#marker-documentation-link");
        assert_no_browser_errors(page, "marker direct route");
    });
}
