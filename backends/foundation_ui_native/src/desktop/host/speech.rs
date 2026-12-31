//! Paint 60 frames-per-second speech waveforms and indicators on the desktop canvas.

use std::{
    cell::RefCell,
    collections::{BTreeMap, VecDeque},
    f32::consts::{PI, TAU},
    rc::Rc,
    time::{Duration, Instant},
};

use foundation_theme::compiled::KnownProp;
use foundation_ui_wire::drawing::{Drawing, DrawingCommand};
use gpui::{
    AnyElement, App, Bounds, ContentMask, Context, Div, Hsla, IntoElement, ParentElement, Path,
    PathBuilder, Pixels, Point, Stateful, Styled, Window, canvas, linear_color_stop,
    linear_gradient, point, px, size,
};

use super::{DesktopNode, Surface, style};

/// Audio duration represented by one level bucket.
const LEVEL_INTERVAL: Duration = Duration::from_millis(80);

/// Maximum number of recent audio levels kept per waveform.
const LEVEL_HISTORY: usize = 256;

/// Playhead lag behind the newest level, in level buckets.
const PLAYHEAD_LAG: f64 = 1.75;

/// Phase correction gain for uneven level arrival times.
const PLAYHEAD_PHASE_GAIN: f64 = 0.1;

/// Pace correction gain for uneven level arrival intervals.
const PLAYHEAD_PACE_GAIN: f64 = 0.01;

/// Maximum lead distance ahead of the playhead, in level buckets.
const PLAYHEAD_MAX_LEAD: f32 = 3.0;

/// Gap between compact waveform bars, relative to bar width.
const COMPACT_GAP_RATIO: f32 = 2.5;

/// Liquid wave crest reach from the midline, relative to height.
const CREST_RATIO: f32 = 0.42;

/// Hyperbolic tangent softness for high liquid wave crests.
const CREST_SOFTNESS: f32 = 1.4;

/// Liquid surface ribbon width at the edges, relative to the center.
const LINE_TAPER: f32 = 0.25;

/// Minimum point count for a flat liquid surface ribbon.
const MIN_SURFACE_POINTS: usize = 32;

/// Opacity of the liquid water fill at its crest.
const WATER_OPACITY: f32 = 0.16;

/// Distance between simulated liquid surface nodes, in pixels.
const NODE_SPACING: f32 = 3.0;

/// Minimum number of simulated liquid surface nodes.
const MIN_NODES: usize = 16;

/// Maximum integration time step, in seconds.
const STEP: f32 = 1.0 / 240.0;

/// Maximum frame delta applied to the liquid simulation, in seconds.
const MAX_FRAME: f32 = 0.05;

/// Spring coupling stiffness between adjacent liquid nodes.
const STIFFNESS: f32 = 2_600.0;

/// Restoring force pulling liquid nodes back to zero.
const RESTORING: f32 = 4.0;

/// Velocity damping rate per second for liquid waves.
const DAMPING: f32 = 2.4;

/// Center oscillation frequency in hertz while audio is active.
const SOURCE_FREQUENCY: f32 = 3.2;

/// Center source displacement amplitude at full audio level.
const SOURCE_AMPLITUDE: f32 = 0.9;

/// Pull strength toward the center source per integration step.
const SOURCE_PULL: f32 = 0.35;

/// Exponential smoothing time constant for the center source, in seconds.
const SOURCE_RESPONSE: f32 = 0.05;

/// Level threshold that triggers a new syllable drop.
const DROP_LEVEL: f32 = 0.18;

/// Level threshold that releases the active syllable state.
const DROP_RELEASE: f32 = 0.09;

/// Level jump required to trigger another drop within one syllable.
const DROP_RISE: f32 = 0.15;

/// Velocity impulse applied by a full-level syllable drop.
const DROP_STRENGTH: f32 = 9.0;

/// Half-width of a syllable drop impulse, in surface nodes.
const DROP_REACH: isize = 4;

/// Idle duration in seconds before an unused surface width is pruned.
const STALE_AFTER: f32 = 0.5;

/// Number of bars in the stop button indicator.
const INDICATOR_BARS: usize = 4;

/// Amplitude weight for each indicator bar.
const INDICATOR_WEIGHTS: [f32; INDICATOR_BARS] = [0.65, 1.0, 0.85, 0.55];

/// Playhead lag for each indicator bar, in level buckets.
const INDICATOR_LAGS: [f32; INDICATOR_BARS] = [1.0, 0.0, 0.5, 1.5];

/// Static indicator bar heights used under reduced motion or static preview.
const INDICATOR_STILL: [f32; INDICATOR_BARS] = [0.4, 0.7, 0.55, 0.35];

/// Breathing amplitude for indicator bars during silence.
const BREATH: f32 = 0.12;

/// Breathing oscillation speed, in radians per second.
const BREATH_RATE: f32 = 2.4;

/// Phase offset between adjacent indicator bars, in radians.
const BREATH_SPREAD: f32 = 0.9;

/// Indicator bar width relative to the shorter side.
const BAR_RATIO: f32 = 0.085;

/// Indicator bar gap relative to the shorter side.
const GAP_RATIO: f32 = 0.075;

/// Maximum indicator bar height relative to the shorter side.
const HEIGHT_RATIO: f32 = 0.46;

/// Kind of native speech canvas to paint.
#[derive(Clone, Copy, Eq, PartialEq)]
enum SpeechSurfaceKind {
    Compact,
    Liquid,
    IndicatorBars,
}

/// Per-frame speech animation store owned by `Surface`.
#[derive(Default)]
pub(super) struct SpeechMotionState {
    nodes: BTreeMap<String, Rc<RefCell<SpeechNodeState>>>,
}

impl SpeechMotionState {
    /// Synchronize active speech nodes and request animation frames only when capturing.
    pub(super) fn update(&mut self, root: &DesktopNode, window: &mut Window, cx: &App) {
        let mut previous = std::mem::take(&mut self.nodes);
        let now = cx.background_executor().now();
        let reduced = cx.reduce_motion();
        self.visit(root, &mut previous, window, now, reduced, false);
    }

    fn visit(
        &mut self,
        node: &DesktopNode,
        previous: &mut BTreeMap<String, Rc<RefCell<SpeechNodeState>>>,
        window: &mut Window,
        now: Instant,
        reduced: bool,
        static_preview: bool,
    ) {
        let static_preview = static_preview || has_class(node, "static-preview");
        if let Some(kind) = surface_kind(node) {
            let key = node_key(node);
            let extracted = node
                .drawing()
                .map_or_else(Vec::new, |drawing| extract_levels(kind, drawing));
            let capturing = !has_class(node, "speech-idle");
            let animate = capturing && !static_preview && !reduced;
            let entry = previous
                .remove(&key)
                .unwrap_or_else(|| Rc::new(RefCell::new(SpeechNodeState::new(now))));
            {
                let mut state = entry.borrow_mut();
                state.ingest(&extracted, now);
                state.animate = animate;
                state.static_preview = static_preview;
                state.last_now = now;
            }
            if animate {
                window.request_animation_frame();
            }
            self.nodes.insert(key, entry);
        }
        for child in node.children() {
            self.visit(child, previous, window, now, reduced, static_preview);
        }
    }

    fn get(&self, node: &DesktopNode) -> Option<Rc<RefCell<SpeechNodeState>>> {
        self.nodes.get(&node_key(node)).cloned()
    }
}

/// Return true when a drawing surface uses the native speech canvas renderer.
pub(super) fn is_speech_surface(node: &DesktopNode) -> bool {
    surface_kind(node).is_some()
}

/// Render a compact waveform, liquid waveform, or 4-bar indicator on a GPU canvas.
pub(super) fn render(
    view: Stateful<Div>,
    node: &DesktopNode,
    surface: &Surface,
    dark: bool,
    cx: &Context<Surface>,
) -> AnyElement {
    let Some(kind) = surface_kind(node) else {
        return view.into_any_element();
    };
    let color = resolve_color(node, surface, dark);
    let now = cx.background_executor().now();
    let node_state = surface
        .speech_motion
        .get(node)
        .unwrap_or_else(|| Rc::new(RefCell::new(SpeechNodeState::new(now))));
    let reduced = cx.reduce_motion();
    #[cfg(feature = "desktop-headless-tests")]
    let name = node.name().map(str::to_owned);
    #[cfg(feature = "desktop-headless-tests")]
    let measured = surface.painted_plots.clone();

    let content = match kind {
        SpeechSurfaceKind::Compact => render_compact(
            &node_state,
            color,
            now,
            reduced,
            #[cfg(feature = "desktop-headless-tests")]
            name,
            #[cfg(feature = "desktop-headless-tests")]
            measured,
        ),
        SpeechSurfaceKind::Liquid => render_liquid(
            node_state,
            color,
            reduced,
            #[cfg(feature = "desktop-headless-tests")]
            name,
            #[cfg(feature = "desktop-headless-tests")]
            measured,
        ),
        SpeechSurfaceKind::IndicatorBars => render_indicator_bars(
            &node_state,
            color,
            now,
            reduced,
            #[cfg(feature = "desktop-headless-tests")]
            name,
            #[cfg(feature = "desktop-headless-tests")]
            measured,
        ),
    };
    view.child(content).into_any_element()
}

fn render_compact(
    node_state: &Rc<RefCell<SpeechNodeState>>,
    color: Hsla,
    now: Instant,
    reduced: bool,
    #[cfg(feature = "desktop-headless-tests")] name: Option<String>,
    #[cfg(feature = "desktop-headless-tests")] measured: super::drawing::PaintedPlots,
) -> AnyElement {
    let state = node_state.borrow();
    let animate = state.animate && !reduced && !state.static_preview;
    let levels = state.timeline.levels_vec();
    let scroll = state
        .timeline
        .lead_at(now)
        .filter(|_| animate)
        .map_or(0.0, |lead| -lead);
    drop(state);

    canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            let bar = (bounds.size.height * 0.125).round().clamp(px(2.0), px(4.0));
            let gap = (bar * COMPACT_GAP_RATIO).round();
            let rects = compact_bar_rects(bounds, &levels, scroll, bar, gap);
            window.with_content_mask(Some(ContentMask { bounds }), |window| {
                for rect in &rects {
                    if let Some(path) = capsule(*rect) {
                        window.paint_path(path, color);
                    }
                }
            });
            #[cfg(feature = "desktop-headless-tests")]
            if let Some(plot_name) = name.as_ref() {
                let rgba = hsla_to_u32(color);
                let mut plots = measured.borrow_mut();
                for (ix, rect) in rects.iter().enumerate() {
                    plots.insert(
                        (plot_name.clone(), format!("bar-{ix}")),
                        super::drawing::PaintedMark {
                            points: vec![rect.origin, rect.bottom_right()],
                            color: Some(rgba),
                            gradient: None,
                            tooltip: None,
                            paint_width: bounds.size.width,
                            stroke: px(0.0),
                        },
                    );
                }
                if animate {
                    record_animated_flag(&mut plots, plot_name, bounds.size.width);
                }
            }
        },
    )
    .size_full()
    .into_any_element()
}

fn render_liquid(
    node_state: Rc<RefCell<SpeechNodeState>>,
    color: Hsla,
    reduced: bool,
    #[cfg(feature = "desktop-headless-tests")] name: Option<String>,
    #[cfg(feature = "desktop-headless-tests")] measured: super::drawing::PaintedPlots,
) -> AnyElement {
    let animate = {
        let state = node_state.borrow();
        state.animate && !reduced && !state.static_preview
    };

    canvas(
        move |bounds, _, cx| {
            let mut state = node_state.borrow_mut();
            if !animate {
                return still_heights(state.timeline.latest());
            }
            let now = cx.background_executor().now();
            let width = f32::from(bounds.size.width);
            let SpeechNodeState {
                timeline, surfaces, ..
            } = &mut *state;
            surfaces.advance(now, width, timeline);
            surfaces.heights(width).to_vec()
        },
        move |bounds, heights, window, _| {
            let line = (bounds.size.height * 0.1).max(px(2.0));
            let points = surface_points(bounds, &heights);
            let water_top = color.opacity(WATER_OPACITY);
            let water_bottom = color.opacity(0.0);
            window.with_content_mask(Some(ContentMask { bounds }), |window| {
                let mut water = PathBuilder::fill();
                trace(&mut water, &points);
                water.line_to(bounds.bottom_right());
                water.line_to(bounds.bottom_left());
                water.close();
                if let Ok(water) = water.build() {
                    window.paint_path(
                        water,
                        linear_gradient(
                            180.0,
                            linear_color_stop(water_top, 0.0),
                            linear_color_stop(water_bottom, 1.0),
                        ),
                    );
                }
                let (top, bottom) = ribbon(&points, line);
                let mut surface = PathBuilder::fill();
                trace(&mut surface, &top);
                if let Some(end) = bottom.last() {
                    surface.line_to(*end);
                }
                let bottom_rev: Vec<_> = bottom.iter().rev().copied().collect();
                follow(&mut surface, &bottom_rev);
                surface.close();
                if let Ok(surface) = surface.build() {
                    window.paint_path(surface, color);
                }
            });
            #[cfg(feature = "desktop-headless-tests")]
            if let Some(plot_name) = name.as_ref() {
                let rgba = hsla_to_u32(color);
                let mut plots = measured.borrow_mut();
                plots.insert(
                    (plot_name.clone(), String::from("water")),
                    super::drawing::PaintedMark {
                        points: points.clone(),
                        color: None,
                        gradient: Some((180.0, hsla_to_u32(water_top), hsla_to_u32(water_bottom))),
                        tooltip: None,
                        paint_width: bounds.size.width,
                        stroke: px(0.0),
                    },
                );
                plots.insert(
                    (plot_name.clone(), String::from("surface")),
                    super::drawing::PaintedMark {
                        points,
                        color: Some(rgba),
                        gradient: None,
                        tooltip: None,
                        paint_width: bounds.size.width,
                        stroke: line,
                    },
                );
                if animate {
                    record_animated_flag(&mut plots, plot_name, bounds.size.width);
                }
            }
        },
    )
    .size_full()
    .into_any_element()
}

fn render_indicator_bars(
    node_state: &Rc<RefCell<SpeechNodeState>>,
    color: Hsla,
    now: Instant,
    reduced: bool,
    #[cfg(feature = "desktop-headless-tests")] name: Option<String>,
    #[cfg(feature = "desktop-headless-tests")] measured: super::drawing::PaintedPlots,
) -> AnyElement {
    let state = node_state.borrow();
    let animate = state.animate && !reduced && !state.static_preview;
    let heights = if animate {
        let levels = state.timeline.levels_vec();
        let lead = state.timeline.lead_at(now);
        indicator_bar_heights(&levels, state.timeline.recorded(), lead)
    } else {
        INDICATOR_STILL
    };
    drop(state);

    canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            let rects = indicator_bar_rects(bounds, &heights);
            for rect in &rects {
                if let Some(path) = capsule(*rect) {
                    window.paint_path(path, color);
                }
            }
            #[cfg(feature = "desktop-headless-tests")]
            if let Some(plot_name) = name.as_ref() {
                let rgba = hsla_to_u32(color);
                let mut plots = measured.borrow_mut();
                for (ix, rect) in rects.iter().enumerate() {
                    plots.insert(
                        (plot_name.clone(), format!("bar-{ix}")),
                        super::drawing::PaintedMark {
                            points: vec![rect.origin, rect.bottom_right()],
                            color: Some(rgba),
                            gradient: None,
                            tooltip: None,
                            paint_width: bounds.size.width,
                            stroke: px(0.0),
                        },
                    );
                }
                if animate {
                    record_animated_flag(&mut plots, plot_name, bounds.size.width);
                }
            }
        },
    )
    .size_full()
    .into_any_element()
}

#[cfg(feature = "desktop-headless-tests")]
fn record_animated_flag(
    plots: &mut BTreeMap<(String, String), super::drawing::PaintedMark>,
    plot_name: &str,
    paint_width: Pixels,
) {
    plots.insert(
        (plot_name.to_owned(), String::from("$speech_animated")),
        super::drawing::PaintedMark {
            points: Vec::new(),
            color: Some(1),
            gradient: None,
            tooltip: None,
            paint_width,
            stroke: px(0.0),
        },
    );
}

#[cfg(feature = "desktop-headless-tests")]
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "Normalized RGBA channels in 0.0..=1.0 fit in u8"
)]
fn hsla_to_u32(color: Hsla) -> u32 {
    let rgba = gpui::Rgba::from(color);
    let byte = |channel: f32| (channel.clamp(0.0, 1.0) * 255.0).round() as u32;
    (byte(rgba.r) << 24) | (byte(rgba.g) << 16) | (byte(rgba.b) << 8) | byte(rgba.a)
}

fn resolve_color(node: &DesktopNode, surface: &Surface, dark: bool) -> Hsla {
    let rgba = style::prop(node, &surface.utilities, KnownProp::DrawingColor, dark)
        .and_then(style::as_color)
        .or_else(|| {
            style::prop(node, &surface.utilities, KnownProp::Color, dark).and_then(style::as_color)
        })
        .unwrap_or_else(|| gpui::rgb(if dark { 0x00fa_fafa } else { 0x0017_1717 }));
    Hsla::from(rgba)
}

fn surface_kind(node: &DesktopNode) -> Option<SpeechSurfaceKind> {
    if has_class(node, "speech-waveform-compact") {
        Some(SpeechSurfaceKind::Compact)
    } else if has_class(node, "speech-waveform-liquid") {
        Some(SpeechSurfaceKind::Liquid)
    } else if has_class(node, "speech-stop-bars") {
        Some(SpeechSurfaceKind::IndicatorBars)
    } else {
        None
    }
}

fn node_key(node: &DesktopNode) -> String {
    node.name()
        .map_or_else(|| format!("speech-node-{}", node.id()), str::to_owned)
}

fn has_class(node: &DesktopNode, target: &str) -> bool {
    super::super::keyboard::has_class(node, target)
}

fn extract_levels(kind: SpeechSurfaceKind, drawing: &Drawing) -> Vec<f32> {
    match kind {
        SpeechSurfaceKind::Compact => drawing
            .marks
            .iter()
            .filter_map(|mark| rect_height(&mark.commands))
            .map(|height| (height / 0.85).clamp(0.0, 1.0))
            .collect(),
        SpeechSurfaceKind::Liquid => drawing.marks.first().map_or_default(|mark| {
            mark.commands
                .iter()
                .filter_map(|cmd| match cmd {
                    DrawingCommand::Line([_, y]) if *y <= 0.5 => {
                        Some(((0.5 - *y) / 0.42).clamp(0.0, 1.0))
                    }
                    _ => None,
                })
                .collect()
        }),
        SpeechSurfaceKind::IndicatorBars => drawing
            .marks
            .iter()
            .enumerate()
            .filter_map(|(ix, mark)| {
                let height = rect_height(&mark.commands)?;
                let weight = INDICATOR_WEIGHTS.get(ix).copied().unwrap_or(1.0);
                Some((height / (weight * 0.85)).clamp(0.0, 1.0))
            })
            .collect(),
    }
}

fn rect_height(commands: &[DrawingCommand]) -> Option<f32> {
    let mut min_y = f32::INFINITY;
    let mut max_y = f32::NEG_INFINITY;
    for cmd in commands {
        let y = match cmd {
            DrawingCommand::Move([_, y]) | DrawingCommand::Line([_, y]) => *y,
            _ => continue,
        };
        min_y = min_y.min(y);
        max_y = max_y.max(y);
    }
    if min_y.is_finite() && max_y.is_finite() {
        Some((max_y - min_y).max(0.0))
    } else {
        None
    }
}

struct SpeechNodeState {
    timeline: LevelTimeline,
    surfaces: LiquidSurfaces,
    last_extracted: Vec<f32>,
    animate: bool,
    static_preview: bool,
    last_now: Instant,
}

impl SpeechNodeState {
    fn new(now: Instant) -> Self {
        Self {
            timeline: LevelTimeline::new(),
            surfaces: LiquidSurfaces::default(),
            last_extracted: Vec::new(),
            animate: false,
            static_preview: false,
            last_now: now,
        }
    }

    fn ingest(&mut self, extracted: &[f32], now: Instant) {
        if extracted.is_empty() {
            return;
        }
        if self.last_extracted.is_empty() {
            let len = extracted.len();
            for (ix, &level) in extracted.iter().enumerate() {
                let steps_ago = u32::try_from(len.saturating_sub(1 + ix)).unwrap_or(0);
                let at = now
                    .checked_sub(LEVEL_INTERVAL.saturating_mul(steps_ago))
                    .unwrap_or(now);
                self.timeline.push_level(level, at);
            }
            self.last_extracted = extracted.to_vec();
            return;
        }
        if self.last_extracted != extracted {
            if let Some(&latest) = extracted.last() {
                self.timeline.push_level(latest, now);
            }
            self.last_extracted = extracted.to_vec();
        }
    }
}

/// Level history and playhead clock matching `gpui-kit`'s `LevelMeter`.
struct LevelTimeline {
    levels: VecDeque<f32>,
    recorded: u64,
    anchor: Option<Instant>,
    pace: f64,
}

impl LevelTimeline {
    fn new() -> Self {
        Self {
            levels: VecDeque::with_capacity(LEVEL_HISTORY),
            recorded: 0,
            anchor: None,
            pace: LEVEL_INTERVAL.as_secs_f64(),
        }
    }

    fn push_level(&mut self, level: f32, now: Instant) {
        if self.levels.len() == LEVEL_HISTORY {
            self.levels.pop_front();
        }
        self.levels.push_back(level.clamp(0.0, 1.0));
        self.recorded = self.recorded.saturating_add(1);
        self.align_playhead(now);
    }

    #[expect(
        clippy::cast_precision_loss,
        reason = "Recorded level count stays small during a single dictation session"
    )]
    fn align_playhead(&mut self, now: Instant) {
        let Some(anchor) = self.anchor else {
            self.anchor = now.checked_sub(LEVEL_INTERVAL);
            return;
        };
        let error = signed_secs(now, anchor) - self.recorded as f64 * self.pace;
        let interval = LEVEL_INTERVAL.as_secs_f64();
        let pace = (self.pace + error * PLAYHEAD_PACE_GAIN).clamp(interval / 2.0, interval * 2.0);
        let elapsed_levels = signed_secs(now, anchor) / self.pace;
        let reanchored = shift_instant(now, -elapsed_levels * pace);
        self.pace = pace;
        self.anchor = Some(shift_instant(reanchored, error * PLAYHEAD_PHASE_GAIN));
    }

    #[expect(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        reason = "Playhead lead is clamped to 0.0..=3.0 and fits cleanly in f32"
    )]
    fn lead_at(&self, now: Instant) -> Option<f32> {
        let anchor = self.anchor?;
        let playhead = signed_secs(now, anchor) / self.pace - PLAYHEAD_LAG;
        let lead = (self.recorded as f64 - playhead) as f32;
        Some(lead.clamp(0.0, PLAYHEAD_MAX_LEAD))
    }

    fn levels(&self) -> impl ExactSizeIterator<Item = f32> + '_ {
        self.levels.iter().copied()
    }

    fn levels_vec(&self) -> Vec<f32> {
        self.levels.iter().copied().collect()
    }

    fn latest(&self) -> f32 {
        self.levels.back().copied().unwrap_or(0.0)
    }

    const fn recorded(&self) -> u64 {
        self.recorded
    }
}

fn signed_secs(later: Instant, earlier: Instant) -> f64 {
    later.checked_duration_since(earlier).map_or_else(
        || -earlier.duration_since(later).as_secs_f64(),
        |elapsed| elapsed.as_secs_f64(),
    )
}

fn shift_instant(instant: Instant, secs: f64) -> Instant {
    let by = Duration::from_secs_f64(secs.abs());
    if secs >= 0.0 {
        instant + by
    } else {
        instant.checked_sub(by).unwrap_or(instant)
    }
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "Waveform pixel width is positive and fits in usize"
)]
fn node_count(width: f32) -> usize {
    ((width.max(0.0) / NODE_SPACING) as usize).max(MIN_NODES)
}

/// Collection of liquid surfaces keyed by layout width.
#[derive(Default)]
struct LiquidSurfaces(Vec<LiquidSurface>);

impl LiquidSurfaces {
    fn advance(&mut self, now: Instant, width: f32, timeline: &LevelTimeline) {
        let nodes = node_count(width);
        self.0.retain(|surface| {
            surface.heights.len() == nodes
                || surface
                    .advanced
                    .and_then(|advanced| now.checked_duration_since(advanced))
                    .is_none_or(|idle| idle.as_secs_f32() < STALE_AFTER)
        });
        let ix = self
            .0
            .iter()
            .position(|surface| surface.heights.len() == nodes)
            .unwrap_or_else(|| {
                self.0.push(LiquidSurface::new());
                self.0.len() - 1
            });
        self.0[ix].advance(now, width, timeline);
    }

    fn heights(&self, width: f32) -> &[f32] {
        let nodes = node_count(width);
        self.0
            .iter()
            .find(|surface| surface.heights.len() == nodes)
            .map_or(&[], LiquidSurface::heights)
    }
}

/// One-dimensional spring-wave water surface driven by speech levels.
struct LiquidSurface {
    heights: Vec<f32>,
    velocities: Vec<f32>,
    advanced: Option<Instant>,
    level: f32,
    phase: f32,
    seen: u64,
    sounding: bool,
    previous: f32,
    seed: u32,
}

impl LiquidSurface {
    const fn new() -> Self {
        Self {
            heights: Vec::new(),
            velocities: Vec::new(),
            advanced: None,
            level: 0.0,
            phase: 0.0,
            seen: 0,
            sounding: false,
            previous: 0.0,
            seed: 0x9e37_79b9,
        }
    }

    fn heights(&self) -> &[f32] {
        &self.heights
    }

    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss,
        reason = "Sub-step count is at most 12 per frame and fits in usize and f32"
    )]
    fn advance(&mut self, now: Instant, width: f32, timeline: &LevelTimeline) {
        let nodes = node_count(width);
        if self.heights.len() != nodes {
            self.heights = vec![0.0; nodes];
            self.velocities = vec![0.0; nodes];
        }

        let elapsed = self
            .advanced
            .and_then(|advanced| now.checked_duration_since(advanced))
            .map_or(0.0, |elapsed| elapsed.as_secs_f32().min(MAX_FRAME));
        self.advanced = Some(now);

        self.drop_syllables(timeline);
        let level = timeline.latest();
        self.level += (level - self.level) * (1.0 - (-elapsed / SOURCE_RESPONSE).exp());

        let steps = (elapsed / STEP).ceil() as usize;
        for _ in 0..steps {
            self.step(elapsed / steps as f32);
        }
    }

    #[expect(
        clippy::cast_possible_truncation,
        reason = "Fresh level count per frame fits in usize"
    )]
    fn drop_syllables(&mut self, timeline: &LevelTimeline) {
        let fresh = timeline.recorded().saturating_sub(self.seen) as usize;
        self.seen = timeline.recorded();
        let levels = timeline.levels();
        let skip = levels.len().saturating_sub(fresh);
        for level in levels.skip(skip) {
            if level < DROP_RELEASE {
                self.sounding = false;
            } else if level >= DROP_LEVEL && (!self.sounding || level >= self.previous + DROP_RISE)
            {
                self.sounding = true;
                self.drop(level);
            }
            self.previous = level;
        }
    }

    #[expect(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "Surface node indices stay small and within bounds"
    )]
    fn drop(&mut self, level: f32) {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        let place = 0.12 + 0.76 * (self.seed as f32 / u32::MAX as f32);
        let last = self.heights.len().saturating_sub(1);
        let center = (place * last as f32) as isize;
        for offset in -DROP_REACH..=DROP_REACH {
            let ix = center + offset;
            if ix > 0 && (ix as usize) < last {
                let falloff = (-(offset * offset) as f32 / 5.0).exp();
                self.velocities[ix as usize] -= level * DROP_STRENGTH * falloff;
            }
        }
    }

    #[expect(
        clippy::cast_precision_loss,
        clippy::cast_possible_wrap,
        clippy::cast_sign_loss,
        clippy::suboptimal_flops,
        reason = "Spring wave integration matches the reference formula verbatim"
    )]
    fn step(&mut self, dt: f32) {
        let (heights, velocities) = (&mut self.heights, &mut self.velocities);
        let last = heights.len() - 1;

        self.phase = (self.phase + dt * TAU * SOURCE_FREQUENCY) % TAU;
        let source = self.level * SOURCE_AMPLITUDE * self.phase.sin();
        let middle = heights.len() / 2;
        for offset in -2_isize..=2 {
            let ix = (middle as isize + offset) as usize;
            let target = source * (-(offset * offset) as f32 / 2.0).exp();
            heights[ix] += (target - heights[ix]) * SOURCE_PULL;
        }

        let damping = (-DAMPING * dt).exp();
        for ix in 1..last {
            let curvature = heights[ix - 1] + heights[ix + 1] - 2.0 * heights[ix];
            velocities[ix] += (STIFFNESS * curvature - RESTORING * heights[ix]) * dt;
            velocities[ix] *= damping;
        }
        for ix in 1..last {
            heights[ix] += velocities[ix] * dt;
        }
        heights[0] = 0.0;
        heights[last] = 0.0;
    }
}

/// Static ripple surface used under reduced motion or static preview.
#[expect(
    clippy::cast_precision_loss,
    reason = "Fixed 64-point ripple index fits in f32"
)]
fn still_heights(level: f32) -> Vec<f32> {
    const POINTS: usize = 64;
    (0..POINTS)
        .map(|ix| {
            let from_middle = ix as f32 / (POINTS - 1) as f32 - 0.5;
            let envelope = (-(from_middle / 0.3).powi(2)).exp();
            level * SOURCE_AMPLITUDE * (TAU * 2.5 * from_middle).cos() * envelope
        })
        .collect()
}

/// Edge taper that pins the liquid surface to zero at both ends.
fn edge_taper(t: f32) -> f32 {
    (PI * t.clamp(0.0, 1.0)).sin().max(0.0).powf(0.35)
}

#[expect(
    clippy::cast_precision_loss,
    reason = "Surface point count fits in f32"
)]
fn surface_points(bounds: Bounds<Pixels>, heights: &[f32]) -> Vec<Point<Pixels>> {
    let middle = bounds.center().y;
    let crest = bounds.size.height * CREST_RATIO;
    let count = if heights.is_empty() {
        MIN_SURFACE_POINTS
    } else {
        heights.len().max(2)
    };
    (0..count)
        .map(|ix| {
            let t = ix as f32 / (count - 1) as f32;
            let height = heights.get(ix).copied().unwrap_or(0.0);
            let rise = (height * CREST_SOFTNESS).tanh() * edge_taper(t);
            point(bounds.left() + bounds.size.width * t, middle + crest * rise)
        })
        .collect()
}

fn trace(path: &mut PathBuilder, points: &[Point<Pixels>]) {
    let Some(first) = points.first() else {
        return;
    };
    path.move_to(*first);
    follow(path, points);
}

fn follow(path: &mut PathBuilder, points: &[Point<Pixels>]) {
    let Some(last) = points.last() else {
        return;
    };
    for pair in points[1..].windows(2) {
        let middle = point((pair[0].x + pair[1].x) / 2.0, (pair[0].y + pair[1].y) / 2.0);
        path.curve_to(middle, pair[0]);
    }
    path.line_to(*last);
}

#[expect(
    clippy::cast_precision_loss,
    clippy::suboptimal_flops,
    reason = "Ribbon normal calculation matches the reference formula verbatim"
)]
fn ribbon(points: &[Point<Pixels>], width: Pixels) -> (Vec<Point<Pixels>>, Vec<Point<Pixels>>) {
    let last = points.len().saturating_sub(1).max(1);
    points
        .iter()
        .enumerate()
        .map(|(ix, at)| {
            let before = points[ix.saturating_sub(1)];
            let after = points[(ix + 1).min(points.len() - 1)];
            let (dx, dy) = (f32::from(after.x - before.x), f32::from(after.y - before.y));
            let length = dx.hypot(dy).max(f32::EPSILON);
            let swell = (PI * ix as f32 / last as f32).sin().max(0.0);
            let half = width * (LINE_TAPER + (1.0 - LINE_TAPER) * swell) / 2.0;
            let offset = point(half * (-dy / length), half * (dx / length));
            (*at - offset, *at + offset)
        })
        .unzip()
}

/// Build an anti-aliased capsule path filling `rect`.
fn capsule(rect: Bounds<Pixels>) -> Option<Path> {
    let radius = rect.size.width.min(rect.size.height) / 2.0;
    let radii = point(radius, radius);
    let (left, right) = (rect.left(), rect.right());
    let (top, bottom) = (rect.top() + radius, rect.bottom() - radius);
    let mut path = PathBuilder::fill();
    path.move_to(point(left, top));
    path.arc_to(radii, px(0.0), false, true, point(right, top));
    path.line_to(point(right, bottom));
    path.arc_to(radii, px(0.0), false, true, point(left, bottom));
    path.close();
    path.build().ok()
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "Compact waveform bar count is bounded by layout width"
)]
fn compact_bar_rects(
    bounds: Bounds<Pixels>,
    levels: &[f32],
    scroll: f32,
    bar: Pixels,
    gap: Pixels,
) -> Vec<Bounds<Pixels>> {
    let pitch = bar + gap;
    let height = bounds.size.height;
    let middle = bounds.origin.y + height / 2.0;
    let count = ((bounds.size.width + gap) / pitch - scroll.min(0.0))
        .ceil()
        .max(0.0) as usize
        + 1;
    (0..count)
        .filter_map(|from_end| {
            let right = bounds.right() - pitch * (from_end as f32 + scroll);
            let left = right - bar;
            if left < bounds.left() - px(0.5) || left >= bounds.right() {
                return None;
            }
            let level = levels[levels.len().checked_sub(from_end + 1)?];
            let bar_height = (height * level.clamp(0.0, 1.0)).max(bar);
            Some(Bounds::new(
                point(left, middle - bar_height / 2.0),
                size(bar, bar_height),
            ))
        })
        .collect()
}

#[expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::suboptimal_flops,
    reason = "Indicator bar interpolation matches the reference formula verbatim"
)]
fn indicator_bar_heights(
    levels: &[f32],
    recorded: u64,
    lead: Option<f32>,
) -> [f32; INDICATOR_BARS] {
    let (Some(lead), Some(last)) = (lead, levels.len().checked_sub(1)) else {
        return [0.0; INDICATOR_BARS];
    };
    let playhead = last as f32 - lead;
    let at = |position: f32| {
        let position = position.clamp(0.0, last as f32);
        let below = position.floor() as usize;
        let above = (below + 1).min(last);
        let fraction = position - below as f32;
        levels[below] + (levels[above] - levels[below]) * fraction
    };
    let seconds = (recorded as f32 - lead) * LEVEL_INTERVAL.as_secs_f32();
    let quiet = 1.0 - (at(playhead) * 4.0).min(1.0);

    std::array::from_fn(|ix| {
        let voice = at(playhead - INDICATOR_LAGS[ix]) * INDICATOR_WEIGHTS[ix];
        let phase = seconds * BREATH_RATE + ix as f32 * BREATH_SPREAD;
        let breath = BREATH * (0.5 + 0.5 * phase.sin()) * quiet;
        voice.max(breath).clamp(0.0, 1.0)
    })
}

#[expect(
    clippy::cast_precision_loss,
    reason = "Indicator bar count is four and fits in f32"
)]
fn indicator_bar_rects(
    bounds: Bounds<Pixels>,
    heights: &[f32; INDICATOR_BARS],
) -> Vec<Bounds<Pixels>> {
    let side = bounds.size.width.min(bounds.size.height);
    let bar = side * BAR_RATIO;
    let gap = side * GAP_RATIO;
    let full = side * HEIGHT_RATIO;
    let total = bar * INDICATOR_BARS as f32 + gap * (INDICATOR_BARS - 1) as f32;
    let left = bounds.center().x - total / 2.0;
    let middle = bounds.center().y;
    heights
        .iter()
        .enumerate()
        .map(|(ix, height)| {
            let bar_height = bar + (full - bar) * *height;
            Bounds::new(
                point(left + (bar + gap) * ix as f32, middle - bar_height / 2.0),
                size(bar, bar_height),
            )
        })
        .collect()
}
