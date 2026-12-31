//! Run the shared `Clipboard` acceptance scenarios against the live Web host.

use std::{
    future::{ready, Future},
    time::Duration,
};

use foundation_browser::{controls::TimerControl, Page};
use foundation_core::valtron::block_on_future_scoped;

use super::{
    protocol::{Check, Input, LiveClipboardPanel},
    spec::{run_scenario, Scenario},
};
use crate::browser::{
    click, read, run_browser, run_browser_expecting_console_errors, wait_until_ready, POLL, TIMEOUT,
};

const VIEWPORT_WIDTH: u32 = 1141;
const VIEWPORT_HEIGHT: u32 = 1399;

struct WebClipboard<'a> {
    page: &'a Page<'a>,
    timers: TimerControl<'a>,
}

impl<'a> WebClipboard<'a> {
    fn open(page: &'a Page<'a>, timers: TimerControl<'a>) -> Self {
        Self { page, timers }
    }

    fn settle(&self) {
        let _ = self.page.wait_for_reactive(25, 2_000);
    }

    fn install_clipboard_spy(&self) {
        self.page
            .eval(
                "(() => { \
                    if (window.__eweClipboardSpyInstalled) return; \
                    window.__eweClipboardSpyInstalled = true; \
                    window.__eweClipboardWrites = 0; \
                    if (navigator.clipboard && typeof navigator.clipboard.writeText === 'function') { \
                        const origWrite = navigator.clipboard.writeText.bind(navigator.clipboard); \
                        window.__eweOrigWriteText = origWrite; \
                        navigator.clipboard.writeText = async (text) => { \
                            const res = await origWrite(text); \
                            window.__eweClipboardWrites += 1; \
                            return res; \
                        }; \
                    } \
                    if (typeof document.execCommand === 'function') { \
                        const origExec = document.execCommand.bind(document); \
                        document.execCommand = (cmd, showUi, value) => { \
                            const ok = origExec(cmd, showUi, value); \
                            if (String(cmd).toLowerCase() === 'copy' && ok) { \
                                window.__eweClipboardWrites += 1; \
                            } \
                            return ok; \
                        }; \
                    } \
                })()",
            )
            .expect("Install real clipboard spy");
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
        self.page
            .locator(&format!("#{id}"))
            .click()
            .unwrap_or_else(|error| panic!("Click #{id}: {error}"));
        self.settle();
    }

    fn press_enter_id(&self, id: &str) {
        self.scroll_into_view(id);
        let focused = self
            .page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{id}'); \
                    if (!el || el.disabled) return false; \
                    el.focus(); \
                    return document.activeElement === el; \
                }})()"
            ))
            .ok()
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        assert!(focused, "Expected #{id} to accept focus before Enter");
        self.page
            .locator(&format!("#{id}"))
            .press("Enter")
            .unwrap_or_else(|error| panic!("Press Enter on #{id}: {error}"));
        self.settle();
    }

    fn frame_seq(&self) -> u64 {
        self.page
            .eval("globalThis.__primalFrames?.seq ?? 0")
            .ok()
            .and_then(|v| v.as_u64())
            .unwrap_or(0)
    }

    fn wait_for_frame_after(&self, before: u64, label: &str) {
        block_on_future_scoped(self.page.wait_for_observation(label, TIMEOUT, POLL, || {
            Ok((self.frame_seq() > before).then_some(()))
        }))
        .unwrap_or_else(|error| panic!("Expected frame update for {label}: {error}"));
    }

    fn edit_input(&self, id: &str, value: &str) {
        self.scroll_into_view(id);
        let locator = self.page.locator(&format!("#{id}"));
        if value.is_empty() {
            let has_existing = self
                .page
                .eval(&format!(
                    "(() => {{ \
                        const el = document.getElementById('{id}'); \
                        if (!el) return false; \
                        el.focus(); \
                        if (!el.value) return false; \
                        el.select(); \
                        return true; \
                    }})()"
                ))
                .ok()
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            if has_existing {
                let before = self.frame_seq();
                locator.press("Backspace").unwrap();
                self.wait_for_frame_after(before, &format!("clear #{id}"));
                self.settle();
            }
            return;
        }
        let _ = self.page.eval(&format!(
            "(() => {{ \
                const el = document.getElementById('{id}'); \
                if (el && 'value' in el) el.value = ''; \
            }})()"
        ));
        let before = self.frame_seq();
        locator.fill(value).unwrap();
        self.wait_for_frame_after(before, &format!("fill #{id}"));
        self.settle();
    }
}

impl LiveClipboardPanel for WebClipboard<'_> {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::SeedClipboard(text) => {
                let encoded = serde_json::to_string(text).unwrap();
                self.page
                    .eval(&format!(
                        "(async () => {{ \
                            if (window.__eweOrigWriteText) {{ \
                                await window.__eweOrigWriteText({encoded}); \
                            }} else {{ \
                                await navigator.clipboard.writeText({encoded}); \
                            }} \
                        }})()"
                    ))
                    .expect("Seed real browser clipboard");
            }
            Input::EditField(text) => self.edit_input("clipboard-input", text),
            Input::TapCopy(control) => self.click_id(control.id()),
            Input::PressEnterCopy(control) => self.press_enter_id(control.id()),
            Input::AdvanceMs(ms) => {
                let _ = self
                    .timers
                    .advance(Duration::from_millis(ms))
                    .expect("Advance browser clipboard timers");
                self.settle();
            }
            Input::NarrowViewport => {
                self.page
                    .set_viewport(390, 900)
                    .expect("Resize to narrow viewport");
                self.settle();
            }
            Input::DefaultViewport => {
                self.page
                    .set_viewport(VIEWPORT_WIDTH, VIEWPORT_HEIGHT)
                    .expect("Restore default viewport");
                self.settle();
            }
            Input::OpenPreview => {
                let before_back = self.frame_seq();
                self.click_id("panel-back");
                self.wait_for_frame_after(before_back, "panel-back");
                self.wait_for_element("component-search");
                let before_search = self.frame_seq();
                self.page
                    .locator("#component-search")
                    .fill("clipboard")
                    .expect("Filter catalog to clipboard");
                self.wait_for_frame_after(before_search, "filter clipboard");
                self.wait_for_element("gallery-clipboard-copy");
                self.settle();
            }
            Input::EditPreview(text) => self.edit_input("gallery-clipboard-input", text),
            Input::TapPreviewReset => self.click_id("gallery-clipboard-reset"),
            Input::TriggerRejectedCopy => {
                self.scroll_into_view("clipboard-copy");
                self.page
                    .eval(
                        "(() => { \
                            const el = document.getElementById('clipboard-copy'); \
                            if (el) el.value = 'stale-rejected-value'; \
                        })()",
                    )
                    .expect("Mutate copy button value for server rejection check");
                self.page
                    .locator("#clipboard-copy")
                    .click()
                    .expect("Click rejected copy button");
                self.settle();
            }
        }
        ready(())
    }

    #[allow(clippy::too_many_lines)]
    fn verify(&mut self, check: Check) -> impl Future<Output = ()> {
        match check {
            Check::Title(expected) => read(self.page, "panel-title", expected),
            Check::Description(expected) => {
                self.scroll_into_view("panel-description");
                read(self.page, "panel-description", expected);
            }
            Check::ElementVisible(id) => self.verify_element_visible(id),
            Check::TextEquals(id, expected) => {
                self.scroll_into_view(id);
                read(self.page, id, expected);
            }
            Check::InputValue(id, expected) => self.verify_input_value(id, expected),
            Check::Icons(first, second) => self.verify_icons(first, second),
            Check::NoticeVisible(expected) => self.verify_notice_visible(expected),
            Check::ConfirmationText(expected) => {
                self.scroll_into_view("clipboard-confirmation");
                read(self.page, "clipboard-confirmation", expected);
            }
            Check::ClipboardText(expected) => self.verify_clipboard_text(expected),
            Check::ClipboardWriteCount(expected) => {
                let writes = self
                    .page
                    .eval("window.__eweClipboardWrites ?? 0")
                    .ok()
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0);
                assert_eq!(
                    writes,
                    u64::try_from(expected).unwrap_or(u64::MAX),
                    "Expected {expected} real browser clipboard write(s)"
                );
            }
            Check::SuffixFitsInRow => self.verify_suffix_fits_in_row(),
        }
        ready(())
    }
}

impl WebClipboard<'_> {
    fn verify_element_visible(&self, id: &str) {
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
                            if (!el || el.hidden) return false; \
                            const r = el.getBoundingClientRect(); \
                            return r.width > 0 && r.height > 0; \
                        }})()"
                    ))
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected visible #{id}: {error}"));
    }

    fn verify_input_value(&self, id: &str, expected: &str) {
        self.scroll_into_view(id);
        let expected_json = serde_json::to_string(expected).unwrap();
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("#{id} value == {expected:?}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&format!(
                        "document.getElementById('{id}')?.value === {expected_json}"
                    ))
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| {
            let actual = self
                .page
                .eval(&format!("document.getElementById('{id}')?.value"))
                .ok();
            panic!("Expected #{id} value {expected:?}: {error}. Actual: {actual:?}");
        });
    }

    fn verify_icons(&self, first: &str, second: &str) {
        let first_expected = format!("/explorer-media/{first}");
        let second_expected = format!("/explorer-media/{second}");
        let first_json = serde_json::to_string(&first_expected).unwrap();
        let second_json = serde_json::to_string(&second_expected).unwrap();
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("clipboard icons ({first_expected}, {second_expected})"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&format!(
                        "(() => {{ \
                            const a = document.getElementById('clipboard-default-icon')?.getAttribute('src'); \
                            const b = document.getElementById('clipboard-suffix-icon')?.getAttribute('src'); \
                            return a === {first_json} && b === {second_json}; \
                        }})()"
                    ))
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| {
            let actual = self
                .page
                .eval("[document.getElementById('clipboard-default-icon')?.getAttribute('src'), document.getElementById('clipboard-suffix-icon')?.getAttribute('src')]")
                .ok();
            panic!("Expected icons ({first_expected}, {second_expected}): {error}. Actual: {actual:?}");
        });
    }

    fn verify_notice_visible(&self, expected: bool) {
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("#clipboard-notice visible == {expected}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&format!(
                        "(() => {{ \
                            const el = document.getElementById('clipboard-notice'); \
                            if (!el) return false; \
                            const visible = !el.hidden && getComputedStyle(el).display !== 'none'; \
                            return visible === {expected}; \
                        }})()"
                    ))
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| panic!("Expected #clipboard-notice visible={expected}: {error}"));
    }

    fn verify_clipboard_text(&self, expected: &str) {
        let expected_json = serde_json::to_string(expected).unwrap();
        block_on_future_scoped(self.page.wait_for_observation(
            &format!("real browser clipboard == {expected:?}"),
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval(&format!(
                        "(async () => (await navigator.clipboard.readText()) === {expected_json})()"
                    ))
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap_or_else(|error| {
            let actual = self.page.eval("navigator.clipboard.readText()").ok();
            panic!("Expected real browser clipboard {expected:?}: {error}. Actual: {actual:?}");
        });
    }

    fn verify_suffix_fits_in_row(&self) {
        let result = self
            .page
            .eval(
                "(() => { \
                    const field = document.getElementById('clipboard-input'); \
                    const btn = document.getElementById('clipboard-copy'); \
                    if (!field || !btn) return { ok: false, reason: 'missing' }; \
                    const f = field.getBoundingClientRect(); \
                    const b = btn.getBoundingClientRect(); \
                    const ok = b.width > 0 && b.height > 0 \
                        && b.left >= f.left && b.right <= f.right + 1 \
                        && b.top >= f.top - 1 && b.bottom <= f.bottom + 1; \
                    return { ok, f, b }; \
                })()",
            )
            .expect("Measure suffix fit in narrow viewport");
        assert_eq!(
            result.get("ok").and_then(serde_json::Value::as_bool),
            Some(true),
            "Expected #clipboard-copy to fit inside #clipboard-input: {result}"
        );
    }
}

fn with_clipboard_panel_expecting_errors(
    expected_console_errors: &[&str],
    run: impl FnOnce(&mut WebClipboard<'_>) + Send,
) {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    let setup = |_: &foundation_browser::BrowserDriver, page: &Page<'_>, address: &str| {
        let timers = page
            .control_timers(Duration::from_millis(1500)..=Duration::from_millis(6000))
            .unwrap();
        page.set_viewport(VIEWPORT_WIDTH, VIEWPORT_HEIGHT).unwrap();
        page.goto(address).unwrap();
        wait_until_ready(page);
        page.activate().unwrap();
        page.grant_permissions(None, &["clipboardReadWrite", "clipboardSanitizedWrite"])
            .unwrap();
        let mut driver = WebClipboard::open(page, timers);
        driver.install_clipboard_spy();
        click(page, "Clipboard");
        read(page, "panel-title", "Clipboard");
        driver.wait_for_element("clipboard-gallery");
        driver.settle();
        run(&mut driver);
    };
    if expected_console_errors.is_empty() {
        run_browser(app, ctx, setup);
    } else {
        run_browser_expecting_console_errors(app, ctx, expected_console_errors, setup);
    }
}

fn with_clipboard_panel(run: impl FnOnce(&mut WebClipboard<'_>) + Send) {
    with_clipboard_panel_expecting_errors(&[], run);
}

#[test]
fn clipboard_web_all_cards_and_variants() {
    with_clipboard_panel(|panel| {
        block_on_future_scoped(run_scenario(panel, Scenario::AllCardsAndVariants));
    });
}

#[test]
fn clipboard_web_default_copy_and_timers() {
    with_clipboard_panel(|panel| {
        block_on_future_scoped(run_scenario(panel, Scenario::DefaultCopyAndTimers));
    });
}

#[test]
fn clipboard_web_with_input_edit_and_copy() {
    with_clipboard_panel(|panel| {
        block_on_future_scoped(run_scenario(panel, Scenario::WithInputEditAndCopy));
    });
}

#[test]
fn clipboard_web_keyboard_and_independent_deadlines() {
    with_clipboard_panel(|panel| {
        block_on_future_scoped(run_scenario(
            panel,
            Scenario::KeyboardAndIndependentDeadlines,
        ));
    });
}

#[test]
fn clipboard_web_narrow_viewport_preview_and_rejection() {
    with_clipboard_panel_expecting_errors(&["Copy the displayed value"], |panel| {
        block_on_future_scoped(run_scenario(
            panel,
            Scenario::NarrowViewportPreviewAndRejection,
        ));
    });
}
