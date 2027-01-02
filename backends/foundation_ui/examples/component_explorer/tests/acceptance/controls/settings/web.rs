//! Run the shared `Settings` acceptance scenarios against the live Web host.

use std::{
    future::{ready, Future},
    time::Duration,
};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    live_protocol::{Check, Input, LiveSettingsPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::browser::{
    assert_no_browser_errors, assert_rendered_control, click, open_component_route, read,
    run_browser, wait_until_ready, POLL, TIMEOUT,
};

struct WebSettings<'a> {
    page: &'a Page<'a>,
}

impl WebSettings<'_> {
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

impl LiveSettingsPanel for WebSettings<'_> {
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
        click(page, "Settings");
        read(page, "panel-title", "Settings");
        let mut driver = WebSettings { page };
        block_on_future_scoped(run_scenario(&mut driver, scenario));
        assert_no_browser_errors(page, &format!("settings::{scenario:?}"));
    });
}

#[test]
fn initial_gallery_sections_render() {
    run_web_case(Scenario::InitialGallerySectionsRender);
}

#[test]
fn navigation_search_and_reveal_flow() {
    run_web_case(Scenario::NavigationSearchAndRevealFlow);
}

#[test]
fn density_change_and_reset_all() {
    run_web_case(Scenario::DensityChangeAndResetAll);
}

#[test]
fn theme_toggle_preserves_settings_sections() {
    run_web_case(Scenario::ThemeTogglePreservesSettingsSections);
}

#[test]
fn direct_settings_route_renders_controls_search_and_locking() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        open_component_route(page, address, "settings", "Settings");
        for selector in [
            "#settings-toolbar",
            "#settings-open-general-font",
            "#settings-reveal-line-height",
            "#settings-reveal-auto-update",
            "#settings-search-update",
            "#settings-search",
            "#settings-nav-general",
            "#settings-nav-software-update",
            "#settings-nav-about",
            "#settings-dark-mode",
            "#settings-auto-switch-theme",
            "#settings-resettable",
            "#settings-font-size",
            "#settings-line-height",
            "#settings-disable-settings",
            "#settings-density-comfortable",
            "#settings-density-compact",
            "#settings-cli-path",
        ] {
            assert_rendered_control(page, selector);
        }

        let driver = WebSettings { page };

        // Lock settings and verify font size input becomes disabled, then unlock.
        driver.click_id("settings-disable-settings");
        block_on_future_scoped(page.wait_for_observation(
            "settings-font-size disabled",
            TIMEOUT,
            POLL,
            || {
                page.eval("document.getElementById('settings-font-size')?.disabled === true")
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .expect("Expected settings-font-size to be disabled when locked");
        driver.click_id("settings-disable-settings");
        block_on_future_scoped(page.wait_for_observation(
            "settings-font-size re-enabled",
            TIMEOUT,
            POLL,
            || {
                page.eval("document.getElementById('settings-font-size')?.disabled === false")
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .expect("Expected settings-font-size to re-enable when unlocked");

        // Quick search button keeps Settings panel open and shows Software Update.
        driver.click_id("settings-search-update");
        read(page, "panel-title", "Settings");
        driver.verify_text("settings-page-title", "Software Update");
        driver.verify_visible("settings-row-updates-auto-update");

        assert_no_browser_errors(page, "settings::direct_route");
    });
}
