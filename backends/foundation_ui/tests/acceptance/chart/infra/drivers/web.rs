//! Live headless browser driver for the Chart executable acceptance tests.
//!
//! Renders real `foundation_ui` charts into EWF1 wire frames and drives them
//! inside Chromium through `foundation_browser::BrowserDriver`.

use std::{
    io::{Read, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    thread,
    time::Duration,
};

use foundation_browser::{supervisor::TestBrowserProfile, web, BrowserDriver, LaunchConfig};
use foundation_context::Ctx;
use foundation_core::valtron::block_on_future_scoped;
use foundation_ui::components::charts::{
    BarFill, BarOrigin, CartesianChart, ChartCategory, ChartSeries,
};
use foundation_ui::components::visuals::{BarChart, BarValue};
use foundation_ui_runtime::{
    action::{encode_updates, Context},
    view::full_view,
};
use foundation_ui_traits::Html;
use foundation_ui_wire::writer::{ClientCaps, FrameHeader, WriterConfig};

use crate::chart::protocol::{ChartInteractionState, ChartSurface, ChartVisualProbe};

const EXPLORER_CSS: &str =
    include_str!("../../../../../examples/component_explorer/web/explorer.css");

const PAGE_HTML: &str = r#"<!doctype html>
<html lang="en" data-theme="light">
<head>
  <meta charset="utf-8">
  <title>Chart Web Acceptance</title>
  <link rel="stylesheet" href="/assets/explorer.css">
  <style>
    body { margin: 0; padding: 24px; background: #ffffff; color: #0a0a0a; font-family: system-ui, sans-serif; }
    .acceptance-stage { display: flex; flex-direction: column; gap: 24px; max-width: 720px; }
    .acceptance-card { position: relative; padding: 16px; border: 1px solid #e5e5e5; border-radius: 12px; background: #ffffff; }
    canvas { display: block; width: 640px; height: 240px; }
  </style>
</head>
<body>
  <div id="application" data-ewe-root></div>
  <script type="module">
    import { NodeRegistry, Patcher } from "/assets/foundation-wasm-ui.js";
    import { FrameApplicator } from "/assets/foundation-ui-frames.js";

    const mount = document.getElementById("application");
    const registry = new NodeRegistry().seedDocument(document);
    const applicator = new FrameApplicator({
      document,
      registry,
      viewMount: mount,
      onReport(report) {
        (window.__eweFrameReports ??= []).push(report);
      },
    });
    Patcher.runtime.frames = applicator;

    async function applyUrl(url) {
      const response = await fetch(url);
      if (!response.ok) throw new Error("Failed to fetch " + url + ": " + response.status);
      const bytes = new Uint8Array(await response.arrayBuffer());
      applicator.receive(bytes, { viewMount: mount });
      applicator.flush();
    }

    window.__applyFrameUrl = applyUrl;
    await applyUrl("/chart.ewf1");
    mount.dataset.ready = "true";
  </script>
</body>
</html>
"#;

struct LoopbackServer {
    stop: Arc<AtomicBool>,
    address: SocketAddr,
    worker: Option<thread::JoinHandle<()>>,
}

impl LoopbackServer {
    fn start(initial_frame: Vec<u8>, replay_frame: Vec<u8>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("Bind chart acceptance loopback");
        listener
            .set_nonblocking(true)
            .expect("Set loopback listener non-blocking");
        let address = listener.local_addr().expect("Read loopback address");
        let stop = Arc::new(AtomicBool::new(false));
        let stop_flag = Arc::clone(&stop);
        let css = Arc::new(
            format!("{}\n{}", foundation_ui_wire::vocab::CORE_CSS, EXPLORER_CSS).into_bytes(),
        );
        let initial_frame = Arc::new(initial_frame);
        let replay_frame = Arc::new(replay_frame);

        let worker = thread::spawn(move || {
            while !stop_flag.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        let _ = stream.set_nonblocking(false);
                        let css = Arc::clone(&css);
                        let initial = Arc::clone(&initial_frame);
                        let replay = Arc::clone(&replay_frame);
                        thread::spawn(move || {
                            handle_connection(stream, &css, &initial, &replay);
                        });
                    }
                    Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(5));
                    }
                    Err(_) => break,
                }
            }
        });

        Self {
            stop,
            address,
            worker: Some(worker),
        }
    }

    fn url(&self) -> String {
        format!("http://{}", self.address)
    }
}

impl Drop for LoopbackServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

fn handle_connection(mut stream: TcpStream, css: &[u8], initial_frame: &[u8], replay_frame: &[u8]) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let mut buf = [0u8; 4096];
    let read = stream.read(&mut buf).unwrap_or(0);
    if read == 0 {
        return;
    }
    let request = String::from_utf8_lossy(&buf[..read]);
    let path = request
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .unwrap_or("/");

    let (status, content_type, body): (&str, &str, Vec<u8>) = match path {
        "/" => (
            "200 OK",
            "text/html; charset=utf-8",
            PAGE_HTML.as_bytes().to_vec(),
        ),
        "/assets/explorer.css" => ("200 OK", "text/css; charset=utf-8", css.to_vec()),
        "/chart.ewf1" => (
            "200 OK",
            "application/vnd.ewe.frame",
            initial_frame.to_vec(),
        ),
        "/replay.ewf1" => ("200 OK", "application/vnd.ewe.frame", replay_frame.to_vec()),
        other if other.starts_with("/assets/") => {
            let name = other.trim_start_matches("/assets/");
            let runtimes_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../foundation_wasm_jsruntime/runtimes");
            if !name.contains("..") && !name.contains('/') {
                if let Ok(bytes) = std::fs::read(runtimes_dir.join(name)) {
                    ("200 OK", "text/javascript; charset=utf-8", bytes)
                } else {
                    (
                        "404 Not Found",
                        "text/plain; charset=utf-8",
                        b"Not Found".to_vec(),
                    )
                }
            } else {
                (
                    "404 Not Found",
                    "text/plain; charset=utf-8",
                    b"Not Found".to_vec(),
                )
            }
        }
        _ => (
            "404 Not Found",
            "text/plain; charset=utf-8",
            b"Not Found".to_vec(),
        ),
    };

    let header = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(header.as_bytes());
    let _ = stream.write_all(&body);
    let _ = stream.flush();
}

fn append_class(node: &mut Html, extra: &str) {
    if let Some((_, value)) = node
        .attributes
        .iter_mut()
        .find(|(key, _)| key.name() == Some("class"))
    {
        let merged = format!("{} {extra}", value.as_ref());
        *value = merged.into();
    } else {
        node.attributes
            .push(("class".into(), extra.to_owned().into()));
    }
}

fn append_canvas_class(node: &mut Html, extra: &str) {
    if node
        .attributes
        .iter()
        .any(|(key, _)| key.name() == Some("drawing"))
    {
        append_class(node, extra);
    }
    for child in &mut node.children {
        append_canvas_class(child, extra);
    }
}

fn text_node(id: &str, text: &str) -> Html {
    let mut node = Html::view_element("Text", vec![("id".into(), id.to_owned().into())], false);
    node.children = vec![Html::text(text.to_owned())];
    node
}

fn build_stage_html(replay_cycle: Option<u64>) -> Html {
    // 1. Bar chart with revenue-bars (grid + rounded corners) and hover/keyboard guides.
    let mut bar_chart = BarChart::new("cash-bar", "cash-bar-summary", "Net Cash Flow")
        .with_style(BarOrigin::Bottom, BarFill::Solid, false)
        .with_bar_palette(vec![0x3b82_f6ff])
        .with_axis_maximum(10_000)
        .render(&[
            BarValue::new("cash-bar-jan", "January", 9000),
            BarValue::new("cash-bar-jun", "June", 4500),
            BarValue::new("cash-bar-aug", "August", 6200),
        ]);
    let bar_classes = match replay_cycle {
        Some(cycle) => {
            format!("revenue-bars column-guide series-guide draw-cycle-{cycle} draw-bottom")
        }
        None => "revenue-bars column-guide series-guide".to_owned(),
    };
    append_canvas_class(&mut bar_chart, &bar_classes);
    // Attach explicit tooltip readings matching component_explorer conventions.
    if let Some(readings) = bar_chart.children.iter_mut().find(|child| {
        child
            .attributes
            .iter()
            .any(|(k, v)| k.name() == Some("class") && v.as_ref().contains("chart-readings"))
    }) {
        readings
            .children
            .push(text_node("cash-bar-jan-tooltip", "January\nRevenue 9000"));
        readings
            .children
            .push(text_node("cash-bar-jun-tooltip", "June\nRevenue 4500"));
        readings
            .children
            .push(text_node("cash-bar-aug-tooltip", "August\nRevenue 6200"));
    }

    // 2. Area chart with area-fade + bar-grid + shared-x-guide.
    let categories = vec![
        ChartCategory::new("apr", "Apr"),
        ChartCategory::new("may", "May"),
        ChartCategory::new("jun", "Jun"),
        ChartCategory::new("jul", "Jul"),
    ];
    let mut area_chart = CartesianChart::new("visitors-area", "Visitors", categories)
        .with_smoothing()
        .with_full_width_area()
        .with_gradient()
        .with_area_palette(vec![0x3b82_f6c0])
        .area(
            &[ChartSeries::new(
                "desktop",
                "Desktop",
                vec![80.0, 92.0, 86.0, 95.0],
            )],
            false,
        )
        .expect("Render area chart");
    append_canvas_class(
        &mut area_chart,
        "bar-grid area-fade shared-x-guide series-guide",
    );

    let mut bar_card = Html::view_element(
        "Stack",
        vec![("class".into(), "acceptance-card".into())],
        false,
    );
    bar_card.children = vec![bar_chart];
    let mut area_card = Html::view_element(
        "Stack",
        vec![("class".into(), "acceptance-card".into())],
        false,
    );
    area_card.children = vec![area_chart];
    let mut stage = Html::view_element(
        "Stack",
        vec![("class".into(), "acceptance-stage".into())],
        false,
    );
    stage.children = vec![bar_card, area_card];
    stage
}

fn encode_html_frame(ctx: &Ctx, tree: &Html) -> Vec<u8> {
    let caps = ClientCaps::web_current();
    let view = Context::for_render_on_platform(ctx.clone(), caps.mount, caps.platform);
    full_view(&view, view.receiver(), tree, None::<&()>).expect("Lower chart Html to operations");
    let header = FrameHeader {
        stream_id: 0,
        sequence_id: 0,
        ack: 0,
    };
    encode_updates(
        ctx,
        view.into_receiver().drain(),
        &caps,
        header,
        &WriterConfig::default(),
    )
    .expect("Encode EWF1 chart frame")
}

pub(in crate::chart) struct WebReport {
    _server: LoopbackServer,
    browser: Option<BrowserDriver<'static>>,
    base_url: String,
    mounted: bool,
}

impl WebReport {
    pub(in crate::chart) fn new() -> Self {
        let ctx = foundation_core::env::host();
        let initial_frame = encode_html_frame(&ctx, &build_stage_html(None));
        let replay_frame = encode_html_frame(&ctx, &build_stage_html(Some(1)));
        let server = LoopbackServer::start(initial_frame, replay_frame);
        let base_url = server.url();

        let profile = TestBrowserProfile::create(env!("CARGO_MANIFEST_DIR"), &ctx)
            .expect("Create isolated browser profile for chart acceptance");
        let launch_config = LaunchConfig::default()
            .ctx(ctx)
            .headless(!web::is_headful())
            .test_profile(profile);
        let browser = BrowserDriver::launch(launch_config).expect("Launch headless browser");

        Self {
            _server: server,
            browser: Some(browser),
            base_url,
            mounted: false,
        }
    }

    fn with_page<R>(&self, action: impl FnOnce(&foundation_browser::Page<'_>) -> R) -> R {
        let browser = self.browser.as_ref().expect("Browser is open");
        let page = browser
            .new_page()
            .or_else(|_| browser.new_page())
            .expect("Open browser page");
        page.set_viewport(1024, 900).expect("Set viewport");
        page.goto(&self.base_url).expect("Navigate to chart page");
        block_on_future_scoped(page.wait_for_observation(
            "chart acceptance ready",
            Duration::from_secs(10),
            Duration::from_millis(25),
            || {
                page.eval("document.getElementById('application')?.dataset.ready === 'true'")
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .expect("Wait for chart frame mount");
        page.wait_for_reactive(50, 2000)
            .expect("Wait for initial chart paint");
        action(&page)
    }

    fn read_interaction_state(page: &foundation_browser::Page<'_>) -> ChartInteractionState {
        let val = page
            .eval(
                r#"(() => {
                    const canvas = document.getElementById('cash-bar-plot');
                    const tooltip = document.querySelector('.ewe-chart-tooltip');
                    const visible = Boolean(tooltip && !tooltip.hidden && getComputedStyle(tooltip).display !== 'none' && getComputedStyle(tooltip).visibility !== 'hidden' && tooltip.textContent.trim().length > 0);
                    return {
                        tooltip_visible: visible,
                        tooltip_text: tooltip ? tooltip.textContent.trim() : '',
                        aria_description: canvas ? (canvas.getAttribute('aria-description') || '') : '',
                        tabindex: canvas ? canvas.getAttribute('tabindex') : null,
                    };
                })()"#,
            )
            .expect("Read chart interaction state");
        ChartInteractionState {
            tooltip_visible: val["tooltip_visible"].as_bool().unwrap_or(false),
            tooltip_text: val["tooltip_text"].as_str().unwrap_or_default().to_owned(),
            aria_description: val["aria_description"]
                .as_str()
                .unwrap_or_default()
                .to_owned(),
            tabindex: val["tabindex"].as_str().map(ToOwned::to_owned),
        }
    }
}

impl Drop for WebReport {
    fn drop(&mut self) {
        if let Some(browser) = self.browser.take() {
            let _ = browser.close();
        }
    }
}

impl ChartSurface for WebReport {
    fn mount_interactive_charts(&mut self) {
        self.mounted = true;
    }

    fn hover_bar_datum(&mut self, index: usize) -> ChartInteractionState {
        assert!(self.mounted, "Mount charts before hovering");
        self.with_page(|page| {
            let fraction = (index as f64 + 0.5) / 3.0;
            let script = format!(
                r#"(() => {{
                    const canvas = document.getElementById('cash-bar-plot');
                    const r = canvas.getBoundingClientRect();
                    const x = r.left + 34 + (r.width - 34) * {fraction};
                    const y = r.top + r.height * 0.5;
                    canvas.dispatchEvent(new PointerEvent('pointermove', {{
                        bubbles: true, clientX: x, clientY: y, pointerType: 'mouse'
                    }}));
                    return true;
                }})()"#
            );
            page.eval(&script)
                .expect("Dispatch pointermove on bar chart");
            let _ = page.wait_for_reactive(60, 1000);
            Self::read_interaction_state(page)
        })
    }

    fn leave_bar_chart(&mut self) -> ChartInteractionState {
        self.with_page(|page| {
            // Hover first, then leave on the same page to verify clearing.
            page.eval(
                r#"(() => {
                    const canvas = document.getElementById('cash-bar-plot');
                    const r = canvas.getBoundingClientRect();
                    canvas.dispatchEvent(new PointerEvent('pointermove', {
                        bubbles: true, clientX: r.left + 34 + (r.width - 34) * 0.16, clientY: r.top + r.height * 0.5, pointerType: 'mouse'
                    }));
                    canvas.dispatchEvent(new PointerEvent('pointerleave', { bubbles: true, pointerType: 'mouse' }));
                    return true;
                })()"#,
            )
            .expect("Dispatch pointerleave on bar chart");
            let _ = page.wait_for_reactive(60, 1000);
            Self::read_interaction_state(page)
        })
    }

    fn focus_bar_chart(&mut self) -> ChartInteractionState {
        self.with_page(|page| {
            page.eval("document.getElementById('cash-bar-plot')?.focus()")
                .expect("Focus bar chart");
            Self::read_interaction_state(page)
        })
    }

    fn press_bar_chart_key(&mut self, key: &str) -> ChartInteractionState {
        // Note: each key press step in the keyboard scenario runs sequentially;
        // replay the sequence up to `key` on a live page so state transitions are real.
        let sequence: &[&str] = match key {
            "Home" => &["Home"],
            "ArrowRight" => &["Home", "ArrowRight"],
            "Escape" => &["Home", "ArrowRight", "Escape"],
            other => &[other],
        };
        self.with_page(|page| {
            for k in sequence {
                let script = format!(
                    r#"(() => {{
                        const canvas = document.getElementById('cash-bar-plot');
                        canvas.focus();
                        canvas.dispatchEvent(new KeyboardEvent('keydown', {{ key: {k:?}, bubbles: true, cancelable: true }}));
                        return true;
                    }})()"#
                );
                page.eval(&script).expect("Dispatch keydown on bar chart");
                let _ = page.wait_for_reactive(40, 1000);
            }
            Self::read_interaction_state(page)
        })
    }

    fn probe_grid_and_gradient(&mut self) -> ChartVisualProbe {
        self.with_page(|page| {
            let val = page
                .eval(
                    r#"(() => {
                        const bar = document.getElementById('cash-bar-plot');
                        const area = document.getElementById('visitors-area-plot');
                        const barStyle = getComputedStyle(bar);
                        const areaStyle = getComputedStyle(area);

                        // Check background grid line pixel on bar chart (top grid line at plot inset top, far right gap between bars or top edge).
                        const bCtx = bar.getContext('2d');
                        const dpr = window.devicePixelRatio || 1;
                        const topY = Math.round(34 * dpr);
                        const insetLeft = Math.round(34 * dpr);
                        // Sample along the top grid line across the plot width (skip bars by taking max alpha along topY).
                        const row = bCtx.getImageData(insetLeft, topY, Math.max(1, bar.width - insetLeft), 2).data;
                        let gridAlpha = 0;
                        for (let i = 3; i < row.length; i += 4) {
                            if (row[i] > gridAlpha) gridAlpha = row[i];
                        }

                        // Sample area-fade vertical gradient at x = 50% width, near top of filled area vs near bottom.
                        const aCtx = area.getContext('2d');
                        const midX = Math.round(area.width * 0.5);
                        const col = aCtx.getImageData(midX, 0, 1, area.height).data;
                        // Find first non-zero alpha inside the fill (below stroke) and near bottom (85% height).
                        let topAlpha = 0;
                        let bottomAlpha = 0;
                        const yHigh = Math.round(area.height * 0.35);
                        const yLow = Math.round(area.height * 0.90);
                        topAlpha = col[yHigh * 4 + 3] || 0;
                        bottomAlpha = col[yLow * 4 + 3] || 0;

                        return {
                            plot_grid_intervals: barStyle.getPropertyValue('--ewe-plot-grid-intervals').trim(),
                            bar_corners: barStyle.getPropertyValue('--ewe-bar-corners').trim(),
                            bar_radius: barStyle.getPropertyValue('--ewe-bar-radius').trim(),
                            grid_line_alpha: gridAlpha,
                            area_top_alpha: topAlpha,
                            area_bottom_alpha: bottomAlpha,
                        };
                    })()"#,
                )
                .expect("Probe grid and area gradient");
            ChartVisualProbe {
                plot_grid_intervals: val["plot_grid_intervals"]
                    .as_str()
                    .unwrap_or_default()
                    .to_owned(),
                bar_corners: val["bar_corners"].as_str().unwrap_or_default().to_owned(),
                bar_radius: val["bar_radius"].as_str().unwrap_or_default().to_owned(),
                grid_line_alpha: val["grid_line_alpha"].as_u64().unwrap_or(0) as u8,
                area_top_alpha: val["area_top_alpha"].as_u64().unwrap_or(0) as u8,
                area_bottom_alpha: val["area_bottom_alpha"].as_u64().unwrap_or(0) as u8,
                replay_settled_ink_pixels: 0,
            }
        })
    }

    fn trigger_replay_entrance(&mut self) -> ChartVisualProbe {
        self.with_page(|page| {
            page.eval("window.__applyFrameUrl('/replay.ewf1')")
                .expect("Apply replay chart frame");
            // Wait for 1s entrance animation to finish.
            thread::sleep(Duration::from_millis(1200));
            let _ = page.wait_for_reactive(60, 1000);
            let val = page
                .eval(
                    r#"(() => {
                        const bar = document.getElementById('cash-bar-plot');
                        const ctx = bar.getContext('2d');
                        const data = ctx.getImageData(0, 0, bar.width, bar.height).data;
                        let ink = 0;
                        for (let i = 3; i < data.length; i += 16) {
                            if (data[i] > 20) ink++;
                        }
                        return ink;
                    })()"#,
                )
                .expect("Count settled ink pixels after replay");
            ChartVisualProbe {
                replay_settled_ink_pixels: val.as_u64().unwrap_or(0) as u32,
                ..ChartVisualProbe::default()
            }
        })
    }
}
