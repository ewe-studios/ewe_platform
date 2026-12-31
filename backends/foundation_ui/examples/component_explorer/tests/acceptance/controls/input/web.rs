//! Run the shared `Input` acceptance scenarios against the live Web host.

use std::{
    future::{ready, Future},
    time::Duration,
};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    live_protocol::{Check, Input, LiveInputPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::browser::{click, read, run_browser, wait_until_ready, POLL, TIMEOUT};

const SIZE_IDS: [&str; 4] = [
    "input-story-size-xsmall",
    "input-story-size-small",
    "input-story-size-medium",
    "input-story-size-large",
];

struct WebInput<'a> {
    page: &'a Page<'a>,
}

impl WebInput<'_> {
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
        let _ = self.page.eval(&format!(
            "document.getElementById('{id}')?.scrollIntoView({{ block: 'center', inline: 'nearest', behavior: 'instant' }})"
        ));
        let _ = block_on_future_scoped(self.page.wait_for_observation(
            &format!("element #{id} inside viewport"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&format!(
                        "(() => {{ \
                            const el = document.getElementById('{id}'); \
                            if (!el) return false; \
                            if (el.classList.contains('kit-textarea-hidden-trigger')) return true; \
                            const r = el.getBoundingClientRect(); \
                            return r.top >= 0 && r.bottom <= window.innerHeight; \
                        }})()"
                    ))
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ));
    }

    fn click_id(&self, id: &str) {
        self.scroll_into_view(id);
        let before = self.frame_seq();
        let is_hidden_trigger = self
            .page
            .eval(&format!(
                "document.getElementById('{id}')?.classList.contains('kit-textarea-hidden-trigger') ?? false"
            ))
            .ok()
            .and_then(|value| value.as_bool())
            .unwrap_or(false);
        if is_hidden_trigger {
            self.page
                .eval(&format!("document.getElementById('{id}')?.click()"))
                .unwrap_or_else(|error| panic!("Trigger hidden #{id}: {error}"));
        } else {
            let locator = self.page.locator(&format!("#{id}"));
            locator
                .click()
                .unwrap_or_else(|error| panic!("Click #{id}: {error}"));
        }
        self.wait_for_frame_after(before);
        self.settle();
    }

    fn fill_id(&self, id: &str, text: &str) {
        self.scroll_into_view(id);
        let _ = self.page.eval(&format!(
            "(() => {{ \
                const el = document.getElementById('{id}'); \
                const target = el && (el.tagName === 'INPUT' || el.tagName === 'TEXTAREA' ? el : el.querySelector('input, textarea')); \
                if (target && 'value' in target) target.value = ''; \
            }})()"
        ));
        let locator = self.page.locator(&format!("#{id}"));
        locator
            .fill(text)
            .unwrap_or_else(|error| panic!("Fill #{id} with {text:?}: {error}"));
        let _ = self.page.eval(&format!(
            "(() => {{ \
                const el = document.getElementById('{id}'); \
                const target = el && (el.tagName === 'INPUT' || el.tagName === 'TEXTAREA' ? el : el.querySelector('input, textarea')); \
                if (target) target.blur(); \
            }})()"
        ));
        self.settle();
    }

    fn submit_id(&self, id: &str, text: &str) {
        let before_fill = self.frame_seq();
        self.fill_id(id, text);
        // Wait for any change-driven panel update to finish before pressing Enter.
        let _ = block_on_future_scoped(self.page.wait_for_observation(
            &format!("fill frame seq > {before_fill}"),
            Duration::from_millis(1_500),
            POLL,
            || Ok((self.frame_seq() > before_fill).then_some(())),
        ));
        self.settle();
        self.scroll_into_view(id);
        let _ = self.page.eval(&format!(
            "(() => {{ \
                const el = document.getElementById('{id}'); \
                const target = el && (el.tagName === 'INPUT' || el.tagName === 'TEXTAREA' ? el : el.querySelector('input, textarea')); \
                if (target) target.focus(); \
            }})()"
        ));
        let before_submit = self.frame_seq();
        let locator = self.page.locator(&format!("#{id}"));
        locator
            .press("Enter")
            .unwrap_or_else(|error| panic!("Press Enter on #{id}: {error}"));
        self.wait_for_frame_after(before_submit);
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
                            return r.width > 0 && r.height > 0; \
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
        .unwrap_or_else(|error| panic!("Expected #{id} absent: {error}"));
    }

    fn verify_checkable_menu(&self, menu_id: &str, item_ids: &[&str], expected: &[(&str, bool)]) {
        let ids_json = serde_json::to_string(item_ids).unwrap();
        let expected_json = serde_json::to_string(expected).unwrap();
        let script = format!(
            r"(() => {{
                if (!document.getElementById('{menu_id}')) return false;
                const ids = {ids_json};
                const expected = {expected_json};
                if (ids.length !== expected.length) return false;
                for (let i = 0; i < ids.length; i++) {{
                    const el = document.getElementById(ids[i]);
                    if (!el) return false;
                    const text = el.textContent.replace('✓', '').trim();
                    const checked = el.getAttribute('aria-pressed') === 'true'
                        || el.getAttribute('aria-checked') === 'true'
                        || el.dataset.checked === 'true';
                    if (text !== expected[i][0] || checked !== expected[i][1]) return false;
                }}
                return true;
            }})()"
        );
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("{menu_id} entries {expected:?}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&script)
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected {menu_id} {expected:?}: {error}"));
    }
}

impl LiveInputPanel for WebInput<'_> {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Observe => {}
            Input::OpenSizes => self.click_id("input-story-size"),
            Input::ChooseSize(size) => self.click_id(size.id()),
            Input::Tap(id) => self.click_id(id),
            Input::TypeText(id, text) => self.fill_id(id, text),
            Input::SubmitText(id, text) => self.submit_id(id, text),
            Input::ToggleTheme => self.click_id("catalog-theme"),
        }
        ready(())
    }

    #[allow(clippy::too_many_lines)]
    fn verify(&mut self, check: Check) -> impl Future<Output = ()> {
        match check {
            Check::Title(expected) => read(self.page, "panel-title", expected),
            Check::SizeLabel(expected) => {
                self.scroll_into_view("input-story-size");
                read(self.page, "input-story-size", expected);
            }
            Check::ElementVisible(id) => self.verify_visible(id),
            Check::ElementAbsent(id) => self.verify_absent(id),
            Check::SizesMenu(expected) => {
                self.verify_checkable_menu("input-story-size-menu", &SIZE_IDS, expected);
            }
            Check::SizeMenuClosed => self.verify_absent("input-story-size-menu"),
            Check::TextEquals(id, expected) => {
                self.scroll_into_view(id);
                read(self.page, id, expected);
            }
            Check::TextContains(id, expected) => {
                self.scroll_into_view(id);
                let expected_json = serde_json::to_string(expected).unwrap();
                let script = format!(
                    "(() => {{ \
                        const el = document.getElementById('{id}'); \
                        return Boolean(el) && (el.textContent || '').includes({expected_json}); \
                    }})()"
                );
                block_on_future_scoped(self.page.wait_for_observation(
                    &format!("#{id} contains {expected:?}"),
                    TIMEOUT,
                    POLL,
                    || {
                        self.page
                            .eval(&script)
                            .map(|value| (value.as_bool() == Some(true)).then_some(()))
                    },
                ))
                .unwrap_or_else(|error| panic!("Expected #{id} to contain {expected:?}: {error}"));
            }
            Check::FieldValue(id, expected) => {
                self.scroll_into_view(id);
                let expected_json = serde_json::to_string(expected).unwrap();
                let script = format!(
                    "(() => {{ \
                        const el = document.getElementById('{id}'); \
                        if (!el) return false; \
                        const target = el.tagName === 'INPUT' || el.tagName === 'TEXTAREA' \
                            ? el : el.querySelector('input, textarea'); \
                        return Boolean(target) && target.value === {expected_json}; \
                    }})()"
                );
                block_on_future_scoped(self.page.wait_for_observation(
                    &format!("#{id} value == {expected:?}"),
                    TIMEOUT,
                    POLL,
                    || {
                        self.page
                            .eval(&script)
                            .map(|value| (value.as_bool() == Some(true)).then_some(()))
                    },
                ))
                .unwrap_or_else(|error| panic!("Expected #{id} value {expected:?}: {error}"));
            }
            Check::FieldEnabled(id, expected) => {
                self.scroll_into_view(id);
                let script = format!(
                    "(() => {{ \
                        const el = document.getElementById('{id}'); \
                        if (!el) return false; \
                        const target = el.tagName === 'INPUT' || el.tagName === 'TEXTAREA' \
                            ? el : el.querySelector('input, textarea') || el; \
                        const enabled = !target.disabled \
                            && target.getAttribute('aria-disabled') !== 'true' \
                            && !target.classList.contains('text-input-disabled'); \
                        return enabled === {expected}; \
                    }})()"
                );
                block_on_future_scoped(self.page.wait_for_observation(
                    &format!("#{id} enabled == {expected}"),
                    TIMEOUT,
                    POLL,
                    || {
                        self.page
                            .eval(&script)
                            .map(|value| (value.as_bool() == Some(true)).then_some(()))
                    },
                ))
                .unwrap_or_else(|error| panic!("Expected #{id} enabled={expected}: {error}"));
            }
            Check::FieldMasked(id, expected) => {
                self.scroll_into_view(id);
                let script = format!(
                    "(() => {{ \
                        const el = document.getElementById('{id}'); \
                        if (!el) return false; \
                        const target = el.tagName === 'INPUT' || el.tagName === 'TEXTAREA' \
                            ? el : el.querySelector('input, textarea') || el; \
                        const hasClass = target.classList.contains('masked-input'); \
                        const style = getComputedStyle(target); \
                        const security = (style.webkitTextSecurity || style.getPropertyValue('-webkit-text-security') || '').trim(); \
                        const renderedMasked = target.type === 'password' || security === 'disc'; \
                        return hasClass === {expected} && renderedMasked === {expected}; \
                    }})()"
                );
                block_on_future_scoped(self.page.wait_for_observation(
                    &format!("#{id} masked == {expected}"),
                    TIMEOUT,
                    POLL,
                    || {
                        self.page
                            .eval(&script)
                            .map(|value| (value.as_bool() == Some(true)).then_some(()))
                    },
                ))
                .unwrap_or_else(|error| {
                    let classes = self
                        .page
                        .eval(&format!(
                            "document.getElementById('{id}')?.className ?? null"
                        ))
                        .ok();
                    let toggle_info = self
                        .page
                        .eval(&format!(
                            "(() => {{ \
                                const btn = document.getElementById('{id}-toggle'); \
                                if (!btn) return null; \
                                const r = btn.getBoundingClientRect(); \
                                const hit = document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2); \
                                return {{ \
                                    onclick: btn.getAttribute('primal:onclick'), \
                                    value: btn.value, \
                                    disabled: btn.disabled, \
                                    hasState: btn.hasAttribute('primal::state'), \
                                    rect: {{ x: r.left, y: r.top, w: r.width, h: r.height }}, \
                                    hitId: hit ? hit.id : null, \
                                    hitTag: hit ? hit.tagName : null, \
                                    iconSrc: document.getElementById('{id}-toggle-icon')?.getAttribute('src') ?? null \
                                }}; \
                            }})()"
                        ))
                        .ok();
                    let script_errors = self.page.script_errors().ok();
                    panic!("Expected #{id} masked={expected}: {error} (classes={classes:?}, toggle={toggle_info:?}, script_errors={script_errors:?})")
                });
            }
            Check::FieldReadOnly(id, expected) => {
                self.scroll_into_view(id);
                let script = format!(
                    "(() => {{ \
                        const el = document.getElementById('{id}'); \
                        if (!el) return false; \
                        const target = el.tagName === 'INPUT' || el.tagName === 'TEXTAREA' \
                            ? el : el.querySelector('input, textarea') || el; \
                        return Boolean(target.readOnly) === {expected}; \
                    }})()"
                );
                block_on_future_scoped(self.page.wait_for_observation(
                    &format!("#{id} readOnly == {expected}"),
                    TIMEOUT,
                    POLL,
                    || {
                        self.page
                            .eval(&script)
                            .map(|value| (value.as_bool() == Some(true)).then_some(()))
                    },
                ))
                .unwrap_or_else(|error| panic!("Expected #{id} readOnly={expected}: {error}"));
            }
            Check::FieldPlaceholder(id, expected) => {
                self.scroll_into_view(id);
                let expected_json = serde_json::to_string(expected).unwrap();
                let script = format!(
                    "(() => {{ \
                        const el = document.getElementById('{id}'); \
                        if (!el) return false; \
                        const target = el.tagName === 'INPUT' || el.tagName === 'TEXTAREA' \
                            ? el : el.querySelector('input, textarea') || el; \
                        return (target.getAttribute('placeholder') || '') === {expected_json}; \
                    }})()"
                );
                block_on_future_scoped(self.page.wait_for_observation(
                    &format!("#{id} placeholder == {expected:?}"),
                    TIMEOUT,
                    POLL,
                    || {
                        self.page
                            .eval(&script)
                            .map(|value| (value.as_bool() == Some(true)).then_some(()))
                    },
                ))
                .unwrap_or_else(|error| panic!("Expected #{id} placeholder {expected:?}: {error}"));
            }
            Check::IsDark(expected) => {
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
        click(page, "Input");
        read(page, "panel-title", "Input");
        let mut driver = WebInput { page };
        block_on_future_scoped(run_scenario(&mut driver, scenario));
    });
}

#[test]
fn all_cards_and_variants_render() {
    run_web_case(Scenario::AllCardsAndVariants);
}

#[test]
fn toolbar_size_menu_switches_every_size() {
    run_web_case(Scenario::ToolbarSizes);
}

#[test]
fn default_clear_typing_and_password_reveal() {
    run_web_case(Scenario::DefaultClearAndPassword);
}

#[test]
fn prefix_format_validation_and_escape_clear() {
    run_web_case(Scenario::PrefixFormatAndEscape);
}

#[test]
fn context_menu_tokens_list_and_completion() {
    run_web_case(Scenario::ContextTokensAndMenus);
}

#[test]
fn theme_toggle_switches_appearance_and_restores() {
    run_web_case(Scenario::ThemeToggle);
}
