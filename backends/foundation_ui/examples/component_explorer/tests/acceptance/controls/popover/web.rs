//! Run the shared `Popover` acceptance scenarios against the live Web host.

use std::future::{ready, Future};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    live_protocol::{Check, Input, LivePopoverPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::browser::{
    assert_rendered_control, click, read, run_browser, wait_until_ready, POLL, TIMEOUT,
};

struct WebPopover<'a> {
    page: &'a Page<'a>,
}

impl WebPopover<'_> {
    fn frame_seq(&self) -> u64 {
        self.page
            .eval("window.__primalFrames?.seq ?? 0")
            .ok()
            .and_then(|value| value.as_u64())
            .unwrap_or(0)
    }

    fn wait_for_frame_after(&self, before: u64) {
        let _ = block_on_future_scoped(self.page.wait_for_observation(
            &format!("frame seq > {before}"),
            TIMEOUT,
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
        self.wait_for_frame_after(before);
        self.settle();
    }

    fn secondary_click_id(&self, id: &str) {
        self.scroll_into_view(id);
        let before = self.frame_seq();
        let _ = self.page.eval(&format!(
            "(() => {{ \
                const el = document.getElementById('{id}'); \
                if (!el) return false; \
                const r = el.getBoundingClientRect(); \
                el.dispatchEvent(new MouseEvent('contextmenu', {{ \
                    bubbles: true, \
                    cancelable: true, \
                    button: 2, \
                    clientX: r.left + r.width / 2, \
                    clientY: r.top + r.height / 2 \
                }})); \
                return true; \
            }})()"
        ));
        self.wait_for_frame_after(before);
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
                            if (!el || el.closest('[hidden], [inert]')) return false; \
                            const r = el.getBoundingClientRect(); \
                            return r.width > 0 && r.height > 0; \
                        }})()"
                    ))
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected visible #{id}: {error}"));
    }

    fn verify_present(&self, id: &str, expected: bool) {
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("#{id} present == {expected}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&format!(
                        "(document.getElementById('{id}') !== null) === {expected}"
                    ))
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected #{id} present={expected}: {error}"));
    }
}

impl LivePopoverPanel for WebPopover<'_> {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Observe => {}
            Input::Tap(id) => self.click_id(id),
            Input::SecondaryClick(id) => self.secondary_click_id(id),
            Input::Type(id, text) => {
                self.scroll_into_view(id);
                let before = self.frame_seq();
                let _ = self.page.eval(&format!(
                    "(() => {{ \
                        const el = document.getElementById('{id}'); \
                        if (el && 'value' in el) el.value = ''; \
                    }})()"
                ));
                self.page
                    .locator(&format!("#{id}"))
                    .fill(text)
                    .unwrap_or_else(|error| panic!("Fill #{id} with {text:?}: {error}"));
                let _ = self
                    .page
                    .eval(&format!("document.getElementById('{id}')?.blur()"));
                if id == "popover-search" {
                    self.wait_for_frame_after(before);
                }
                self.settle();
            }
            Input::ToggleArrow => self.click_id("popover-arrow"),
            Input::DismissOutside => {
                self.scroll_into_view("panel-title");
                let before = self.frame_seq();
                self.page
                    .locator("#panel-title")
                    .click()
                    .unwrap_or_else(|error| {
                        panic!("Click outside popover on #panel-title: {error}")
                    });
                self.wait_for_frame_after(before);
                self.settle();
            }
            Input::DismissEscape => {
                let before = self.frame_seq();
                self.page
                    .locator("body")
                    .press("Escape")
                    .unwrap_or_else(|error| panic!("Press Escape on body: {error}"));
                self.wait_for_frame_after(before);
                self.settle();
            }
            Input::WaitAsyncLoaded => {
                block_on_future_scoped(self.page.wait_for_observation(
                    "async popover submenu loaded",
                    TIMEOUT,
                    POLL,
                    || {
                        self.page
                            .eval("document.getElementById('popover-loaded-1') !== null")
                            .map(|value| (value.as_bool() == Some(true)).then_some(()))
                    },
                ))
                .unwrap_or_else(|error| panic!("Expected async submenu loaded: {error}"));
                self.settle();
            }
            Input::ToggleTheme => self.click_id("catalog-theme"),
        }
        ready(())
    }

    #[allow(clippy::too_many_lines)]
    fn verify(&mut self, check: Check) -> impl Future<Output = ()> {
        match check {
            Check::Title(expected) => read(self.page, "panel-title", expected),
            Check::Description(expected) => {
                self.scroll_into_view("panel-description");
                read(self.page, "panel-description", expected);
            }
            Check::ElementVisible(id) => self.verify_visible(id),
            Check::ElementPresent(id, expected) => self.verify_present(id, expected),
            Check::TextEquals(id, expected) => self.verify_text_equals(id, expected),
            Check::TextContains(id, expected) => self.verify_text_contains(id, expected),
            Check::InputValue(id, expected) => self.verify_input_value(id, expected),
            Check::ArrowChecked(expected) => self.verify_arrow_checked(expected),
            Check::ResultEquals(expected) => {
                self.scroll_into_view("popover-result");
                read(self.page, "popover-result", expected);
            }
            Check::IsDark(expected) => self.verify_is_dark(expected),
        }
        ready(())
    }
}

impl WebPopover<'_> {
    fn verify_text_equals(&self, id: &str, expected: &str) {
        self.scroll_into_view(id);
        if id == "popover-arrow" {
            let expected_json = serde_json::to_string(expected).unwrap();
            block_on_future_scoped(self.page.wait_for_observation(
                &format!("#popover-arrow label == {expected:?}"),
                TIMEOUT,
                POLL,
                || {
                    self.page
                        .eval(&format!(
                            "(() => {{ \
                                const el = document.getElementById('popover-arrow'); \
                                if (!el) return false; \
                                const label = el.parentElement?.querySelector('.ewe-checkbox-label')?.textContent \
                                    || el.getAttribute('aria-label') \
                                    || el.textContent \
                                    || ''; \
                                return label.trim() === {expected_json}; \
                            }})()"
                        ))
                        .map(|value| (value.as_bool() == Some(true)).then_some(()))
                },
            ))
            .unwrap_or_else(|error| {
                panic!("Expected #popover-arrow label == {expected:?}: {error}")
            });
        } else {
            read(self.page, id, expected);
        }
    }

    fn verify_text_contains(&self, id: &str, expected: &str) {
        self.scroll_into_view(id);
        let expected_json = serde_json::to_string(expected).unwrap();
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("#{id} contains {expected:?}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&format!(
                        "(document.getElementById('{id}')?.textContent || '').includes({expected_json})"
                    ))
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected #{id} to contain {expected:?}: {error}"));
    }

    fn verify_input_value(&self, id: &str, expected: &str) {
        self.scroll_into_view(id);
        let expected_json = serde_json::to_string(expected).unwrap();
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("#{id} value == {expected:?}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&format!(
                        "document.getElementById('{id}')?.value === {expected_json}"
                    ))
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected #{id} value == {expected:?}: {error}"));
    }

    fn verify_arrow_checked(&self, expected: bool) {
        self.scroll_into_view("popover-arrow");
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("#popover-arrow checked == {expected}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&format!(
                        "(() => {{ \
                            const el = document.getElementById('popover-arrow'); \
                            if (!el) return false; \
                            const checked = typeof el.checked === 'boolean' \
                                ? el.checked \
                                : el.getAttribute('aria-checked') === 'true'; \
                            return checked === {expected}; \
                        }})()"
                    ))
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected #popover-arrow checked == {expected}: {error}"));
    }

    fn verify_is_dark(&self, expected: bool) {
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

fn run_web_case(scenario: Scenario) {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        page.goto(address).unwrap();
        wait_until_ready(page);
        click(page, "Popover");
        read(page, "panel-title", "Popover");
        let mut driver = WebPopover { page };
        block_on_future_scoped(run_scenario(&mut driver, scenario));
    });
}

#[test]
fn all_cards_and_variants_render() {
    run_web_case(Scenario::AllCardsAndVariants);
}

#[test]
fn default_and_dismiss_work() {
    run_web_case(Scenario::DefaultAndDismiss);
}

#[test]
fn form_and_list_work() {
    run_web_case(Scenario::FormAndList);
}

#[test]
fn context_style_boundary_and_async_work() {
    run_web_case(Scenario::ContextStyleBoundaryAndAsync);
}

#[test]
fn anchors_and_arrows_work() {
    run_web_case(Scenario::AnchorsAndArrows);
}

#[test]
fn theme_toggle_switches_appearance_and_restores() {
    run_web_case(Scenario::ThemeToggle);
}

#[test]
#[allow(clippy::too_many_lines)]
fn trigger_buttons_are_centered_and_async_menu_uses_single_rich_popup() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        page.goto(&format!("{address}/components/popover")).unwrap();
        wait_until_ready(page);
        read(page, "panel-title", "Popover");

        let driver = WebPopover { page };
        driver.wait_for_element("popover-form");
        let before = driver.frame_seq();
        page.locator("body").press("Escape").unwrap();
        driver.wait_for_frame_after(before);
        driver.settle();
        driver.verify_present("popover-form", false);

        // Verify centered Popover trigger buttons align horizontally within their section frames.
        for (frame_id, button_id) in [
            ("popover-frame-form", "popover-edit"),
            ("popover-frame-list", "popover-list"),
            ("popover-frame-right", "popover-right"),
            ("popover-frame-style", "popover-style"),
            ("popover-frame-async", "popover-async"),
        ] {
            assert_rendered_control(page, &format!("#{button_id}"));
            let delta = page
                .eval(&format!(
                    "(() => {{ \
                        const frame = document.getElementById('{frame_id}'); \
                        const btn = document.getElementById('{button_id}'); \
                        if (!frame || !btn) return 9999; \
                        const fr = frame.getBoundingClientRect(); \
                        const br = btn.getBoundingClientRect(); \
                        const frameCenter = fr.left + fr.width / 2; \
                        const btnCenter = br.left + br.width / 2; \
                        return Math.abs(btnCenter - frameCenter); \
                    }})()"
                ))
                .unwrap()
                .as_f64()
                .unwrap_or(9999.0);
            assert!(
                delta <= 4.0,
                "Expected #{button_id} to be horizontally centered in #{frame_id} (|dx| = {delta:.1}px)"
            );
        }

        // Open Async Menu and verify a single rich Menu popup with no stray wrapper box.
        driver.click_id("popover-async");
        for selector in [
            "#popover-form",
            "#popover-async-menu",
            "#popover-copy",
            "#popover-submenu",
        ] {
            assert_rendered_control(page, selector);
        }

        let report = page
            .eval(
                "(() => { \
                    const form = document.getElementById('popover-form'); \
                    const menu = document.getElementById('popover-async-menu'); \
                    const copy = document.getElementById('popover-copy'); \
                    const sub = document.getElementById('popover-submenu'); \
                    const arrow = document.getElementById('popover-submenu-arrow'); \
                    if (!form || !menu || !copy || !sub) return { ok: false, reason: 'missing elements' }; \
                    const fr = form.getBoundingClientRect(); \
                    const mr = menu.getBoundingClientRect(); \
                    const cr = copy.getBoundingClientRect(); \
                    const sr = sub.getBoundingClientRect(); \
                    const nestedPopovers = form.querySelectorAll('.popover, .menu-entries').length; \
                    return { \
                        ok: true, \
                        isMenuPopup: form.classList.contains('menu-entries') \
                            && form.classList.contains('kit-menu-popup') \
                            && form.classList.contains('popup-dropdown') \
                            && !form.classList.contains('picker-popover'), \
                        nestedPopovers, \
                        copyRich: copy.classList.contains('menu-item') && copy.classList.contains('kit-menu-row'), \
                        subRich: sub.classList.contains('menu-item') && sub.classList.contains('menu-submenu'), \
                        hasArrow: Boolean(arrow && arrow.getBoundingClientRect().width > 0), \
                        formWidth: fr.width, \
                        menuInsideForm: mr.top >= fr.top - 1 && mr.bottom <= fr.bottom + 1 && mr.left >= fr.left - 1 && mr.right <= fr.right + 1, \
                        rowsInsideForm: cr.top >= fr.top - 1 && sr.bottom <= fr.bottom + 1 \
                    }; \
                })()",
            )
            .unwrap();
        assert_eq!(report["ok"].as_bool(), Some(true), "Report: {report}");
        assert_eq!(
            report["isMenuPopup"].as_bool(),
            Some(true),
            "Async Menu popup must use Menu popup classes: {report}"
        );
        assert_eq!(
            report["nestedPopovers"].as_u64(),
            Some(0),
            "Async Menu popup must not nest a second popover: {report}"
        );
        assert_eq!(
            report["copyRich"].as_bool(),
            Some(true),
            "Copy item must render as a rich menu row: {report}"
        );
        assert_eq!(
            report["subRich"].as_bool(),
            Some(true),
            "Async Submenu item must render as a rich submenu row: {report}"
        );
        assert_eq!(
            report["hasArrow"].as_bool(),
            Some(true),
            "Async Submenu item must render its chevron icon: {report}"
        );
        let form_width = report["formWidth"].as_f64().unwrap_or(0.0);
        assert!(
            (140.0..=260.0).contains(&form_width),
            "Async Menu popup width should match menu token width (got {form_width:.1}px): {report}"
        );
        assert_eq!(
            report["menuInsideForm"].as_bool(),
            Some(true),
            "Menu entries must sit inside #popover-form without floating out: {report}"
        );
        assert_eq!(
            report["rowsInsideForm"].as_bool(),
            Some(true),
            "Menu rows must sit inside #popover-form bounds: {report}"
        );
    });
}
