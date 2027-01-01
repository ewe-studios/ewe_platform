//! Run the shared `Shimmer` acceptance scenarios against the live Web host.

use std::{
    future::{ready, Future},
    time::Duration,
};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    live_protocol::{Check, Input, LiveShimmerPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::browser::{
    assert_rendered_control, click, open_component_route, read, run_browser, wait_until_ready,
    POLL, TIMEOUT,
};

struct WebShimmer<'a> {
    page: &'a Page<'a>,
}

impl WebShimmer<'_> {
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

    fn is_interactive(&self, id: &str) -> bool {
        self.page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{id}'); \
                    if (!el) return false; \
                    return el.tagName === 'BUTTON' || el.hasAttribute('ewe:on:tap') || el.closest('button') !== null; \
                }})()"
            ))
            .ok()
            .and_then(|value| value.as_bool())
            .unwrap_or(false)
    }

    fn click_id(&self, id: &str) {
        self.scroll_into_view(id);
        let interactive = self.is_interactive(id);
        let before = self.frame_seq();
        self.page
            .locator(&format!("#{id}"))
            .click()
            .unwrap_or_else(|error| panic!("Click #{id}: {error}"));
        let wait_limit = if interactive {
            TIMEOUT
        } else {
            Duration::from_millis(150)
        };
        self.wait_for_frame_after(before, wait_limit);
        self.settle();
    }

    fn verify_visible(&self, id: &str) {
        self.wait_for_element(id);
        assert_rendered_control(self.page, &format!("#{id}"));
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
}

impl LiveShimmerPanel for WebShimmer<'_> {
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
            Check::Text(id, expected) => self.verify_text(id, expected),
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
        click(page, "Shimmer");
        read(page, "panel-title", "Shimmer");
        let mut driver = WebShimmer { page };
        block_on_future_scoped(run_scenario(&mut driver, scenario));
    });
}

#[test]
fn initial_sections_and_labels_render() {
    run_web_case(Scenario::InitialSectionsAndLabelsRender);
}

#[test]
fn replay_button_triggers_one_shot_playback() {
    run_web_case(Scenario::ReplayButtonTriggersOneShotPlayback);
}

#[test]
fn theme_toggle_preserves_shimmer_sections() {
    run_web_case(Scenario::ThemeTogglePreservesShimmerSections);
}

#[test]
fn direct_route_renders_shimmer_sections_and_replay_classes() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        open_component_route(page, address, "shimmer", "Shimmer");

        for selector in [
            "#shimmer-default-frame",
            "#shimmer-default-0",
            "#shimmer-color-frame",
            "#shimmer-duration-frame",
            "#shimmer-spread-frame",
            "#shimmer-direction-frame",
            "#shimmer-play-once-frame",
            "#shimmer-play-once-label",
            "#shimmer-replay",
            "#shimmer-reusable-frame",
            "#shimmer-typography-frame",
            "#shimmer-marker-frame",
            "#shimmer-attachment-frame",
        ] {
            assert_rendered_control(page, selector);
        }

        let initial_classes = page
            .eval("document.getElementById('shimmer-play-once-label')?.className ?? ''")
            .expect("Read initial play-once classes");
        let initial_text = initial_classes.as_str().unwrap_or_default();
        assert!(
            initial_text.contains("shimmer-static") && initial_text.contains("shimmer-gen-0"),
            "Expected initial one-shot shimmer static gen-0, got: {initial_text:?}"
        );

        let driver = WebShimmer { page };
        driver.click_id("shimmer-replay");
        block_on_future_scoped(page.wait_for_observation(
            "shimmer-play-once-label running gen-1",
            TIMEOUT,
            POLL,
            || {
                page.eval(
                    "(() => { \
                        const cls = document.getElementById('shimmer-play-once-label')?.className ?? ''; \
                        return cls.includes('shimmer-running') && cls.includes('shimmer-gen-1'); \
                    })()",
                )
                .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .expect("First replay increments generation to shimmer-gen-1");

        driver.click_id("shimmer-replay");
        block_on_future_scoped(page.wait_for_observation(
            "shimmer-play-once-label running gen-2",
            TIMEOUT,
            POLL,
            || {
                page.eval(
                    "(() => { \
                        const cls = document.getElementById('shimmer-play-once-label')?.className ?? ''; \
                        return cls.includes('shimmer-running') && cls.includes('shimmer-gen-2'); \
                    })()",
                )
                .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .expect("Second replay increments generation to shimmer-gen-2");

        audit_shimmer_classes(page);
    });
}

fn audit_shimmer_classes(page: &Page<'_>) {
    let audit = page
        .eval(
            "(() => { \
                const has = (id, cls) => document.getElementById(id)?.classList.contains(cls) ?? false; \
                return { \
                    autoColor: has('shimmer-color-0', 'shimmer-color-auto'), \
                    primaryColor: has('shimmer-color-1', 'shimmer-color-primary'), \
                    successColor: has('shimmer-color-2', 'shimmer-color-success'), \
                    quickDuration: has('shimmer-duration-0', 'shimmer-duration-ms-1000'), \
                    relaxedDuration: has('shimmer-duration-2', 'shimmer-duration-ms-4000'), \
                    narrowSpread: has('shimmer-spread-0', 'shimmer-spread-rel-120'), \
                    fixedSpread: has('shimmer-spread-3', 'shimmer-spread-px-48'), \
                    forwardDir: has('shimmer-direction-0', 'shimmer-forward'), \
                    reverseDir: has('shimmer-direction-1', 'shimmer-reverse'), \
                    sharedReusable: has('shimmer-reusable-0', 'shimmer-spread-rel-420') \
                        && has('shimmer-marker-text', 'shimmer-spread-rel-420') \
                        && has('shimmer-attachment-title', 'shimmer-spread-rel-420'), \
                }; \
            })()",
        )
        .expect("Audit Web shimmer classes");

    for key in [
        "autoColor",
        "primaryColor",
        "successColor",
        "quickDuration",
        "relaxedDuration",
        "narrowSpread",
        "fixedSpread",
        "forwardDir",
        "reverseDir",
        "sharedReusable",
    ] {
        assert_eq!(
            audit.get(key).and_then(serde_json::Value::as_bool),
            Some(true),
            "Web shimmer class check {key} failed: {audit}"
        );
    }
}
