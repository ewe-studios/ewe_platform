//! Run the shared `Rating` acceptance scenarios against the live Web host.

use std::{
    future::{ready, Future},
    time::Duration,
};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    live_protocol::{Check, Input, LiveRatingPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::browser::{
    assert_no_browser_errors, assert_rendered_control, click, open_component_route, read,
    run_browser, wait_until_ready, POLL, TIMEOUT,
};

struct WebRating<'a> {
    page: &'a Page<'a>,
}

impl WebRating<'_> {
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
                            return r.width > 0 && r.height > 0 && !el.hidden; \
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

    fn verify_checked(&self, id: &str, expected: bool) {
        self.wait_for_element(id);
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("#{id} checked == {expected}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&format!(
                        "(() => {{ \
                            const el = document.getElementById('{id}'); \
                            if (!el) return null; \
                            const icon = document.getElementById('{id}-icon'); \
                            if (icon) {{ \
                                const src = icon.getAttribute('src') ?? ''; \
                                return src.endsWith('/star-fill.svg') === {expected}; \
                            }} \
                            const checked = el.checked === true \
                                || el.getAttribute('aria-checked') === 'true' \
                                || el.dataset.checked === 'true'; \
                            return checked === {expected}; \
                        }})()"
                    ))
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected #{id} checked={expected}: {error}"));
    }

    fn verify_disabled(&self, id: &str) {
        self.wait_for_element(id);
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("#{id} disabled"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&format!(
                        "(() => {{ \
                            const el = document.getElementById('{id}'); \
                            if (!el) return false; \
                            return Boolean(el.disabled || el.getAttribute('aria-disabled') === 'true'); \
                        }})()"
                    ))
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected #{id} disabled: {error}"));
    }
}

impl LiveRatingPanel for WebRating<'_> {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Tap(id) => self.click_id(id),
            Input::TryTapDisabled(id) => self.try_click_disabled(id),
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
            Check::Disabled(id) => self.verify_disabled(id),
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
        click(page, "Rating");
        read(page, "panel-title", "Rating");
        let mut driver = WebRating { page };
        block_on_future_scoped(run_scenario(&mut driver, scenario));
        assert_no_browser_errors(page, &format!("rating-web-{scenario:?}"));
    });
}

#[test]
fn initial_sections_and_scores_render() {
    run_web_case(Scenario::InitialSectionsAndScoresRender);
}

#[test]
fn selecting_default_star_updates_default_and_color() {
    run_web_case(Scenario::SelectingDefaultStarUpdatesDefaultAndColor);
}

#[test]
fn selecting_filled_star_lowers_rating() {
    run_web_case(Scenario::SelectingFilledStarLowersRating);
}

#[test]
fn selecting_color_star_updates_only_color() {
    run_web_case(Scenario::SelectingColorStarUpdatesOnlyColor);
}

#[test]
fn disabled_rating_rejects_selection() {
    run_web_case(Scenario::DisabledRatingRejectsSelection);
}

#[test]
fn size_menu_switches_size_and_keeps_scores() {
    run_web_case(Scenario::SizeMenuSwitchesSizeAndKeepsScores);
}

#[test]
fn theme_toggle_preserves_rating_sections() {
    run_web_case(Scenario::ThemeTogglePreservesRatingSections);
}

#[test]
fn direct_rating_route_renders_controls_and_scales_stars_on_web() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        open_component_route(page, address, "rating", "Rating");
        assert_rendered_control(page, "#rating-size");
        assert_rendered_control(page, "#rating-stars-frame");
        assert_rendered_control(page, "#rating-disabled-frame");
        assert_rendered_control(page, "#rating-green-frame");
        assert_rendered_control(page, "#rating-stars-1");
        assert_rendered_control(page, "#rating-green-1");
        assert_rendered_control(page, "#rating-stars-title");

        let read_star_height = || {
            page.eval(
                "document.getElementById('rating-stars-1')?.getBoundingClientRect().height ?? 0",
            )
            .expect("Read star height")
            .as_f64()
            .unwrap_or(0.0)
        };
        let medium_height = read_star_height();
        assert!(
            medium_height > 0.0,
            "Medium rating star must have positive height, got {medium_height}"
        );

        let mut driver = WebRating { page };
        block_on_future_scoped(run_scenario(
            &mut driver,
            Scenario::SizeMenuSwitchesSizeAndKeepsScores,
        ));
        let large_height = read_star_height();
        assert!(
            large_height > medium_height,
            "Large rating star ({large_height}) must grow above medium height ({medium_height})"
        );
        assert_no_browser_errors(page, "rating-web-direct-route");
    });
}
