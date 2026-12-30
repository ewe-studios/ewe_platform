//! Run the shared Message executable specification against the live Web host.

use std::future::{ready, Future};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    protocol::{Input, MessagePanel, Rect},
    spec::MessageSpec,
};
use crate::browser::{click, read, run_browser, wait_until_ready, POLL, TIMEOUT};

const SETTLE_MS: u64 = 40;
const REACTIVE_TIMEOUT_MS: u64 = 4_000;
const VIEWPORT_WIDTH: u32 = 1141;
const VIEWPORT_HEIGHT: u32 = 1399;

struct WebMessage<'a> {
    page: &'a Page<'a>,
    clipboard_seed: Option<String>,
}

impl WebMessage<'_> {
    fn settle(&self) {
        self.page
            .wait_for_reactive(SETTLE_MS, REACTIVE_TIMEOUT_MS)
            .expect("Wait for reactive frame to settle");
    }

    fn arm_mutation_watch(&self) {
        let _ = self.page.eval(
            "(() => { \
                window.__eweMsgMutated = false; \
                if (window.__eweMsgObserver) { \
                    window.__eweMsgObserver.disconnect(); \
                } \
                const root = document.getElementById('application') || document.body; \
                const obs = new MutationObserver((records) => { \
                    if (records.some((r) => !(r.type === 'attributes' && r.attributeName === 'value'))) { \
                        window.__eweMsgMutated = true; \
                    } \
                }); \
                obs.observe(root, { childList: true, subtree: true, attributes: true, characterData: true }); \
                window.__eweMsgObserver = obs; \
            })()",
        );
    }

    fn wait_for_mutation(&self, context: &str) {
        let _ =
            block_on_future_scoped(self.page.wait_for_observation(context, TIMEOUT, POLL, || {
                self.page
                    .eval("window.__eweMsgMutated === true")
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            }));
        let _ = self.page.eval(
            "(() => { \
                if (window.__eweMsgObserver) { \
                    window.__eweMsgObserver.disconnect(); \
                    window.__eweMsgObserver = null; \
                } \
            })()",
        );
        self.settle();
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

    fn install_telemetry(&self) {
        let _ = self.page.eval(
            "(() => { \
                if (window.__eweMsgHooked) return; \
                window.__eweMsgHooked = true; \
                window.__eweMsgActionCount = 0; \
                window.__eweMsgLinks = []; \
                window.__eweMsgError = null; \
                const origFetch = window.fetch; \
                window.fetch = (...args) => { \
                    const url = typeof args[0] === 'string' ? args[0] : (args[0]?.url || ''); \
                    if (url.includes('/action')) window.__eweMsgActionCount += 1; \
                    return origFetch.apply(window, args); \
                }; \
                window.addEventListener('error', (event) => { \
                    window.__eweMsgError = String(event.message || event.error || 'error'); \
                }); \
                const origOpen = window.open; \
                window.open = (url, ...rest) => { \
                    if (url) window.__eweMsgLinks.push(String(url)); \
                    return origOpen ? origOpen.call(window, url, ...rest) : null; \
                }; \
            })()",
        );
    }

    fn open_message_panel(&self) -> bool {
        self.install_telemetry();
        if !self.wait_for_element("Message") {
            return false;
        }
        click(self.page, "Message");
        read(self.page, "panel-title", "Message");
        self.wait_for_element("message-gallery");
        self.settle();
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
}

impl MessagePanel for WebMessage<'_> {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        let ok = match input {
            Input::OpenMessage => self.open_message_panel(),
            Input::Click(name) => {
                if self.wait_for_element(name) {
                    self.arm_mutation_watch();
                    click(self.page, name);
                    self.wait_for_mutation(&format!("click #{name}"));
                    true
                } else {
                    false
                }
            }
            Input::Focus(name) => {
                if self.wait_for_element(name) {
                    let _ = self.page.locator(&format!("#{name}")).scroll_into_view();
                    let _ = self
                        .page
                        .eval(&format!("document.getElementById('{name}')?.focus()"));
                    self.settle();
                    true
                } else {
                    false
                }
            }
            Input::Hover(name) => {
                if self.wait_for_element(name) {
                    let locator = self.page.locator(&format!("#{name}"));
                    let _ = locator.scroll_into_view();
                    let _ = locator.hover();
                    self.settle();
                    true
                } else {
                    false
                }
            }
            Input::PressKey(key) => {
                let mapped = match key {
                    "tab" => "Tab",
                    "enter" => "Enter",
                    other => other,
                };
                let target = self.active_selector();
                let expects_mutation = mapped == "Enter" && target == "#msg-action-retry";
                if expects_mutation {
                    self.arm_mutation_watch();
                }
                let _ = self.page.locator(&target).press(mapped);
                if expects_mutation {
                    self.wait_for_mutation(&format!("press {mapped} on {target}"));
                } else {
                    self.settle();
                }
                true
            }
            Input::SeedClipboard(text) => {
                self.clipboard_seed = Some(text.to_owned());
                let escaped = serde_json::to_string(text).unwrap_or_else(|_| "\"\"".to_owned());
                let _ = self.page.eval(&format!(
                    "(() => {{ \
                        window.__eweMsgClipboard = {escaped}; \
                        if (navigator.clipboard) {{ \
                            navigator.clipboard.writeText = async (value) => {{ \
                                window.__eweMsgClipboard = String(value); \
                            }}; \
                        }} \
                    }})()"
                ));
                true
            }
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
                    const text = (el.textContent || '').trim(); \
                    if (text.length > 0) return text; \
                    const aria = el.getAttribute('aria-label'); \
                    return aria ? aria.trim() : ''; \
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
                    return {{ left: r.left, top: r.top, height: r.height }}; \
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

    fn focused(&mut self) -> impl Future<Output = Option<String>> {
        let id = self
            .page
            .eval("document.activeElement?.id || null")
            .ok()
            .and_then(|value| value.as_str().map(ToOwned::to_owned));
        ready(id)
    }

    fn clipboard(&mut self) -> impl Future<Output = Option<String>> {
        let value = self
            .page
            .eval("typeof window.__eweMsgClipboard === 'string' ? window.__eweMsgClipboard : null")
            .ok()
            .and_then(|raw| raw.as_str().map(ToOwned::to_owned))
            .or_else(|| self.clipboard_seed.clone());
        ready(value)
    }

    fn link_requests(&mut self) -> impl Future<Output = Vec<String>> {
        let links = self
            .page
            .eval("Array.isArray(window.__eweMsgLinks) ? window.__eweMsgLinks : []")
            .ok()
            .and_then(|value| {
                value.as_array().map(|items| {
                    items
                        .iter()
                        .filter_map(|item| item.as_str().map(ToOwned::to_owned))
                        .collect()
                })
            })
            .unwrap_or_default();
        ready(links)
    }

    fn action_count(&mut self) -> impl Future<Output = usize> {
        let count = self
            .page
            .eval("Number(window.__eweMsgActionCount || 0)")
            .ok()
            .and_then(|value| value.as_u64())
            .and_then(|n| usize::try_from(n).ok())
            .unwrap_or(0);
        ready(count)
    }

    fn surface_error(&mut self) -> impl Future<Output = Option<String>> {
        let err = self
            .page
            .eval("window.__eweMsgError || null")
            .ok()
            .and_then(|value| value.as_str().map(ToOwned::to_owned));
        ready(err)
    }
}

macro_rules! register_web_case {
    ($scenario:ident) => {
        #[test]
        fn $scenario() {
            let ctx = foundation_core::env::host();
            let app = component_explorer::server::app(ctx.clone()).unwrap();
            run_browser(app, ctx, |_, page, address| {
                page.set_viewport(VIEWPORT_WIDTH, VIEWPORT_HEIGHT).unwrap();
                page.goto(address).unwrap();
                wait_until_ready(page);
                let mut driver = WebMessage {
                    page,
                    clipboard_seed: None,
                };
                block_on_future_scoped(MessageSpec::new(&mut driver).$scenario());
            });
        }
    };
}

register_web_case!(open_message);
register_web_case!(compare_the_sender_slots);
register_web_case!(read_the_support_message);
register_web_case!(tab_copy_to_like);
register_web_case!(tab_like_to_save);
register_web_case!(tab_save_to_retry);
register_web_case!(enter_on_copy_message);
register_web_case!(enter_on_like_message);
register_web_case!(enter_on_save_message);
register_web_case!(inspect_its_footer);
register_web_case!(read_the_two_messages);
register_web_case!(press_enter_on_open);
register_web_case!(read_the_assistant_response);
register_web_case!(press_enter_on_like_this_response);
register_web_case!(read_group_and_custom_style);
register_web_case!(compare_the_visible_headings_and_descriptions);
register_web_case!(activate_its_retry_action);
register_web_case!(click_its_retry_action);
register_web_case!(action_tooltips_show_on_hover);
register_web_case!(read_imessage_bubbles);
register_web_case!(read_android_messages_bubbles);
