//! Run the shared `Image` acceptance scenarios against the live Web host.

use std::{
    future::{ready, Future},
    time::Duration,
};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    live_protocol::{Check, Input, LiveImagePanel},
    live_spec::{run_scenario, Scenario},
};
use crate::browser::{
    assert_rendered_control, click, open_component_route, read, run_browser, wait_until_ready,
    POLL, TIMEOUT,
};

struct WebImage<'a> {
    page: &'a Page<'a>,
}

impl WebImage<'_> {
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
        assert_rendered_control(self.page, &format!("#{id}"));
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
}

impl LiveImagePanel for WebImage<'_> {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::ToggleTheme => self.click_id("catalog-theme"),
        }
        ready(())
    }

    fn verify(&mut self, check: Check) -> impl Future<Output = ()> {
        match check {
            Check::Visible(id) => self.verify_visible(id),
            Check::Absent(id) => self.verify_absent(id),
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
        click(page, "Image");
        read(page, "panel-title", "Image");
        let mut driver = WebImage { page };
        block_on_future_scoped(run_scenario(&mut driver, scenario));
    });
}

#[test]
fn initial_remote_svg_section_renders() {
    run_web_case(Scenario::InitialRemoteSvgSectionRenders);
}

#[test]
fn theme_toggle_preserves_image_section() {
    run_web_case(Scenario::ThemeTogglePreservesImageSection);
}

#[test]
fn image_geometry_source_and_accessibility_hold_on_web() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        page.goto(address).unwrap();
        wait_until_ready(page);
        click(page, "Image");
        read(page, "panel-title", "Image");

        let driver = WebImage { page };
        driver.verify_visible("image-svg");

        block_on_future_scoped(page.wait_for_observation(
            "image-svg loaded",
            TIMEOUT,
            POLL,
            || {
                page.eval(
                    "(() => { \
                        const el = document.getElementById('image-svg'); \
                        if (!el) return false; \
                        const img = el.tagName === 'IMG' ? el : el.querySelector('img'); \
                        return Boolean(img && img.complete && img.naturalWidth > 0 && img.naturalHeight > 0); \
                    })()",
                )
                .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .expect("Wait for #image-svg to finish loading on Web");

        let audit = page
            .eval(
                "(() => { \
                    const el = document.getElementById('image-svg'); \
                    const frame = document.getElementById('image-svg-frame'); \
                    const outer = document.getElementById('image-svg-outer'); \
                    const img = el && el.tagName === 'IMG' ? el : el?.querySelector('img'); \
                    const imgStyle = img ? getComputedStyle(img) : null; \
                    const frameStyle = frame ? getComputedStyle(frame) : null; \
                    const src = img?.getAttribute('src') ?? ''; \
                    const alt = img?.getAttribute('alt') ?? el?.getAttribute('aria-label') ?? ''; \
                    const w = imgStyle ? parseFloat(imgStyle.width) : 0; \
                    const h = imgStyle ? parseFloat(imgStyle.height) : 0; \
                    const fw = frameStyle ? parseFloat(frameStyle.width) : 0; \
                    const fh = frameStyle ? parseFloat(frameStyle.height) : 0; \
                    const radius = frameStyle ? parseFloat(frameStyle.borderTopLeftRadius) : 0; \
                    return { \
                        sourceOk: src.endsWith('/explorer-media/sdk.svg'), \
                        altOk: alt === 'Python and Rust artwork', \
                        sizeOk: Math.abs(w - 152) <= 2 && Math.abs(h - 92) <= 2, \
                        fitOk: imgStyle?.objectFit === 'contain', \
                        frameOk: fw > 0 && Math.abs(fh - 180) <= 2 && Math.abs(radius - 8) <= 1, \
                        outerOk: Boolean(outer && outer.getBoundingClientRect().height > 0), \
                    }; \
                })()",
            )
            .expect("Audit Web Image source, accessibility, sizing, and frame geometry");

        for key in ["sourceOk", "altOk", "sizeOk", "fitOk", "frameOk", "outerOk"] {
            assert_eq!(
                audit.get(key).and_then(serde_json::Value::as_bool),
                Some(true),
                "Web Image check {key} failed: {audit}"
            );
        }
    });
}

#[test]
fn direct_image_route_renders_controls() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        open_component_route(page, address, "image", "Image");
        let driver = WebImage { page };
        driver.wait_for_element("image-svg-outer");
        assert_rendered_control(page, "#image-svg-outer");
        assert_rendered_control(page, "#image-svg-frame");
        assert_rendered_control(page, "#image-svg");
    });
}
