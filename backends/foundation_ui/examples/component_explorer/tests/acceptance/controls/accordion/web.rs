//! Run the shared Accordion executable specification against the live Web host.

use std::{
    future::{ready, Future},
    time::Duration,
};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    dsl::Steps,
    protocol::{Panel, Rect},
};
use crate::browser::{click, read, run_browser, wait_until_ready, POLL, TIMEOUT};

const VIEWPORT_WIDTH: u32 = 1141;
const VIEWPORT_HEIGHT: u32 = 1399;
const SETTLE_MS: u64 = 40;
const REACTIVE_TIMEOUT_MS: u64 = 4_000;

struct WebAccordion<'a> {
    page: &'a Page<'a>,
}

impl WebAccordion<'_> {
    fn settle(&self) {
        self.page
            .wait_for_reactive(SETTLE_MS, REACTIVE_TIMEOUT_MS)
            .expect("Wait for reactive frame to settle");
    }

    fn is_enabled(&self, id: &str) -> bool {
        self.page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{id}'); \
                    return !!el && !el.disabled && el.getAttribute('aria-disabled') !== 'true'; \
                }})()"
            ))
            .ok()
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
    }

    fn wait_for_element(&self, id: &str) {
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("element #{id}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&format!("document.getElementById('{id}') !== null"))
                    .map(|v| (v.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|e| panic!("Wait for element #{id}: {e}"));
    }

    fn arm_mutation_watch(&self) {
        let _ = self.page.eval(
            "(() => { \
                window.__eweAccordionMutated = false; \
                if (window.__eweAccordionObserver) { \
                    window.__eweAccordionObserver.disconnect(); \
                } \
                const root = document.getElementById('accordion-demo') || document.body; \
                const obs = new MutationObserver(() => { window.__eweAccordionMutated = true; }); \
                obs.observe(root, { childList: true, subtree: true, attributes: true, characterData: true }); \
                window.__eweAccordionObserver = obs; \
            })()",
        );
    }

    fn wait_for_mutation(&self, context: &str) {
        let _ =
            block_on_future_scoped(self.page.wait_for_observation(context, TIMEOUT, POLL, || {
                self.page
                    .eval("window.__eweAccordionMutated === true")
                    .map(|v| (v.as_bool() == Some(true)).then_some(()))
            }));
        let _ = self.page.eval(
            "(() => { \
                if (window.__eweAccordionObserver) { \
                    window.__eweAccordionObserver.disconnect(); \
                    window.__eweAccordionObserver = null; \
                } \
            })()",
        );
        self.settle();
    }

    #[allow(dead_code)]
    fn parse_rgba(color: &str) -> Option<[u8; 4]> {
        let trimmed = color.trim();
        let inner = trimmed
            .strip_prefix("rgba(")
            .or_else(|| trimmed.strip_prefix("rgb("))?
            .strip_suffix(')')?;
        let parts: Vec<&str> = inner.split(',').map(str::trim).collect();
        if parts.len() < 3 {
            return None;
        }
        let r: u8 = parts[0].parse().ok()?;
        let g: u8 = parts[1].parse().ok()?;
        let b: u8 = parts[2].parse().ok()?;
        let a: u8 = if let Some(alpha_str) = parts.get(3) {
            let alpha: f32 = alpha_str.parse().ok()?;
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let byte = (alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
            byte
        } else {
            255
        };
        if a == 0 {
            return None;
        }
        Some([r, g, b, a])
    }
}

impl Panel for WebAccordion<'_> {
    fn click(&mut self, name: &str) -> impl Future<Output = ()> {
        self.wait_for_element(name);
        if self.is_enabled(name) {
            self.arm_mutation_watch();
            click(self.page, name);
            self.wait_for_mutation(&format!("DOM mutation after clicking #{name}"));
        } else {
            let _ = self
                .page
                .eval(&format!("document.getElementById('{name}')?.click()"));
            self.settle();
        }
        ready(())
    }

    fn enable_motion(&mut self) -> impl Future<Output = ()> {
        ready(())
    }

    fn angle(&self, _name: &str) -> impl Future<Output = Option<f32>> {
        ready(None)
    }

    fn advance(&mut self, _duration: Duration) -> impl Future<Output = ()> {
        ready(())
    }

    fn focus(&mut self, name: &str) -> impl Future<Output = bool> {
        let focused = self
            .page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{name}'); \
                    if (!el || el.disabled || el.getAttribute('aria-disabled') === 'true') return false; \
                    el.focus(); \
                    return document.activeElement === el; \
                }})()"
            ))
            .ok()
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        ready(focused)
    }

    fn key(&mut self, key: &str) -> impl Future<Output = ()> {
        let mapped = match key {
            "escape" => "Escape",
            "enter" => "Enter",
            "space" => " ",
            "tab" => "Tab",
            "down" => "ArrowDown",
            "up" => "ArrowUp",
            other => other,
        };
        let target = block_on_future_scoped(self.focused())
            .map_or_else(|| "body".to_owned(), |id| format!("#{id}"));
        self.page
            .locator(&target)
            .press(mapped)
            .unwrap_or_else(|e| panic!("Press {mapped} on {target}: {e}"));
        self.settle();
        ready(())
    }

    fn focused(&mut self) -> impl Future<Output = Option<String>> {
        let active = self
            .page
            .eval("document.activeElement?.id || null")
            .ok()
            .and_then(|v| v.as_str().map(str::to_owned))
            .filter(|id| !id.is_empty());
        ready(active)
    }

    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        let value = self
            .page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{name}'); \
                    if (!el) return null; \
                    const target = (el.tagName === 'INPUT' && el.parentElement?.tagName === 'LABEL') \
                        ? el.parentElement : el; \
                    const r = target.getBoundingClientRect(); \
                    if (r.width <= 0 || r.height <= 0) return null; \
                    return (target.textContent || '').trim(); \
                }})()"
            ))
            .ok()
            .and_then(|v| v.as_str().map(str::to_owned));
        ready(value)
    }

    fn image(&self, name: &str) -> impl Future<Output = Option<String>> {
        let src = self
            .page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{name}'); \
                    if (!el) return null; \
                    const img = el.tagName === 'IMG' ? el : el.querySelector('img'); \
                    if (img) return img.getAttribute('src') || img.getAttribute('alt') || null; \
                    return el.getAttribute('data-icon') || el.getAttribute('src') || null; \
                }})()"
            ))
            .ok()
            .and_then(|v| v.as_str().map(str::to_owned));
        let stem = src.and_then(|value| {
            let trimmed = value.trim();
            if trimmed.is_empty() {
                return None;
            }
            Some(
                trimmed
                    .rsplit('/')
                    .next()
                    .unwrap_or(trimmed)
                    .trim_end_matches(".svg")
                    .to_owned(),
            )
        });
        ready(stem)
    }

    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>> {
        let val = self
            .page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{name}'); \
                    if (!el) return null; \
                    const target = (el.tagName === 'INPUT' && el.parentElement?.tagName === 'LABEL') \
                        ? el.parentElement : el; \
                    const r = target.getBoundingClientRect(); \
                    if (r.width <= 0 || r.height <= 0) return null; \
                    return {{ x: r.left, y: r.top, width: r.width, height: r.height }}; \
                }})()"
            ))
            .ok();
        let rect = val.and_then(|v| {
            let obj = v.as_object()?;
            #[allow(clippy::cast_possible_truncation)]
            Some(Rect {
                x: obj.get("x")?.as_f64()? as f32,
                y: obj.get("y")?.as_f64()? as f32,
                width: obj.get("width")?.as_f64()? as f32,
                height: obj.get("height")?.as_f64()? as f32,
            })
        });
        ready(rect)
    }

    fn expanded(&mut self, name: &str) -> impl Future<Output = Option<bool>> {
        let state = self
            .page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{name}'); \
                    if (!el) return null; \
                    const raw = el.getAttribute('aria-expanded') \
                        ?? el.getAttribute('expanded') \
                        ?? el.dataset.expanded; \
                    if (raw === 'true') return true; \
                    if (raw === 'false') return false; \
                    return null; \
                }})()"
            ))
            .ok()
            .and_then(|v| v.as_bool());
        ready(state)
    }

    fn selected(&mut self, name: &str) -> impl Future<Output = Option<bool>> {
        let state = self
            .page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{name}'); \
                    if (!el) return null; \
                    const raw = el.getAttribute('aria-selected') \
                        ?? el.getAttribute('aria-pressed') \
                        ?? el.getAttribute('selected') \
                        ?? el.dataset.selected; \
                    if (raw === 'true') return true; \
                    if (raw === 'false') return false; \
                    return el.classList.contains('accordion-selected'); \
                }})()"
            ))
            .ok()
            .and_then(|v| v.as_bool());
        ready(state)
    }

    fn checked(&mut self, name: &str) -> impl Future<Output = Option<bool>> {
        let state = self
            .page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{name}'); \
                    if (!el) return null; \
                    const raw = el.getAttribute('aria-checked') ?? el.dataset.checked; \
                    if (raw === 'true') return true; \
                    if (raw === 'false') return false; \
                    if (typeof el.checked === 'boolean') return el.checked; \
                    const input = el.querySelector('input[type=\"checkbox\"], [role=\"switch\"], [role=\"checkbox\"]'); \
                    if (!input) return null; \
                    const inner = input.getAttribute('aria-checked'); \
                    if (inner === 'true') return true; \
                    if (inner === 'false') return false; \
                    if (typeof input.checked === 'boolean') return input.checked; \
                    return null; \
                }})()"
            ))
            .ok()
            .and_then(|v| v.as_bool());
        ready(state)
    }

    fn outlined(&mut self, name: &str) -> impl Future<Output = bool> {
        let outlined = block_on_future_scoped(self.outline_color(name)).is_some();
        ready(outlined)
    }

    fn outline_color(&mut self, name: &str) -> impl Future<Output = Option<[u8; 4]>> {
        let color = self
            .page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{name}'); \
                    if (!el) return null; \
                    const s = getComputedStyle(el); \
                    if (parseFloat(s.borderTopWidth) <= 0) return null; \
                    return s.borderTopColor; \
                }})()"
            ))
            .ok()
            .and_then(|v| v.as_str().map(str::to_owned));
        ready(color.as_deref().and_then(Self::parse_rgba))
    }

    fn fills(&mut self, name: &str) -> impl Future<Output = Vec<[u8; 4]>> {
        let Some(color) = self
            .page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{name}'); \
                    if (!el) return null; \
                    return getComputedStyle(el).backgroundColor; \
                }})()"
            ))
            .ok()
            .and_then(|v| v.as_str().map(str::to_owned))
        else {
            return ready(Vec::new());
        };
        ready(Self::parse_rgba(&color).into_iter().collect())
    }
}

fn run_web_case(run: impl FnOnce(&Page<'_>)) {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        page.set_viewport(VIEWPORT_WIDTH, VIEWPORT_HEIGHT).unwrap();
        page.goto(address).unwrap();
        wait_until_ready(page);
        click(page, "Accordion");
        read(page, "panel-title", "Accordion");
        run(page);
    });
}

macro_rules! web_cases {
    ($($name:ident),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                run_web_case(|page| {
                    let driver = WebAccordion { page };
                    driver.settle();
                    let mut steps = Steps(driver);
                    block_on_future_scoped(steps.$name());
                });
            }
        )+
    };
}

web_cases!(
    read_accessibility,
    collapse,
    read_content,
    read_animation,
    privacy,
    help,
    multiple_animation,
    close_animation,
    multiple_privacy,
    disabled_item,
    disable_both,
    blocked_content,
    blocked_help,
    expand_content,
    activate_switch,
    select_checkbox,
    xsmall,
    small,
    medium,
    large,
    options,
    headings,
    page_description,
);
