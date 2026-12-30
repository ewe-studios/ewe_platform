//! Run the shared `Tooltip` acceptance scenarios against the live Web host.

use std::future::{ready, Future};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    live_protocol::{Check, HintSide, Input, LiveTooltipPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::browser::{click, read, run_browser, wait_until_ready, POLL, TIMEOUT};

struct WebTooltip<'a> {
    page: &'a Page<'a>,
}

impl WebTooltip<'_> {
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

    fn hover_id(&self, id: &str) {
        self.scroll_into_view(id);
        self.page
            .locator(&format!("#{id}"))
            .hover()
            .unwrap_or_else(|error| panic!("Hover #{id}: {error}"));
        self.settle();
    }

    fn focus_id(&self, id: &str) {
        self.scroll_into_view(id);
        let _ = self
            .page
            .eval(&format!("document.getElementById('{id}')?.focus()"));
        self.settle();
    }

    fn blur_id(&self, id: &str) {
        let _ = self
            .page
            .eval(&format!("document.getElementById('{id}')?.blur()"));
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
        .unwrap_or_else(|error| panic!("Expected #{id} present={expected}: {error}"));
    }

    fn verify_label_text(&self, id: &str, expected: &str) {
        self.scroll_into_view(id);
        let script = format!(
            "(() => {{ \
                const el = document.getElementById('{id}'); \
                if (!el) return ''; \
                const label = document.querySelector(`label[for='${{el.id}}']`) || el.closest('label'); \
                return (label ? label.textContent : el.textContent || '').trim(); \
            }})()"
        );
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("#{id} text == {expected:?}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&script)
                    .map(|value| (value.as_str() == Some(expected)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected #{id} text == {expected:?}: {error}"));
    }

    fn verify_checked(&self, id: &str, expected: bool) {
        self.scroll_into_view(id);
        let script = format!(
            "(() => {{ \
                const el = document.getElementById('{id}'); \
                if (!el) return false; \
                const checked = el.tagName === 'INPUT' \
                    ? Boolean(el.checked) \
                    : (el.getAttribute('aria-pressed') === 'true' \
                        || el.getAttribute('aria-checked') === 'true' \
                        || el.dataset.checked === 'true'); \
                return checked === {expected}; \
            }})()"
        );
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("#{id} checked == {expected}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&script)
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected #{id} checked={expected}: {error}"));
    }

    fn verify_hint_hidden(&self, hint_id: &str) {
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("#{hint_id} hidden"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&format!(
                        "(() => {{ \
                            const el = document.getElementById('{hint_id}'); \
                            if (!el) return true; \
                            return Number.parseFloat(getComputedStyle(el).opacity) < 0.05; \
                        }})()"
                    ))
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected #{hint_id} hidden: {error}"));
    }

    fn verify_hint_revealed(
        &self,
        trigger_id: &str,
        hint_id: &str,
        expected_text: &str,
        side: HintSide,
    ) {
        let side_check = match side {
            HintSide::Top => "h.bottom <= t.top + 2",
            HintSide::Left => "h.right <= t.left + 2",
            HintSide::Right => "h.left >= t.right - 2",
        };
        let expected_json = serde_json::to_string(expected_text).unwrap();
        let script = format!(
            "(() => {{ \
                const trigger = document.getElementById('{trigger_id}'); \
                const hint = document.getElementById('{hint_id}'); \
                if (!trigger || !hint) return {{ ok: false, reason: 'missing' }}; \
                const style = getComputedStyle(hint); \
                const t = trigger.getBoundingClientRect(); \
                const h = hint.getBoundingClientRect(); \
                const text = (hint.textContent || '').trim(); \
                const opacity = Number.parseFloat(style.opacity); \
                const sideOk = {side_check}; \
                const ok = opacity > 0.9 && h.width > 0 && h.height > 0 && text === {expected_json} && sideOk; \
                return {{ ok, opacity, text, sideOk, trigger: {{ left: t.left, right: t.right, top: t.top, bottom: t.bottom }}, hint: {{ left: h.left, right: h.right, top: h.top, bottom: h.bottom }} }}; \
            }})()"
        );
        let mut last = serde_json::Value::Null;
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("#{hint_id} revealed on {side:?}"),
            TIMEOUT,
            POLL,
            || {
                let value = self.page.eval(&script)?;
                let ok = value.get("ok").and_then(serde_json::Value::as_bool) == Some(true);
                last = value;
                Ok(ok.then_some(()))
            },
        ))
        .unwrap_or_else(|error| {
            panic!("Expected #{hint_id} revealed on {side:?} for #{trigger_id}: {error}; observed {last}")
        });
    }
}

impl LiveTooltipPanel for WebTooltip<'_> {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Observe => {}
            Input::Tap(id) => self.click_id(id),
            Input::Hover(id) => self.hover_id(id),
            Input::Focus(id) => self.focus_id(id),
            Input::Blur(id) => self.blur_id(id),
            Input::ToggleTheme => self.click_id("catalog-theme"),
        }
        ready(())
    }

    fn verify(&mut self, check: Check) -> impl Future<Output = ()> {
        match check {
            Check::Title(expected) => read(self.page, "panel-title", expected),
            Check::Description(expected) => {
                self.scroll_into_view("panel-description");
                read(self.page, "panel-description", expected);
            }
            Check::ElementVisible(id) => self.verify_visible(id),
            Check::ElementPresent(id, expected) => self.verify_present(id, expected),
            Check::TextEquals(id, expected) => self.verify_label_text(id, expected),
            Check::Checked(id, expected) => self.verify_checked(id, expected),
            Check::HintHiddenFromTouch(hint_id) | Check::HintHiddenOnWeb(hint_id) => {
                self.verify_hint_hidden(hint_id);
            }
            Check::HintRevealed {
                trigger_id,
                hint_id,
                expected_text,
                side,
            } => self.verify_hint_revealed(trigger_id, hint_id, expected_text, side),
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
        click(page, "Tooltip");
        read(page, "panel-title", "Tooltip");
        let mut driver = WebTooltip { page };
        block_on_future_scoped(run_scenario(&mut driver, scenario));
    });
}

#[test]
fn all_cards_and_variants_render() {
    run_web_case(Scenario::AllCardsAndVariants);
}

#[test]
fn hover_and_focus_reveal_and_place_every_tooltip() {
    run_web_case(Scenario::HintsAndPlacements);
}

#[test]
fn selection_toggles_and_clipboard_keep_working() {
    run_web_case(Scenario::SelectionTogglesAndClipboard);
}

#[test]
fn removing_and_restoring_trigger_updates_view() {
    run_web_case(Scenario::RemoveAndRestoreTrigger);
}

#[test]
fn theme_toggle_switches_appearance_and_restores() {
    run_web_case(Scenario::ThemeToggle);
}
