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
use crate::browser::{
    assert_no_browser_errors, assert_rendered_control, click, open_component_route, read,
    run_browser, wait_until_ready, POLL, TIMEOUT,
};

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
            Check::TextContains(id, expected) => self.verify_text_contains(id, expected),
            Check::FieldValue(id, expected) => self.verify_field_value(id, expected),
            Check::FieldEnabled(id, expected) => self.verify_field_enabled(id, expected),
            Check::FieldMasked(id, expected) => self.verify_field_masked(id, expected),
            Check::FieldReadOnly(id, expected) => self.verify_field_read_only(id, expected),
            Check::FieldPlaceholder(id, expected) => self.verify_field_placeholder(id, expected),
            Check::IsDark(expected) => self.verify_is_dark(expected),
        }
        ready(())
    }
}

impl WebInput<'_> {
    fn verify_text_contains(&self, id: &str, expected: &str) {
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

    fn verify_field_value(&self, id: &str, expected: &str) {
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

    fn verify_field_enabled(&self, id: &str, expected: bool) {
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

    fn verify_field_masked(&self, id: &str, expected: bool) {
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

    fn verify_field_read_only(&self, id: &str, expected: bool) {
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

    fn verify_field_placeholder(&self, id: &str, expected: &str) {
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

fn wait_for_input_value(page: &Page<'_>, id: &str, expected: &str) {
    let expected_json = serde_json::to_string(expected).unwrap();
    let script = format!("document.getElementById('{id}')?.value === {expected_json}");
    block_on_future_scoped(page.wait_for_observation(
        &format!("#{id} value == {expected:?}"),
        TIMEOUT,
        POLL,
        || {
            page.eval(&script)
                .map(|value| (value.as_bool() == Some(true)).then_some(()))
        },
    ))
    .unwrap_or_else(|error| {
        let actual = page
            .eval(&format!("document.getElementById('{id}')?.value ?? null"))
            .ok();
        panic!("Expected #{id} value {expected:?} (actual={actual:?}): {error}");
    });
}

#[test]
fn direct_route_currency_formatter_formats_and_rejects_invalid_input() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        open_component_route(page, address, "input", "Input");
        assert_rendered_control(page, "#input-currency");

        let currency = page.locator("#input-currency");
        currency.scroll_into_view().unwrap();
        currency.click().unwrap();
        currency.fill("1234.5").unwrap();
        wait_for_input_value(page, "input-currency", "1,234.5");
        read(page, "input-currency-value", "Value: \"1234.5\"");

        // Reject non-numeric characters while keeping focus and formatted text.
        currency.fill("abc").unwrap();
        wait_for_input_value(page, "input-currency", "1,234.5");
        read(page, "input-currency-value", "Value: \"1234.5\"");

        // Allow up to 3 fraction digits and reject a 4th fraction digit.
        currency.fill("67").unwrap();
        wait_for_input_value(page, "input-currency", "1,234.567");
        read(page, "input-currency-value", "Value: \"1234.567\"");
        currency.fill("8").unwrap();
        wait_for_input_value(page, "input-currency", "1,234.567");
        read(page, "input-currency-value", "Value: \"1234.567\"");

        // Backspace updates both the formatted display and the raw readout.
        currency.press("Backspace").unwrap();
        currency.press("Backspace").unwrap();
        wait_for_input_value(page, "input-currency", "1,234.5");
        read(page, "input-currency-value", "Value: \"1234.5\"");

        assert_no_browser_errors(page, "currency formatter direct route");
    });
}

#[test]
fn direct_route_phone_pattern_alphanumeric_validation_and_escape_match_desktop() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        open_component_route(page, address, "input", "Input");

        // Phone mask formats display and ignores extra or non-digit keys.
        assert_rendered_control(page, "#input-phone");
        let phone = page.locator("#input-phone");
        phone.click().unwrap();
        phone.fill("4155550198xyz9").unwrap();
        wait_for_input_value(page, "input-phone", "(415)-555-0198");
        read(page, "input-phone-value", "Value: \"(415)-555-0198\"");
        read(page, "input-phone-unmask", "Unmask Value: \"4155550198\"");

        // Mask pattern inserts separators and rejects invalid slot characters.
        assert_rendered_control(page, "#input-pattern");
        let pattern = page.locator("#input-pattern");
        pattern.click().unwrap();
        pattern.fill("abc123def").unwrap();
        wait_for_input_value(page, "input-pattern", "abc-123-def");
        pattern.fill("9").unwrap();
        wait_for_input_value(page, "input-pattern", "abc-123-def");
        read(page, "input-pattern-value", "Value: \"abc-123-def\"");
        read(page, "input-pattern-unmask", "Unmask Value: \"abc123def\"");

        // Alphanumeric filter rejects punctuation.
        assert_rendered_control(page, "#input-suffix");
        let suffix = page.locator("#input-suffix");
        suffix.click().unwrap();
        suffix.fill("Ab9").unwrap();
        wait_for_input_value(page, "input-suffix", "Ab9");
        suffix.fill("!@#").unwrap();
        wait_for_input_value(page, "input-suffix", "Ab9");

        // Float validation rejects non-float characters.
        assert_rendered_control(page, "#input-validation");
        let validation = page.locator("#input-validation");
        validation.click().unwrap();
        validation.fill("12.5").unwrap();
        wait_for_input_value(page, "input-validation", "12.5");
        validation.fill("x").unwrap();
        wait_for_input_value(page, "input-validation", "12.5");

        // Escape clears the field and removes its clear button.
        assert_rendered_control(page, "#input-escape");
        let escape = page.locator("#input-escape");
        escape.click().unwrap();
        escape.fill("hello").unwrap();
        wait_for_input_value(page, "input-escape", "hello");
        escape.press("Escape").unwrap();
        wait_for_input_value(page, "input-escape", "");
        let driver = WebInput { page };
        driver.verify_absent("input-escape-clear");

        // Focused value readout tracks a public-draft field while focused.
        assert_rendered_control(page, "#input-default-2");
        let email = page.locator("#input-default-2");
        email.click().unwrap();
        email.fill("live draft").unwrap();
        wait_for_input_value(page, "input-default-2", "live draft");
        read(page, "input-focused-value", "live draft");

        assert_no_browser_errors(page, "formatted input direct route");
    });
}
