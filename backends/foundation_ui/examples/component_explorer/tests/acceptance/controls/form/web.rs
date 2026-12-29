//! Run the shared Form executable specification against the live Web host.

use std::future::{ready, Future};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;
use foundation_ui::components::fields::CalendarDate;

use super::{
    protocol::{FormPanel, FormSizeOption, Input, Rect},
    spec::FormSpec,
};
use crate::browser::{click, read, run_browser, wait_until_ready, POLL, TIMEOUT};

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
                let _ = self.page.eval(&format!(
                    "(() => {{ const el = document.getElementById('{id}'); if (el && 'value' in el) el.value = ''; }})()"
                ));
                let locator = self.page.locator(&format!("#{id}"));
                locator.scroll_into_view().unwrap();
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
