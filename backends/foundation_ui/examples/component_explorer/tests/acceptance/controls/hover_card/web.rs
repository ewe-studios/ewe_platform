//! Run the shared `HoverCard` acceptance scenarios against the live Web host.

use std::{
    env, fs,
    future::{ready, Future},
    path::PathBuf,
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
        let _ = self.page.eval(&format!(
            "document.getElementById('{id}')?.scrollIntoView({{ block: 'center', inline: 'nearest' }})"
        ));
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
                const inViewport = c.left >= 0 && c.top >= 0 && c.right <= window.innerWidth && c.bottom <= window.innerHeight; \
                const classes = card.classList; \
                let alignOk = true; \
                if (classes.contains('popup-top-left') || classes.contains('popup-bottom-left')) {{ \
                    alignOk = Math.abs(c.left - t.left) <= 12 || c.left <= 10 || c.right >= window.innerWidth - 10; \
                }} else if (classes.contains('popup-top-right') || classes.contains('popup-bottom-right')) {{ \
                    alignOk = Math.abs(c.right - t.right) <= 12 || c.left <= 10 || c.right >= window.innerWidth - 10; \
                }} else if (classes.contains('popup-top-center') || classes.contains('popup-bottom-center')) {{ \
                    const tCenter = t.left + t.width / 2; \
                    const cCenter = c.left + c.width / 2; \
                    alignOk = Math.abs(cCenter - tCenter) <= 12 || c.left <= 10 || c.right >= window.innerWidth - 10; \
                }} \
                const isSingleLineCard = card.id.startsWith('hc-pos-card-') || card.id === 'hc-fast-card' || card.id === 'hc-slow-card'; \
                const geometryOk = !isSingleLineCard || (c.width > t.width && c.height < 64); \
                const hasSurface = style.backgroundColor !== 'rgba(0, 0, 0, 0)' && style.backgroundColor !== 'transparent'; \
                const hasBorder = Number.parseFloat(style.borderTopWidth) > 0; \
                const wrapsText = style.whiteSpace === 'normal'; \
                const ok = opacity > 0.9 && c.width > 0 && c.height > 0 && text === {expected_json} && sideOk && inViewport && alignOk && geometryOk && hasSurface && hasBorder && wrapsText; \
                return {{ ok, opacity, text, sideOk, inViewport, alignOk, geometryOk, hasSurface, hasBorder, wrapsText, bg: style.backgroundColor, whiteSpace: style.whiteSpace, trigger: {{ left: t.left, right: t.right, top: t.top, bottom: t.bottom, width: t.width }}, card: {{ left: c.left, right: c.right, top: c.top, bottom: c.bottom, width: c.width, height: c.height }} }}; \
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
                last = value;
                Ok(ok.then_some(()))
            },
        ))
        .unwrap_or_else(|error| {
            panic!("Expected #{card_id} revealed on {side:?} for #{trigger_id}: {error}; observed {last}")
        });
        assert_rendered_control(self.page, &format!("#{card_id}"));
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

const ALL_HOVER_CARDS: [(&str, &str, &str, &str, &str, CardSide); 11] = [
    (
        "01-default",
        "hc-default-trigger",
        "hc-default-card",
        "hc-default-title",
        "This is a hover card",
        CardSide::Top,
    ),
    (
        "02-rich",
        "hc-rich-trigger",
        "hc-rich-card",
        "hc-rich-name",
        "Jason Lee",
        CardSide::Top,
    ),
    (
        "03-long",
        "hc-long-trigger",
        "hc-long-card",
        "hover-card-api-link",
        "API reference",
        CardSide::Top,
    ),
    (
        "04-fast",
        "hc-fast-trigger",
        "hc-fast-card",
        "hc-fast-text",
        "This hover card opens after 200ms",
        CardSide::Top,
    ),
    (
        "05-slow",
        "hc-slow-trigger",
        "hc-slow-card",
        "hc-slow-text",
        "This hover card opens after 1000ms",
        CardSide::Top,
    ),
    (
        "06-pos-top-left",
        "hc-pos-top-left",
        "hc-pos-card-top-left",
        "hc-pos-text-top-left",
        "Positioned at Top Left",
        CardSide::Top,
    ),
    (
        "07-pos-top-center",
        "hc-pos-top-center",
        "hc-pos-card-top-center",
        "hc-pos-text-top-center",
        "Positioned at Top Center",
        CardSide::Top,
    ),
    (
        "08-pos-top-right",
        "hc-pos-top-right",
        "hc-pos-card-top-right",
        "hc-pos-text-top-right",
        "Positioned at Top Right",
        CardSide::Top,
    ),
    (
        "09-pos-bottom-left",
        "hc-pos-bottom-left",
        "hc-pos-card-bottom-left",
        "hc-pos-text-bottom-left",
        "Positioned at Bottom Left",
        CardSide::Bottom,
    ),
    (
        "10-pos-bottom-center",
        "hc-pos-bottom-center",
        "hc-pos-card-bottom-center",
        "hc-pos-text-bottom-center",
        "Positioned at Bottom Center",
        CardSide::Bottom,
    ),
    (
        "11-pos-bottom-right",
        "hc-pos-bottom-right",
        "hc-pos-card-bottom-right",
        "hc-pos-text-bottom-right",
        "Positioned at Bottom Right",
        CardSide::Bottom,
    ),
];

#[test]
fn every_hover_card_anchors_cleanly_in_light_and_dark_with_critic_captures() {
    let critic_dir = env::var("EWE_HOVER_CARD_CRITIC_DIR")
        .ok()
        .map(PathBuf::from);
    if let Some(dir) = &critic_dir {
        fs::create_dir_all(dir)
            .unwrap_or_else(|error| panic!("Create critic directory {}: {error}", dir.display()));
    }
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        open_component_route(page, address, "hover-card", "HoverCard");
        let driver = WebHoverCard { page };

        // Hovering non-trigger text in Section 2 must never open the rich hover card.
        driver.hover_id("hc-rich-prefix");
        std::thread::sleep(Duration::from_millis(700));
        driver.verify_card_hidden("hc-rich-card");
        driver.hover_id("panel-title");

        for theme in ["light", "dark"] {
            if theme == "dark" {
                driver.click_id("catalog-theme");
            }
            let _ = page.eval(
                "(() => { \
                    const gallery = document.getElementById('hover-card-gallery'); \
                    for (let el = gallery?.parentElement; el; el = el.parentElement) { \
                        if (el.scrollTop > 0) el.scrollTop = 0; \
                    } \
                    window.scrollTo(0, 0); \
                    document.getElementById('hover-card-heading-1')?.scrollIntoView({ block: 'start', inline: 'nearest' }); \
                })()",
            );
            driver.hover_id("panel-title");
            driver.settle();
            if let Some(dir) = &critic_dir {
                page.screenshot(dir.join(format!("{theme}-00-page-top.png")))
                    .unwrap_or_else(|error| panic!("Capture {theme} top page: {error}"));
                driver.scroll_into_view("hover-card-frame-5");
                driver.settle();
                page.screenshot(dir.join(format!("{theme}-00-page-bottom.png")))
                    .unwrap_or_else(|error| panic!("Capture {theme} bottom page: {error}"));
            }

            for (slug, trigger_id, card_id, text_id, expected_text, side) in ALL_HOVER_CARDS {
                driver.scroll_into_view(trigger_id);
                assert_rendered_control(page, &format!("#{trigger_id}"));
                driver.verify_card_hidden(card_id);
                driver.hover_id(trigger_id);
                driver.verify_card_revealed(trigger_id, card_id, text_id, expected_text, side);
                let expected_bg = if theme == "dark" {
                    "rgb(10, 10, 10)"
                } else {
                    "rgb(255, 255, 255)"
                };
                let observed_bg = page
                    .eval(&format!(
                        "getComputedStyle(document.getElementById('{card_id}')).backgroundColor"
                    ))
                    .ok()
                    .and_then(|v| v.as_str().map(str::to_owned));
                assert_eq!(
                    observed_bg.as_deref(),
                    Some(expected_bg),
                    "HoverCard #{card_id} must use {theme} surface {expected_bg}, got {observed_bg:?}"
                );
                if let Some(dir) = &critic_dir {
                    page.screenshot(dir.join(format!("{theme}-{slug}.png")))
                        .unwrap_or_else(|error| panic!("Capture {theme}-{slug}: {error}"));
                }
                driver.hover_id("panel-title");
                driver.verify_card_hidden(card_id);
            }
        }
    });
}

#[test]
fn hover_card_stays_open_on_card_dismisses_on_escape_and_tracks_scroll() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        open_component_route(page, address, "hover-card", "HoverCard");
        let driver = WebHoverCard { page };

        // 1. Moving the pointer from trigger onto the open card keeps it open past hover-close-delay (300ms).
        driver.hover_id("hc-default-trigger");
        driver.verify_card_revealed(
            "hc-default-trigger",
            "hc-default-card",
            "hc-default-title",
            "This is a hover card",
            CardSide::Top,
        );
        driver.hover_id("hc-default-card");
        std::thread::sleep(Duration::from_millis(450));
        driver.verify_card_revealed(
            "hc-default-trigger",
            "hc-default-card",
            "hc-default-title",
            "This is a hover card",
            CardSide::Top,
        );

        // 2. Pressing Escape via real CDP keyboard input dismisses the open hover card.
        page.locator("#hc-default-trigger")
            .press("Escape")
            .unwrap_or_else(|error| panic!("Press Escape: {error}"));
        driver.verify_card_hidden("hc-default-card");

        // 3. Scrolling the gallery via real CDP mouse_wheel repositions the open card with its trigger.
        driver.scroll_into_view("hc-rich-trigger");
        driver.hover_id("hc-rich-trigger");
        driver.verify_card_revealed(
            "hc-rich-trigger",
            "hc-rich-card",
            "hc-rich-name",
            "Jason Lee",
            CardSide::Top,
        );
        let before = page
            .eval(
                "(() => { \
                    const t = document.getElementById('hc-rich-trigger').getBoundingClientRect(); \
                    const c = document.getElementById('hc-rich-card').getBoundingClientRect(); \
                    return { tTop: t.top, cTop: c.top, x: t.left + t.width / 2, y: t.top + t.height / 2 }; \
                })()",
            )
            .expect("Read trigger and card bounds before wheel scroll");
        let before_t_top = before["tTop"].as_f64().expect("trigger top");
        let before_c_top = before["cTop"].as_f64().expect("card top");
        let wheel_x = before["x"].as_f64().expect("wheel x");
        let wheel_y = before["y"].as_f64().expect("wheel y");

        page.mouse_wheel(wheel_x, wheel_y, 0.0, 140.0)
            .unwrap_or_else(|error| panic!("Wheel scroll gallery: {error}"));

        let mut last = serde_json::Value::Null;
        block_on_future_scoped(page.wait_for_observation(
            "hover card tracks scrolled trigger",
            TIMEOUT,
            POLL,
            || {
                let value = page.eval(&format!(
                    "(() => {{ \
                        const t = document.getElementById('hc-rich-trigger').getBoundingClientRect(); \
                        const c = document.getElementById('hc-rich-card').getBoundingClientRect(); \
                        const moved = Math.abs(t.top - {before_t_top}) > 5 && Math.abs(c.top - {before_c_top}) > 5; \
                        const anchored = Math.abs((t.top - c.bottom) - 4) <= 6; \
                        const visible = Number.parseFloat(getComputedStyle(document.getElementById('hc-rich-card')).opacity) > 0.9; \
                        return {{ ok: moved && anchored && visible, moved, anchored, visible, tTop: t.top, cTop: c.top, cBottom: c.bottom }}; \
                    }})()"
                ))?;
                let ok = value.get("ok").and_then(serde_json::Value::as_bool) == Some(true);
                last = value;
                Ok(ok.then_some(()))
            },
        ))
        .unwrap_or_else(|error| {
            panic!("Expected #hc-rich-card to reposition with scrolled trigger: {error}; observed {last}")
        });
    });
}
