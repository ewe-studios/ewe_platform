//! Run the shared `InputGroup` acceptance scenarios against the live Web host.

use std::{
    future::{ready, Future},
    time::Duration,
};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    live_protocol::{Check, Input, LiveInputGroupPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::browser::{
    assert_no_browser_errors, assert_rendered_control, click, open_component_route, read,
    run_browser, wait_until_ready, POLL, TIMEOUT,
};

struct WebInputGroup<'a> {
    page: &'a Page<'a>,
}

impl WebInputGroup<'_> {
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

    fn try_click_disabled(&self, id: &str) {
        self.scroll_into_view(id);
        let _ = self.page.locator(&format!("#{id}")).click();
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

    fn replace_text(&self, id: &str, text: &str, submit: bool) {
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
        if submit {
            let before_submit = self.frame_seq();
            locator
                .press("Enter")
                .unwrap_or_else(|error| panic!("Press Enter on #{id}: {error}"));
            self.wait_for_frame_after(before_submit, TIMEOUT);
        } else {
            self.wait_for_frame_after(before, TIMEOUT);
        }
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
                            if (!el) return false; \
                            const disabled = Boolean( \
                                el.disabled \
                                || el.getAttribute('aria-disabled') === 'true' \
                                || el.getAttribute('enabled') === 'false' \
                            ); \
                            return (!disabled) === {expected}; \
                        }})()"
                    ))
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected #{id} enabled={expected}: {error}"));
    }
}

impl LiveInputGroupPanel for WebInputGroup<'_> {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Tap(id) => self.click_id(id),
            Input::TryTapDisabled(id) => self.try_click_disabled(id),
            Input::TypeText(id, text) => self.replace_text(id, text, false),
            Input::SubmitText(id, text) => self.replace_text(id, text, true),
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
            Check::Disabled(id) => self.verify_enabled(id, false),
            Check::Enabled(id) => self.verify_enabled(id, true),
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
        click(page, "InputGroup");
        read(page, "panel-title", "InputGroup");
        let mut driver = WebInputGroup { page };
        block_on_future_scoped(run_scenario(&mut driver, scenario));
        assert_no_browser_errors(page, &format!("input-group-web-{scenario:?}"));
    });
}

#[test]
fn initial_sections_and_default_search_render() {
    run_web_case(Scenario::InitialSectionsAndDefaultSearchRender);
}

#[test]
fn text_addons_and_buttons_work() {
    run_web_case(Scenario::TextAddonsAndButtonsWork);
}

#[test]
fn dropdown_menus_and_popover_work() {
    run_web_case(Scenario::DropdownMenusAndPopoverWork);
}

#[test]
fn actions_shortcut_validation_and_disabled_states() {
    run_web_case(Scenario::ActionsShortcutValidationAndDisabledStates);
}

#[test]
fn composers_form_and_chat_work() {
    run_web_case(Scenario::ComposersFormAndChatWork);
}

#[test]
fn theme_toggle_preserves_input_group_sections() {
    run_web_case(Scenario::ThemeTogglePreservesInputGroupSections);
}

#[test]
fn direct_input_group_route_renders_controls_and_sizes_on_web() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        open_component_route(page, address, "input-group", "InputGroup");
        assert_rendered_control(page, "#input-group-default-frame");
        assert_rendered_control(page, "#input-group-default-search");
        assert_rendered_control(page, "#input-group-alignment-frame");
        assert_rendered_control(page, "#input-group-icons-frame");
        assert_rendered_control(page, "#input-group-text-frame");
        assert_rendered_control(page, "#input-group-buttons-frame");
        assert_rendered_control(page, "#input-group-sizes-frame");

        let read_height = |id: &str| {
            page.locator(&format!("#{id}"))
                .scroll_into_view()
                .unwrap_or_else(|error| panic!("Scroll #{id} into view: {error}"));
            page.eval(&format!(
                "document.getElementById('{id}')?.getBoundingClientRect().height ?? 0"
            ))
            .expect("Read InputGroup height")
            .as_f64()
            .unwrap_or(0.0)
        };
        let xs = read_height("input-group-size-xs-group");
        let sm = read_height("input-group-size-sm-group");
        let md = read_height("input-group-size-md-group");
        let lg = read_height("input-group-size-lg-group");
        assert!(
            xs > 0.0 && xs < sm && sm < md && md < lg,
            "InputGroup sizes must scale strictly (xs={xs}, sm={sm}, md={md}, lg={lg})"
        );
        assert_no_browser_errors(page, "input-group-web-direct-route");
    });
}
