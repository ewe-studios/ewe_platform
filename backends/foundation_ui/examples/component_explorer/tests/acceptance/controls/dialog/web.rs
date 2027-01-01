//! Run the shared Dialog executable specification against the live Web host.

use std::future::{ready, Future};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    dsl::{Example, Step},
    protocol::{Action, DialogPanel, Key as ProtocolKey, Layout, Target},
    spec::{dialog_examples, DialogSpec},
};
use crate::browser::{
    assert_rendered_control, click, read, run_browser, wait_until_ready, POLL, TIMEOUT,
};

const VIEWPORT_HEIGHT: u32 = 720;

fn target_id(target: Target) -> &'static str {
    match target {
        Target::Open => "dialog-open",
        Target::Other => "dialog-other-open",
        Target::Untitled => "dialog-untitled",
        Target::Restart => "dialog-custom",
        Target::Reset => "dialog-reset",
        Target::Scroll => "dialog-scroll",
        Target::Table => "dialog-table",
        Target::SelectableText => "dialog-text",
        Target::Padding => "dialog-padding",
        Target::Style => "dialog-style",
        Target::Compact => "dialog-width",
        Target::Content => "dialog-content",
        Target::Title => "dialog-title",
        Target::HeaderClose => "dialog-header-close",
        Target::Draft => "dialog-draft",
        Target::DraftStatus => "dialog-draft-status",
        Target::Reply => "dialog-form-input",
        Target::Birth => "dialog-birth",
        Target::Cancel => "dialog-close",
        Target::Confirm => "dialog-confirm",
        Target::Result => "dialog-result",
        Target::Count => "dialog-count",
        Target::Rows => "dialog-rows",
        Target::Notes => "dialog-notes",
        Target::Brief => "dialog-brief",
        Target::TableRow2 => "dialog-table-row-2",
        Target::Message => "dialog-message",
        Target::Options => "dialog-options",
        Target::OptionsMenu => "dialog-options-menu",
        Target::OptOverlay => "dialog-option-overlay",
        Target::OptClosable => "dialog-option-closable",
        Target::OptCloseButton => "dialog-option-close-button",
        Target::OptKeyboard => "dialog-option-keyboard",
        Target::EntranceSlide => "dialog-entrance-slide",
        Target::EntranceFade => "dialog-entrance-fade",
        Target::EntranceFadeSlide => "dialog-entrance-fade-slide",
        Target::EntranceNone => "dialog-entrance-none",
        Target::RunAction => "dialog-run-action",
        Target::ActionNotice => "dialog-action-ran",
        Target::ShareOpen => "dialog-share-open",
        Target::ShareBody => "dialog-share-body",
        Target::ShareFile => "dialog-share-file",
        Target::ShareRecipient => "dialog-share-recipient",
        Target::ShareAccess => "dialog-share-access",
        Target::ShareChoices => "dialog-share-choices",
        Target::ShareView => "dialog-share-view",
        Target::ShareEdit => "dialog-share-edit",
        Target::ShareNote => "dialog-share-note",
        Target::ShareClose => "dialog-share-close",
        Target::ShareCancel => "dialog-share-cancel",
        Target::ShareConfirm => "dialog-share-confirm",
        Target::ShareConfirmed => "dialog-share-confirmed",
        Target::ShareSavedNote => "dialog-share-saved-note",
        Target::ShareReset => "dialog-share-reset",
        Target::OpenHeading => "dialog-open-heading",
        Target::CustomHeading => "dialog-custom-heading",
        Target::ScrollHeading => "dialog-scroll-heading",
        Target::TableHeading => "dialog-table-heading",
        Target::UntitledHeading => "dialog-untitled-heading",
        Target::PaddingHeading => "dialog-padding-heading",
        Target::StyleHeading => "dialog-style-heading",
        Target::WidthHeading => "dialog-width-heading",
        Target::TextHeading => "dialog-text-heading",
        Target::FocusHeading => "dialog-focus-heading",
    }
}

struct WebDialog<'a> {
    page: &'a Page<'a>,
    draft: Option<String>,
    viewport_height: f64,
}

impl<'a> WebDialog<'a> {
    fn new(page: &'a Page<'a>, width: Option<u32>) -> Self {
        let viewport_width = width.unwrap_or(1320);
        page.set_viewport(viewport_width, VIEWPORT_HEIGHT).unwrap();
        let _ = page.eval(
            "(() => { \
                window.__eweDialogClipboard = null; \
                document.addEventListener('copy', (event) => { \
                    const fromClipboard = event.clipboardData?.getData('text/plain') || ''; \
                    const fromSelection = window.getSelection?.()?.toString() || ''; \
                    window.__eweDialogClipboard = fromClipboard || fromSelection || null; \
                }, true); \
            })()",
        );
        Self {
            page,
            draft: None,
            viewport_height: f64::from(VIEWPORT_HEIGHT),
        }
    }

    fn settle(&self) {
        let _ = self.page.wait_for_reactive(25, 2_000);
    }

    fn arm_mutation_watch(&self) {
        let _ = self.page.eval(
            "(() => { \
                window.__eweDialogMutated = false; \
                if (window.__eweDialogObserver) { \
                    window.__eweDialogObserver.disconnect(); \
                } \
                const root = document.getElementById('dialog-sample') || document.body; \
                const obs = new MutationObserver(() => { window.__eweDialogMutated = true; }); \
                obs.observe(root, { childList: true, subtree: true, attributes: true, characterData: true }); \
                window.__eweDialogObserver = obs; \
            })()",
        );
    }

    fn wait_for_mutation(&self, context: &str, timeout: std::time::Duration) {
        let _ =
            block_on_future_scoped(self.page.wait_for_observation(context, timeout, POLL, || {
                self.page
                    .eval("window.__eweDialogMutated === true")
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            }));
        let _ = self.page.eval(
            "(() => { \
                if (window.__eweDialogObserver) { \
                    window.__eweDialogObserver.disconnect(); \
                    window.__eweDialogObserver = null; \
                } \
            })()",
        );
        self.settle();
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

    fn read_draft(&self, target: Target) -> Option<String> {
        let id = target_id(target);
        self.page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{id}'); \
                    if (!el) return null; \
                    return typeof el.value === 'string' ? el.value : null; \
                }})()"
            ))
            .ok()
            .and_then(|value| value.as_str().map(ToOwned::to_owned))
    }

    fn active_selector(&self) -> String {
        self.page
            .eval("document.activeElement?.id || ''")
            .ok()
            .and_then(|value| value.as_str().map(ToOwned::to_owned))
            .filter(|id| !id.is_empty())
            .map_or_else(|| "body".to_owned(), |id| format!("#{id}"))
    }

    fn press_key(&mut self, key: ProtocolKey) {
        let target_selector = self.active_selector();
        match key {
            ProtocolKey::X => {
                let _ = self.page.locator(&target_selector).press("x");
                self.settle();
                self.draft = self.read_draft(Target::Draft);
            }
            ProtocolKey::Escape => {
                self.arm_mutation_watch();
                let _ = self.page.locator(&target_selector).press("Escape");
                self.wait_for_mutation(
                    "DOM mutation after Escape",
                    std::time::Duration::from_millis(800),
                );
            }
            ProtocolKey::Home => {
                let _ = self.page.locator(&target_selector).press("Home");
                self.settle();
            }
            ProtocolKey::End => {
                let _ = self.page.locator(&target_selector).press("End");
                self.settle();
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
            ProtocolKey::SelectAll => {
                let _ = self.page.eval(
                    "(() => { \
                        const el = document.activeElement; \
                        if (!el) return; \
                        el.dispatchEvent(new KeyboardEvent('keydown', { key: 'a', code: 'KeyA', metaKey: true, ctrlKey: true, bubbles: true, cancelable: true })); \
                    })()",
                );
                self.settle();
            }
            ProtocolKey::Copy => {
                let _ = self.page.eval(
                    "(() => { \
                        const text = window.getSelection?.()?.toString() || ''; \
                        window.__eweDialogClipboard = text.length > 0 ? text : null; \
                        const el = document.activeElement || document.body; \
                        el.dispatchEvent(new KeyboardEvent('keydown', { key: 'c', code: 'KeyC', metaKey: true, ctrlKey: true, bubbles: true, cancelable: true })); \
                    })()",
                );
                self.settle();
            }
        }
    }
}

impl DialogPanel for WebDialog<'_> {
    fn act(&mut self, action: Action) -> impl Future<Output = ()> {
        match action {
            Action::Enter(target) => {
                let id = target_id(target);
                self.wait_for_element(id);
                self.arm_mutation_watch();
                let _ = self.page.eval(&format!(
                    "(() => {{ \
                        const el = document.getElementById('{id}'); \
                        if (!el) return; \
                        el.scrollIntoView({{ block: 'nearest' }}); \
                        el.focus({{ preventScroll: true }}); \
                        const ev = new KeyboardEvent('keydown', {{ key: 'Enter', code: 'Enter', bubbles: true, cancelable: true }}); \
                        const notPrevented = el.dispatchEvent(ev); \
                        if (notPrevented && el.tagName === 'BUTTON' && !el.disabled) el.click(); \
                    }})()"
                ));
                self.wait_for_mutation(&format!("DOM mutation after Enter #{id}"), TIMEOUT);
            }
            Action::Click(target) => {
                let id = target_id(target);
                self.wait_for_element(id);
                self.arm_mutation_watch();
                click(self.page, id);
                let wait = if matches!(target, Target::Message) {
                    std::time::Duration::from_millis(150)
                } else {
                    TIMEOUT
                };
                self.wait_for_mutation(&format!("DOM mutation after Click #{id}"), wait);
            }
            Action::ClickBackdrop => {
                self.arm_mutation_watch();
                let _ = self
                    .page
                    .eval("document.getElementById('dialog-modal')?.click()");
                self.wait_for_mutation(
                    "DOM mutation after backdrop click",
                    std::time::Duration::from_millis(800),
                );
            }
            Action::Focus(target) => {
                let id = target_id(target);
                self.wait_for_element(id);
                let _ = self.page.eval(&format!(
                    "(() => {{ \
                        const el = document.getElementById('{id}'); \
                        if (!el) return false; \
                        el.scrollIntoView({{ block: 'nearest' }}); \
                        el.focus(); \
                        return true; \
                    }})()"
                ));
                self.settle();
            }
            Action::Type(target, text) => {
                let id = target_id(target);
                self.wait_for_element(id);
                let locator = self.page.locator(&format!("#{id}"));
                let _ = locator.scroll_into_view();
                locator.fill(text).unwrap();
                self.settle();
                self.arm_mutation_watch();
                let _ = locator.press("Enter");
                self.wait_for_mutation(
                    &format!("DOM mutation after Type #{id}"),
                    std::time::Duration::from_millis(3000),
                );
            }
            Action::Key(key) => self.press_key(key),
            Action::Wheel => {
                self.wait_for_element("dialog-rows");
                let _ = self.page.eval(
                    "(() => { \
                        const el = document.getElementById('dialog-rows'); \
                        if (!el) return; \
                        el.dispatchEvent(new WheelEvent('wheel', { deltaY: 480, bubbles: true, cancelable: true })); \
                        el.scrollTop = el.scrollHeight; \
                    })()",
                );
                self.settle();
            }
        }
        ready(())
    }

    fn closed(&mut self) -> impl Future<Output = bool> {
        let closed = block_on_future_scoped(self.page.wait_for_observation(
            "dialog content absent",
            TIMEOUT,
            POLL,
            || {
                self.page
                    .eval("document.getElementById('dialog-content') === null")
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .is_ok();
        ready(closed)
    }

    fn visible(&mut self, target: Target) -> impl Future<Output = bool> {
        let id = target_id(target);
        let visible = self
            .page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{id}'); \
                    if (!el || el.closest('[hidden], [inert]')) return false; \
                    const r = el.getBoundingClientRect(); \
                    return r.width > 0 && r.height > 0; \
                }})()"
            ))
            .ok()
            .and_then(|value| value.as_bool())
            .unwrap_or(false);
        ready(visible)
    }

    fn focused(&mut self, target: Target) -> impl Future<Output = bool> {
        let id = target_id(target);
        let ok = self
            .page
            .eval(&format!("document.activeElement?.id === '{id}'"))
            .ok()
            .and_then(|value| value.as_bool())
            .unwrap_or(false);
        ready(ok)
    }

    fn checked(&mut self, target: Target) -> impl Future<Output = Option<bool>> {
        let id = target_id(target);
        let checked = self
            .page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{id}'); \
                    if (!el) return null; \
                    if (el.tagName === 'INPUT') return Boolean(el.checked); \
                    const aria = el.getAttribute('aria-checked') ?? el.getAttribute('aria-pressed'); \
                    if (aria === 'true') return true; \
                    if (aria === 'false') return false; \
                    if (el.classList.contains('menu-checkbox') || el.classList.contains('menu-radio') || el.classList.contains('kit-menu-row')) {{ \
                        return document.getElementById('{id}-check') !== null; \
                    }} \
                    return null; \
                }})()"
            ))
            .ok()
            .and_then(|value| value.as_bool());
        ready(checked)
    }

    fn draft(&mut self, target: Target) -> impl Future<Output = Option<String>> {
        ready(self.read_draft(target))
    }

    fn saved_draft_preserved(&mut self) -> impl Future<Output = bool> {
        let initial = self.draft.as_deref().expect("Capture the unsent draft");
        ready(self.read_draft(Target::Draft).as_deref() == Some(initial))
    }

    fn text(&mut self, target: Target) -> impl Future<Output = Option<String>> {
        let id = target_id(target);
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

    fn selected(&mut self, target: Target) -> impl Future<Output = Option<bool>> {
        let id = target_id(target);
        let value = self
            .page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{id}'); \
                    if (!el) return null; \
                    const aria = el.getAttribute('aria-selected') ?? el.getAttribute('aria-pressed'); \
                    if (aria === 'true') return true; \
                    if (aria === 'false') return false; \
                    return el.classList.contains('kit-dialog-table-row-selected'); \
                }})()"
            ))
            .ok()
            .and_then(|value| value.as_bool());
        ready(value)
    }

    fn clipboard(&mut self) -> impl Future<Output = Option<String>> {
        let value = self
            .page
            .eval(
                "(() => { \
                    if (typeof window.__eweDialogClipboard === 'string' && window.__eweDialogClipboard.length > 0) { \
                        return window.__eweDialogClipboard; \
                    } \
                    const sel = window.getSelection?.()?.toString() || ''; \
                    return sel.length > 0 ? sel : null; \
                })()",
            )
            .ok()
            .and_then(|value| value.as_str().map(ToOwned::to_owned));
        ready(value)
    }

    fn layout(&mut self, expected: Layout) -> impl Future<Output = bool> {
        let viewport_height = self.viewport_height;
        let ok = match expected {
            Layout::FirstRowVisible => self
                .page
                .eval(
                    "(() => { \
                        const vp = document.getElementById('dialog-rows')?.getBoundingClientRect(); \
                        const row = document.getElementById('dialog-row-1')?.getBoundingClientRect(); \
                        if (!vp || !row) return false; \
                        return row.top >= vp.top - 1 && row.bottom <= vp.bottom + 1; \
                    })()",
                )
                .ok()
                .and_then(|value| value.as_bool())
                .unwrap_or(false),
            Layout::LastRowVisible => self
                .page
                .eval(
                    "(() => { \
                        const vp = document.getElementById('dialog-rows')?.getBoundingClientRect(); \
                        const row = document.getElementById('dialog-row-14')?.getBoundingClientRect(); \
                        if (!vp || !row) return false; \
                        return row.top >= vp.top - 1 && row.bottom <= vp.bottom + 1; \
                    })()",
                )
                .ok()
                .and_then(|value| value.as_bool())
                .unwrap_or(false),
            Layout::CancelReachable | Layout::ConfirmReachable => {
                let target = match expected {
                    Layout::CancelReachable => Target::Cancel,
                    _ => Target::Confirm,
                };
                let id = target_id(target);
                self.page
                    .eval(&format!(
                        "(() => {{ \
                            const body = document.getElementById('dialog-content')?.getBoundingClientRect(); \
                            const action = document.getElementById('{id}')?.getBoundingClientRect(); \
                            if (!body || !action) return false; \
                            return action.left >= body.left - 1 \
                                && action.bottom <= body.bottom + 1 \
                                && action.bottom <= {viewport_height} + 1; \
                        }})()"
                    ))
                    .ok()
                    .and_then(|value| value.as_bool())
                    .unwrap_or(false)
            }
        };
        ready(ok)
    }
}

fn run_web_case(example: &Example, name: &str, width: Option<u32>) {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        page.goto(address).unwrap();
        wait_until_ready(page);
        click(page, "Dialog");
        read(page, "panel-title", "Dialog");
        let mut driver = WebDialog::new(page, width);
        driver.settle();
        block_on_future_scoped(DialogSpec::new(&mut driver).act_and_observe(example, name));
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
    ($example:ident, $width:expr, _) => {};
    ($example:ident, $width:expr, $name:ident) => {
        #[test]
        fn $name() {
            run_web_case(&$example, stringify!($name), $width);
        }
    };
}

macro_rules! register_standard {
    ($example:ident, Standard, $name:tt) => {
        register_case!($example, None, $name);
    };
    ($example:ident, Resized, $name:tt) => {};
}

macro_rules! register_resized {
    ($example:ident, $width:expr, Resized, $name:tt) => {
        register_case!($example, Some($width), $name);
    };
    ($example:ident, $width:expr, Standard, $name:tt) => {};
}

macro_rules! register_web_modes {
    ($($example:ident($fixture:ident) { $($name:tt => $action:expr, $then:expr,)+ })+) => {
        $(
            const $example: Example = Example {
                steps: &[$(Step {
                    name: case_name!($name),
                    action: $action,
                    then: &$then,
                },)+],
            };
        )+

        mod web_server {
            use super::*;

            $($(register_standard!($example, $fixture, $name);)+)+

            mod wide {
                use super::*;

                $($(register_resized!($example, 1320, $fixture, $name);)+)+
            }

            mod narrow {
                use super::*;

                $($(register_resized!($example, 640, $fixture, $name);)+)+
            }
        }
    };
}

dialog_examples!(register_web_modes);

#[test]
fn section_trigger_buttons_are_horizontally_centered() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        page.goto(&format!("{address}/components/dialog")).unwrap();
        wait_until_ready(page);
        read(page, "panel-title", "Dialog");

        for button_id in [
            "dialog-open",
            "dialog-custom",
            "dialog-scroll",
            "dialog-table",
            "dialog-untitled",
            "dialog-padding",
            "dialog-style",
            "dialog-width",
            "dialog-text",
        ] {
            let frame_id = format!("{button_id}-frame");
            assert_rendered_control(page, &format!("#{button_id}"));
            let delta = page
                .eval(&format!(
                    "(() => {{ \
                        const frame = document.getElementById('{frame_id}'); \
                        const btn = document.getElementById('{button_id}'); \
                        if (!frame || !btn) return 9999; \
                        const fr = frame.getBoundingClientRect(); \
                        const br = btn.getBoundingClientRect(); \
                        const frameCenter = fr.left + fr.width / 2; \
                        const btnCenter = br.left + br.width / 2; \
                        return Math.abs(btnCenter - frameCenter); \
                    }})()"
                ))
                .unwrap()
                .as_f64()
                .unwrap_or(9999.0);
            assert!(
                delta <= 4.0,
                "Expected #{button_id} to be horizontally centered in #{frame_id} (|dx| = {delta:.1}px)"
            );
        }
    });
}
