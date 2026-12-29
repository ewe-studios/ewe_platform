//! Live headless browser driver for the Chart executable acceptance tests.
//!
//! Renders real `foundation_ui` charts into EWF1 wire frames and drives them
//! inside Chromium through `foundation_browser::BrowserDriver`.

use std::{
    io::{Read, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    num::NonZeroU32,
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
    BarFill, BarOrigin, Candle, CandlestickChart, CartesianChart, ChartCategory, ChartSeries,
    LineShape, PieChart, PieSlice, SankeyChart, SankeyLink, SankeyNode,
};
use foundation_ui::components::visuals::{BarChart, BarValue, RadarAxis, RadarChart, RadarSeries};
use foundation_ui_runtime::{
    action::{encode_updates, Context},
    view::full_view,
};
use foundation_ui_traits::Html;
use foundation_ui_wire::writer::{ClientCaps, FrameHeader, WriterConfig};

use crate::chart::protocol::{
    ChartFamily, ChartFamilyAudit, ChartInteractionState, ChartSurface, ChartVisualProbe,
};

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
    .round-plot { position: relative; width: 220px; height: 220px; }
    .round-plot canvas { width: 220px; height: 220px; }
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

fn push_readings(chart: &mut Html, items: &[(&str, &str)]) {
    if let Some(readings) = chart.children.iter_mut().find(|child| {
        child
            .attributes
            .iter()
            .any(|(k, v)| k.name() == Some("class") && v.as_ref().contains("chart-readings"))
    }) {
        for (id, text) in items {
            readings.children.push(text_node(id, text));
        }
    } else {
        let mut readings = Html::view_element(
            "Stack",
            vec![("class".into(), "chart-readings".into())],
            false,
        );
        for (id, text) in items {
            readings.children.push(text_node(id, text));
        }
        chart.children.push(readings);
    }
}

fn card(child: Html) -> Html {
    let mut box_el = Html::view_element(
        "Stack",
        vec![("class".into(), "acceptance-card".into())],
        false,
    );
    box_el.children = vec![child];
    box_el
}

fn build_bar_chart(replay_cycle: Option<u64>) -> Html {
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
    push_readings(
        &mut bar_chart,
        &[
            ("cash-bar-jan-tooltip", "January\nRevenue 9000"),
            ("cash-bar-jun-tooltip", "June\nRevenue 4500"),
            ("cash-bar-aug-tooltip", "August\nRevenue 6200"),
        ],
    );
    // Include realistic .solid-overlay label layer to catch pointer-blocking regressions.
    let mut overlay = Html::view_element(
        "Stack",
        vec![("class".into(), "solid-overlay".into())],
        false,
    );
    overlay.children = vec![text_node("cash-bar-overlay-label", "$10K")];
    bar_chart.children.push(overlay);
    bar_chart
}

fn build_area_chart() -> Html {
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
    area_chart
}

fn build_line_chart() -> Html {
    let categories = vec![
        ChartCategory::new("jan", "Jan"),
        ChartCategory::new("feb", "Feb"),
        ChartCategory::new("mar", "Mar"),
        ChartCategory::new("apr", "Apr"),
    ];
    let mut line_chart = CartesianChart::new("mrr-line", "MRR", categories)
        .with_smoothing()
        .with_dots()
        .line(
            &[ChartSeries::new("mrr", "MRR", vec![39.0, 41.0, 44.0, 48.0])],
            LineShape::Straight,
        )
        .expect("Render line chart");
    append_canvas_class(
        &mut line_chart,
        "bar-grid shared-x-guide series-guide point-guides",
    );
    line_chart
}

fn build_pie_chart() -> Html {
    let mut pie = PieChart::new("browser-pie", "Browser Share")
        .render(&[
            PieSlice::new("browser-pie-chrome", "Chrome", 63.0),
            PieSlice::new("browser-pie-safari", "Safari", 22.0),
            PieSlice::new("browser-pie-edge", "Edge", 15.0),
        ])
        .expect("Render pie chart");
    push_readings(
        &mut pie,
        &[
            ("browser-pie-chrome-tooltip", "Chrome 63%"),
            ("browser-pie-safari-tooltip", "Safari 22%"),
            ("browser-pie-edge-tooltip", "Edge 15%"),
        ],
    );
    let mut wrapper =
        Html::view_element("Stack", vec![("class".into(), "round-plot".into())], false);
    wrapper.children = vec![pie];
    wrapper
}

fn build_donut_chart() -> Html {
    let mut donut = PieChart::new("share-donut", "Donut Share")
        .with_inner_radius(0.58)
        .expect("Valid inner radius")
        .render(&[
            PieSlice::new("share-donut-chrome", "Chrome", 63.0),
            PieSlice::new("share-donut-safari", "Safari", 22.0),
            PieSlice::new("share-donut-edge", "Edge", 15.0),
        ])
        .expect("Render donut chart");
    push_readings(
        &mut donut,
        &[
            ("share-donut-chrome-tooltip", "Chrome 63%"),
            ("share-donut-safari-tooltip", "Safari 22%"),
            ("share-donut-edge-tooltip", "Edge 15%"),
        ],
    );
    // Include realistic .round-center overlay to catch pointer-blocking regressions.
    let mut center = Html::view_element(
        "Stack",
        vec![("class".into(), "round-center".into())],
        false,
    );
    center.children = vec![text_node("share-donut-center-value", "63%")];
    let mut wrapper =
        Html::view_element("Stack", vec![("class".into(), "round-plot".into())], false);
    wrapper.children = vec![donut, center];
    wrapper
}

fn build_radar_chart() -> Html {
    let labels = [
        "Performance",
        "Reliability",
        "Security",
        "Usability",
        "Docs",
        "Support",
    ];
    let axes = labels
        .into_iter()
        .enumerate()
        .map(|(i, label)| {
            let angle = f64::from(u8::try_from(i).expect("spoke")) * std::f64::consts::FRAC_PI_3;
            RadarAxis::new(
                label.to_ascii_lowercase(),
                label,
                [angle.sin(), -angle.cos()],
                NonZeroU32::new(100).expect("percent"),
            )
            .expect("axis")
        })
        .collect();
    let mut radar = RadarChart::new("score-radar", axes).render(&[RadarSeries::new(
        "alpha",
        "Alpha",
        vec![88, 81, 76, 92, 70, 64],
    )]);
    append_canvas_class(&mut radar, "spoke-guide series-guide");
    let mut wrapper =
        Html::view_element("Stack", vec![("class".into(), "round-plot".into())], false);
    wrapper.children = vec![radar];
    wrapper
}

fn build_candlestick_chart() -> Html {
    let mut candles = CandlestickChart::new("price-candle", "Daily Price")
        .render(&[
            Candle::new("price-candle-d1", "Jun 1", 180.0, 190.0, 175.0, 186.0).expect("c1"),
            Candle::new("price-candle-d2", "Jun 2", 186.0, 196.0, 182.0, 194.0).expect("c2"),
            Candle::new("price-candle-d3", "Jun 3", 194.0, 202.0, 189.0, 191.0).expect("c3"),
            Candle::new("price-candle-d4", "Jun 4", 191.0, 205.0, 188.0, 203.0).expect("c4"),
        ])
        .expect("Render candlestick chart");
    append_canvas_class(&mut candles, "session-grid shared-x-guide series-guide");
    candles
}

fn build_sankey_chart() -> Html {
    let nodes = vec![
        SankeyNode::new("income-sankey-auto", "Automotive").with_color(0x3b82_f6ff),
        SankeyNode::new("income-sankey-energy", "Energy").with_color(0x2563_ebff),
        SankeyNode::new("income-sankey-total", "Total Revenue").with_color(0x1d4e_d8ff),
        SankeyNode::new("income-sankey-profit", "Gross Profit").with_color(0x16a3_4aff),
        SankeyNode::new("income-sankey-cost", "Cost Of Revenue").with_color(0xf59e_0bff),
    ];
    let links = vec![
        SankeyLink::new(
            "income-sankey-l1",
            "income-sankey-auto",
            "income-sankey-total",
            82.0,
        ),
        SankeyLink::new(
            "income-sankey-l2",
            "income-sankey-energy",
            "income-sankey-total",
            13.0,
        ),
        SankeyLink::new(
            "income-sankey-l3",
            "income-sankey-total",
            "income-sankey-profit",
            17.0,
        ),
        SankeyLink::new(
            "income-sankey-l4",
            "income-sankey-total",
            "income-sankey-cost",
            78.0,
        ),
    ];
    let mut sankey = SankeyChart::new("income-sankey", "Income Statement")
        .with_caption_layout(240.0, 3)
        .render(&nodes, &links)
        .expect("Render sankey chart");
    append_canvas_class(&mut sankey, "flow-guide");
    push_readings(
        &mut sankey,
        &[
            ("income-sankey-auto-amount", "$82.0B"),
            ("income-sankey-energy-amount", "$13.0B"),
            ("income-sankey-total-amount", "$95.0B"),
            ("income-sankey-profit-amount", "$17.0B"),
            ("income-sankey-cost-amount", "$78.0B"),
        ],
    );
    sankey
}

fn build_stage_html(replay_cycle: Option<u64>) -> Html {
    let mut stage = Html::view_element(
        "Stack",
        vec![("class".into(), "acceptance-stage".into())],
        false,
    );
    stage.children = vec![
        card(build_bar_chart(replay_cycle)),
        card(build_area_chart()),
        card(build_line_chart()),
        card(build_pie_chart()),
        card(build_donut_chart()),
        card(build_radar_chart()),
        card(build_candlestick_chart()),
        card(build_sankey_chart()),
    ];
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

    fn read_interaction_state_for(
        page: &foundation_browser::Page<'_>,
        plot_id: &str,
    ) -> ChartInteractionState {
        let script = format!(
            "(() => {{
                const canvas = document.getElementById({plot_id:?});
                const tooltip = document.querySelector('.ewe-chart-tooltip');
                const visible = Boolean(tooltip && !tooltip.hidden && getComputedStyle(tooltip).display !== 'none' && getComputedStyle(tooltip).visibility !== 'hidden' && tooltip.textContent.trim().length > 0);
                return {{
                    tooltip_visible: visible,
                    tooltip_text: tooltip ? tooltip.textContent.trim() : '',
                    aria_description: canvas ? (canvas.getAttribute('aria-description') || '') : '',
                    tabindex: canvas ? canvas.getAttribute('tabindex') : null,
                }};
            }})()"
        );
        let val = page.eval(&script).expect("Read chart interaction state");
        ChartInteractionState {
            tooltip_visible: val["tooltip_visible"].as_bool().unwrap_or(false),
            tooltip_text: val["tooltip_text"].as_str().unwrap_or_default().to_owned(),
            aria_description: val["aria_description"]
                .as_str()
                .unwrap_or_default()
                .to_owned(),
            tabindex: val["tabindex"].as_str().map(ToOwned::to_owned),
            pointer_blocked_by: None,
        }
    }

    fn read_interaction_state(page: &foundation_browser::Page<'_>) -> ChartInteractionState {
        Self::read_interaction_state_for(page, "cash-bar-plot")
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
            let fraction = (f64::from(u32::try_from(index).unwrap_or(0)) + 0.5) / 3.0;
            let script = format!(
                "(() => {{
                    const canvas = document.getElementById('cash-bar-plot');
                    const r = canvas.getBoundingClientRect();
                    const x = r.left + 34 + (r.width - 34) * {fraction};
                    const y = r.top + r.height * 0.5;
                    canvas.dispatchEvent(new PointerEvent('pointermove', {{
                        bubbles: true, clientX: x, clientY: y, pointerType: 'mouse'
                    }}));
                    return true;
                }})()"
            );
            page.eval(&script)
                .expect("Dispatch pointermove on bar chart");
            let _ = page.wait_for_reactive(60, 1000);
            Self::read_interaction_state(page)
        })
    }

    fn leave_bar_chart(&mut self) -> ChartInteractionState {
        self.with_page(|page| {
            page.eval(
                "(() => {
                    const canvas = document.getElementById('cash-bar-plot');
                    const r = canvas.getBoundingClientRect();
                    canvas.dispatchEvent(new PointerEvent('pointermove', {
                        bubbles: true, clientX: r.left + 34 + (r.width - 34) * 0.16, clientY: r.top + r.height * 0.5, pointerType: 'mouse'
                    }));
                    canvas.dispatchEvent(new PointerEvent('pointerleave', { bubbles: true, pointerType: 'mouse' }));
                    return true;
                })()",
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
        let sequence: &[&str] = match key {
            "Home" => &["Home"],
            "ArrowRight" => &["Home", "ArrowRight"],
            "Escape" => &["Home", "ArrowRight", "Escape"],
            other => &[other],
        };
        self.with_page(|page| {
            for k in sequence {
                let script = format!(
                    "(() => {{
                        const canvas = document.getElementById('cash-bar-plot');
                        canvas.focus();
                        canvas.dispatchEvent(new KeyboardEvent('keydown', {{ key: {k:?}, bubbles: true, cancelable: true }}));
                        return true;
                    }})()"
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
                    "(() => {
                        const bar = document.getElementById('cash-bar-plot');
                        const area = document.getElementById('visitors-area-plot');
                        const barStyle = getComputedStyle(bar);

                        const bCtx = bar.getContext('2d');
                        const dpr = window.devicePixelRatio || 1;
                        const topY = Math.round(34 * dpr);
                        const insetLeft = Math.round(34 * dpr);
                        const row = bCtx.getImageData(insetLeft, topY, Math.max(1, bar.width - insetLeft), 2).data;
                        let gridAlpha = 0;
                        for (let i = 3; i < row.length; i += 4) {
                            if (row[i] > gridAlpha) gridAlpha = row[i];
                        }

                        const aCtx = area.getContext('2d');
                        const midX = Math.round(area.width * 0.5);
                        const col = aCtx.getImageData(midX, 0, 1, area.height).data;
                        const yHigh = Math.round(area.height * 0.35);
                        const yLow = Math.round(area.height * 0.90);
                        const topAlpha = col[yHigh * 4 + 3] || 0;
                        const bottomAlpha = col[yLow * 4 + 3] || 0;

                        return {
                            plot_grid_intervals: barStyle.getPropertyValue('--ewe-plot-grid-intervals').trim(),
                            bar_corners: barStyle.getPropertyValue('--ewe-bar-corners').trim(),
                            bar_radius: barStyle.getPropertyValue('--ewe-bar-radius').trim(),
                            grid_line_alpha: gridAlpha,
                            area_top_alpha: topAlpha,
                            area_bottom_alpha: bottomAlpha,
                        };
                    })()",
                )
                .expect("Probe grid and area gradient");
            ChartVisualProbe {
                plot_grid_intervals: val["plot_grid_intervals"]
                    .as_str()
                    .unwrap_or_default()
                    .to_owned(),
                bar_corners: val["bar_corners"].as_str().unwrap_or_default().to_owned(),
                bar_radius: val["bar_radius"].as_str().unwrap_or_default().to_owned(),
                grid_line_alpha: u8::try_from(val["grid_line_alpha"].as_u64().unwrap_or(0))
                    .unwrap_or(u8::MAX),
                area_top_alpha: u8::try_from(val["area_top_alpha"].as_u64().unwrap_or(0))
                    .unwrap_or(u8::MAX),
                area_bottom_alpha: u8::try_from(val["area_bottom_alpha"].as_u64().unwrap_or(0))
                    .unwrap_or(u8::MAX),
                replay_settled_ink_pixels: 0,
            }
        })
    }

    fn trigger_replay_entrance(&mut self) -> ChartVisualProbe {
        self.with_page(|page| {
            page.eval("window.__applyFrameUrl('/replay.ewf1')")
                .expect("Apply replay chart frame");
            thread::sleep(Duration::from_millis(1200));
            let _ = page.wait_for_reactive(60, 1000);
            let val = page
                .eval(
                    "(() => {
                        const bar = document.getElementById('cash-bar-plot');
                        const ctx = bar.getContext('2d');
                        const data = ctx.getImageData(0, 0, bar.width, bar.height).data;
                        let ink = 0;
                        for (let i = 3; i < data.length; i += 16) {
                            if (data[i] > 20) ink++;
                        }
                        return ink;
                    })()",
                )
                .expect("Count settled ink pixels after replay");
            ChartVisualProbe {
                replay_settled_ink_pixels: u32::try_from(val.as_u64().unwrap_or(0))
                    .unwrap_or(u32::MAX),
                ..ChartVisualProbe::default()
            }
        })
    }

    fn audit_all_chart_families(&mut self) -> Vec<ChartFamilyAudit> {
        assert!(self.mounted, "Mount charts before auditing");
        self.with_page(|page| {
            let mut audits = Vec::with_capacity(ChartFamily::ALL.len());
            for family in ChartFamily::ALL {
                let plot_id = family.plot_id();
                // Two distinct normalized sample points appropriate for each geometry.
                let (p1, p2): ((f64, f64), (f64, f64)) = match family {
                    ChartFamily::Pie | ChartFamily::Donut => ((0.82, 0.50), (0.20, 0.30)),
                    ChartFamily::Radar => ((0.50, 0.25), (0.72, 0.65)),
                    ChartFamily::Sankey => ((0.24, 0.45), (0.72, 0.68)),
                    _ => ((0.22, 0.50), (0.78, 0.50)),
                };

                // 1. Scroll into view and check real pointer hit-testing via elementFromPoint.
                let blocker_script = format!(
                    "(() => {{
                        const c = document.getElementById({plot_id:?});
                        if (!c) return 'MISSING_CANVAS';
                        c.scrollIntoView({{ block: 'center' }});
                        const r = c.getBoundingClientRect();
                        const hit = document.elementFromPoint(r.left + r.width * {x1}, r.top + r.height * {y1});
                        return hit && hit !== c ? (hit.tagName + '#' + hit.id + '.' + Array.from(hit.classList).join('.')) : null;
                    }})()",
                    x1 = p1.0,
                    y1 = p1.1,
                );
                let pointer_blocked_by = page
                    .eval(&blocker_script)
                    .expect("Check elementFromPoint")
                    .as_str()
                    .map(ToOwned::to_owned);

                // 2. Hover first point (dispatch on elementFromPoint target so overlays truly block!).
                let hover_script = |px: f64, py: f64| {
                    format!(
                        "(() => {{
                            const c = document.getElementById({plot_id:?});
                            const r = c.getBoundingClientRect();
                            const x = r.left + r.width * {px};
                            const y = r.top + r.height * {py};
                            const target = document.elementFromPoint(x, y) || c;
                            target.dispatchEvent(new PointerEvent('pointermove', {{
                                bubbles: true, clientX: x, clientY: y, pointerType: 'mouse'
                            }}));
                            return true;
                        }})()"
                    )
                };
                page.eval(&hover_script(p1.0, p1.1))
                    .expect("Hover first datum");
                let _ = page.wait_for_reactive(30, 500);
                let hover_first = Self::read_interaction_state_for(page, plot_id);

                page.eval(&hover_script(p2.0, p2.1))
                    .expect("Hover second datum");
                let _ = page.wait_for_reactive(30, 500);
                let hover_second = Self::read_interaction_state_for(page, plot_id);

                page.eval(&format!(
                    "document.getElementById({plot_id:?})?.dispatchEvent(new PointerEvent('pointerleave', {{ bubbles: true, pointerType: 'mouse' }}))"
                ))
                .expect("Leave chart");
                let _ = page.wait_for_reactive(30, 500);
                let hover_leave = Self::read_interaction_state_for(page, plot_id);

                // 3. Keyboard Home -> ArrowRight -> ArrowLeft -> Escape.
                let press_key = |key: &str| {
                    page.eval(&format!(
                        "(() => {{
                            const c = document.getElementById({plot_id:?});
                            c.focus();
                            c.dispatchEvent(new KeyboardEvent('keydown', {{ key: {key:?}, bubbles: true, cancelable: true }}));
                            return true;
                        }})()"
                    ))
                    .expect("Dispatch keydown");
                    let _ = page.wait_for_reactive(25, 500);
                    Self::read_interaction_state_for(page, plot_id)
                };
                let key_home = press_key("Home");
                let key_right = press_key("ArrowRight");
                let key_left = press_key("ArrowLeft");
                let key_escape = press_key("Escape");

                audits.push(ChartFamilyAudit {
                    family: match family {
                        ChartFamily::Area => "Area",
                        ChartFamily::Bar => "Bar",
                        ChartFamily::Line => "Line",
                        ChartFamily::Pie => "Pie",
                        ChartFamily::Donut => "Donut",
                        ChartFamily::Radar => "Radar",
                        ChartFamily::Candlestick => "Candlestick",
                        ChartFamily::Sankey => "Sankey",
                    },
                    plot_id,
                    pointer_blocked_by,
                    hover_first,
                    hover_second,
                    hover_leave,
                    key_home,
                    key_right,
                    key_left,
                    key_escape,
                });
            }
            audits
        })
    }
}
