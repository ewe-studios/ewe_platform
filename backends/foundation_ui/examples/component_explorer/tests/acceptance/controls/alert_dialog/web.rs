//! Run the shared `AlertDialog` executable specification against the live Web host.

use std::{
    future::{ready, Future},
    time::Duration,
};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    dsl::{AlertDialogExample, AlertDialogSteps, Step},
    protocol::{Action, AlertDialogPanel, Key as ProtocolKey, Layout, Target},
    spec::{alert_dialog_examples, AlertDialogSpec},
};
use crate::browser::{click, read, run_browser, wait_until_ready, POLL, TIMEOUT};

const VIEWPORT_WIDTH: u32 = 1141;
const VIEWPORT_HEIGHT: u32 = 1399;
const SETTLE_MS: u64 = 40;
const REACTIVE_TIMEOUT_MS: u64 = 4_000;

struct WebAlertDialog<'a> {
    page: &'a Page<'a>,
}

impl<'a> WebAlertDialog<'a> {
    fn new(page: &'a Page<'a>) -> Self {
        page.set_viewport(VIEWPORT_WIDTH, VIEWPORT_HEIGHT)
            .expect("Set Web AlertDialog viewport");
        Self { page }
    }

    fn settle(&self) {
        self.page
            .wait_for_reactive(SETTLE_MS, REACTIVE_TIMEOUT_MS)
            .expect("Wait for reactive frame to settle");
    }

    fn element_exists(&self, id: &str) -> bool {
        self.page
            .eval(&format!("document.getElementById('{id}') !== null"))
            .ok()
            .and_then(|value| value.as_bool())
            .unwrap_or(false)
    }

    fn wait_for_element(&self, id: &str) {
        let _ = block_on_future_scoped(self.page.wait_for_observation(
            &format!("element #{id}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&format!("document.getElementById('{id}') !== null"))
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ));
    }

    fn arm_mutation_watch(&self) {
        let _ = self.page.eval(
            "(() => { \
                window.__eweAlertDialogMutated = false; \
                if (window.__eweAlertDialogObserver) { \
                    window.__eweAlertDialogObserver.disconnect(); \
                } \
                const root = document.getElementById('application') || document.body; \
                const obs = new MutationObserver(() => { \
                    window.__eweAlertDialogMutated = true; \
                }); \
                obs.observe(root, { childList: true, subtree: true, attributes: true, characterData: true }); \
                window.__eweAlertDialogObserver = obs; \
            })()",
        );
    }

    fn wait_for_mutation(&self, context: &str, timeout: Duration) {
        let _ =
            block_on_future_scoped(self.page.wait_for_observation(context, timeout, POLL, || {
                self.page
                    .eval("window.__eweAlertDialogMutated === true")
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            }));
        let _ = self.page.eval(
            "(() => { \
                if (window.__eweAlertDialogObserver) { \
                    window.__eweAlertDialogObserver.disconnect(); \
                    window.__eweAlertDialogObserver = null; \
                } \
            })()",
        );
        self.settle();
    }

    fn active_selector(&self) -> String {
        self.page
            .eval("document.activeElement?.id || ''")
            .ok()
            .and_then(|value| value.as_str().map(ToOwned::to_owned))
            .filter(|id| !id.is_empty())
            .map_or_else(|| "#alert-dialog-modal".to_owned(), |id| format!("#{id}"))
    }

    fn eval_bool(&self, script: &str) -> bool {
        self.page
            .eval(script)
            .ok()
            .and_then(|value| value.as_bool())
            .unwrap_or(false)
    }

    fn focus_id(&self, id: &str) {
        self.wait_for_element(id);
        let ok = self.eval_bool(&format!(
            "(() => {{ \
                const el = document.getElementById('{id}'); \
                if (!el) return false; \
                el.focus(); \
                return document.activeElement?.id === '{id}'; \
            }})()"
        ));
        assert!(ok, "Focus #{id}");
        self.settle();
    }

    fn press_key(&self, key: ProtocolKey) {
        let target_selector = self.active_selector();
        match key {
            ProtocolKey::Escape => {
                self.arm_mutation_watch();
                let _ = self.page.locator(&target_selector).press("Escape");
                self.wait_for_mutation("Escape on AlertDialog", Duration::from_millis(400));
            }
            ProtocolKey::Tab => {
                let _ = self.page.locator(&target_selector).press("Tab");
                self.settle();
            }
            ProtocolKey::ShiftTab => {
                let _ = self.page.eval(
                    "(() => { \
                        const scope = document.activeElement?.closest?.('dialog[open]') || document; \
                        const selector = 'a[href], button:not(:disabled), input:not(:disabled), select:not(:disabled), textarea:not(:disabled), [tabindex]'; \
                        const tabbable = Array.from(scope.querySelectorAll(selector)).filter((el) => { \
                            if (el.tabIndex < 0 || el.closest('[hidden], [inert]')) return false; \
                            if (scope !== document && el.closest('dialog[open]') !== scope) return false; \
                            const r = el.getBoundingClientRect(); \
                            return r.width > 0 && r.height > 0; \
                        }); \
                        const index = tabbable.indexOf(document.activeElement); \
                        if (index > 0) tabbable[index - 1].focus({ preventScroll: true }); \
                        else if (tabbable.length > 0) tabbable[tabbable.length - 1].focus({ preventScroll: true }); \
                    })()",
                );
                self.settle();
            }
        }
    }
}

impl AlertDialogPanel for WebAlertDialog<'_> {
    fn act(&mut self, action: Action) -> impl Future<Output = ()> {
        match action {
            Action::Click(target) => {
                let id = target.id();
                self.wait_for_element(id);
                let timeout = if target == Target::Reset
                    && !self.element_exists("alert-dialog-notification")
                {
                    Duration::from_millis(250)
                } else {
                    TIMEOUT
                };
                self.arm_mutation_watch();
                click(self.page, id);
                self.wait_for_mutation(&format!("Click #{id}"), timeout);
            }
            Action::ClickBackdrop => {
                self.arm_mutation_watch();
                let _ = self
                    .page
                    .eval("document.getElementById('alert-dialog-modal')?.click()");
                self.wait_for_mutation("Backdrop click on AlertDialog", Duration::from_millis(400));
            }
            Action::Key(key) => self.press_key(key),
        }
        ready(())
    }

    fn closed(&mut self) -> impl Future<Output = bool> {
        let closed = block_on_future_scoped(self.page.wait_for_observation(
            "alert-dialog-modal absent",
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval("document.getElementById('alert-dialog-modal') === null")
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .is_ok();
        ready(closed)
    }

    fn visible(&mut self, target: Target) -> impl Future<Output = bool> {
        let id = target.id();
        let visible = self.eval_bool(&format!(
            "(() => {{ \
                const el = document.getElementById('{id}'); \
                if (!el || el.closest('[hidden], [inert]')) return false; \
                const r = el.getBoundingClientRect(); \
                return r.width > 0 && r.height > 0; \
            }})()"
        ));
        ready(visible)
    }

    fn opener_restored(&mut self, opener: Target) -> impl Future<Output = bool> {
        let id = opener.id();
        let restored = block_on_future_scoped(self.page.wait_for_observation(
            &format!("focus restored to #{id}"),
            Duration::from_millis(1500),
            POLL,
            || {
                self.page
                    .eval(&format!("document.activeElement?.id === '{id}'"))
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .is_ok();
        ready(restored)
    }

    fn text(&mut self, target: Target) -> impl Future<Output = Option<String>> {
        let id = target.id();
        let value = self
            .page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{id}'); \
                    if (!el) return null; \
                    return (el.textContent || '').trim(); \
                }})()"
            ))
            .ok()
            .and_then(|value| value.as_str().map(ToOwned::to_owned));
        ready(value)
    }

    fn layout(&mut self, expected: Layout) -> impl Future<Output = bool> {
        let script = match expected {
            Layout::VerticalActions => {
                "(() => { \
                    const f = document.getElementById('alert-dialog-footer')?.getBoundingClientRect(); \
                    const c = document.getElementById('alert-dialog-confirm')?.getBoundingClientRect(); \
                    const x = document.getElementById('alert-dialog-cancel')?.getBoundingClientRect(); \
                    if (!f || !c || !x) return false; \
                    return x.top >= c.bottom - 1 && Math.abs(c.width - f.width) <= 2 && Math.abs(x.width - f.width) <= 2; \
                })()"
            }
            Layout::HorizontalActions => {
                "(() => { \
                    const c = document.getElementById('alert-dialog-confirm')?.getBoundingClientRect(); \
                    const x = document.getElementById('alert-dialog-cancel')?.getBoundingClientRect(); \
                    if (!c || !x) return false; \
                    return c.left >= x.right - 1 && Math.abs(c.top - x.top) <= 2; \
                })()"
            }
            Layout::FullWidthConfirm => {
                "(() => { \
                    const f = document.getElementById('alert-dialog-footer')?.getBoundingClientRect(); \
                    const c = document.getElementById('alert-dialog-confirm')?.getBoundingClientRect(); \
                    if (!f || !c) return false; \
                    return Math.abs(c.width - f.width) <= 2; \
                })()"
            }
            Layout::HeaderIconLeading => {
                "(() => { \
                    const i = document.getElementById('alert-dialog-icon')?.getBoundingClientRect(); \
                    const t = document.getElementById('alert-dialog-title')?.getBoundingClientRect(); \
                    if (!i || !t) return false; \
                    return i.right <= t.left + 1 && Math.abs(i.top - t.top) <= 4; \
                })()"
            }
            Layout::HeaderIconTopCentered => {
                "(() => { \
                    const m = document.getElementById('alert-dialog-modal')?.getBoundingClientRect(); \
                    const i = document.getElementById('alert-dialog-icon')?.getBoundingClientRect(); \
                    const t = document.getElementById('alert-dialog-title')?.getBoundingClientRect(); \
                    if (!m || !i || !t) return false; \
                    return i.bottom <= t.top + 1 && Math.abs((i.left + i.width / 2) - (m.left + m.width / 2)) <= 4; \
                })()"
            }
            Layout::CrossInHeader => {
                "(() => { \
                    const m = document.getElementById('alert-dialog-modal')?.getBoundingClientRect(); \
                    const x = document.getElementById('alert-dialog-cross')?.getBoundingClientRect(); \
                    const b = document.getElementById('alert-dialog-message')?.getBoundingClientRect(); \
                    if (!m || !x || !b) return false; \
                    return (x.left + x.width / 2) > (m.left + m.width / 2) && x.top < b.top; \
                })()"
            }
        };
        ready(self.eval_bool(script))
    }
}

fn with_alert_dialog_page(run: impl FnOnce(&mut WebAlertDialog<'_>) + Send) {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        page.goto(address).unwrap();
        wait_until_ready(page);
        click(page, "AlertDialog");
        read(page, "panel-title", "AlertDialog");
        let mut driver = WebAlertDialog::new(page);
        driver.settle();
        run(&mut driver);
    });
}

fn run_web_case(example: &AlertDialogExample, name: &str) {
    with_alert_dialog_page(|driver| {
        block_on_future_scoped(AlertDialogSpec::new(driver).act_and_observe(example, name));
    });
}

macro_rules! case_name {
    (_) => {
        None
    };
    ($name:ident) => {
        Some(stringify!($name))
    };
}

macro_rules! register_case {
    ($example:ident, _) => {};
    ($example:ident, $name:ident) => {
        #[test]
        fn $name() {
            run_web_case(&$example, stringify!($name));
        }
    };
}

macro_rules! register_web_modes {
    ($($example:ident { $($name:tt => $action:expr, $then:expr,)+ })+) => {
        $(
            const $example: AlertDialogExample = AlertDialogExample {
                steps: &[$(Step {
                    name: case_name!($name),
                    action: $action,
                    then: &$then,
                },)+],
            };
        )+

        mod web_server {
            use super::*;

            $($(register_case!($example, $name);)+)+

            #[test]
            fn confirm_mode_tab_and_shift_tab_cycle_inside_modal() {
                with_alert_dialog_page(|driver| {
                    block_on_future_scoped(async {
                        let mut steps = AlertDialogSteps::new(driver);
                        steps
                            .when(&Step {
                                name: None,
                                action: Action::Click(Target::Confirmation),
                                then: &[],
                            })
                            .await;
                    });
                    for (start, key, expected) in [
                        (
                            "alert-dialog-cancel",
                            ProtocolKey::Tab,
                            "alert-dialog-confirm",
                        ),
                        (
                            "alert-dialog-confirm",
                            ProtocolKey::Tab,
                            "alert-dialog-cancel",
                        ),
                        (
                            "alert-dialog-cancel",
                            ProtocolKey::ShiftTab,
                            "alert-dialog-confirm",
                        ),
                        (
                            "alert-dialog-confirm",
                            ProtocolKey::ShiftTab,
                            "alert-dialog-cancel",
                        ),
                    ] {
                        driver.focus_id(start);
                        driver.press_key(key);
                        assert!(
                            driver.eval_bool(&format!(
                                "document.activeElement?.id === '{expected}'"
                            )),
                            "Expected focus on #{expected} after {key:?} from #{start}"
                        );
                    }
                    assert!(driver.eval_bool("document.getElementById('alert-dialog-modal') !== null"));
                });
            }

            #[test]
            fn icons_and_destructive_styles_render_in_web_modals() {
                with_alert_dialog_page(|driver| {
                    for (trigger, icon_id, expected_icon, close_id) in [
                        (Target::File, "alert-dialog-icon", "info.svg", Target::Cancel),
                        (
                            Target::Permission,
                            "alert-dialog-icon",
                            "triangle-alert.svg",
                            Target::Cancel,
                        ),
                        (
                            Target::Sync,
                            "alert-dialog-cross-icon",
                            "close.svg",
                            Target::Cross,
                        ),
                    ] {
                        block_on_future_scoped(driver.act(Action::Click(trigger)));
                        let src = driver
                            .page
                            .eval(&format!(
                                "document.getElementById('{icon_id}')?.getAttribute('src') ?? \
                                 document.getElementById('{icon_id}')?.querySelector('img')?.getAttribute('src') ?? ''"
                            ))
                            .ok()
                            .and_then(|v| v.as_str().map(ToOwned::to_owned))
                            .unwrap_or_default();
                        assert!(
                            src.ends_with(expected_icon),
                            "Expected #{icon_id} to end with {expected_icon}, got {src:?}"
                        );
                        block_on_future_scoped(driver.act(Action::Click(close_id)));
                        assert!(block_on_future_scoped(driver.closed()));
                    }

                    assert!(driver.eval_bool(
                        "document.getElementById('alert-dialog-account')?.classList.contains('kit-confirm-danger-outline') ?? false"
                    ));
                    block_on_future_scoped(driver.act(Action::Click(Target::Account)));
                    assert!(driver.eval_bool(
                        "document.getElementById('alert-dialog-confirm')?.classList.contains('kit-confirm-danger-outline') ?? false"
                    ));
                    block_on_future_scoped(driver.act(Action::Click(Target::Cancel)));
                });
            }
        }
    };
}

alert_dialog_examples!(register_web_modes);
