//! Exercise every Chart card on `/components/chart` against the live Web host.
//!
//! Verifies unblocked pointer hit-testing (`elementFromPoint`), two-point hover
//! tooltip updates, `pointerleave` clearing, keyboard guide navigation
//! (`Home`, `ArrowRight`, `ArrowLeft`, `Escape`), and the Replay control.

use std::path::Path;

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use crate::browser::{
    assert_no_browser_errors, assert_rendered_control, click, open_component_route, run_browser,
    wait_until_ready, POLL, TIMEOUT,
};

const VIEWPORT_WIDTH: u32 = 1280;
const VIEWPORT_HEIGHT: u32 = 1000;
const SETTLE_MS: u64 = 40;
const REACTIVE_TIMEOUT_MS: u64 = 4_000;

/// Every visible chart plot rendered on `/components/chart` and its two probe coordinates.
///
/// Coordinates are normalized `(x, y)` inside the canvas bounding box.
struct ChartProbe {
    id: &'static str,
    p1: (f64, f64),
    p2: (f64, f64),
}

const ALL_CHART_PROBES: &[ChartProbe] = &[
    // Stacked Area (Visitors)
    ChartProbe {
        id: "chart-area-stacked-plot",
        p1: (0.25, 0.50),
        p2: (0.75, 0.50),
    },
    // Pie & Donut (hit distinct slices inside `contain` bounds, avoiding 12 o'clock pad gaps)
    ChartProbe {
        id: "chart-pie-plot",
        p1: (0.50, 0.30),
        p2: (0.50, 0.70),
    },
    ChartProbe {
        id: "chart-pie-donut-plot",
        p1: (0.54, 0.18),
        p2: (0.46, 0.18),
    },
    ChartProbe {
        id: "chart-pie-pad-angle-plot",
        p1: (0.62, 0.16),
        p2: (0.20, 0.30),
    },
    ChartProbe {
        id: "chart-pie-label-plot",
        p1: (0.58, 0.20),
        p2: (0.42, 0.80),
    },
    // Radar
    ChartProbe {
        id: "chart-radar-plot",
        p1: (0.50, 0.25),
        p2: (0.72, 0.65),
    },
    ChartProbe {
        id: "chart-radar-multiple-plot",
        p1: (0.50, 0.25),
        p2: (0.72, 0.65),
    },
    ChartProbe {
        id: "chart-radar-dots-plot",
        p1: (0.50, 0.25),
        p2: (0.72, 0.65),
    },
    ChartProbe {
        id: "chart-radar-lines-only-plot",
        p1: (0.50, 0.25),
        p2: (0.72, 0.65),
    },
    // Vertical, Stacked, Rounded, Negative, and Regional Bars
    ChartProbe {
        id: "chart-bar-plot",
        p1: (0.25, 0.60),
        p2: (0.75, 0.60),
    },
    ChartProbe {
        id: "chart-bar-regions-plot",
        p1: (0.25, 0.60),
        p2: (0.75, 0.60),
    },
    ChartProbe {
        id: "chart-stacked-plot",
        p1: (0.25, 0.60),
        p2: (0.75, 0.60),
    },
    ChartProbe {
        id: "chart-bar-rounded-plot",
        p1: (0.25, 0.60),
        p2: (0.75, 0.60),
    },
    ChartProbe {
        id: "chart-bar-bottom-plot",
        p1: (0.25, 0.60),
        p2: (0.75, 0.60),
    },
    ChartProbe {
        id: "chart-bar-top-plot",
        p1: (0.25, 0.40),
        p2: (0.75, 0.40),
    },
    // Horizontal Bars (row-guide: sweep vertically)
    ChartProbe {
        id: "chart-bar-left-plot",
        p1: (0.40, 0.20),
        p2: (0.40, 0.80),
    },
    ChartProbe {
        id: "chart-bar-right-plot",
        p1: (0.60, 0.20),
        p2: (0.60, 0.80),
    },
    ChartProbe {
        id: "chart-bar-negative-plot",
        p1: (0.25, 0.50),
        p2: (0.75, 0.50),
    },
    // Gradient Bars
    ChartProbe {
        id: "chart-bar-gradient-bottom-plot",
        p1: (0.25, 0.60),
        p2: (0.75, 0.60),
    },
    ChartProbe {
        id: "chart-bar-gradient-top-plot",
        p1: (0.25, 0.40),
        p2: (0.75, 0.40),
    },
    ChartProbe {
        id: "chart-bar-gradient-left-plot",
        p1: (0.40, 0.20),
        p2: (0.40, 0.80),
    },
    ChartProbe {
        id: "chart-bar-gradient-right-plot",
        p1: (0.60, 0.20),
        p2: (0.60, 0.80),
    },
    ChartProbe {
        id: "chart-bar-gradient-per-bar-plot",
        p1: (0.25, 0.60),
        p2: (0.75, 0.60),
    },
    ChartProbe {
        id: "chart-bar-gradient-diagonal-plot",
        p1: (0.25, 0.60),
        p2: (0.75, 0.60),
    },
    // Lines
    ChartProbe {
        id: "chart-line-plot",
        p1: (0.25, 0.50),
        p2: (0.75, 0.50),
    },
    ChartProbe {
        id: "chart-line-linear-plot",
        p1: (0.25, 0.50),
        p2: (0.75, 0.50),
    },
    ChartProbe {
        id: "chart-line-step-after-plot",
        p1: (0.25, 0.50),
        p2: (0.75, 0.50),
    },
    ChartProbe {
        id: "chart-line-dots-plot",
        p1: (0.25, 0.50),
        p2: (0.75, 0.50),
    },
    // Areas
    ChartProbe {
        id: "chart-area-plot",
        p1: (0.25, 0.50),
        p2: (0.75, 0.50),
    },
    ChartProbe {
        id: "chart-area-linear-plot",
        p1: (0.25, 0.50),
        p2: (0.75, 0.50),
    },
    ChartProbe {
        id: "chart-area-gradient-plot",
        p1: (0.25, 0.50),
        p2: (0.75, 0.50),
    },
    ChartProbe {
        id: "chart-area-in-progress-plot",
        p1: (0.25, 0.50),
        p2: (0.65, 0.50),
    },
    // Candlesticks
    ChartProbe {
        id: "chart-candles-plot",
        p1: (0.25, 0.50),
        p2: (0.75, 0.50),
    },
    ChartProbe {
        id: "chart-candles-narrow-plot",
        p1: (0.25, 0.50),
        p2: (0.75, 0.50),
    },
    ChartProbe {
        id: "chart-candles-wide-plot",
        p1: (0.25, 0.50),
        p2: (0.75, 0.50),
    },
    ChartProbe {
        id: "chart-candles-tick-margin-plot",
        p1: (0.25, 0.50),
        p2: (0.75, 0.50),
    },
    // Sankey Annual Income Statements
    ChartProbe {
        id: "chart-flows-plot",
        p1: (0.28, 0.45),
        p2: (0.70, 0.65),
    },
    ChartProbe {
        id: "chart-flows-2024-plot",
        p1: (0.28, 0.45),
        p2: (0.70, 0.65),
    },
];

fn open_chart_gallery(page: &Page<'_>, address: &str) {
    page.set_viewport(VIEWPORT_WIDTH, VIEWPORT_HEIGHT).unwrap();
    page.goto(address).unwrap();
    wait_until_ready(page);
    click(page, "Chart");
    block_on_future_scoped(
        page.wait_for_observation("Chart panel open", TIMEOUT, POLL, || {
            page.eval("document.getElementById('panel-title')?.textContent?.trim() === 'Chart'")
                .map(|value| (value.as_bool() == Some(true)).then_some(()))
        }),
    )
    .expect("Chart panel must open");
    let _ = page.wait_for_reactive(SETTLE_MS, REACTIVE_TIMEOUT_MS);
}

fn audit_chart_slice(page: &Page<'_>, probes: &[ChartProbe]) -> Vec<String> {
    let mut failures = Vec::new();
    for probe in probes {
        let script = format!(
            "(() => {{
                const c = document.getElementById({id:?});
                if (!c) return {{ error: 'MISSING_CANVAS' }};
                c.scrollIntoView({{ block: 'center' }});
                const r = c.getBoundingClientRect();
                if (r.width <= 0 || r.height <= 0) return {{ error: 'ZERO_SIZE' }};

                const x1 = r.left + r.width * {x1};
                const y1 = r.top + r.height * {y1};
                const x2 = r.left + r.width * {x2};
                const y2 = r.top + r.height * {y2};

                const hit1 = document.elementFromPoint(x1, y1);
                const blockedBy = hit1 && hit1 !== c
                    ? (hit1.tagName + '#' + hit1.id + '.' + Array.from(hit1.classList).join('.'))
                    : null;

                // Dispatch real pointermove on the actual elementFromPoint target so overlays block!
                (hit1 || c).dispatchEvent(new PointerEvent('pointermove', {{
                    bubbles: true, clientX: x1, clientY: y1, pointerType: 'mouse'
                }}));
                const tip1 = document.querySelector('.ewe-chart-tooltip:not([hidden])')?.textContent?.trim() || '';

                const hit2 = document.elementFromPoint(x2, y2);
                (hit2 || c).dispatchEvent(new PointerEvent('pointermove', {{
                    bubbles: true, clientX: x2, clientY: y2, pointerType: 'mouse'
                }}));
                const tip2 = document.querySelector('.ewe-chart-tooltip:not([hidden])')?.textContent?.trim() || '';

                c.dispatchEvent(new PointerEvent('pointerleave', {{ bubbles: true, pointerType: 'mouse' }}));
                const tipAfterLeave = document.querySelector('.ewe-chart-tooltip:not([hidden])')?.textContent?.trim() || '';

                const tabindex = c.getAttribute('tabindex');
                c.focus();
                c.dispatchEvent(new KeyboardEvent('keydown', {{ key: 'Home', bubbles: true, cancelable: true }}));
                const kHome = c.getAttribute('aria-description') || '';
                const kHomeTip = document.querySelector('.ewe-chart-tooltip:not([hidden])')?.textContent?.trim() || '';

                c.dispatchEvent(new KeyboardEvent('keydown', {{ key: 'ArrowRight', bubbles: true, cancelable: true }}));
                const kRight = c.getAttribute('aria-description') || '';

                c.dispatchEvent(new KeyboardEvent('keydown', {{ key: 'ArrowLeft', bubbles: true, cancelable: true }}));
                const kLeft = c.getAttribute('aria-description') || '';

                c.dispatchEvent(new KeyboardEvent('keydown', {{ key: 'Escape', bubbles: true, cancelable: true }}));
                const kEsc = c.getAttribute('aria-description') || '';
                const kEscTip = document.querySelector('.ewe-chart-tooltip:not([hidden])')?.textContent?.trim() || '';

                return {{
                    blockedBy,
                    tip1,
                    tip2,
                    tipAfterLeave,
                    tabindex,
                    kHome,
                    kHomeTip,
                    kRight,
                    kLeft,
                    kEsc,
                    kEscTip,
                }};
            }})()",
            id = probe.id,
            x1 = probe.p1.0,
            y1 = probe.p1.1,
            x2 = probe.p2.0,
            y2 = probe.p2.1,
        );
        let res = page.eval(&script).expect("Evaluate chart audit script");
        record_probe_failures(probe.id, &res, &mut failures);
    }
    failures
}

fn record_probe_failures(id: &str, res: &serde_json::Value, failures: &mut Vec<String>) {
    if let Some(err) = res.get("error").and_then(|v| v.as_str()) {
        failures.push(format!("{id}: {err}"));
        return;
    }
    if let Some(blocker) = res.get("blockedBy").and_then(|v| v.as_str()) {
        failures.push(format!("{id}: pointer blocked by {blocker}"));
    }
    let tip1 = res["tip1"].as_str().unwrap_or_default();
    let tip2 = res["tip2"].as_str().unwrap_or_default();
    let tip_leave = res["tipAfterLeave"].as_str().unwrap_or_default();
    if tip1.is_empty() {
        failures.push(format!("{id}: first hover produced no tooltip"));
    }
    if tip2.is_empty() {
        failures.push(format!("{id}: second hover produced no tooltip"));
    }
    if !tip1.is_empty() && tip1 == tip2 {
        failures.push(format!(
            "{id}: hover tooltip did not change between two points (stayed {tip1:?})"
        ));
    }
    if !tip_leave.is_empty() {
        failures.push(format!(
            "{id}: pointerleave did not clear tooltip ({tip_leave:?})"
        ));
    }
    if res["tabindex"].as_str() != Some("0") {
        failures.push(format!("{id}: missing tabindex='0'"));
    }
    let k_home = res["kHome"].as_str().unwrap_or_default();
    let k_home_tip = res["kHomeTip"].as_str().unwrap_or_default();
    let k_right = res["kRight"].as_str().unwrap_or_default();
    let k_left = res["kLeft"].as_str().unwrap_or_default();
    let k_esc = res["kEsc"].as_str().unwrap_or_default();
    let k_esc_tip = res["kEscTip"].as_str().unwrap_or_default();
    if k_home.is_empty() || k_home_tip.is_empty() {
        failures.push(format!(
            "{id}: Home key did not set aria-description and tooltip"
        ));
    }
    if k_right.is_empty() || k_right == k_home {
        failures.push(format!(
            "{id}: ArrowRight did not advance guide (home={k_home:?}, right={k_right:?})"
        ));
    }
    if k_left != k_home {
        failures.push(format!(
            "{id}: ArrowLeft did not return to Home guide (home={k_home:?}, left={k_left:?})"
        ));
    }
    if !k_esc.is_empty() || !k_esc_tip.is_empty() {
        failures.push(format!(
            "{id}: Escape did not clear guide (aria={k_esc:?}, tip={k_esc_tip:?})"
        ));
    }
}

#[test]
fn every_chart_card_supports_pointer_hover_and_keyboard_guides() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        open_chart_gallery(page, address);
        let failures = audit_chart_slice(page, ALL_CHART_PROBES);
        assert!(
            failures.is_empty(),
            "Chart gallery interaction failures ({} issues across {} charts):\n  - {}",
            failures.len(),
            ALL_CHART_PROBES.len(),
            failures.join("\n  - ")
        );
    });
}

#[test]
fn replay_button_retriggers_entrance_and_settles() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        open_chart_gallery(page, address);
        let replay_clicked = page
            .eval(
                r#"(() => {
                    const label = document.getElementById('chart-replay-label');
                    const btn = label?.closest('button, [role="button"]')
                        || Array.from(document.querySelectorAll('button, [role="button"]'))
                            .find(b => b.textContent.trim().includes('Replay'));
                    if (!btn) return false;
                    btn.click();
                    return true;
                })()"#,
            )
            .unwrap();
        assert_eq!(
            replay_clicked.as_bool(),
            Some(true),
            "Chart gallery must render a clickable Replay button"
        );
        block_on_future_scoped(page.wait_for_observation(
            "Replay draw-cycle-* applied",
            TIMEOUT,
            POLL,
            || {
                let value =
                    page.eval("Boolean(document.querySelector('[class*=\"draw-cycle-\"]'))")?;
                Ok((value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .expect("Clicking Replay must apply draw-cycle-* entrance classes to chart surfaces");
    });
}

#[test]
fn radar_labels_do_not_collapse_or_overlap() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        open_chart_gallery(page, address);
        let result = page
            .eval(
                r#"(() => {
                    const cardIds = [
                        'chart-radar-card',
                        'chart-radar-multiple-card',
                        'chart-radar-dots-card',
                        'chart-radar-lines-only-card',
                    ];
                    const failures = [];
                    for (const cardId of cardIds) {
                        const card = document.getElementById(cardId);
                        if (!card) {
                            failures.push(`${cardId}: missing card`);
                            continue;
                        }
                        card.scrollIntoView({ block: 'center' });
                        const plot = card.querySelector('[class*="radar-plot-"]');
                        if (!plot) {
                            failures.push(`${cardId}: missing radar-plot-* container`);
                            continue;
                        }
                        const plotRect = plot.getBoundingClientRect();
                        const slots = Array.from(card.querySelectorAll('.radar-slot'));
                        if (slots.length !== 6) {
                            failures.push(`${cardId}: expected 6 .radar-slot elements, found ${slots.length}`);
                            continue;
                        }
                        const rects = slots.map((slot, idx) => {
                            const r = slot.getBoundingClientRect();
                            return {
                                idx,
                                text: slot.textContent.trim(),
                                left: r.left,
                                top: r.top,
                                right: r.right,
                                bottom: r.bottom,
                                relLeft: r.left - plotRect.left,
                                relTop: r.top - plotRect.top,
                            };
                        });
                        for (const r of rects) {
                            if (Math.abs(r.relLeft) < 2 && Math.abs(r.relTop) < 2) {
                                failures.push(
                                    `${cardId}: slot ${r.idx} (${r.text}) collapsed to (0, 0) relative to plot`
                                );
                            }
                        }
                        for (let i = 0; i < rects.length; i++) {
                            for (let j = i + 1; j < rects.length; j++) {
                                const a = rects[i];
                                const b = rects[j];
                                const overlapsX = a.left < b.right - 0.5 && a.right > b.left + 0.5;
                                const overlapsY = a.top < b.bottom - 0.5 && a.bottom > b.top + 0.5;
                                if (overlapsX && overlapsY) {
                                    failures.push(
                                        `${cardId}: slot ${a.idx} (${a.text}) overlaps slot ${b.idx} (${b.text})`
                                    );
                                }
                            }
                        }
                    }
                    return failures;
                })()"#,
            )
            .expect("Evaluate radar label geometry check");
        let failures = result
            .as_array()
            .expect("Expected array of radar label failures");
        assert!(
            failures.is_empty(),
            "Radar label layout failures ({}):\n  - {}",
            failures.len(),
            failures
                .iter()
                .filter_map(|v| v.as_str())
                .collect::<Vec<_>>()
                .join("\n  - ")
        );
    });
}

#[test]
fn chart_card_text_stays_inside_card_bounds() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        open_chart_gallery(page, address);
        let result = page
            .eval(
                r#"(() => {
                    const cards = Array.from(document.querySelectorAll('.explorer-chart-case'));
                    const failures = [];
                    if (cards.length !== 38) {
                        failures.push(`Expected 38 .explorer-chart-case cards, found ${cards.length}`);
                    }
                    for (let idx = 0; idx < cards.length; idx++) {
                        const card = cards[idx];
                        const cardLabel = card.id || `card[${idx}]`;
                        card.scrollIntoView({ block: 'center' });
                        const cardRect = card.getBoundingClientRect();

                        const walker = document.createTreeWalker(card, NodeFilter.SHOW_ELEMENT);
                        let node = walker.nextNode();
                        while (node) {
                            if (node.closest('.chart-readings') || node.closest('[hidden]')) {
                                node = walker.nextNode();
                                continue;
                            }
                            const hasDirectText = Array.from(node.childNodes).some(
                                (c) => c.nodeType === Node.TEXT_NODE && c.textContent.trim().length > 0
                            );
                            if (hasDirectText) {
                                const style = getComputedStyle(node);
                                const r = node.getBoundingClientRect();
                                if (style.display !== 'none' && style.visibility !== 'hidden' && r.width > 0 && r.height > 0) {
                                    if (r.right > cardRect.right + 1.5) {
                                        failures.push(
                                            `${cardLabel}: text "${node.textContent.trim()}" overflows right (${r.right.toFixed(1)} > ${(cardRect.right + 1.5).toFixed(1)})`
                                        );
                                    }
                                    if (r.left < cardRect.left - 1.5) {
                                        failures.push(
                                            `${cardLabel}: text "${node.textContent.trim()}" overflows left (${r.left.toFixed(1)} < ${(cardRect.left - 1.5).toFixed(1)})`
                                        );
                                    }
                                    if (r.bottom > cardRect.bottom + 1.5) {
                                        failures.push(
                                            `${cardLabel}: text "${node.textContent.trim()}" overflows bottom (${r.bottom.toFixed(1)} > ${(cardRect.bottom + 1.5).toFixed(1)})`
                                        );
                                    }
                                }
                            }
                            node = walker.nextNode();
                        }

                        const finding = card.querySelector('[id$="-finding"]');
                        const note = card.querySelector('[id$="-note"]');
                        if (finding && note) {
                            const fRect = finding.getBoundingClientRect();
                            const nRect = note.getBoundingClientRect();
                            if (nRect.top < fRect.top - 1.0) {
                                failures.push(
                                    `${cardLabel}: note top (${nRect.top.toFixed(1)}) sits above finding top (${fRect.top.toFixed(1)})`
                                );
                            }
                        }
                    }
                    return failures;
                })()"#,
            )
            .expect("Evaluate chart card text bounds check");
        let failures = result
            .as_array()
            .expect("Expected array of card text failures");
        assert!(
            failures.is_empty(),
            "Chart card text bound failures ({}):\n  - {}",
            failures.len(),
            failures
                .iter()
                .filter_map(|v| v.as_str())
                .collect::<Vec<_>>()
                .join("\n  - ")
        );
    });
}

const CHART_CANVAS_AND_OVERLAP_AUDIT_JS: &str = r#"(() => {
    const cards = Array.from(document.querySelectorAll('.explorer-chart-case'));
    const failures = [];
    if (cards.length !== 38) {
        failures.push(`Expected 38 .explorer-chart-case cards, found ${cards.length}`);
    }
    for (let idx = 0; idx < cards.length; idx++) {
        const card = cards[idx];
        const cardLabel = card.id || `card[${idx}]`;
        card.scrollIntoView({ block: 'center' });

        // Verify every chart canvas has non-zero dimensions and drawn pixels.
        const canvases = Array.from(card.querySelectorAll('canvas'));
        if (canvases.length === 0) {
            failures.push(`${cardLabel}: missing chart canvas`);
        }
        for (const c of canvases) {
            const cr = c.getBoundingClientRect();
            if (cr.width <= 0 || cr.height <= 0 || c.width <= 0 || c.height <= 0) {
                failures.push(`${cardLabel}: zero-size canvas ${c.id}`);
                continue;
            }
            const ctx2d = c.getContext('2d');
            if (!ctx2d) {
                failures.push(`${cardLabel}: missing 2d context on ${c.id}`);
                continue;
            }
            const data = ctx2d.getImageData(0, 0, c.width, c.height).data;
            let drawn = 0;
            for (let i = 3; i < data.length; i += 4) {
                if (data[i] > 0) {
                    drawn++;
                    break;
                }
            }
            if (drawn === 0) {
                failures.push(`${cardLabel}: blank canvas ${c.id}`);
            }
        }

        // Verify visible text labels inside the card do not collide.
        const boxes = [];
        const walker = document.createTreeWalker(card, NodeFilter.SHOW_ELEMENT);
        let node = walker.nextNode();
        while (node) {
            if (node.closest('.chart-readings') || node.closest('[hidden]')) {
                node = walker.nextNode();
                continue;
            }
            const hasDirectText = Array.from(node.childNodes).some(
                (c) => c.nodeType === Node.TEXT_NODE && c.textContent.trim().length > 0
            );
            if (hasDirectText) {
                const style = getComputedStyle(node);
                const r = node.getBoundingClientRect();
                if (style.display !== 'none' && style.visibility !== 'hidden' && r.width > 0 && r.height > 0) {
                    boxes.push({
                        text: node.textContent.trim(),
                        left: r.left,
                        top: r.top,
                        right: r.right,
                        bottom: r.bottom,
                    });
                }
            }
            node = walker.nextNode();
        }
        for (let i = 0; i < boxes.length; i++) {
            for (let j = i + 1; j < boxes.length; j++) {
                const a = boxes[i];
                const b = boxes[j];
                const ox = Math.min(a.right, b.right) - Math.max(a.left, b.left);
                const oy = Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top);
                if (ox > 1.0 && oy > 2.5) {
                    failures.push(
                        `${cardLabel}: "${a.text}" overlaps "${b.text}" (${ox.toFixed(1)}x${oy.toFixed(1)}px)`
                    );
                }
            }
        }
    }
    return failures;
})()"#;

#[test]
#[allow(clippy::too_many_lines)]
fn all_chart_cards_render_non_blank_canvases_without_garbled_text_overlap() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        open_chart_gallery(page, address);
        let result = page
            .eval(CHART_CANVAS_AND_OVERLAP_AUDIT_JS)
            .expect("Evaluate chart canvas and text overlap audit");
        let failures = result
            .as_array()
            .expect("Expected array of chart canvas/overlap failures");
        assert!(
            failures.is_empty(),
            "Chart canvas and text overlap failures ({}):\n  - {}",
            failures.len(),
            failures
                .iter()
                .filter_map(serde_json::Value::as_str)
                .collect::<Vec<_>>()
                .join("\n  - ")
        );
    });
}

#[test]
#[allow(clippy::too_many_lines)]
fn revenue_by_region_hover_highlight_matches_each_bar() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        page.set_viewport(VIEWPORT_WIDTH, VIEWPORT_HEIGHT).unwrap();
        open_component_route(page, address, "chart", "Chart");
        let _ = page.wait_for_reactive(SETTLE_MS, REACTIVE_TIMEOUT_MS);
        assert_rendered_control(page, "#chart-bar-regions-plot");

        // Measure the exact painted horizontal pixel spans of all 5 bars while idle.
        let baseline = page
            .eval(
                r"(() => {
                    const card = document.getElementById('chart-bar-regions-card');
                    const c = document.getElementById('chart-bar-regions-plot');
                    if (!card || !c) return { error: 'MISSING_ELEMENTS' };
                    card.scrollIntoView({ block: 'center' });
                    const r = c.getBoundingClientRect();
                    const dpr = window.devicePixelRatio || 1;
                    const ctx2d = c.getContext('2d');
                    if (!ctx2d || c.width <= 0 || c.height <= 0) return { error: 'INVALID_CANVAS' };

                    const img = ctx2d.getImageData(0, 0, c.width, c.height).data;
                    const w = c.width;
                    const h = c.height;

                    // Pick a scanline near the bottom where all 5 bars are solid blue.
                    const barScanY = Math.max(0, h - Math.max(4, Math.round(6 * dpr)));
                    const bars = [];
                    let inBar = false;
                    let startX = 0;
                    for (let x = 0; x < w; x++) {
                        const idx = (barScanY * w + x) * 4;
                        const b = img[idx + 2];
                        const a = img[idx + 3];
                        const isBlueBar = a >= 90 && b >= 180;
                        if (isBlueBar && !inBar) {
                            inBar = true;
                            startX = x;
                        } else if (!isBlueBar && inBar) {
                            inBar = false;
                            bars.push({ left: startX, right: x - 1 });
                        }
                    }
                    if (inBar) {
                        bars.push({ left: startX, right: w - 1 });
                    }

                    // Pick a clean scanline above all bars (where idle alpha is 0 across the row).
                    let cleanScanY = -1;
                    const maxScanY = Math.floor(h * 0.25);
                    for (let y = Math.max(2, Math.round(4 * dpr)); y < maxScanY; y++) {
                        let empty = true;
                        for (let x = 0; x < w; x++) {
                            if (img[(y * w + x) * 4 + 3] > 0) {
                                empty = false;
                                break;
                            }
                        }
                        if (empty) {
                            cleanScanY = y;
                            break;
                        }
                    }

                    // Record Bar 0 opaque center pixel color while idle.
                    const bar0Mid = bars[0] ? Math.floor((bars[0].left + bars[0].right) / 2) : 0;
                    const b0Idx = (barScanY * w + bar0Mid) * 4;
                    const bar0IdleRgba = [img[b0Idx], img[b0Idx + 1], img[b0Idx + 2], img[b0Idx + 3]];

                    return {
                        rect: { left: r.left, top: r.top, width: r.width, height: r.height },
                        dpr,
                        width: w,
                        height: h,
                        barScanY,
                        cleanScanY,
                        bars,
                        bar0IdleRgba,
                    };
                })()",
            )
            .expect("Measure idle Revenue by Region bar geometry");

        assert!(
            baseline.get("error").is_none(),
            "Failed to inspect idle Revenue by Region canvas: {baseline:?}"
        );
        let bars = baseline["bars"]
            .as_array()
            .expect("Expected bars array")
            .clone();
        assert_eq!(
            bars.len(),
            5,
            "Expected 5 rendered bars in Revenue by Region, got {bars:?}"
        );
        let clean_scan_y = baseline["cleanScanY"]
            .as_i64()
            .expect("Expected cleanScanY");
        assert!(
            clean_scan_y >= 0,
            "Could not find empty scanline above Revenue by Region bars"
        );
        let dpr = baseline["dpr"].as_f64().unwrap_or(1.0);
        let rect_left = baseline["rect"]["left"].as_f64().unwrap();
        let rect_top = baseline["rect"]["top"].as_f64().unwrap();
        let rect_height = baseline["rect"]["height"].as_f64().unwrap();
        let bar_scan_y = baseline["barScanY"].as_i64().unwrap();
        let bar0_idle = baseline["bar0IdleRgba"]
            .as_array()
            .expect("Expected bar0IdleRgba");

        let expected_regions = ["N. America", "Europe", "APAC", "LatAm", "Middle East"];
        let mut failures = Vec::new();

        for (index, (bar, region)) in bars.iter().zip(expected_regions.iter()).enumerate() {
            let bar_left = bar["left"].as_f64().unwrap();
            let bar_right = bar["right"].as_f64().unwrap();
            let bar_width = bar_right - bar_left + 1.0;
            let bar_center_px = f64::midpoint(bar_left, bar_right);

            let hover_x = rect_left + bar_center_px / dpr;
            let hover_y = rect_top + rect_height * 0.85;

            // Real CDP mouse move onto the bar.
            page.mouse_move(hover_x, hover_y)
                .unwrap_or_else(|err| panic!("CDP mouse_move onto {region} bar failed: {err}"));

            // Wait for tooltip to reflect this region and canvas frame to paint.
            let expected_region = (*region).to_owned();
            block_on_future_scoped(page.wait_for_observation(
                "region tooltip active",
                TIMEOUT,
                POLL,
                || {
                    let tip = page.eval(
                        "document.querySelector('.ewe-chart-tooltip:not([hidden])')?.textContent?.trim() || ''",
                    )?;
                    Ok(tip
                        .as_str()
                        .is_some_and(|text| text.contains(&expected_region))
                        .then_some(()))
                },
            ))
            .unwrap_or_else(|err| panic!("Tooltip never updated for {region}: {err}"));

            // Wait one animation frame for canvas repaint.
            let _ = page.eval(
                "new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve(true))))",
            );

            if index == 0 {
                if let Some(capture_path) = std::env::var_os("EWE_CHART_REGIONS_CAPTURE") {
                    page.screenshot(Path::new(&capture_path))
                        .expect("Capture Revenue by Region hovered screenshot");
                }
            }

            let probe = page
                .eval(&format!(
                    r"(() => {{
                        const c = document.getElementById('chart-bar-regions-plot');
                        const ctx2d = c.getContext('2d');
                        const img = ctx2d.getImageData(0, 0, c.width, c.height).data;
                        const w = c.width;
                        const scanY = {clean_scan_y};
                        let bandLeft = -1;
                        let bandRight = -1;
                        for (let x = 0; x < w; x++) {{
                            const a = img[(scanY * w + x) * 4 + 3];
                            if (a > 0) {{
                                if (bandLeft === -1) bandLeft = x;
                                bandRight = x;
                            }}
                        }}
                        const midX = Math.floor({bar_center_px});
                        const pIdx = ({bar_scan_y} * w + midX) * 4;
                        const activeBarRgba = [img[pIdx], img[pIdx + 1], img[pIdx + 2], img[pIdx + 3]];
                        return {{ bandLeft, bandRight, activeBarRgba }};
                    }})()"
                ))
                .expect("Measure hovered highlight band");

            let band_left = probe["bandLeft"].as_f64().unwrap_or(-1.0);
            let band_right = probe["bandRight"].as_f64().unwrap_or(-1.0);
            if band_left < 0.0 || band_right < 0.0 {
                failures.push(format!("{region}: no highlight band painted above bar"));
                continue;
            }
            let band_width = band_right - band_left + 1.0;
            let tolerance = 2.0 * dpr;

            if (band_left - bar_left).abs() > tolerance
                || (band_right - bar_right).abs() > tolerance
            {
                failures.push(format!(
                    "{region}: highlight band [{band_left:.1}..{band_right:.1}] (w={band_width:.1}px) \
                     does not match bar [{bar_left:.1}..{bar_right:.1}] (w={bar_width:.1}px)"
                ));
            }

            if index == 0 {
                let hovered_rgba = probe["activeBarRgba"]
                    .as_array()
                    .expect("Expected activeBarRgba");
                let r_diff =
                    (hovered_rgba[0].as_i64().unwrap() - bar0_idle[0].as_i64().unwrap()).abs();
                let g_diff =
                    (hovered_rgba[1].as_i64().unwrap() - bar0_idle[1].as_i64().unwrap()).abs();
                let b_diff =
                    (hovered_rgba[2].as_i64().unwrap() - bar0_idle[2].as_i64().unwrap()).abs();
                if r_diff > 2 || g_diff > 2 || b_diff > 2 {
                    failures.push(format!(
                        "{region}: highlight painted on top of active bar (idle={bar0_idle:?}, hovered={hovered_rgba:?})"
                    ));
                }
            }
        }

        assert_no_browser_errors(page, "revenue by region bar highlight alignment");
        assert!(
            failures.is_empty(),
            "Revenue by Region highlight alignment failures:\n  - {}",
            failures.join("\n  - ")
        );
    });
}
