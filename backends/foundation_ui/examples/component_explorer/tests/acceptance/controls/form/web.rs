//! Run the shared Form executable specification against the live Web host.

use std::future::{ready, Future};
use std::path::PathBuf;

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;
use foundation_ui::components::fields::CalendarDate;

use super::{
    protocol::{FormPanel, FormSizeOption, Input, Rect},
    spec::FormSpec,
};
use crate::browser::{
    assert_no_browser_errors, assert_rendered_control, click, open_component_route, read,
    run_browser, wait_until_ready, POLL, TIMEOUT,
};

const SETTLE_MS: u64 = 40;
const REACTIVE_TIMEOUT_MS: u64 = 4_000;

fn size_id(option: FormSizeOption) -> &'static str {
    match option {
        FormSizeOption::XSmall => "form-size-xsmall",
        FormSizeOption::Small => "form-size-small",
        FormSizeOption::Medium => "form-size-medium",
        FormSizeOption::Large => "form-size-large",
    }
}

fn parse_css_rgba(raw: &str) -> Option<[f32; 4]> {
    let trimmed = raw.trim();
    let inner = trimmed
        .strip_prefix("rgba(")
        .or_else(|| trimmed.strip_prefix("rgb("))?
        .strip_suffix(')')?;
    let parts: Vec<f32> = inner
        .split([',', '/'])
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(|part| part.parse::<f32>().ok())
        .collect::<Option<Vec<_>>>()?;
    match parts.as_slice() {
        [r, g, b] => Some([r / 255.0, g / 255.0, b / 255.0, 1.0]),
        [r, g, b, a] => Some([r / 255.0, g / 255.0, b / 255.0, *a]),
        _ => None,
    }
}

struct WebForm<'a> {
    page: &'a Page<'a>,
}

impl WebForm<'_> {
    fn settle(&self) {
        self.page
            .wait_for_reactive(SETTLE_MS, REACTIVE_TIMEOUT_MS)
            .expect("Wait for reactive frame to settle");
    }

    fn wait_for_element(&self, id: &str) -> bool {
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
        .is_ok()
    }

    fn arm_mutation_watch(&self) {
        let _ = self.page.eval(
            "(() => { \
                window.__eweFormMutated = false; \
                if (window.__eweFormObserver) { \
                    window.__eweFormObserver.disconnect(); \
                } \
                const root = document.getElementById('application') || document.body; \
                const obs = new MutationObserver((records) => { \
                    if (records.some((r) => !(r.type === 'attributes' && r.attributeName === 'value'))) { \
                        window.__eweFormMutated = true; \
                    } \
                }); \
                obs.observe(root, { childList: true, subtree: true, attributes: true, characterData: true }); \
                window.__eweFormObserver = obs; \
            })()",
        );
    }

    fn wait_for_mutation(&self, context: &str) {
        let _ =
            block_on_future_scoped(self.page.wait_for_observation(context, TIMEOUT, POLL, || {
                self.page
                    .eval("window.__eweFormMutated === true")
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            }));
        let _ = self.page.eval(
            "(() => { \
                if (window.__eweFormObserver) { \
                    window.__eweFormObserver.disconnect(); \
                    window.__eweFormObserver = null; \
                } \
            })()",
        );
        self.settle();
    }

    fn click_and_wait(&self, id: &str) -> bool {
        if !self.wait_for_element(id) {
            return false;
        }
        self.arm_mutation_watch();
        click(self.page, id);
        self.wait_for_mutation(&format!("click #{id}"));
        true
    }

    fn cdp_click_visible(&self, selector: &str) {
        assert_rendered_control(self.page, selector);
        let quoted = serde_json::to_string(selector)
            .unwrap_or_else(|error| panic!("Encode selector {selector}: {error}"));
        let point = self
            .page
            .eval(&format!(
                "(() => {{ \
                    const el = document.querySelector({quoted}); \
                    const r = el.getBoundingClientRect(); \
                    return {{ x: r.left + r.width / 2, y: r.top + r.height / 2 }}; \
                }})()"
            ))
            .unwrap_or_else(|error| panic!("Read bounds for {selector}: {error}"));
        let x = point
            .get("x")
            .and_then(serde_json::Value::as_f64)
            .expect("x coordinate");
        let y = point
            .get("y")
            .and_then(serde_json::Value::as_f64)
            .expect("y coordinate");
        self.arm_mutation_watch();
        self.page.mouse_move(x, y).unwrap();
        self.page.mouse_down(x, y).unwrap();
        self.page.mouse_up(x, y).unwrap();
        self.wait_for_mutation(&format!("CDP click {selector}"));
    }

    fn read_draft(&self, id: &str) -> Option<String> {
        self.page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{id}'); \
                    if (!el) return null; \
                    if ('value' in el) return String(el.value); \
                    return el.textContent ?? null; \
                }})()"
            ))
            .ok()
            .and_then(|value| value.as_str().map(ToOwned::to_owned))
    }
}

impl FormPanel for WebForm<'_> {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        let ok = match input {
            Input::OpenForm => {
                if !self.wait_for_element("Form") {
                    return ready(false);
                }
                click(self.page, "Form");
                read(self.page, "panel-title", "Form");
                self.settle();
                true
            }
            Input::ToggleTheme => self.click_and_wait("catalog-theme"),
            Input::OpenSizeMenu => self.click_and_wait("form-size"),
            Input::SelectSize(opt) => self.click_and_wait(size_id(opt)),
            Input::OpenOptions => self.click_and_wait("form-options"),
            Input::ToggleHorizontal => self.click_and_wait("form-option-horizontal"),
            Input::ToggleColumns => self.click_and_wait("form-option-columns"),
            Input::OpenTitleSelect => self.click_and_wait("form-title-select-trigger"),
            Input::SelectTitle(title) => self.click_and_wait(&format!("form-title-select-{title}")),
            Input::TypeInto(id, text) => {
                if !self.wait_for_element(id) {
                    return ready(false);
                }
                let locator = self.page.locator(&format!("#{id}"));
                locator.scroll_into_view().unwrap();
                locator.click().unwrap();
                let _ = self.page.eval(&format!(
                    "(() => {{ const el = document.getElementById('{id}'); if (el && typeof el.select === 'function') el.select(); }})()"
                ));
                locator.press("Backspace").unwrap();
                locator.fill(text).unwrap();
                self.settle();
                true
            }
            Input::AppendInto(id, suffix) => {
                if !self.wait_for_element(id) {
                    return ready(false);
                }
                let locator = self.page.locator(&format!("#{id}"));
                locator.scroll_into_view().unwrap();
                locator.fill(suffix).unwrap();
                self.settle();
                true
            }
            Input::OpenBirthday => self.click_and_wait("form-birthday-open"),
            Input::SelectBirthdayDay(y, m, d) => {
                self.click_and_wait(&format!("form-birthday-{y:04}-{m:02}-{d:02}"))
            }
            Input::ToggleNewsletter => self.click_and_wait("form-newsletter"),
            Input::ToggleFutureEvents => self.click_and_wait("form-future-events"),
            Input::OpenColor => self.click_and_wait("form-theme-color"),
            Input::SelectColorSwatch(id) => self.click_and_wait(id),
        };
        ready(ok)
    }

    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        let text = self
            .page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{name}'); \
                    if (!el) return null; \
                    const direct = (el.textContent || '').trim(); \
                    if (direct.length > 0) return direct; \
                    const labelFor = document.querySelector(`label[for='${{el.id}}']`); \
                    if (labelFor) {{ \
                        const t = (labelFor.textContent || '').trim(); \
                        if (t.length > 0) return t; \
                    }} \
                    const parentLabel = el.closest('label'); \
                    if (parentLabel) {{ \
                        const t = (parentLabel.textContent || '').trim(); \
                        if (t.length > 0) return t; \
                    }} \
                    const aria = el.getAttribute('aria-label'); \
                    if (aria && aria.trim().length > 0) return aria.trim(); \
                    return direct; \
                }})()"
            ))
            .ok()
            .and_then(|value| value.as_str().map(ToOwned::to_owned));
        ready(text)
    }

    fn draft(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(self.read_draft(name))
    }

    fn placeholder(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        let value = self
            .page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{name}'); \
                    if (!el) return null; \
                    return el.getAttribute('placeholder') ?? el.placeholder ?? null; \
                }})()"
            ))
            .ok()
            .and_then(|raw| raw.as_str().map(ToOwned::to_owned));
        ready(value)
    }

    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>> {
        let rect = self
            .page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{name}'); \
                    if (!el) return null; \
                    const r = el.getBoundingClientRect(); \
                    return {{ left: r.left, top: r.top, width: r.width, height: r.height }}; \
                }})()"
            ))
            .ok()
            .and_then(|value| {
                #[allow(
                    clippy::cast_possible_truncation,
                    reason = "CSS pixel bounds fit cleanly in f32"
                )]
                Some(Rect {
                    left: value.get("left")?.as_f64()? as f32,
                    top: value.get("top")?.as_f64()? as f32,
                    width: value.get("width")?.as_f64()? as f32,
                    height: value.get("height")?.as_f64()? as f32,
                })
            });
        ready(rect)
    }

    fn has_node(&mut self, name: &str) -> impl Future<Output = bool> {
        let found = self
            .page
            .eval(&format!("document.getElementById('{name}') !== null"))
            .ok()
            .and_then(|value| value.as_bool())
            .unwrap_or(false);
        ready(found)
    }

    fn is_checked(&mut self, name: &str) -> impl Future<Output = Option<bool>> {
        let checked = self
            .page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{name}'); \
                    if (!el) return null; \
                    if (el.tagName === 'INPUT') return Boolean(el.checked); \
                    const aria = el.getAttribute('aria-checked'); \
                    if (aria === 'true') return true; \
                    if (aria === 'false') return false; \
                    const inner = el.querySelector('input[type=checkbox], [role=switch], [role=checkbox]'); \
                    if (inner) {{ \
                        if (inner.tagName === 'INPUT') return Boolean(inner.checked); \
                        return inner.getAttribute('aria-checked') === 'true'; \
                    }} \
                    return null; \
                }})()"
            ))
            .ok()
            .and_then(|value| value.as_bool());
        ready(checked)
    }

    fn is_dark(&mut self) -> impl Future<Output = bool> {
        let dark = self
            .page
            .eval(
                "(() => { \
                    const htmlTheme = document.documentElement.dataset.theme; \
                    const baseDark = htmlTheme === 'dark' || document.documentElement.classList.contains('dark'); \
                    const opposite = document.getElementById('component-catalog')?.classList.contains('gallery-opposite') ?? false; \
                    return baseDark !== opposite; \
                })()",
            )
            .ok()
            .and_then(|value| value.as_bool())
            .unwrap_or(false);
        ready(dark)
    }

    fn fill_color(&mut self, name: &str) -> impl Future<Output = Option<[f32; 4]>> {
        let raw = self
            .page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{name}'); \
                    if (!el) return null; \
                    return getComputedStyle(el).backgroundColor; \
                }})()"
            ))
            .ok()
            .and_then(|value| value.as_str().map(ToOwned::to_owned));
        ready(raw.as_deref().and_then(parse_css_rgba))
    }

    fn border_color(&mut self, name: &str) -> impl Future<Output = Option<[f32; 4]>> {
        let raw = self
            .page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{name}'); \
                    if (!el) return null; \
                    return getComputedStyle(el).borderTopColor; \
                }})()"
            ))
            .ok()
            .and_then(|value| value.as_str().map(ToOwned::to_owned));
        ready(raw.as_deref().and_then(parse_css_rgba))
    }
}

macro_rules! register_web_case {
    ($scenario:ident) => {
        #[test]
        fn $scenario() {
            let ctx = foundation_core::env::host();
            ctx.store(component_explorer::CalendarToday(
                CalendarDate::new(2026, 12, 16).expect("Valid test date"),
            ));
            let app = component_explorer::server::app(ctx.clone()).unwrap();
            run_browser(app, ctx, |_, page, address| {
                page.set_viewport(1141, 1399).unwrap();
                page.goto(address).unwrap();
                wait_until_ready(page);
                let mut driver = WebForm { page };
                block_on_future_scoped(FormSpec::new(&mut driver).$scenario());
                assert_no_browser_errors(page, stringify!($scenario));
            });
        }
    };
}

register_web_case!(open_and_inspect_initial_values);
register_web_case!(title_options_and_selection);
register_web_case!(horizontal_and_multiple_columns);
register_web_case!(linked_choices_birthday_and_color);
register_web_case!(sizes_scale_email_height);
register_web_case!(headings_and_descriptions);

#[test]
fn direct_route_title_droplist_real_cdp_and_full_controls() {
    let ctx = foundation_core::env::host();
    ctx.store(component_explorer::CalendarToday(
        CalendarDate::new(2026, 12, 16).expect("Valid test date"),
    ));
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        page.set_viewport(1141, 1399).unwrap();
        open_component_route(page, address, "form", "Form");
        let driver = WebForm { page };
        driver.settle();

        for selector in [
            "#form-size",
            "#form-options",
            "#form-title-select-trigger",
            "#form-name",
            "#form-email",
            "#form-bio",
            "#form-birthday-open",
            "#form-newsletter",
            "#form-theme-color",
            "#form-future-events",
        ] {
            assert_rendered_control(page, selector);
        }

        // Verify Theme color trigger spans full width matching Email input.
        let widths = page
            .eval(
                "(() => { \
                    const email = document.getElementById('form-email').getBoundingClientRect().width; \
                    const color = document.getElementById('form-theme-color').getBoundingClientRect().width; \
                    return { email, color }; \
                })()",
            )
            .expect("Measure email and color widths");
        let email_w = widths["email"].as_f64().expect("email width");
        let color_w = widths["color"].as_f64().expect("color width");
        assert!(
            (email_w - color_w).abs() <= 4.0,
            "Theme color trigger ({color_w}px) must match Email input width ({email_w}px)"
        );

        // Verify Bio textarea uses UI sans-serif font matching Email input.
        let fonts = page
            .eval(
                "(() => { \
                    const email = getComputedStyle(document.getElementById('form-email')).fontFamily; \
                    const bio = getComputedStyle(document.getElementById('form-bio')).fontFamily; \
                    return { email, bio }; \
                })()",
            )
            .expect("Read computed font families");
        assert_eq!(
            fonts["bio"].as_str(),
            fonts["email"].as_str(),
            "Bio textarea must inherit UI font family instead of monospace"
        );

        let critic_dir = std::env::var_os("EWE_FORM_CRITIC_DIR").map(PathBuf::from);
        if let Some(dir) = &critic_dir {
            std::fs::create_dir_all(dir).expect("Create critic capture directory");
            page.screenshot(dir.join("web-form-light-full.png"))
                .expect("Capture light full page");
        }

        // Open title droplist with real CDP pointer input and verify popup is unclipped and hit-testable.
        driver.cdp_click_visible("#form-title-select-trigger");
        assert_rendered_control(page, "#form-title-select-menu");
        for opt in ["mr", "mrs", "ms", "dr"] {
            assert_rendered_control(page, &format!("label:has(#form-title-select-{opt})"));
        }
        let menu_height = page
            .eval(
                "document.getElementById('form-title-select-menu').getBoundingClientRect().height",
            )
            .expect("Measure title select menu height")
            .as_f64()
            .expect("menu height");
        assert!(
            menu_height >= 100.0,
            "Title droplist popup must not be clipped by InputGroup (height={menu_height}px)"
        );

        if let Some(dir) = &critic_dir {
            page.screenshot(dir.join("web-form-light-title-open.png"))
                .expect("Capture light open title droplist");
        }

        // Select "Dr." with real CDP pointer input and verify trigger updates and popup closes.
        driver.cdp_click_visible("label:has(#form-title-select-dr)");
        read(page, "form-title-select-trigger", "Dr.");
        assert_eq!(
            page.eval("document.getElementById('form-title-select-menu') === null")
                .expect("Check title popup closed")
                .as_bool(),
            Some(true),
            "Title droplist popup must close after selecting Dr."
        );

        // Re-open title droplist and select "Mr." with real CDP pointer input.
        driver.cdp_click_visible("#form-title-select-trigger");
        assert_rendered_control(page, "#form-title-select-menu");
        driver.cdp_click_visible("label:has(#form-title-select-mr)");
        read(page, "form-title-select-trigger", "Mr.");
        assert_eq!(
            page.eval("document.getElementById('form-title-select-menu') === null")
                .expect("Check title popup closed after Mr.")
                .as_bool(),
            Some(true),
            "Title droplist popup must close after selecting Mr."
        );

        if let Some(dir) = &critic_dir {
            page.screenshot(dir.join("web-form-light-after-mr.png"))
                .expect("Capture light after selecting Mr.");
        }

        // Verify Size menu uses clean Menu rows and updates size.
        driver.cdp_click_visible("#form-size");
        assert_rendered_control(page, "#form-size-menu");
        if let Some(dir) = &critic_dir {
            page.screenshot(dir.join("web-form-light-size-menu.png"))
                .expect("Capture light size menu");
        }
        driver.cdp_click_visible("#form-size-large");
        read(page, "form-size", "Size: Large");
        driver.cdp_click_visible("#form-size");
        driver.cdp_click_visible("#form-size-medium");
        read(page, "form-size", "Size: Medium");

        // Verify Theme color HSLA tab renders sliders without errors.
        driver.cdp_click_visible("#form-theme-color");
        assert_rendered_control(page, "#form-color-popup");
        driver.cdp_click_visible("#form-color-tab-hsla");
        assert_rendered_control(page, "#form-color-hue");
        driver.cdp_click_visible("#form-color-tab-palette");
        driver.cdp_click_visible("#form-color-shade-ef4444");
        read(page, "form-theme-color-value", "#EF4444");

        // Switch to Dark mode and capture full page + open title droplist.
        driver.cdp_click_visible("#catalog-theme");
        if let Some(dir) = &critic_dir {
            page.screenshot(dir.join("web-form-dark-full.png"))
                .expect("Capture dark full page");
            driver.cdp_click_visible("#form-title-select-trigger");
            assert_rendered_control(page, "#form-title-select-menu");
            page.screenshot(dir.join("web-form-dark-title-open.png"))
                .expect("Capture dark open title droplist");
            driver.cdp_click_visible("label:has(#form-title-select-ms)");
            read(page, "form-title-select-trigger", "Ms.");
        }

        assert_no_browser_errors(
            page,
            "direct_route_title_droplist_real_cdp_and_full_controls",
        );
    });
}
