//! Run the shared `Tag` acceptance scenarios against the live Web host.

use std::{
    future::{ready, Future},
    time::Duration,
};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    live_protocol::{Check, Input, LiveTagPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::browser::{
    assert_rendered_control, click, open_component_route, read, run_browser, wait_until_ready,
    POLL, TIMEOUT,
};

const SIZE_IDS: [&str; 4] = [
    "tag-size-xsmall",
    "tag-size-small",
    "tag-size-medium",
    "tag-size-large",
];

struct WebTag<'a> {
    page: &'a Page<'a>,
}

impl WebTag<'_> {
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
        assert_rendered_control(self.page, &format!("#{id}"));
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
                    const labelEl = document.querySelector(`label[for='${{ids[i]}}']`) || el.closest('label');
                    const rawText = labelEl ? labelEl.textContent : (el.getAttribute('aria-label') || el.textContent || '');
                    const text = rawText.replace('✓', '').trim();
                    const checked = el.tagName === 'INPUT'
                        ? Boolean(el.checked)
                        : (el.getAttribute('aria-checked') === 'true'
                            || el.getAttribute('aria-pressed') === 'true'
                            || el.dataset.checked === 'true');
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

impl LiveTagPanel for WebTag<'_> {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::OpenSizes => self.click_id("tag-size"),
            Input::ChooseSize(size) => self.click_id(size.id()),
            Input::Click(id) => self.click_id(id),
            Input::ToggleTheme => self.click_id("catalog-theme"),
        }
        ready(())
    }

    fn verify(&mut self, check: Check) -> impl Future<Output = ()> {
        match check {
            Check::SizeMenuClosed => self.verify_absent("tag-size-choices"),
            Check::SizesMenu(expected) => {
                self.verify_checkable_menu("tag-size-choices", &SIZE_IDS, expected);
            }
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
        click(page, "Tag");
        read(page, "panel-title", "Tag");
        let mut driver = WebTag { page };
        block_on_future_scoped(run_scenario(&mut driver, scenario));
    });
}

#[test]
fn all_sections_and_variants_render() {
    run_web_case(Scenario::AllSectionsAndVariantsRender);
}

#[test]
fn toolbar_size_menu_updates_tag_sizes() {
    run_web_case(Scenario::ToolbarSizeMenuUpdatesTagSizes);
}

#[test]
fn tag_chips_remain_non_interactive() {
    run_web_case(Scenario::TagChipsRemainNonInteractive);
}

#[test]
fn theme_toggle_preserves_tag_sections() {
    run_web_case(Scenario::ThemeTogglePreservesTagSections);
}

#[test]
fn tag_geometry_shapes_and_sizes_hold_on_web() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        page.goto(address).unwrap();
        wait_until_ready(page);
        click(page, "Tag");
        read(page, "panel-title", "Tag");

        let audit = page
            .eval(
                "(() => { \
                    const filled = document.getElementById('tag-filled-primary'); \
                    const outline = document.getElementById('tag-outline-primary'); \
                    const rounded = document.getElementById('tag-rounded-primary'); \
                    const square = document.getElementById('tag-square-primary'); \
                    const radius = (el) => el ? parseFloat(getComputedStyle(el).borderTopLeftRadius) : -1; \
                    const bg = (el) => el ? getComputedStyle(el).backgroundColor : ''; \
                    const fr = filled ? filled.getBoundingClientRect() : null; \
                    return { \
                        filledNonZero: Boolean(fr && fr.width > 0 && fr.height > 0), \
                        outlineDifferentBg: bg(filled) !== bg(outline), \
                        pillRadiusGreaterThanSoft: radius(rounded) > radius(filled), \
                        softRadiusGreaterThanSquare: radius(filled) > radius(square), \
                        squareZeroRadius: radius(square) === 0, \
                        mediumHeight: fr ? fr.height : 0, \
                    }; \
                })()",
            )
            .expect("Audit Web tag shapes and geometry");

        for key in [
            "filledNonZero",
            "outlineDifferentBg",
            "pillRadiusGreaterThanSoft",
            "softRadiusGreaterThanSquare",
            "squareZeroRadius",
        ] {
            assert_eq!(
                audit.get(key).and_then(serde_json::Value::as_bool),
                Some(true),
                "Web tag check {key} failed: {audit}"
            );
        }

        let medium_height = audit
            .get("mediumHeight")
            .and_then(serde_json::Value::as_f64)
            .unwrap_or(0.0);

        let driver = WebTag { page };
        driver.click_id("tag-size");
        driver.click_id("tag-size-small");
        driver.verify_text("tag-size", "Size: Small");
        let small_height = page
            .eval("document.getElementById('tag-filled-primary')?.getBoundingClientRect().height ?? 0")
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0);
        assert!(
            small_height > 0.0 && small_height < medium_height,
            "Small tag height ({small_height}) must be smaller than Medium ({medium_height})"
        );

        driver.click_id("tag-size");
        driver.click_id("tag-size-large");
        driver.verify_text("tag-size", "Size: Large");
        let large_height = page
            .eval("document.getElementById('tag-filled-primary')?.getBoundingClientRect().height ?? 0")
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0);
        assert!(
            large_height > medium_height,
            "Large tag height ({large_height}) must be larger than Medium ({medium_height})"
        );
    });
}

#[test]
fn direct_tag_route_renders_controls() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        open_component_route(page, address, "tag", "Tag");
        let driver = WebTag { page };
        driver.wait_for_element("tag-size");
        assert_rendered_control(page, "#tag-size");
        assert_rendered_control(page, "#tag-filled-primary");
        assert_rendered_control(page, "#tag-outline-primary");
        assert_rendered_control(page, "#tag-rounded-primary");
    });
}
