//! Run the shared `GroupBox` acceptance scenarios against the live Web host.

use std::{
    future::{ready, Future},
    time::Duration,
};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    live_protocol::{Check, Input, LiveGroupBoxPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::browser::{
    assert_rendered_control, click, open_component_route, read, run_browser, wait_until_ready,
    POLL, TIMEOUT,
};

struct WebGroupBox<'a> {
    page: &'a Page<'a>,
}

impl WebGroupBox<'_> {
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
                            return r.width > 0 && r.height > 0 \
                                && style.display !== 'none' \
                                && style.visibility === 'visible' \
                                && parseFloat(style.opacity || '1') > 0 \
                                && !el.hidden; \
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

    fn verify_checked(&self, id: &str, expected: bool) {
        self.scroll_into_view(id);
        let script = format!(
            "(() => {{ \
                const el = document.getElementById('{id}'); \
                if (!el) return null; \
                if (el.tagName === 'INPUT') {{ \
                    return Boolean(el.checked); \
                }} \
                const input = el.querySelector('input[type=\"checkbox\"], input[type=\"radio\"]'); \
                if (input) {{ \
                    return Boolean(input.checked); \
                }} \
                if (el.hasAttribute('aria-checked')) {{ \
                    return el.getAttribute('aria-checked') === 'true'; \
                }} \
                if (el.hasAttribute('aria-pressed')) {{ \
                    return el.getAttribute('aria-pressed') === 'true'; \
                }} \
                return el.dataset.checked === 'true'; \
            }})()"
        );
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("#{id} checked == {expected}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&script)
                    .map(|value| (value.as_bool() == Some(expected)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected #{id} checked={expected}: {error}"));
    }
}

impl LiveGroupBoxPanel for WebGroupBox<'_> {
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
            Check::Checked(id, expected) => self.verify_checked(id, expected),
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
        click(page, "GroupBox");
        read(page, "panel-title", "GroupBox");
        let mut driver = WebGroupBox { page };
        block_on_future_scoped(run_scenario(&mut driver, scenario));
    });
}

#[test]
fn all_sections_and_initial_states_render() {
    run_web_case(Scenario::AllSectionsAndInitialStatesRender);
}

#[test]
fn default_checkboxes_and_save_preserve_independent_state() {
    run_web_case(Scenario::DefaultCheckboxesAndSavePreserveIndependentState);
}

#[test]
fn filled_and_without_title_switches_operate_independently() {
    run_web_case(Scenario::FilledAndWithoutTitleSwitchesOperateIndependently);
}

#[test]
fn outlined_appearance_radios_switch_exclusively() {
    run_web_case(Scenario::OutlinedAppearanceRadiosSwitchExclusively);
}

#[test]
fn theme_toggle_preserves_group_box_sections() {
    run_web_case(Scenario::ThemeTogglePreservesGroupBoxSections);
}

#[test]
fn group_box_direct_route_renders_controls_and_geometry() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        open_component_route(page, address, "group-box", "GroupBox");

        for selector in [
            "#group-box-email-all",
            "#group-box-email-product",
            "#group-box-email-account",
            "#group-box-save-preferences",
            "#group-box-filled-private-profile",
            "#group-box-filled-private-contributions",
            "#group-box-save-contributions",
            "#group-box-appearance-light",
            "#group-box-appearance-dark",
            "#group-box-appearance-system",
            "#group-box-without-title-private-profile",
        ] {
            assert_rendered_control(page, selector);
        }

        let geometry = page
            .eval(
                "(() => { \
                    const untitled = document.getElementById('group-box-without-title')?.getBoundingClientRect(); \
                    const untitledContent = document.getElementById('group-box-without-title-content')?.getBoundingClientRect(); \
                    const customTitle = document.getElementById('group-box-custom-title')?.getBoundingClientRect(); \
                    const customContent = document.getElementById('group-box-custom-content')?.getBoundingClientRect(); \
                    return Boolean( \
                        untitled && untitledContent && customTitle && customContent \
                        && Math.abs(untitled.top - untitledContent.top) <= 2.0 \
                        && customTitle.top < customContent.top \
                        && customContent.height > 20.0 \
                    ); \
                })()",
            )
            .ok()
            .and_then(|value| value.as_bool())
            .unwrap_or(false);
        assert!(
            geometry,
            "GroupBox direct route must preserve without-title alignment and custom-style geometry"
        );
    });
}
