//! Run the shared `Textarea` acceptance scenarios against the live Web host.

use std::{
    future::{ready, Future},
    time::Duration,
};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    live_protocol::{Check, Input, LiveTextareaPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::browser::{
    assert_no_browser_errors, assert_rendered_control, click, open_component_route, read,
    run_browser, wait_until_ready, POLL, TIMEOUT,
};

struct WebTextarea<'a> {
    page: &'a Page<'a>,
}

impl WebTextarea<'_> {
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

    fn verify_text_contains(&self, id: &str, needle: &str) {
        self.wait_for_element(id);
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("#{id} text contains {needle:?}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&format!(
                        "(document.getElementById('{id}')?.textContent ?? '').trim()"
                    ))
                    .map(|value| {
                        value
                            .as_str()
                            .is_some_and(|text| text.contains(needle))
                            .then_some(())
                    })
            },
        ))
        .unwrap_or_else(|error| panic!("Expected #{id} text containing {needle:?}: {error}"));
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

    fn verify_draft_starts_with(&self, id: &str, prefix: &str) {
        self.wait_for_element(id);
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("#{id} value starts with {prefix:?}"),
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
                    .map(|value| {
                        value
                            .as_str()
                            .is_some_and(|draft| draft.starts_with(prefix))
                            .then_some(())
                    })
            },
        ))
        .unwrap_or_else(|error| panic!("Expected #{id} value starting with {prefix:?}: {error}"));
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

impl LiveTextareaPanel for WebTextarea<'_> {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Tap(id) => self.click_id(id),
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
            Check::TextContains(id, needle) => self.verify_text_contains(id, needle),
            Check::Draft(id, expected) => self.verify_draft(id, expected),
            Check::DraftStartsWith(id, prefix) => self.verify_draft_starts_with(id, prefix),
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
        click(page, "Textarea");
        read(page, "panel-title", "Textarea");
        let mut driver = WebTextarea { page };
        block_on_future_scoped(run_scenario(&mut driver, scenario));
        assert_no_browser_errors(page, &format!("textarea-web-{scenario:?}"));
    });
}

#[test]
fn initial_sections_and_headings_render() {
    run_web_case(Scenario::InitialSectionsAndHeadingsRender);
}

#[test]
fn insert_replace_and_size_menu_work() {
    run_web_case(Scenario::InsertReplaceAndSizeMenuWork);
}

#[test]
fn composer_and_notes_typing_work() {
    run_web_case(Scenario::ComposerAndNotesTypingWork);
}

#[test]
fn tokens_workflow_save_restore_send_readonly_disabled() {
    run_web_case(Scenario::TokensWorkflowSaveRestoreSendReadonlyDisabled);
}

#[test]
fn theme_toggle_preserves_textarea_sections() {
    run_web_case(Scenario::ThemeTogglePreservesTextareaSections);
}

#[test]
fn direct_textarea_route_renders_controls_with_real_visibility() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        open_component_route(page, address, "textarea", "Textarea");
        assert_rendered_control(page, "#textarea-size");
        assert_rendered_control(page, "#textarea-notes-frame");
        assert_rendered_control(page, "#textarea-notes");
        assert_rendered_control(page, "#textarea-notes-insert");
        assert_rendered_control(page, "#textarea-notes-replace");
        assert_rendered_control(page, "#textarea-no-wrap");
        assert_rendered_control(page, "#textarea-auto-grow");
        assert_rendered_control(page, "#textarea-spell-check");
        assert_rendered_control(page, "#textarea-chat");
        assert_rendered_control(page, "#textarea-composer");
        assert_rendered_control(page, "#textarea-tokens");
        assert_rendered_control(page, "#textarea-tokens-send");
        assert_no_browser_errors(page, "textarea-web-direct-route");
    });
}
