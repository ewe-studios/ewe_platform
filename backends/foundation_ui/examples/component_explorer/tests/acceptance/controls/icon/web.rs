//! Run the shared `Icon` acceptance scenarios against the live Web host.

use std::{
    future::{ready, Future},
    time::Duration,
};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    live_protocol::{Check, Input, LiveIconPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::browser::{
    assert_rendered_control, click, open_component_route, read, run_browser, wait_until_ready,
    POLL, TIMEOUT,
};

struct WebIcon<'a> {
    page: &'a Page<'a>,
}

impl WebIcon<'_> {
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
                            return el === null || el.hidden; \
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

impl LiveIconPanel for WebIcon<'_> {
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
        click(page, "Icon");
        read(page, "panel-title", "Icon");
        let mut driver = WebIcon { page };
        block_on_future_scoped(run_scenario(&mut driver, scenario));
    });
}

#[test]
fn initial_six_sections_and_icon_slots_render() {
    run_web_case(Scenario::InitialSixSectionsAndIconSlotsRender);
}

#[test]
fn search_button_and_actions_menu_update_report() {
    run_web_case(Scenario::SearchButtonAndActionsMenuUpdateReport);
}

#[test]
fn compact_icon_buttons_and_custom_counter_preserve_report() {
    run_web_case(Scenario::CompactIconButtonsAndCustomCounterPreserveReport);
}

#[test]
fn theme_toggle_preserves_icon_sections() {
    run_web_case(Scenario::ThemeTogglePreservesIconSections);
}

#[test]
fn icon_sizes_colors_and_inline_drawings_hold_on_web() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        page.goto(address).unwrap();
        wait_until_ready(page);
        click(page, "Icon");
        read(page, "panel-title", "Icon");

        let audit = page
            .eval(
                "(() => { \
                    const rect = (id) => document.getElementById(id)?.getBoundingClientRect() ?? null; \
                    const small = rect('icon-svg-small'); \
                    const large = rect('icon-svg-large'); \
                    const cloneArrow = rect('icon-clone-arrow'); \
                    const entityArrow = rect('icon-entity-arrow'); \
                    const counter = rect('icon-custom-counter'); \
                    const maxEl = document.getElementById('icon-color-maximize'); \
                    const minEl = document.getElementById('icon-color-minimize'); \
                    const maxColor = maxEl ? getComputedStyle(maxEl).color : ''; \
                    const minColor = minEl ? getComputedStyle(minEl).color : ''; \
                    const setIds = [ \
                        'icon-set-info', 'icon-set-map', 'icon-set-bot', \
                        'icon-set-github', 'icon-set-calendar', 'icon-set-globe', 'icon-set-heart' \
                    ]; \
                    const setRects = setIds.map(rect); \
                    const setOrdered = setRects.every((r, idx) => r && r.width > 0 && r.height > 0 && (idx === 0 || r.left > setRects[idx - 1].left)); \
                    return { \
                        smallSized: Boolean(small && Math.abs(small.width - 14) <= 2 && Math.abs(small.height - 14) <= 2), \
                        largeSized: Boolean(large && Math.abs(large.width - 24) <= 2 && Math.abs(large.height - 24) <= 2), \
                        arrowsSized: Boolean(cloneArrow && entityArrow && Math.abs(cloneArrow.width - 24) <= 2 && Math.abs(entityArrow.width - 24) <= 2), \
                        counterSized: Boolean(counter && Math.abs(counter.width - 20) <= 2 && Math.abs(counter.height - 20) <= 2), \
                        colorsDistinct: maxColor !== '' && minColor !== '' && maxColor !== minColor, \
                        setOrdered, \
                    }; \
                })()",
            )
            .expect("Audit Web icon geometry and semantic colors");

        for key in [
            "smallSized",
            "largeSized",
            "arrowsSized",
            "counterSized",
            "colorsDistinct",
            "setOrdered",
        ] {
            assert_eq!(
                audit.get(key).and_then(serde_json::Value::as_bool),
                Some(true),
                "Web icon check {key} failed: {audit}"
            );
        }
    });
}

#[test]
fn direct_icon_route_renders_controls() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        open_component_route(page, address, "icon", "Icon");
        let driver = WebIcon { page };
        driver.wait_for_element("icon-svg-frame");
        assert_rendered_control(page, "#icon-svg-frame");
        assert_rendered_control(page, "#icon-svg-small");
        assert_rendered_control(page, "#icon-search");
        assert_rendered_control(page, "#icon-set-frame");
    });
}
