//! Run the shared `Toolbar` acceptance scenarios against the live Web host.

use std::{
    future::{ready, Future},
    time::Duration,
};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    live_protocol::{Check, Input, LiveToolbarPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::browser::{
    assert_no_browser_errors, assert_rendered_control, click, open_component_route, read,
    run_browser, wait_until_ready, POLL, TIMEOUT,
};

struct WebToolbar<'a> {
    page: &'a Page<'a>,
}

impl WebToolbar<'_> {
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

    fn current_value_len(&self, id: &str) -> usize {
        self.page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{id}'); \
                    if (!el) return 0; \
                    const target = (el.tagName === 'INPUT' || el.tagName === 'TEXTAREA') ? el : el.querySelector('input, textarea'); \
                    return target && typeof target.value === 'string' ? target.value.length : 0; \
                }})()"
            ))
            .ok()
            .and_then(|value| value.as_u64())
            .and_then(|len| usize::try_from(len).ok())
            .unwrap_or(0)
    }

    fn replace_text(&self, id: &str, text: &str) {
        self.scroll_into_view(id);
        let locator = self.page.locator(&format!("#{id}"));
        locator
            .click()
            .unwrap_or_else(|error| panic!("Focus #{id} before typing: {error}"));
        let existing_len = self.current_value_len(id);
        let before = self.frame_seq();
        if existing_len > 0 {
            locator
                .press("End")
                .unwrap_or_else(|error| panic!("Press End on #{id}: {error}"));
            for _ in 0..existing_len {
                locator
                    .press("Backspace")
                    .unwrap_or_else(|error| panic!("Press Backspace on #{id}: {error}"));
            }
        }
        if !text.is_empty() {
            locator
                .fill(text)
                .unwrap_or_else(|error| panic!("Type {text:?} into #{id}: {error}"));
        }
        self.wait_for_frame_after(before, TIMEOUT);
        self.settle();
    }

    fn press_key(&self, id: &str, key: &str) {
        self.scroll_into_view(id);
        let before = self.frame_seq();
        self.page
            .locator(&format!("#{id}"))
            .press(key)
            .unwrap_or_else(|error| panic!("Press {key} on #{id}: {error}"));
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
                                && parseFloat(style.opacity || '1') > 0 \
                                && r.width > 0 && r.height > 0; \
                        }})()"
                    ))
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected visible #{id}: {error}"));
        assert_rendered_control(self.page, &format!("#{id}"));
    }

    fn assert_active_element(&self, expected_id: &str) {
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("activeElement == #{expected_id}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval("document.activeElement?.id ?? ''")
                    .map(|value| (value.as_str() == Some(expected_id)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| {
            let actual = self.page.eval("document.activeElement?.id ?? ''").ok();
            panic!("Expected activeElement #{expected_id}: {error} (actual={actual:?})");
        });
    }

    fn assert_horizontal_row_layout(&self, toolbar_id: &str, child_ids: &[&str]) {
        self.scroll_into_view(toolbar_id);
        let ids_json = serde_json::to_string(child_ids).expect("Serialize child IDs");
        let report = self
            .page
            .eval(&format!(
                "(() => {{ \
                    const bar = document.getElementById('{toolbar_id}'); \
                    if (!bar) return {{ ok: false, reason: 'missing toolbar' }}; \
                    const barRect = bar.getBoundingClientRect(); \
                    if (barRect.height <= 0 || barRect.height > 64) {{ \
                        return {{ ok: false, reason: 'unexpected single-row height ' + barRect.height }}; \
                    }} \
                    const ids = {ids_json}; \
                    let prevRight = -Infinity; \
                    let firstCenterY = null; \
                    for (const id of ids) {{ \
                        const el = document.getElementById(id); \
                        if (!el) return {{ ok: false, reason: 'missing child ' + id }}; \
                        const r = el.getBoundingClientRect(); \
                        if (r.width <= 0 || r.height <= 0) {{ \
                            return {{ ok: false, reason: 'zero bounds on ' + id }}; \
                        }} \
                        const centerY = r.top + r.height / 2; \
                        if (firstCenterY === null) firstCenterY = centerY; \
                        if (Math.abs(centerY - firstCenterY) > 10) {{ \
                            return {{ ok: false, reason: 'vertical misalignment on ' + id + ': ' + centerY + ' vs ' + firstCenterY }}; \
                        }} \
                        if (r.left < prevRight - 1) {{ \
                            return {{ ok: false, reason: 'not left-to-right on ' + id + ': left=' + r.left + ' prevRight=' + prevRight }}; \
                        }} \
                        prevRight = r.right; \
                    }} \
                    return {{ ok: true, height: barRect.height }}; \
                }})()"
            ))
            .unwrap_or_else(|error| panic!("Measure layout for #{toolbar_id}: {error}"));
        assert_eq!(
            report.get("ok").and_then(serde_json::Value::as_bool),
            Some(true),
            "Horizontal single-row layout check failed for #{toolbar_id}: {report}"
        );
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

    fn verify_draft(&self, id: &str, expected: &str) {
        self.wait_for_element(id);
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("#{id} value == {expected:?}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&format!(
                        "(() => {{ \
                            const el = document.getElementById('{id}'); \
                            if (!el) return null; \
                            const target = (el.tagName === 'INPUT' || el.tagName === 'TEXTAREA') ? el : el.querySelector('input, textarea'); \
                            return target && typeof target.value === 'string' ? target.value : null; \
                        }})()"
                    ))
                    .map(|value| (value.as_str() == Some(expected)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected #{id} value {expected:?}: {error}"));
    }

    fn verify_pressed(&self, id: &str, expected: bool) {
        self.wait_for_element(id);
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("#{id} pressed == {expected}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&format!(
                        "(() => {{ \
                            const el = document.getElementById('{id}'); \
                            if (!el) return null; \
                            const pressed = el.getAttribute('aria-pressed') === 'true' \
                                || el.getAttribute('aria-checked') === 'true' \
                                || el.getAttribute('checked') === 'true' \
                                || el.classList.contains('toolbar-toggle-pressed') \
                                || Boolean(el.checked); \
                            return pressed; \
                        }})()"
                    ))
                    .map(|value| (value.as_bool() == Some(expected)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected #{id} pressed={expected}: {error}"));
    }

    fn verify_enabled(&self, id: &str, expected: bool) {
        self.wait_for_element(id);
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("#{id} enabled == {expected}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&format!(
                        "(() => {{ \
                            const el = document.getElementById('{id}'); \
                            if (!el) return null; \
                            const ctrl = el.tagName === 'INPUT' || el.tagName === 'BUTTON' \
                                ? el \
                                : (el.querySelector('input, button') ?? el); \
                            const disabled = Boolean(ctrl.disabled) \
                                || ctrl.getAttribute('aria-disabled') === 'true' \
                                || ctrl.getAttribute('enabled') === 'false'; \
                            return !disabled; \
                        }})()"
                    ))
                    .map(|value| (value.as_bool() == Some(expected)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected #{id} enabled={expected}: {error}"));
    }
}

impl LiveToolbarPanel for WebToolbar<'_> {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Click(id) => self.click_id(id),
            Input::TypeText(id, text) => self.replace_text(id, text),
            Input::ToggleTheme => self.click_id("catalog-theme"),
        }
        ready(())
    }

    fn verify(&mut self, check: Check) -> impl Future<Output = ()> {
        match check {
            Check::Visible(id) => self.verify_visible(id),
            Check::Absent(id) => self.verify_absent(id),
            Check::Text(id, expected) => self.verify_text(id, expected),
            Check::Draft(id, expected) => self.verify_draft(id, expected),
            Check::Pressed(id, expected) => self.verify_pressed(id, expected),
            Check::Enabled(id, expected) => self.verify_enabled(id, expected),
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
        click(page, "Toolbar");
        read(page, "panel-title", "Toolbar");
        let mut driver = WebToolbar { page };
        block_on_future_scoped(run_scenario(&mut driver, scenario));
        assert_no_browser_errors(page, &format!("toolbar::{scenario:?}"));
    });
}

#[test]
fn initial_sections_and_defaults_render() {
    run_web_case(Scenario::InitialSectionsAndDefaultsRender);
}

#[test]
fn formatting_toggles_and_font_select_work() {
    run_web_case(Scenario::FormattingTogglesAndFontSelectWork);
}

#[test]
fn mixed_controls_search_market_and_order_status_work() {
    run_web_case(Scenario::MixedControlsSearchMarketAndOrderStatusWork);
}

#[test]
fn size_menu_and_disabled_toggle_work() {
    run_web_case(Scenario::SizeMenuAndDisabledToggleWork);
}

#[test]
fn theme_toggle_preserves_toolbar_state() {
    run_web_case(Scenario::ThemeTogglePreservesToolbarState);
}

#[test]
fn direct_toolbar_route_renders_controls_and_supports_keyboard_confirm() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        open_component_route(page, address, "toolbar", "Toolbar");
        assert_rendered_control(page, "#toolbar-size");
        assert_rendered_control(page, "#toolbar-new");
        assert_rendered_control(page, "#toolbar-save");
        assert_rendered_control(page, "#toolbar-undo");
        assert_rendered_control(page, "#toolbar-redo");
        assert_rendered_control(page, "#toolbar-bold");
        assert_rendered_control(page, "#toolbar-italic");
        assert_rendered_control(page, "#toolbar-underline");
        assert_rendered_control(page, "#toolbar-font-trigger");
        assert_rendered_control(page, "#toolbar-search");
        assert_rendered_control(page, "#toolbar-market-trigger");
        assert_rendered_control(page, "#toolbar-order-status-trigger");
        assert_rendered_control(page, "#toolbar-refresh");
        assert_rendered_control(page, "#toolbar-configure-columns");

        let driver = WebToolbar { page };
        driver.assert_horizontal_row_layout(
            "toolbar-default",
            &[
                "toolbar-group-document",
                "toolbar-group-history",
                "toolbar-group-formatting",
                "toolbar-font",
            ],
        );
        driver.assert_horizontal_row_layout(
            "toolbar-mixed",
            &[
                "toolbar-search-box",
                "toolbar-market",
                "toolbar-order-status",
                "toolbar-refresh",
                "toolbar-configure-columns",
            ],
        );

        // Verify WAI-ARIA roving focus across #toolbar-default via real CDP ArrowRight / ArrowLeft.
        driver.click_id("toolbar-new");
        driver.assert_active_element("toolbar-new");
        let default_order = [
            "toolbar-save",
            "toolbar-undo",
            "toolbar-redo",
            "toolbar-bold",
            "toolbar-italic",
            "toolbar-underline",
            "toolbar-font-trigger",
            "toolbar-new",
        ];
        let mut current = "toolbar-new";
        for next in default_order {
            page.locator(&format!("#{current}"))
                .press("ArrowRight")
                .unwrap_or_else(|error| panic!("Press ArrowRight on #{current}: {error}"));
            driver.assert_active_element(next);
            current = next;
        }
        page.locator("#toolbar-new")
            .press("ArrowLeft")
            .expect("Press ArrowLeft on #toolbar-new");
        driver.assert_active_element("toolbar-font-trigger");
        driver.verify_pressed("toolbar-bold", true);

        driver.click_id("toolbar-order-status-trigger");
        driver.verify_visible("toolbar-order-status-menu");
        driver.replace_text("toolbar-order-status-query", "fill");
        driver.verify_visible("toolbar-order-status-filled");
        driver.verify_absent("toolbar-order-status-open");
        driver.verify_absent("toolbar-order-status-in-progress");
        driver.verify_absent("toolbar-order-status-cancelled");
        driver.press_key("toolbar-order-status-query", "Enter");
        driver.verify_absent("toolbar-order-status-menu");
        driver.verify_text("toolbar-order-status-label", "Filled");
        assert_no_browser_errors(page, "toolbar::direct_route");
    });
}
