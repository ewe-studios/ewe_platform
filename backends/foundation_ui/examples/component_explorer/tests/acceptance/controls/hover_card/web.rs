//! Run the shared `HoverCard` acceptance scenarios against the live Web host.

use std::{
    future::{ready, Future},
    time::Duration,
};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    live_protocol::{CardSide, Check, Input, LiveHoverCardPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::browser::{
    assert_rendered_control, click, open_component_route, read, run_browser, wait_until_ready,
    POLL, TIMEOUT,
};

struct WebHoverCard<'a> {
    page: &'a Page<'a>,
}

impl WebHoverCard<'_> {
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

    fn hover_id(&self, id: &str) {
        self.scroll_into_view(id);
        self.settle();
        self.page
            .locator(&format!("#{id}"))
            .hover()
            .unwrap_or_else(|error| panic!("Hover #{id}: {error}"));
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
                            return style.display !== 'none' \
                                && style.visibility === 'visible' \
                                && Number.parseFloat(style.opacity) > 0 \
                                && r.width > 0 && r.height > 0; \
                        }})()"
                    ))
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected visible #{id}: {error}"));
    }

    fn verify_text(&self, id: &str, expected: &str) {
        self.scroll_into_view(id);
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
        .unwrap_or_else(|error| panic!("Expected #{id} text == {expected:?}: {error}"));
    }

    fn verify_card_hidden(&self, card_id: &str) {
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("#{card_id} hidden"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&format!(
                        "(() => {{ \
                            const el = document.getElementById('{card_id}'); \
                            if (!el) return true; \
                            return Number.parseFloat(getComputedStyle(el).opacity) < 0.05; \
                        }})()"
                    ))
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected #{card_id} hidden: {error}"));
    }

    fn verify_card_revealed(
        &self,
        trigger_id: &str,
        card_id: &str,
        text_id: &str,
        expected_text: &str,
        side: CardSide,
    ) {
        let side_check = match side {
            CardSide::Top => "c.bottom <= t.top + 4",
            CardSide::Bottom => "c.top >= t.bottom - 4",
        };
        let expected_json = serde_json::to_string(expected_text).unwrap();
        let script = format!(
            "(() => {{ \
                const trigger = document.getElementById('{trigger_id}'); \
                const card = document.getElementById('{card_id}'); \
                const textEl = document.getElementById('{text_id}'); \
                if (!trigger || !card || !textEl) return {{ ok: false, reason: 'missing' }}; \
                const style = getComputedStyle(card); \
                const t = trigger.getBoundingClientRect(); \
                const c = card.getBoundingClientRect(); \
                const text = (textEl.textContent || '').trim(); \
                const opacity = Number.parseFloat(style.opacity); \
                const sideOk = {side_check}; \
                const hasSurface = style.backgroundColor !== 'rgba(0, 0, 0, 0)' && style.backgroundColor !== 'transparent'; \
                const hasBorder = Number.parseFloat(style.borderTopWidth) > 0; \
                const wrapsText = style.whiteSpace === 'normal'; \
                const ok = opacity > 0.9 && c.width > 0 && c.height > 0 && text === {expected_json} && sideOk && hasSurface && hasBorder && wrapsText; \
                return {{ ok, opacity, text, sideOk, hasSurface, hasBorder, wrapsText, bg: style.backgroundColor, whiteSpace: style.whiteSpace, trigger: {{ top: t.top, bottom: t.bottom }}, card: {{ top: c.top, bottom: c.bottom, width: c.width, height: c.height }} }}; \
            }})()"
        );
        let mut last = serde_json::Value::Null;
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("#{card_id} revealed on {side:?}"),
            TIMEOUT,
            POLL,
            || {
                let value = self.page.eval(&script)?;
                let ok = value.get("ok").and_then(serde_json::Value::as_bool) == Some(true);
                if !ok {
                    let _ = self.page.locator(&format!("#{trigger_id}")).hover();
                }
                last = value;
                Ok(ok.then_some(()))
            },
        ))
        .unwrap_or_else(|error| {
            panic!("Expected #{card_id} revealed on {side:?} for #{trigger_id}: {error}; observed {last}")
        });
    }
}

impl LiveHoverCardPanel for WebHoverCard<'_> {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Observe => {}
            Input::Hover(id) => self.hover_id(id),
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
            Check::TextEquals(id, expected) => self.verify_text(id, expected),
            Check::CardHiddenFromTouch(card_id) | Check::CardHiddenOnWeb(card_id) => {
                self.verify_card_hidden(card_id);
            }
            Check::CardRevealed {
                trigger_id,
                card_id,
                text_id,
                expected_text,
                side,
            } => self.verify_card_revealed(trigger_id, card_id, text_id, expected_text, side),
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
        click(page, "HoverCard");
        read(page, "panel-title", "HoverCard");
        let mut driver = WebHoverCard { page };
        block_on_future_scoped(run_scenario(&mut driver, scenario));
    });
}

#[test]
fn all_sections_and_triggers_render() {
    run_web_case(Scenario::AllSectionsAndTriggers);
}

#[test]
fn default_and_rich_content_cards_reveal_on_hover() {
    run_web_case(Scenario::DefaultAndRichContentReveal);
}

#[test]
fn long_content_and_timing_cards_reveal_on_hover() {
    run_web_case(Scenario::LongContentAndTimingCards);
}

#[test]
fn position_anchors_reveal_on_expected_sides() {
    run_web_case(Scenario::PositionAnchorsReveal);
}

#[test]
fn theme_toggle_preserves_hover_card_gallery() {
    run_web_case(Scenario::ThemeToggle);
}

#[test]
fn direct_component_route_renders_and_toggles_hover_card_theme() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        open_component_route(page, address, "hover-card", "HoverCard");
        for selector in [
            "#hc-default-trigger",
            "#hc-rich-trigger",
            "#hc-long-trigger",
            "#hc-fast-trigger",
            "#hc-slow-trigger",
            "#hc-pos-top-left",
            "#hc-pos-top-center",
            "#hc-pos-top-right",
            "#hc-pos-bottom-left",
            "#hc-pos-bottom-center",
            "#hc-pos-bottom-right",
        ] {
            assert_rendered_control(page, selector);
        }

        let mut driver = WebHoverCard { page };
        block_on_future_scoped(run_scenario(&mut driver, Scenario::AllSectionsAndTriggers));
        block_on_future_scoped(run_scenario(&mut driver, Scenario::ThemeToggle));
    });
}
