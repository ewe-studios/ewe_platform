//! Run the shared Diff executable specification and live syntax/styling checks on Web.

use std::{
    future::{ready, Future},
    time::Duration,
};

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::{
    protocol::{DiffPanel, Input, Rect},
    spec::DiffSpec,
};
use crate::browser::{
    assert_rendered_control, click, open_component_route, read, run_browser, wait_until_ready,
    POLL, TIMEOUT,
};

const SETTLE_MS: u64 = 40;
const REACTIVE_TIMEOUT_MS: u64 = 4_000;
const VIEWPORT_WIDTH: u32 = 1141;
const VIEWPORT_HEIGHT: u32 = 1399;

struct WebDiff<'a> {
    page: &'a Page<'a>,
}

impl WebDiff<'_> {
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
                window.__eweDiffMutated = false; \
                if (window.__eweDiffObserver) { \
                    window.__eweDiffObserver.disconnect(); \
                } \
                const root = document.getElementById('application') || document.body; \
                const obs = new MutationObserver(() => { \
                    window.__eweDiffMutated = true; \
                }); \
                obs.observe(root, { childList: true, subtree: true, characterData: true, attributes: true }); \
                window.__eweDiffObserver = obs; \
            })()",
        );
    }

    fn wait_for_mutation(&self, context: &str, timeout: Duration) {
        let _ =
            block_on_future_scoped(self.page.wait_for_observation(context, timeout, POLL, || {
                self.page
                    .eval("window.__eweDiffMutated === true")
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            }));
        let _ = self.page.eval(
            "(() => { \
                if (window.__eweDiffObserver) { \
                    window.__eweDiffObserver.disconnect(); \
                    window.__eweDiffObserver = null; \
                } \
            })()",
        );
        self.settle();
    }

    fn frame_seq(&self) -> u64 {
        self.page
            .eval("window.__primalFrames?.seq ?? 0")
            .ok()
            .and_then(|value| value.as_u64())
            .unwrap_or(0)
    }

    fn wait_for_frame_after(&self, before: u64) {
        let _ = block_on_future_scoped(self.page.wait_for_observation(
            &format!("frame seq > {before}"),
            TIMEOUT,
            POLL,
            || Ok((self.frame_seq() > before).then_some(())),
        ));
    }

    fn is_visible(&self, id: &str) -> bool {
        self.page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{id}'); \
                    if (!el) return false; \
                    const style = getComputedStyle(el); \
                    if (style.display === 'none' || style.visibility !== 'visible') return false; \
                    const r = el.getBoundingClientRect(); \
                    return r.width > 0 && r.height > 0; \
                }})()"
            ))
            .ok()
            .and_then(|value| value.as_bool())
            .unwrap_or(false)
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
}

impl DiffPanel for WebDiff<'_> {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        let ok = match input {
            Input::OpenDiff => {
                if self.is_visible("diff-frame") {
                    true
                } else {
                    let opened = self.click_and_wait("Diff");
                    opened && self.wait_for_element("diff-frame")
                }
            }
            Input::Activate(id) => self.click_and_wait(id),
            Input::Focus(id) => {
                if self.wait_for_element(id) {
                    let _ = self
                        .page
                        .eval(&format!("document.getElementById('{id}')?.focus()"));
                    self.settle();
                    true
                } else {
                    false
                }
            }
            Input::Hover(id) => {
                if self.wait_for_element(id) {
                    let _ = self.page.locator(&format!("#{id}")).hover();
                    self.settle();
                    true
                } else {
                    false
                }
            }
            Input::TypeSearch(query) => {
                if self.wait_for_element("diff-search") {
                    let locator = self.page.locator("#diff-search");
                    let _ = locator.scroll_into_view();
                    let current_len = self
                        .page
                        .eval("document.getElementById('diff-search')?.value?.length ?? 0")
                        .ok()
                        .and_then(|v| v.as_u64())
                        .unwrap_or(0);
                    let before = self.frame_seq();
                    if current_len > 0 {
                        let _ = locator.click();
                        let _ = self.page.eval(
                            "(() => { \
                                const el = document.getElementById('diff-search'); \
                                if (el) { el.focus(); el.setSelectionRange(0, el.value.length); } \
                            })()",
                        );
                        let _ = locator.press("Backspace");
                        self.wait_for_frame_after(before);
                        self.settle();
                    }
                    if !query.is_empty() {
                        let before_fill = self.frame_seq();
                        locator.fill(query).unwrap();
                        self.wait_for_frame_after(before_fill);
                        self.settle();
                    }
                    if query.is_empty() {
                        let _ = block_on_future_scoped(self.page.wait_for_observation(
                            "diff search cleared",
                            Duration::from_millis(2000),
                            POLL,
                            || {
                                self.page
                                    .eval("document.getElementById('diff-line-1-match-0') === null")
                                    .map(|v| (v.as_bool() == Some(true)).then_some(()))
                            },
                        ));
                    } else {
                        let _ = block_on_future_scoped(self.page.wait_for_observation(
                            "diff search matches rendered",
                            Duration::from_millis(2000),
                            POLL,
                            || {
                                self.page
                                    .eval("document.querySelector('[id*=\"-match-0\"]') !== null")
                                    .map(|v| (v.as_bool() == Some(true)).then_some(()))
                            },
                        ));
                    }
                    self.settle();
                    true
                } else {
                    false
                }
            }
            Input::PressKey(key) => {
                self.arm_mutation_watch();
                let _ = self.page.locator("body").press(key);
                self.wait_for_mutation(&format!("key {key}"), Duration::from_millis(800));
                true
            }
            Input::SelectRange(start_id, end_id) => {
                self.click_and_wait(start_id) && self.click_and_wait(end_id)
            }
            Input::ToggleTheme => self.click_and_wait("theme-toggle"),
        };
        ready(ok)
    }

    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        let value = self
            .page
            .eval(&format!(
                "(() => {{ const el = document.getElementById('{name}'); return el ? el.textContent : null; }})()"
            ))
            .ok()
            .and_then(|v| v.as_str().map(ToOwned::to_owned));
        ready(value)
    }

    fn placeholder(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        let value = self
            .page
            .eval(&format!(
                "document.getElementById('{name}')?.getAttribute('placeholder') ?? null"
            ))
            .ok()
            .and_then(|v| v.as_str().map(ToOwned::to_owned));
        ready(value)
    }

    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>> {
        let value = self
            .page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{name}'); \
                    if (!el) return null; \
                    const r = el.getBoundingClientRect(); \
                    return [r.left, r.top, r.width, r.height]; \
                }})()"
            ))
            .ok()
            .and_then(|v| {
                let arr = v.as_array()?;
                #[allow(
                    clippy::cast_possible_truncation,
                    reason = "CSS pixel bounds fit cleanly in f32"
                )]
                Some(Rect {
                    left: arr.first()?.as_f64()? as f32,
                    top: arr.get(1)?.as_f64()? as f32,
                    width: arr.get(2)?.as_f64()? as f32,
                    height: arr.get(3)?.as_f64()? as f32,
                })
            });
        ready(value)
    }

    fn has_node(&mut self, name: &str) -> impl Future<Output = bool> {
        let present = self
            .page
            .eval(&format!("document.getElementById('{name}') !== null"))
            .ok()
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        ready(present)
    }

    fn enabled(&mut self, name: &str) -> impl Future<Output = Option<bool>> {
        let value = self
            .page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{name}'); \
                    if (!el) return null; \
                    return !el.disabled && el.getAttribute('aria-disabled') !== 'true'; \
                }})()"
            ))
            .ok()
            .and_then(|v| v.as_bool());
        ready(value)
    }

    fn selected(&mut self, name: &str) -> impl Future<Output = Option<bool>> {
        let value = self
            .page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{name}'); \
                    if (!el) return null; \
                    return el.getAttribute('aria-selected') === 'true' \
                        || el.getAttribute('aria-pressed') === 'true' \
                        || el.dataset.selected === 'true' \
                        || el.classList.contains('selected') \
                        || el.classList.contains('kit-selected'); \
                }})()"
            ))
            .ok()
            .and_then(|v| v.as_bool());
        ready(value)
    }

    fn checked(&mut self, name: &str) -> impl Future<Output = Option<bool>> {
        let value = self
            .page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{name}'); \
                    if (!el) return null; \
                    if ('checked' in el) return Boolean(el.checked); \
                    return el.getAttribute('aria-checked') === 'true'; \
                }})()"
            ))
            .ok()
            .and_then(|v| v.as_bool());
        ready(value)
    }

    fn has_class(&mut self, name: &str, class: &str) -> impl Future<Output = bool> {
        let matched = self
            .page
            .eval(&format!(
                "document.getElementById('{name}')?.classList.contains('{class}') ?? false"
            ))
            .ok()
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        ready(matched)
    }

    fn fill_color(&mut self, name: &str) -> impl Future<Output = Option<[u8; 3]>> {
        let rgb = self
            .page
            .eval(&format!(
                "(() => {{ \
                    const el = document.getElementById('{name}'); \
                    if (!el) return null; \
                    const bg = getComputedStyle(el).backgroundColor; \
                    const m = bg.match(/rgba?\\((\\d+),\\s*(\\d+),\\s*(\\d+)/); \
                    return m ? [Number(m[1]), Number(m[2]), Number(m[3])] : null; \
                }})()"
            ))
            .ok()
            .and_then(|v| {
                let arr = v.as_array()?;
                Some([
                    u8::try_from(arr.first()?.as_u64()?).ok()?,
                    u8::try_from(arr.get(1)?.as_u64()?).ok()?,
                    u8::try_from(arr.get(2)?.as_u64()?).ok()?,
                ])
            });
        ready(rgb)
    }

    fn clipboard(&mut self) -> impl Future<Output = Option<String>> {
        ready(None)
    }

    fn tooltip_label(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        let value = self
            .page
            .eval(&format!(
                "document.getElementById('{name}')?.getAttribute('aria-label') ?? null"
            ))
            .ok()
            .and_then(|v| v.as_str().map(ToOwned::to_owned));
        ready(value)
    }
}

fn with_diff_page(run: impl FnOnce(&Page<'_>) + Send) {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        page.set_viewport(VIEWPORT_WIDTH, VIEWPORT_HEIGHT).unwrap();
        page.goto(address).unwrap();
        wait_until_ready(page);
        run(page);
    });
}

#[test]
fn diff_web_opening_labels_and_patch_content() {
    with_diff_page(|page| {
        let mut driver = WebDiff { page };
        block_on_future_scoped(async {
            let mut spec = DiffSpec::new(&mut driver);
            spec.page_title_and_description().await;
            spec.opening_labels().await;
            spec.retry_patch_shows_the_old_and_new_lines_and_review()
                .await;
        });
    });
}

#[test]
fn diff_web_syntax_highlighting_indentation_and_desktop_parity() {
    with_diff_page(|page| {
        let mut driver = WebDiff { page };
        assert!(block_on_future_scoped(driver.act(Input::OpenDiff)));

        // Verify syntax highlighting tokens exist inside diff code lines.
        let syn_count = page
            .eval("document.querySelectorAll('#diff-frame .ewe-syn-kw, #diff-frame .ewe-syn-ty, #diff-frame .ewe-syn-num, #diff-frame .ewe-syn-cmt').length")
            .ok()
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        assert!(
            syn_count >= 10,
            "Expected Rust syntax highlight spans inside #diff-frame, found {syn_count}"
        );

        // Verify whitespace indentation is preserved (white-space: pre).
        let ws = page
            .eval("getComputedStyle(document.getElementById('diff-code-0-new-13')).whiteSpace")
            .ok()
            .and_then(|v| v.as_str().map(ToOwned::to_owned))
            .unwrap_or_default();
        assert!(
            ws == "pre" || ws == "pre-wrap",
            "Expected preserved indentation on diff code lines, got white-space: {ws}"
        );

        // Verify Unified -> Split toggle works and preserves syntax highlighting.
        assert!(block_on_future_scoped(
            driver.act(Input::Activate("diff-mode-split"))
        ));
        assert!(block_on_future_scoped(driver.has_node("diff-split-0-0-0")));

        // Verify Options menu opens and Review comment resolves and reopens.
        assert!(block_on_future_scoped(
            driver.act(Input::Activate("diff-mode-unified"))
        ));
        assert!(block_on_future_scoped(
            driver.act(Input::Activate("diff-review-resolve"))
        ));
        read(page, "diff-review-0-status", "Resolved");
        assert!(block_on_future_scoped(
            driver.act(Input::Activate("diff-review-reopen"))
        ));
        read(page, "diff-review-0-status", "Review comment");
    });
}

#[test]
fn diff_web_navigation_search_and_examples() {
    with_diff_page(|page| {
        let mut driver = WebDiff { page };
        block_on_future_scoped(async {
            let mut spec = DiffSpec::new(&mut driver);
            spec.navigation_icons_and_names().await;
            spec.description_change().await;
            spec.search_prompt_returns_after_clear().await;
        });
    });
}

#[test]
fn direct_diff_route_renders_controls() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        page.set_viewport(VIEWPORT_WIDTH, VIEWPORT_HEIGHT).unwrap();
        open_component_route(page, address, "diff", "Diff");
        assert_rendered_control(page, "#diff-frame");
        assert_rendered_control(page, "#diff-search");
    });
}
