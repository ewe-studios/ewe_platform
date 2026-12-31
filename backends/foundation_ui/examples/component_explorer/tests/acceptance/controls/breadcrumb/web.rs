//! Run the shared `Breadcrumb` acceptance scenarios against the live Web host.

use std::{
    future::{ready, Future},
    time::Duration,
};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    live_protocol::{Check, Input, LiveBreadcrumbPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::browser::{click, read, run_browser, wait_until_ready, POLL, TIMEOUT};

struct WebBreadcrumb<'a> {
    page: &'a Page<'a>,
}

impl WebBreadcrumb<'_> {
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

impl LiveBreadcrumbPanel for WebBreadcrumb<'_> {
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
        click(page, "Breadcrumb");
        read(page, "panel-title", "Breadcrumb");
        let mut driver = WebBreadcrumb { page };
        block_on_future_scoped(run_scenario(&mut driver, scenario));
    });
}

#[test]
fn initial_default_and_interactive_paths_render() {
    run_web_case(Scenario::InitialDefaultAndInteractivePaths);
}

#[test]
fn interactive_levels_update_selection_report() {
    run_web_case(Scenario::InteractiveLevelsUpdateSelectionReport);
}

#[test]
fn plain_locations_keep_selection_unchanged() {
    run_web_case(Scenario::PlainLocationsKeepSelectionUnchanged);
}

#[test]
fn theme_toggle_preserves_breadcrumb_state() {
    run_web_case(Scenario::ThemeTogglePreservesBreadcrumbState);
}

#[test]
fn chevrons_contrast_and_horizontal_order_hold_on_web() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        page.goto(address).unwrap();
        wait_until_ready(page);
        click(page, "Breadcrumb");
        read(page, "panel-title", "Breadcrumb");

        let audit = page
            .eval(
                "(() => { \
                    const defaultIds = ['breadcrumb-default-home', 'breadcrumb-default-separator-0', 'breadcrumb-default-documents', 'breadcrumb-default-separator-1', 'breadcrumb-default-projects']; \
                    const interactiveIds = ['breadcrumb-home', 'breadcrumb-interactive-separator-0', 'breadcrumb-documents', 'breadcrumb-interactive-separator-1', 'breadcrumb-projects', 'breadcrumb-interactive-separator-2', 'breadcrumb-current']; \
                    const ordered = (ids) => { \
                        const rects = ids.map(id => document.getElementById(id)?.getBoundingClientRect()); \
                        if (rects.some(r => !r || r.width <= 0 || r.height <= 0)) return false; \
                        for (let i = 1; i < rects.length; i++) { \
                            if (rects[i].left <= rects[i - 1].left) return false; \
                        } \
                        return true; \
                    }; \
                    const homeColor = getComputedStyle(document.getElementById('breadcrumb-default-home')).color; \
                    const projectsColor = getComputedStyle(document.getElementById('breadcrumb-default-projects')).color; \
                    const docsColor = getComputedStyle(document.getElementById('breadcrumb-documents')).color; \
                    const currentColor = getComputedStyle(document.getElementById('breadcrumb-current')).color; \
                    const sep0 = document.getElementById('breadcrumb-default-separator-0'); \
                    const sepSrc = sep0?.getAttribute('src') ?? sep0?.getAttribute('source') ?? ''; \
                    return { \
                        defaultOrdered: ordered(defaultIds), \
                        interactiveOrdered: ordered(interactiveIds), \
                        defaultDistinct: homeColor !== projectsColor, \
                        interactiveDistinct: docsColor !== currentColor, \
                        hasRightChevron: sepSrc.includes('chevron-right.svg'), \
                    }; \
                })()",
            )
            .expect("Audit Web breadcrumb layout and contrast");

        assert_eq!(
            audit
                .get("defaultOrdered")
                .and_then(serde_json::Value::as_bool),
            Some(true),
            "Default breadcrumb items must lay out left-to-right: {audit}"
        );
        assert_eq!(
            audit
                .get("interactiveOrdered")
                .and_then(serde_json::Value::as_bool),
            Some(true),
            "Interactive breadcrumb items must lay out left-to-right: {audit}"
        );
        assert_eq!(
            audit
                .get("defaultDistinct")
                .and_then(serde_json::Value::as_bool),
            Some(true),
            "Default final breadcrumb level must have distinct contrast: {audit}"
        );
        assert_eq!(
            audit
                .get("interactiveDistinct")
                .and_then(serde_json::Value::as_bool),
            Some(true),
            "Interactive final breadcrumb level must have distinct contrast: {audit}"
        );
        assert_eq!(
            audit
                .get("hasRightChevron")
                .and_then(serde_json::Value::as_bool),
            Some(true),
            "Breadcrumb separator must render chevron-right.svg in LTR: {audit}"
        );
    });
}
