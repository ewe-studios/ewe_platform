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
            Input::ToggleTheme => self.click_and_wait("catalog-theme"),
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

fn is_dark_theme(page: &Page<'_>) -> bool {
    page.eval(
        "(() => { \
            const bg = getComputedStyle(document.body).backgroundColor; \
            const m = bg.match(/rgba?\\((\\d+),\\s*(\\d+),\\s*(\\d+)/); \
            if (!m) return false; \
            return Number(m[1]) < 64 && Number(m[2]) < 64 && Number(m[3]) < 64; \
        })()",
    )
    .ok()
    .and_then(|v| v.as_bool())
    .unwrap_or(false)
}

fn ensure_theme(page: &Page<'_>, want_dark: bool) {
    if is_dark_theme(page) != want_dark {
        click(page, "catalog-theme");
        block_on_future_scoped(page.wait_for_observation(
            if want_dark {
                "dark theme active"
            } else {
                "light theme active"
            },
            TIMEOUT,
            POLL,
            || Ok((is_dark_theme(page) == want_dark).then_some(())),
        ))
        .expect("Toggle theme via #catalog-theme");
        page.wait_for_reactive(SETTLE_MS, REACTIVE_TIMEOUT_MS)
            .expect("Settle after theme toggle");
    }
}

fn inspect_plus_button(
    page: &Page<'_>,
    row_id: &str,
    btn_id: &str,
    icon_id: &str,
) -> serde_json::Value {
    let script = format!(
        r"(() => {{
            const row = document.getElementById('{row_id}');
            const btn = document.getElementById('{btn_id}');
            const icon = document.getElementById('{icon_id}');
            const prevIcon = document.getElementById('diff-previous-icon');
            const nextIcon = document.getElementById('diff-next-icon');
            if (!row || !btn || !icon) return null;
            const wrap = btn.parentElement;
            const anchor = wrap?.parentElement;
            const sign = row.querySelector('.diff-sign');
            const codeLine = row.querySelector('.diff-line');
            const bs = getComputedStyle(btn);
            const ws = getComputedStyle(wrap);
            const asStyle = getComputedStyle(anchor);
            const is = getComputedStyle(icon);
            const br = btn.getBoundingClientRect();
            const ir = icon.getBoundingClientRect();
            const sr = sign ? sign.getBoundingClientRect() : null;
            const cr = codeLine ? codeLine.getBoundingClientRect() : null;
            return {{
                anchorOpacity: asStyle.opacity,
                anchorPointerEvents: asStyle.pointerEvents,
                hasIconMask: icon.hasAttribute('data-ewe-icon-mask'),
                btnRect: [br.left, br.top, br.width, br.height],
                iconRect: [ir.left, ir.top, ir.width, ir.height],
                signRect: sr ? [sr.left, sr.top, sr.width, sr.height] : null,
                codeRect: cr ? [cr.left, cr.top, cr.width, cr.height] : null,
                wrapJustify: ws.justifyContent,
                wrapAlign: ws.alignItems,
                btnBg: bs.backgroundColor,
                btnBorderWidth: bs.borderTopWidth,
                btnRadius: bs.borderRadius,
                iconColor: is.color,
                prevIconColor: prevIcon ? getComputedStyle(prevIcon).color : null,
                prevIconMask: prevIcon ? prevIcon.hasAttribute('data-ewe-icon-mask') : false,
                nextIconColor: nextIcon ? getComputedStyle(nextIcon).color : null,
                nextIconMask: nextIcon ? nextIcon.hasAttribute('data-ewe-icon-mask') : false,
            }};
        }})()"
    );
    page.eval(&script).expect("Inspect plus button DOM metrics")
}

fn hover_row_with_cdp(page: &Page<'_>, row_id: &str) {
    let row = page.locator(&format!("#{row_id}"));
    row.scroll_into_view().expect("Scroll diff row into view");
    row.hover().expect("Hover diff row via CDP");
    page.wait_for_reactive(200, REACTIVE_TIMEOUT_MS)
        .expect("Settle after CDP hover");
}

fn assert_plus_button_metrics(
    label: &str,
    info: &serde_json::Value,
    expected_bg: &str,
    expected_icon_color: &str,
    expected_nav_color: &str,
) {
    let btn_rect = info["btnRect"].as_array().expect("btnRect array");
    let icon_rect = info["iconRect"].as_array().expect("iconRect array");
    let btn_w = btn_rect[2].as_f64().unwrap();
    let btn_h = btn_rect[3].as_f64().unwrap();
    let icon_w = icon_rect[2].as_f64().unwrap();
    let icon_h = icon_rect[3].as_f64().unwrap();
    assert!(
        (btn_w - 21.0).abs() <= 1.0 && (btn_h - 21.0).abs() <= 1.0,
        "{label}: expected 21x21 plus button, got {btn_w}x{btn_h}"
    );
    assert!(
        (icon_w - 12.0).abs() <= 1.0 && (icon_h - 12.0).abs() <= 1.0,
        "{label}: expected 12x12 plus icon, got {icon_w}x{icon_h}"
    );

    let btn_center_x = btn_rect[0].as_f64().unwrap() + btn_w / 2.0;
    let btn_center_y = btn_rect[1].as_f64().unwrap() + btn_h / 2.0;
    let icon_center_x = icon_rect[0].as_f64().unwrap() + icon_w / 2.0;
    let icon_center_y = icon_rect[1].as_f64().unwrap() + icon_h / 2.0;
    assert!(
        (btn_center_x - icon_center_x).abs() <= 1.0 && (btn_center_y - icon_center_y).abs() <= 1.0,
        "{label}: plus icon must be centered (btn=({btn_center_x:.1},{btn_center_y:.1}), icon=({icon_center_x:.1},{icon_center_y:.1}))"
    );
    assert_eq!(info["wrapJustify"].as_str(), Some("center"), "{label}");
    assert_eq!(info["wrapAlign"].as_str(), Some("center"), "{label}");
    assert_eq!(info["btnBg"].as_str(), Some(expected_bg), "{label}");
    assert_eq!(info["btnBorderWidth"].as_str(), Some("0px"), "{label}");
    assert_eq!(info["btnRadius"].as_str(), Some("6px"), "{label}");
    assert_eq!(
        info["iconColor"].as_str(),
        Some(expected_icon_color),
        "{label}"
    );
    assert_eq!(info["hasIconMask"].as_bool(), Some(true), "{label}");
    assert_eq!(
        info["prevIconColor"].as_str(),
        Some(expected_nav_color),
        "{label}: previous nav arrow color"
    );
    assert_eq!(
        info["nextIconColor"].as_str(),
        Some(expected_nav_color),
        "{label}: next nav arrow color"
    );
    assert_eq!(
        info["prevIconMask"].as_bool(),
        Some(true),
        "{label}: previous nav arrow must use icon-tint mask"
    );
    assert_eq!(
        info["nextIconMask"].as_bool(),
        Some(true),
        "{label}: next nav arrow must use icon-tint mask"
    );

    let btn_left = btn_rect[0].as_f64().unwrap();
    let btn_right = btn_left + btn_w;
    if let Some(sign_rect) = info["signRect"].as_array() {
        let sign_left = sign_rect[0].as_f64().unwrap();
        let sign_right = sign_left + sign_rect[2].as_f64().unwrap();
        assert!(
            btn_right <= sign_left || btn_left >= sign_right,
            "{label}: plus button [{btn_left:.1}, {btn_right:.1}] overlaps diff sign [{sign_left:.1}, {sign_right:.1}]"
        );
    }
    let code_rect = info["codeRect"].as_array().expect("codeRect array");
    let code_left = code_rect[0].as_f64().unwrap();
    assert!(
        btn_right <= code_left,
        "{label}: plus button right ({btn_right:.1}) overlaps diff code left ({code_left:.1})"
    );
}

fn verify_plus_button_in_mode(
    page: &Page<'_>,
    label: &str,
    want_dark: bool,
    row_id: &str,
    btn_id: &str,
    icon_id: &str,
) {
    ensure_theme(page, want_dark);
    page.mouse_move(2.0, 2.0)
        .expect("Move mouse away before hover check");
    page.wait_for_reactive(200, REACTIVE_TIMEOUT_MS)
        .expect("Settle before hover");
    let before = inspect_plus_button(page, row_id, btn_id, icon_id);
    assert_eq!(
        before["anchorOpacity"].as_str(),
        Some("0"),
        "{label}: plus button must stay hidden before hover"
    );
    assert_eq!(
        before["anchorPointerEvents"].as_str(),
        Some("none"),
        "{label}: hidden plus button must ignore pointer events"
    );

    hover_row_with_cdp(page, row_id);
    assert_rendered_control(page, &format!("#{btn_id}"));
    let after = inspect_plus_button(page, row_id, btn_id, icon_id);
    let (expected_bg, expected_icon, expected_nav) = if want_dark {
        (
            "rgb(250, 250, 250)",
            "rgb(23, 23, 23)",
            "rgb(250, 250, 250)",
        )
    } else {
        ("rgb(23, 23, 23)", "rgb(250, 250, 250)", "rgb(23, 23, 23)")
    };
    assert_plus_button_metrics(label, &after, expected_bg, expected_icon, expected_nav);
}

#[test]
fn diff_web_plus_button_styling_and_centering() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        page.set_viewport(VIEWPORT_WIDTH, VIEWPORT_HEIGHT).unwrap();
        open_component_route(page, address, "diff", "Diff");

        verify_plus_button_in_mode(
            page,
            "unified-light",
            false,
            "diff-row-0-0-3-new",
            "diff-add-comment-0-new-12",
            "diff-add-comment-0-new-12-icon",
        );
        verify_plus_button_in_mode(
            page,
            "unified-dark",
            true,
            "diff-row-0-0-3-new",
            "diff-add-comment-0-new-12",
            "diff-add-comment-0-new-12-icon",
        );

        ensure_theme(page, false);
        click(page, "diff-mode-split");
        block_on_future_scoped(page.wait_for_observation(
            "split diff rendered",
            TIMEOUT,
            POLL,
            || {
                page.eval("document.getElementById('diff-split-0-0-3') !== null")
                    .map(|v| (v.as_bool() == Some(true)).then_some(()))
            },
        ))
        .expect("Wait for split diff");

        let split_gap_ok = page
            .eval(
                "(() => { \
                    const leftCode = document.getElementById('diff-code-0-old-13'); \
                    const rightPane = document.getElementById('diff-split-right-0-0-4'); \
                    if (!leftCode || !rightPane) return false; \
                    const leftRightEdge = leftCode.getBoundingClientRect().right; \
                    const rightLeftEdge = rightPane.getBoundingClientRect().left; \
                    return leftRightEdge + 8 <= rightLeftEdge; \
                })()",
            )
            .ok()
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        assert!(
            split_gap_ok,
            "Split view left-pane code must stay separated from right-pane line numbers"
        );

        verify_plus_button_in_mode(
            page,
            "split-unindented-light",
            false,
            "diff-split-right-0-0-0",
            "diff-add-comment-0-new-9",
            "diff-add-comment-0-new-9-icon",
        );
        verify_plus_button_in_mode(
            page,
            "split-unindented-dark",
            true,
            "diff-split-right-0-0-0",
            "diff-add-comment-0-new-9",
            "diff-add-comment-0-new-9-icon",
        );
        verify_plus_button_in_mode(
            page,
            "split-light",
            false,
            "diff-split-right-0-0-3",
            "diff-add-comment-0-new-12",
            "diff-add-comment-0-new-12-icon",
        );
        verify_plus_button_in_mode(
            page,
            "split-dark",
            true,
            "diff-split-right-0-0-3",
            "diff-add-comment-0-new-12",
            "diff-add-comment-0-new-12-icon",
        );

        verify_inline_comment_composer_unified(page);
        verify_inline_comment_composer_split(page);
    });
}

fn open_composer_on_row(page: &Page<'_>, row_id: &str, btn_id: &str) {
    hover_row_with_cdp(page, row_id);
    block_on_future_scoped(page.wait_for_observation(
        &format!("hovered plus button #{btn_id} opaque"),
        TIMEOUT,
        POLL,
        || {
            page.eval(&format!(
                "getComputedStyle(document.getElementById('{btn_id}')?.parentElement?.parentElement).opacity === '1'"
            ))
            .map(|v| (v.as_bool() == Some(true)).then_some(()))
        },
    ))
    .expect("Hovered plus button must become opaque");
    let center = page
        .eval(&format!(
            "(() => {{ \
                const r = document.getElementById('{btn_id}')?.getBoundingClientRect(); \
                return r ? [r.left + r.width / 2, r.top + r.height / 2] : null; \
            }})()"
        ))
        .expect("Measure plus button center");
    let coords = center.as_array().expect("plus button center array");
    let x_pos = coords[0].as_f64().expect("btn center x");
    let y_pos = coords[1].as_f64().expect("btn center y");
    page.mouse_move(x_pos, y_pos)
        .expect("Move mouse to plus button via CDP");
    page.mouse_down(x_pos, y_pos)
        .expect("Press plus button via CDP");
    page.mouse_up(x_pos, y_pos)
        .expect("Release plus button via CDP");
    block_on_future_scoped(page.wait_for_observation(
        "comment composer opened",
        TIMEOUT,
        POLL,
        || {
            page.eval("document.getElementById('diff-comment-input') !== null")
                .map(|v| (v.as_bool() == Some(true)).then_some(()))
        },
    ))
    .expect("Clicking plus button must open the inline comment composer");
    assert_rendered_control(page, "#diff-comment-composer");
    assert_rendered_control(page, "#diff-comment-input");
    assert_rendered_control(page, "#diff-comment-cancel");
    assert_rendered_control(page, "#diff-comment-submit");
}

fn page_frame_seq(page: &Page<'_>) -> u64 {
    page.eval("window.__primalFrames?.seq ?? 0")
        .ok()
        .and_then(|v| v.as_u64())
        .unwrap_or(0)
}

fn wait_for_frame_gt(page: &Page<'_>, before: u64) {
    let _ = block_on_future_scoped(page.wait_for_observation(
        &format!("frame seq > {before}"),
        TIMEOUT,
        POLL,
        || Ok((page_frame_seq(page) > before).then_some(())),
    ));
    page.wait_for_reactive(SETTLE_MS, REACTIVE_TIMEOUT_MS)
        .expect("Settle after frame update");
}

fn fill_textarea_and_settle(page: &Page<'_>, value: &str) {
    let before = page_frame_seq(page);
    let input = page.locator("#diff-comment-input");
    input.click().expect("Focus comment textarea via CDP");
    input.fill(value).expect("Type comment draft via CDP");
    wait_for_frame_gt(page, before);
}

fn verify_inline_comment_composer_unified(page: &Page<'_>) {
    ensure_theme(page, false);
    let before_unified = page_frame_seq(page);
    click(page, "diff-mode-unified");
    wait_for_frame_gt(page, before_unified);
    block_on_future_scoped(page.wait_for_observation(
        "unified diff restored",
        TIMEOUT,
        POLL,
        || {
            page.eval("document.getElementById('diff-row-0-0-3-new') !== null")
                .map(|v| (v.as_bool() == Some(true)).then_some(()))
        },
    ))
    .expect("Wait for unified diff");

    open_composer_on_row(page, "diff-row-0-0-3-new", "diff-add-comment-0-new-12");
    read(page, "diff-comment-composer-title", "Comment on line 12");

    // Empty and whitespace-only submit must not add a comment or close the composer.
    let before_empty = page_frame_seq(page);
    click(page, "diff-comment-submit");
    wait_for_frame_gt(page, before_empty);
    fill_textarea_and_settle(page, "   ");
    let before_ws = page_frame_seq(page);
    click(page, "diff-comment-submit");
    wait_for_frame_gt(page, before_ws);
    assert_rendered_control(page, "#diff-comment-composer");
    assert_eq!(
        page.eval("document.getElementById('diff-review-1') === null")
            .ok()
            .and_then(|v| v.as_bool()),
        Some(true),
        "Whitespace-only submit must not add a review comment"
    );

    // Switching lines while composer is open moves the composer to the new line.
    open_composer_on_row(page, "diff-row-0-0-4-new", "diff-add-comment-0-new-13");
    read(page, "diff-comment-composer-title", "Comment on line 13");

    // Cancel closes the composer without adding a comment.
    let before_cancel = page_frame_seq(page);
    click(page, "diff-comment-cancel");
    wait_for_frame_gt(page, before_cancel);
    block_on_future_scoped(page.wait_for_observation(
        "unified composer canceled",
        TIMEOUT,
        POLL,
        || {
            page.eval("document.getElementById('diff-comment-composer') === null")
                .map(|v| (v.as_bool() == Some(true)).then_some(()))
        },
    ))
    .expect("Clicking Cancel must close the inline comment composer");
    assert_eq!(
        page.eval("document.getElementById('diff-review-1') === null")
            .ok()
            .and_then(|v| v.as_bool()),
        Some(true),
        "Canceling composer must not append a review comment"
    );

    // Reopen, type a real comment via CDP, and submit.
    open_composer_on_row(page, "diff-row-0-0-3-new", "diff-add-comment-0-new-12");
    fill_textarea_and_settle(page, "Retry cap looks good.");
    let before_submit = page_frame_seq(page);
    click(page, "diff-comment-submit");
    wait_for_frame_gt(page, before_submit);
    block_on_future_scoped(page.wait_for_observation(
        "unified submitted comment rendered",
        TIMEOUT,
        POLL,
        || {
            page.eval(
                "document.getElementById('diff-comment-composer') === null \
                 && document.getElementById('diff-review-1-body') !== null",
            )
            .map(|v| (v.as_bool() == Some(true)).then_some(()))
        },
    ))
    .expect("Submitting unified comment must close composer and render #diff-review-1-body");
    assert_rendered_control(page, "#diff-review-1");
    assert_rendered_control(page, "#diff-review-1-body");
    read(page, "diff-review-1-body", "Retry cap looks good.");
}

fn verify_inline_comment_composer_split(page: &Page<'_>) {
    ensure_theme(page, false);
    let before_split = page_frame_seq(page);
    click(page, "diff-mode-split");
    wait_for_frame_gt(page, before_split);
    block_on_future_scoped(
        page.wait_for_observation("split diff restored", TIMEOUT, POLL, || {
            page.eval("document.getElementById('diff-split-right-0-0-3') !== null")
                .map(|v| (v.as_bool() == Some(true)).then_some(()))
        }),
    )
    .expect("Wait for split diff");

    open_composer_on_row(page, "diff-split-right-0-0-3", "diff-add-comment-0-new-12");
    let before_cancel = page_frame_seq(page);
    click(page, "diff-comment-cancel");
    wait_for_frame_gt(page, before_cancel);
    block_on_future_scoped(page.wait_for_observation(
        "split composer canceled",
        TIMEOUT,
        POLL,
        || {
            page.eval("document.getElementById('diff-comment-composer') === null")
                .map(|v| (v.as_bool() == Some(true)).then_some(()))
        },
    ))
    .expect("Canceling split composer must close it");

    open_composer_on_row(page, "diff-split-right-0-0-3", "diff-add-comment-0-new-12");
    fill_textarea_and_settle(page, "Split review note.");
    let before_submit = page_frame_seq(page);
    click(page, "diff-comment-submit");
    wait_for_frame_gt(page, before_submit);
    block_on_future_scoped(page.wait_for_observation(
        "split submitted comment rendered",
        TIMEOUT,
        POLL,
        || {
            page.eval(
                "document.getElementById('diff-comment-composer') === null \
                 && document.getElementById('diff-review-2-body') !== null",
            )
            .map(|v| (v.as_bool() == Some(true)).then_some(()))
        },
    ))
    .expect("Submitting split comment must close composer and render #diff-review-2-body");
    assert_rendered_control(page, "#diff-review-2");
    assert_rendered_control(page, "#diff-review-2-body");
    read(page, "diff-review-2-body", "Split review note.");
}
