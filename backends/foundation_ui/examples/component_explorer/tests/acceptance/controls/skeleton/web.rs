//! Run the shared `Skeleton` acceptance scenarios against the live Web host.

use std::{
    future::{ready, Future},
    time::Duration,
};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    live_protocol::{Check, Input, LiveSkeletonPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::browser::{click, read, run_browser, wait_until_ready, POLL, TIMEOUT};

struct WebSkeleton<'a> {
    page: &'a Page<'a>,
}

impl WebSkeleton<'_> {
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

impl LiveSkeletonPanel for WebSkeleton<'_> {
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
        click(page, "Skeleton");
        read(page, "panel-title", "Skeleton");
        let mut driver = WebSkeleton { page };
        block_on_future_scoped(run_scenario(&mut driver, scenario));
    });
}

#[test]
fn initial_text_and_card_sections_render() {
    run_web_case(Scenario::InitialTextAndCardSectionsRender);
}

#[test]
fn skeleton_shapes_remain_non_interactive() {
    run_web_case(Scenario::SkeletonShapesRemainNonInteractive);
}

#[test]
fn theme_toggle_preserves_skeleton_placeholders() {
    run_web_case(Scenario::ThemeTogglePreservesSkeletonPlaceholders);
}

#[test]
fn skeleton_geometry_pulse_and_radius_hold_on_web() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        page.goto(address).unwrap();
        wait_until_ready(page);
        click(page, "Skeleton");
        read(page, "panel-title", "Skeleton");

        let audit = page
            .eval(
                "(() => { \
                    const rect = (id) => document.getElementById(id)?.getBoundingClientRect() ?? null; \
                    const avatar = document.getElementById('skeleton-avatar'); \
                    const first = document.getElementById('skeleton-text-first'); \
                    const second = document.getElementById('skeleton-text-second'); \
                    const media = document.getElementById('skeleton-media'); \
                    const cardFirst = document.getElementById('skeleton-card-first'); \
                    const cardSecond = document.getElementById('skeleton-card-second'); \
                    const ar = rect('skeleton-avatar'); \
                    const fr = rect('skeleton-text-first'); \
                    const sr = rect('skeleton-text-second'); \
                    const mr = rect('skeleton-media'); \
                    const cfr = rect('skeleton-card-first'); \
                    const csr = rect('skeleton-card-second'); \
                    const avatarRadius = avatar ? parseFloat(getComputedStyle(avatar).borderTopLeftRadius) : 0; \
                    const hasPulse = [avatar, first, second, media, cardFirst, cardSecond] \
                        .every(el => el && el.classList.contains('skeleton-pulse')); \
                    return { \
                        avatarSquare: Boolean(ar && Math.abs(ar.width - 48) <= 2 && Math.abs(ar.height - 48) <= 2), \
                        avatarCircular: avatarRadius >= 20, \
                        textOrdered: Boolean(ar && fr && sr && fr.left >= ar.right && sr.top >= fr.bottom), \
                        secondNarrower: Boolean(fr && sr && sr.width < fr.width && sr.width > 0), \
                        mediaTall: Boolean(mr && mr.width >= 180 && mr.height >= 170), \
                        cardStacked: Boolean(mr && cfr && csr && cfr.top >= mr.bottom && csr.top >= cfr.bottom), \
                        hasPulse, \
                    }; \
                })()",
            )
            .expect("Audit Web skeleton geometry and pulse classes");

        for key in [
            "avatarSquare",
            "avatarCircular",
            "textOrdered",
            "secondNarrower",
            "mediaTall",
            "cardStacked",
            "hasPulse",
        ] {
            assert_eq!(
                audit.get(key).and_then(serde_json::Value::as_bool),
                Some(true),
                "Web skeleton check {key} failed: {audit}"
            );
        }
    });
}
