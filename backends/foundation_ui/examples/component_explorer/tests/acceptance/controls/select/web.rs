//! Run the shared `Select` acceptance scenarios against the live Web host.

use std::future::{ready, Future};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    live_protocol::{Check, Input, LiveSelectPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::browser::{click, read, run_browser, wait_until_ready, POLL, TIMEOUT};

struct WebSelect<'a> {
    page: &'a Page<'a>,
}

impl WebSelect<'_> {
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
            "document.getElementById('{id}')?.scrollIntoView({{ block: 'center', inline: 'nearest' }})"
        ));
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

    fn click_disabled_id(&self, id: &str) {
        self.scroll_into_view(id);
        let _ = self
            .page
            .eval(&format!("document.getElementById('{id}')?.click()"));
        self.settle();
    }

    fn type_text_id(&self, id: &str, text: &str) {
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
        .unwrap_or_else(|error| {
            let observed = self.page.eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{id}'); \
                    const q = document.getElementById('select-fruit-query') || document.getElementById('select-country-query') || document.getElementById('select-language-query'); \
                    const phone = document.getElementById('select-phone'); \
                    const region = document.getElementById('select-region-trigger'); \
                    return {{ \
                        present: el !== null, \
                        seq: window.__primalFrames?.seq ?? null, \
                        errs: window.__eweConsoleErrors ?? [], \
                        q: q ? {{ id: q.id, val: q.value, oninput: q.getAttribute('primal:oninput'), state: !!q.closest('[primal\\\\:\\\\:state]') }} : null, \
                        phone: phone ? {{ val: phone.value, oninput: phone.getAttribute('primal:oninput'), state: !!phone.closest('[primal\\\\:\\\\:state]') }} : null, \
                        region: region ? {{ onclick: region.getAttribute('primal:onclick'), disabled: region.disabled, rect: region.getBoundingClientRect() }} : null, \
                    }}; \
                }})()"
            ));
            panic!("Expected #{id} present={expected} (observed {observed:?}): {error}");
        });
    }
}

impl LiveSelectPanel for WebSelect<'_> {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Observe => {}
            Input::Tap(id) => self.click_id(id),
            Input::TapDisabled(id) => self.click_disabled_id(id),
            Input::TypeText(id, text) => self.type_text_id(id, text),
            Input::ChooseSize(size) => self.click_id(size.id()),
            Input::Dismiss => {
                let before = self.frame_seq();
                self.page
                    .locator("body")
                    .press("Escape")
                    .unwrap_or_else(|error| panic!("Press Escape on body: {error}"));
                self.wait_for_frame_after(before);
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
            Check::ElementEnabled(id, expected) => {
                self.scroll_into_view(id);
                let script = format!(
                    "(() => {{ \
                        const el = document.getElementById('{id}'); \
                        if (!el) return false; \
                        const enabled = !el.disabled \
                            && el.getAttribute('aria-disabled') !== 'true'; \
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
            Check::OptionSelected(id, expected) => {
                self.scroll_into_view(id);
                let script = format!(
                    "(() => {{ \
                        const el = document.getElementById('{id}'); \
                        if (!el) return false; \
                        const selected = el.tagName === 'INPUT' \
                            ? Boolean(el.checked) \
                            : (el.getAttribute('aria-checked') === 'true' \
                                || el.getAttribute('aria-selected') === 'true' \
                                || el.getAttribute('checked') === 'true' \
                                || el.dataset.checked === 'true' \
                                || el.hasAttribute('data-checked')); \
                        return selected === {expected}; \
                    }})()"
                );
                block_on_future_scoped(self.page.wait_for_observation(
                    &format!("#{id} selected == {expected}"),
                    TIMEOUT,
                    POLL,
                    || {
                        self.page
                            .eval(&script)
                            .map(|value| (value.as_bool() == Some(true)).then_some(()))
                    },
                ))
                .unwrap_or_else(|error| panic!("Expected #{id} selected={expected}: {error}"));
            }
            Check::TextEquals(id, expected) => {
                self.scroll_into_view(id);
                read(self.page, id, expected);
            }
            Check::InputValueEquals(id, expected) => {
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
                .unwrap_or_else(|error| {
                    let observed = self.page.eval(&format!(
                        "(() => {{ \
                            const el = document.getElementById('{id}'); \
                            return el ? {{ tag: el.tagName, value: el.value, html: el.outerHTML }} : null; \
                        }})()"
                    ));
                    panic!("Expected #{id} value {expected:?} (observed {observed:?}): {error}");
                });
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
        let _ = page.eval(
            "window.__eweConsoleErrors = []; \
             const origErr = console.error.bind(console); \
             console.error = (...args) => { window.__eweConsoleErrors.push(args.map(String).join(' ')); origErr(...args); };",
        );
        wait_until_ready(page);
        click(page, "Select");
        read(page, "panel-title", "Select");
        let mut driver = WebSelect { page };
        block_on_future_scoped(run_scenario(&mut driver, scenario));
    });
}

#[test]
fn all_cards_and_variants_render() {
    run_web_case(Scenario::AllCardsAndVariants);
}

#[test]
fn search_and_clear_country_works() {
    run_web_case(Scenario::SearchAndClearCountry);
}

#[test]
fn menu_width_and_long_title_truncate() {
    run_web_case(Scenario::MenuWidthAndLongTitle);
}

#[test]
fn disabled_select_rejects_input() {
    run_web_case(Scenario::DisabledRejectsInput);
}

#[test]
fn title_prefix_and_menu_height_update_independently() {
    run_web_case(Scenario::TitlePrefixAndMenuHeight);
}

#[test]
fn variable_item_height_options_render_and_select() {
    run_web_case(Scenario::VariableItemHeight);
}

#[test]
fn search_language_and_empty_dismiss_work() {
    run_web_case(Scenario::SearchAndEmptyDismiss);
}

#[test]
fn custom_appearance_phone_and_send_work() {
    run_web_case(Scenario::CustomAppearancePhoneAndSend);
}

#[test]
fn toolbar_size_and_options_menus_update_selects() {
    run_web_case(Scenario::ToolbarSizeAndOptions);
}

#[test]
fn theme_toggle_switches_appearance_and_restores() {
    run_web_case(Scenario::ThemeToggle);
}
