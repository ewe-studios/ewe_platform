//! Run the shared `Separator` acceptance scenarios against the live Web host.

use std::{
    future::{ready, Future},
    time::Duration,
};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    live_protocol::{Check, Input, LiveSeparatorPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::browser::{
    assert_rendered_control, click, open_component_route, read, run_browser, wait_until_ready,
    POLL, TIMEOUT,
};

struct WebSeparator<'a> {
    page: &'a Page<'a>,
}

impl WebSeparator<'_> {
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
    }
}

impl LiveSeparatorPanel for WebSeparator<'_> {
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
        click(page, "Separator");
        read(page, "panel-title", "Separator");
        let mut driver = WebSeparator { page };
        block_on_future_scoped(run_scenario(&mut driver, scenario));
    });
}

#[test]
fn initial_horizontal_vertical_and_context_sections_render() {
    run_web_case(Scenario::InitialHorizontalVerticalAndContextSectionsRender);
}

#[test]
fn separator_rules_and_context_links_remain_non_interactive() {
    run_web_case(Scenario::SeparatorRulesAndContextLinksRemainNonInteractive);
}

#[test]
fn theme_toggle_preserves_separator_sections() {
    run_web_case(Scenario::ThemeTogglePreservesSeparatorSections);
}

#[test]
fn separator_geometry_orientation_and_dashed_classes_hold_on_web() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        page.goto(address).unwrap();
        wait_until_ready(page);
        click(page, "Separator");
        read(page, "panel-title", "Separator");

        let audit = page
            .eval(
                "(() => { \
                    const rect = (id) => document.getElementById(id)?.getBoundingClientRect() ?? null; \
                    const has = (id, cls) => document.getElementById(id)?.classList.contains(cls) ?? false; \
                    const hs = rect('separator-h-solid'); \
                    const hl = rect('separator-h-label'); \
                    const hd = rect('separator-h-dashed'); \
                    const hdl = rect('separator-h-dashed-label'); \
                    const vs = rect('separator-v-solid'); \
                    const vl = rect('separator-v-label'); \
                    const vd = rect('separator-v-dashed'); \
                    const vdl = rect('separator-v-dashed-label'); \
                    const docs = rect('separator-context-docs'); \
                    const v1 = rect('separator-context-v1'); \
                    const gh = rect('separator-context-github'); \
                    const v2 = rect('separator-context-v2'); \
                    const src = rect('separator-context-source'); \
                    return { \
                        horizontalStacked: Boolean(hs && hl && hd && hdl && hs.top < hl.top && hl.top < hd.top && hd.top < hdl.top), \
                        horizontalWide: Boolean(hs && hd && hs.width >= 400 && hd.width >= 400), \
                        verticalOrdered: Boolean(vs && vl && vd && vdl && vs.left < vl.left && vl.left < vd.left && vd.left < vdl.left), \
                        verticalTall: Boolean(vs && vd && Math.abs(vs.height - 100) <= 2 && Math.abs(vd.height - 100) <= 2), \
                        contextRowOrdered: Boolean(docs && v1 && gh && v2 && src && docs.right <= v1.left + 1 && v1.right <= gh.left + 1 && gh.right <= v2.left + 1 && v2.right <= src.left + 1), \
                        classesValid: has('separator-h-solid', 'separator-horizontal') \
                            && has('separator-h-solid', 'separator-solid') \
                            && has('separator-h-dashed', 'separator-dashed') \
                            && has('separator-v-solid', 'separator-vertical') \
                            && has('separator-v-dashed', 'separator-dashed'), \
                    }; \
                })()",
            )
            .expect("Audit Web separator geometry and orientation classes");

        for key in [
            "horizontalStacked",
            "horizontalWide",
            "verticalOrdered",
            "verticalTall",
            "contextRowOrdered",
            "classesValid",
        ] {
            assert_eq!(
                audit.get(key).and_then(serde_json::Value::as_bool),
                Some(true),
                "Web separator check {key} failed: {audit}"
            );
        }
    });
}

#[test]
fn direct_separator_route_renders_controls() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        open_component_route(page, address, "separator", "Separator");
        let driver = WebSeparator { page };
        driver.wait_for_element("separator-horizontal-frame");
        assert_rendered_control(page, "#separator-horizontal-frame");
        assert_rendered_control(page, "#separator-h-solid");
        assert_rendered_control(page, "#separator-vertical-frame");
        assert_rendered_control(page, "#separator-context-frame");
    });
}
