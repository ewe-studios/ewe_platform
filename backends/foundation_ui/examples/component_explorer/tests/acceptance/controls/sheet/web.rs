//! Run the shared Sheet executable specification against the live Web host.

use std::{
    future::{ready, Future},
    time::Duration,
};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    protocol::{Input, Rect, SheetPanel},
    spec::SheetSpec,
};
use crate::browser::{click, read, run_browser, wait_until_ready, POLL, TIMEOUT};

const SETTLE_MS: u64 = 40;
const REACTIVE_TIMEOUT_MS: u64 = 4_000;
const VIEWPORT_WIDTH: u16 = 1141;
const VIEWPORT_HEIGHT: u16 = 1399;

struct WebSheet<'a> {
    page: &'a Page<'a>,
}

impl WebSheet<'_> {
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
                window.__eweSheetMutated = false; \
                if (window.__eweSheetObserver) { \
                    window.__eweSheetObserver.disconnect(); \
                } \
                const root = document.getElementById('application') || document.body; \
                const obs = new MutationObserver(() => { \
                    window.__eweSheetMutated = true; \
                }); \
                obs.observe(root, { childList: true, subtree: true, characterData: true }); \
                window.__eweSheetObserver = obs; \
            })()",
        );
    }

    fn wait_for_mutation(&self, context: &str, timeout: Duration) {
        let _ =
            block_on_future_scoped(self.page.wait_for_observation(context, timeout, POLL, || {
                self.page
                    .eval("window.__eweSheetMutated === true")
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            }));
        let _ = self.page.eval(
            "(() => { \
                if (window.__eweSheetObserver) { \
                    window.__eweSheetObserver.disconnect(); \
                    window.__eweSheetObserver = null; \
                } \
            })()",
        );
        self.settle();
    }

    fn wait_for_element_absent(&self, id: &str) -> bool {
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("element #{id} absent"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&format!("document.getElementById('{id}') === null"))
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .is_ok()
    }

    fn notice_count(&self) -> u64 {
        self.page
            .eval(
                "document.querySelectorAll('#sheet-notifications [id^=\"sheet-notice-\"]').length",
            )
            .ok()
            .and_then(|value| value.as_u64())
            .unwrap_or(0)
    }

    fn wait_for_notice_count(&self, expected_min: u64) -> bool {
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("sheet notice count >= {expected_min}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&format!(
                        "document.querySelectorAll('#sheet-notifications [id^=\"sheet-notice-\"]').length >= {expected_min}"
                    ))
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .is_ok()
    }

    fn click_and_wait(&self, id: &str) -> bool {
        if !self.wait_for_element(id) {
            return false;
        }
        self.arm_mutation_watch();
        click(self.page, id);
        self.wait_for_mutation(&format!("click #{id}"), TIMEOUT);
        true
    }

    fn type_into(&self, id: &str, text: &str, wait_mutation: bool) -> bool {
        if !self.wait_for_element(id) {
            return false;
        }
        let _ = self.page.eval(&format!(
            "(() => {{ const el = document.getElementById('{id}'); if (el && 'value' in el) el.value = ''; }})()"
        ));
        if wait_mutation {
            self.arm_mutation_watch();
        }
        let locator = self.page.locator(&format!("#{id}"));
        let _ = locator.scroll_into_view();
        locator.fill(text).unwrap();
        let _ = locator.press("Enter");
        if wait_mutation {
            self.wait_for_mutation(&format!("type #{id}"), Duration::from_millis(1500));
        } else {
            self.page
                .wait_for_reactive(100, REACTIVE_TIMEOUT_MS)
                .expect("Wait for typed input reactive frame to settle");
        }
        true
    }

    fn active_selector(&self) -> String {
        self.page
            .eval("document.activeElement?.id || ''")
            .ok()
            .and_then(|value| value.as_str().map(ToOwned::to_owned))
            .filter(|id| !id.is_empty())
            .map_or_else(|| "body".to_owned(), |id| format!("#{id}"))
    }

    fn open_sheet_panel(&self) -> bool {
        if !self.wait_for_element("Sheet") {
            return false;
        }
        click(self.page, "Sheet");
        read(self.page, "panel-title", "Sheet");
        self.settle();
        true
    }

    fn open_right(&self) -> bool {
        let draft_focused = self
            .page
            .eval("document.activeElement?.id === 'sheet-focus-input'")
            .ok()
            .and_then(|value| value.as_bool())
            .unwrap_or(false);
        if !draft_focused {
            return self.click_and_wait("sheet-open-right");
        }
        if !self.wait_for_element("sheet-open-right") {
            return false;
        }
        let _ = self.page.eval(
            "(() => { \
                const btn = document.getElementById('sheet-open-right'); \
                if (btn) btn.click(); \
            })()",
        );
        let opened = self.wait_for_element("sheet-panel");
        self.settle();
        opened
    }

    fn click_and_expect_notice(&self, id: &str) -> bool {
        if !self.wait_for_element(id) {
            return false;
        }
        let before = self.notice_count();
        click(self.page, id);
        let ok = self.wait_for_notice_count(before + 1);
        self.settle();
        ok
    }

    fn open_confirm_dialog(&self) -> bool {
        if !self.wait_for_element("sheet-open-confirm-dialog") {
            return false;
        }
        click(self.page, "sheet-open-confirm-dialog");
        let ok = self.wait_for_element("sheet-confirm-modal");
        self.settle();
        ok
    }

    fn confirm_ok(&self) -> bool {
        if !self.wait_for_element("sheet-confirm-ok") {
            return false;
        }
        let before = self.notice_count();
        click(self.page, "sheet-confirm-ok");
        let closed = self.wait_for_element_absent("sheet-confirm-modal");
        let notified = self.wait_for_notice_count(before + 1);
        self.settle();
        closed && notified
    }

    fn close_sheet(&self, id: &str) -> bool {
        if !self.wait_for_element(id) {
            return false;
        }
        click(self.page, id);
        let closed = self.wait_for_element_absent("sheet-panel");
        self.settle();
        closed
    }

    fn click_backdrop(&self) -> bool {
        let panel_left = self
            .page
            .eval(
                "(() => { \
                    const el = document.getElementById('sheet-panel'); \
                    if (!el) return null; \
                    return el.getBoundingClientRect().left; \
                })()",
            )
            .ok()
            .and_then(|value| value.as_f64());
        let Some(left) = panel_left else {
            return false;
        };
        let x = if left > 20.0 {
            10.0
        } else {
            f64::from(VIEWPORT_WIDTH) - 20.0
        };
        self.arm_mutation_watch();
        let _ = self.page.locator("body").click_at_offset(x, 200.0);
        self.wait_for_mutation("backdrop click", Duration::from_millis(800));
        true
    }

    fn scroll_to_bottom_line(&self) -> bool {
        let scrolled = self
            .page
            .eval(
                "(() => { \
                    const body = document.getElementById('sheet-body'); \
                    if (!body) return false; \
                    body.scrollTop = body.scrollHeight; \
                    const last = document.getElementById('sheet-scroll-line-150'); \
                    if (last) last.scrollIntoView({ block: 'end' }); \
                    return true; \
                })()",
            )
            .ok()
            .and_then(|value| value.as_bool())
            .unwrap_or(false);
        self.settle();
        scrolled
    }
}

impl SheetPanel for WebSheet<'_> {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        let ok = match input {
            Input::OpenSheetPanel => self.open_sheet_panel(),
            Input::OpenOptions => self.click_and_wait("sheet-options"),
            Input::ToggleOverlayClosable => self.click_and_wait("sheet-option-overlay-closable"),
            Input::OpenLeft => self.click_and_wait("sheet-open-left"),
            Input::OpenTop => self.click_and_wait("sheet-open-top"),
            Input::OpenRight => self.open_right(),
            Input::OpenBottom => self.click_and_wait("sheet-open-bottom"),
            Input::OpenScrollable => self.click_and_wait("sheet-open-scrollable"),
            Input::TypeName(text) => self.type_into("sheet-name-input", text, false),
            Input::SearchFood(query) => self.type_into("sheet-food-search", query, true),
            Input::SelectSushi => self.click_and_wait("sheet-food-row-43"),
            Input::LikeSushi => self.click_and_wait("sheet-food-like-43"),
            Input::TestNotification => self.click_and_expect_notice("sheet-test-notification"),
            Input::OpenConfirmDialog => self.open_confirm_dialog(),
            Input::ConfirmOk => self.confirm_ok(),
            Input::ConfirmSheet => self.close_sheet("sheet-confirm"),
            Input::CancelSheet => self.close_sheet("sheet-cancel"),
            Input::PressEscape => {
                let target = self.active_selector();
                self.arm_mutation_watch();
                let _ = self.page.locator(&target).press("Escape");
                self.wait_for_mutation("Escape key", Duration::from_millis(1200));
                true
            }
            Input::ClickBackdrop => self.click_backdrop(),
            Input::ScrollToBottomLine => self.scroll_to_bottom_line(),
            Input::FocusDraftAndType(text) => self.type_into("sheet-focus-input", text, false),
            Input::TestAction => self.click_and_expect_notice("sheet-test-action"),
        };
        ready(ok)
    }

    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        let value = self
            .page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{name}'); \
                    if (!el) return null; \
                    return (el.textContent || '').trim(); \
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

    fn viewport(&mut self) -> impl Future<Output = Rect> {
        let rect = self
            .page
            .eval("({ width: window.innerWidth, height: window.innerHeight })")
            .ok()
            .and_then(|value| {
                #[allow(
                    clippy::cast_possible_truncation,
                    reason = "Viewport pixel bounds fit cleanly in f32"
                )]
                Some(Rect {
                    left: 0.0,
                    top: 0.0,
                    width: value.get("width")?.as_f64()? as f32,
                    height: value.get("height")?.as_f64()? as f32,
                })
            })
            .unwrap_or(Rect {
                left: 0.0,
                top: 0.0,
                width: f32::from(VIEWPORT_WIDTH),
                height: f32::from(VIEWPORT_HEIGHT),
            });
        ready(rect)
    }

    fn has_node(&mut self, name: &str) -> impl Future<Output = bool> {
        let found = self
            .page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{name}'); \
                    if (!el || el.closest('[hidden], [inert]')) return false; \
                    const r = el.getBoundingClientRect(); \
                    return r.width > 0 && r.height > 0; \
                }})()"
            ))
            .ok()
            .and_then(|value| value.as_bool())
            .unwrap_or(false);
        ready(found)
    }

    fn is_focused(&mut self, name: &str) -> impl Future<Output = bool> {
        let focused = self
            .page
            .eval(&format!("document.activeElement?.id === '{name}'"))
            .ok()
            .and_then(|value| value.as_bool())
            .unwrap_or(false);
        ready(focused)
    }

    fn is_checked(&mut self, name: &str) -> impl Future<Output = Option<bool>> {
        let checked = self
            .page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{name}'); \
                    if (!el) return null; \
                    if (el.tagName === 'INPUT') return Boolean(el.checked); \
                    const aria = el.getAttribute('aria-checked') ?? el.getAttribute('aria-pressed'); \
                    if (aria === 'true') return true; \
                    if (aria === 'false') return false; \
                    if (el.classList.contains('menu-checkbox') || el.classList.contains('menu-radio') || el.classList.contains('kit-menu-row')) {{ \
                        return document.getElementById('{name}-check') !== null; \
                    }} \
                    const inner = el.querySelector('input[type=checkbox], [role=menuitemcheckbox], [role=checkbox]'); \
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

    fn input_value(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        let value = self
            .page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{name}'); \
                    if (!el) return null; \
                    return typeof el.value === 'string' ? el.value : null; \
                }})()"
            ))
            .ok()
            .and_then(|raw| raw.as_str().map(ToOwned::to_owned));
        ready(value)
    }

    fn count_prefix(&mut self, prefix: &str) -> impl Future<Output = usize> {
        let count = self
            .page
            .eval(&format!(
                "(() => {{ \
                    const root = document.getElementById('sheet-food-list'); \
                    if (!root) return 0; \
                    return root.querySelectorAll(`[id^='{prefix}']`).length; \
                }})()"
            ))
            .ok()
            .and_then(|value| value.as_u64())
            .and_then(|n| usize::try_from(n).ok())
            .unwrap_or(0);
        ready(count)
    }
}

macro_rules! register_web_case {
    ($scenario:ident) => {
        #[test]
        fn $scenario() {
            let ctx = foundation_core::env::host();
            let app = component_explorer::server::app(ctx.clone()).unwrap();
            run_browser(app, ctx, |_, page, address| {
                page.set_viewport(u32::from(VIEWPORT_WIDTH), u32::from(VIEWPORT_HEIGHT))
                    .unwrap();
                page.goto(address).unwrap();
                wait_until_ready(page);
                let mut driver = WebSheet { page };
                block_on_future_scoped(SheetSpec::new(&mut driver).$scenario());
            });
        }
    };
}

register_web_case!(open_sheet);
register_web_case!(physical_placements);
register_web_case!(search_and_empty_list);
register_web_case!(heart_and_confirm_food);
register_web_case!(nested_confirm_dialog_and_escape);
register_web_case!(scrollable_sheet);
register_web_case!(overlay_backdrop_dismissal);
register_web_case!(focus_back_and_test_action);
register_web_case!(headings_and_descriptions);
