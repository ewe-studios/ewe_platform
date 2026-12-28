//! Match plot guides to the values available in the named view.

mod bar;
pub(super) use bar::Bars;

use std::{cell::Cell, collections::BTreeMap, rc::Rc};

use foundation_ui_wire::drawing::{Drawing, DrawingCommand, DrawingFit};
use gpui::{
    div, point, px, size, Bounds, Context, Div, InteractiveElement, IntoElement, ParentElement,
    Pixels, Point, Stateful, StatefulInteractiveElement, Styled,
};

use super::super::{ButtonFocusKey, DesktopNode, Surface};
use super::{drawing_bounds, project, sector::Sector};

#[derive(Clone)]
pub(super) struct Datum {
    pub(super) name: String,
    pub(super) label: String,
    pub(super) location: [f32; 2],
    pub(super) sector: Option<Sector>,
    pub(super) node: Option<super::flow::Node>,
    band: Option<super::stack::Band>,
    radial_limit: Option<f32>,
    session_pitch: Option<f32>,
    category: bool,
    ink: u32,
    series: bool,
    color_value: bool,
    dots: Vec<([f32; 2], u32)>,
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Source {
    Pointer,
    Keyboard,
}

#[derive(PartialEq)]
pub(in crate::desktop::host) struct Selection {
    pub(in crate::desktop::host) name: String,
    source: Source,
    pointer: Option<Point<Pixels>>,
}

pub(in crate::desktop::host) fn prune(node: &DesktopNode, guides: &mut super::PlotGuides) {
    if !guides.is_empty() {
        let mut active = BTreeMap::new();
        collect_drawings(node, &mut active);
        guides.retain(|name, choice| {
            active
                .get(name.as_str())
                .is_some_and(|drawing| drawing.marks.iter().any(|mark| mark.name == choice.name))
        });
    }
}

fn collect_drawings<'a>(node: &'a DesktopNode, out: &mut BTreeMap<&'a str, &'a Drawing>) {
    if node.is_hidden() {
        return;
    }
    if let (Some(name), Some(drawing)) = (node.name(), node.drawing()) {
        out.insert(name, drawing);
    }
    for child in node.children() {
        collect_drawings(child, out);
    }
}

#[derive(Clone, Copy)]
enum Axis {
    Nodes,
    Both,
    Horizontal,
    Samples,
    Vertical,
}

pub(super) struct Guides {
    axis: Axis,
    name: String,
    pub(super) candidates: Rc<Vec<Datum>>,
    bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    fit: DrawingFit,
    shared_x: bool,
    pub(super) bars: Option<Bars>,
    pub(super) highlight: Option<super::highlight::Highlight>,
}

impl Guides {
    pub(super) fn new(
        node: &DesktopNode,
        drawing: &Drawing,
        surface: &Surface,
        labels: &BTreeMap<&str, &str>,
        limit: Option<f32>,
    ) -> Option<Self> {
        let name = node.name()?.to_owned();
        let radial = super::super::super::keyboard::has_class(node, "spoke-guide");
        let flow = super::super::super::keyboard::has_class(node, "flow-guide");
        let series = super::super::super::keyboard::has_class(node, "series-guide");
        let fade = super::super::super::keyboard::has_class(node, "area-fade");
        let point_guides = fade || super::super::super::keyboard::has_class(node, "point-guides");
        let has = |class| super::super::super::keyboard::has_class(node, class);
        let category = limit.is_none() && (has("column-guide") || has("row-guide"));
        let mut candidates = drawing
            .marks
            .iter()
            .filter_map(|mark| {
                let source = *labels.get(mark.name.as_str())?;
                let tip = labels.get(format!("{}-tooltip", mark.name).as_str());
                let sector = tip
                    .filter(|_| !radial)
                    .and_then(|_| Sector::read(&mark.commands));
                Some(Datum {
                    node: if flow {
                        super::flow::Node::read(mark, labels)
                    } else {
                        None
                    },
                    sector,
                    name: mark.name.clone(),
                    label: tip.copied().unwrap_or(source).to_owned(),
                    location: sector
                        .map(Sector::middle)
                        .or_else(|| sample_center(&mark.commands, point_guides))?,
                    band: limit.and_then(|v| super::stack::Band::read(mark, v)),
                    radial_limit: None,
                    session_pitch: None,
                    category,
                    series,
                    color_value: super::super::super::keyboard::has_class(node, "mark-color-value"),
                    ink: if fade { mark.color | 0xff } else { mark.color },
                    dots: Vec::new(),
                })
            })
            .collect::<Vec<_>>();
        let shared_x = has("shared-x-guide");
        if shared_x && has("session-grid") {
            if let [first, second, ..] = candidates.as_slice() {
                let spacing = (second.location[0] - first.location[0]).abs();
                for session in &mut candidates {
                    session.session_pitch = Some(spacing);
                }
            }
        }
        let axis = if flow {
            Axis::Nodes
        } else if shared_x && (series || fade) {
            Axis::Samples
        } else if shared_x || has("column-guide") {
            Axis::Horizontal
        } else if has("row-guide") {
            Axis::Vertical
        } else {
            Axis::Both
        };
        if radial {
            candidates = spokes(candidates, drawing);
        }
        (!candidates.is_empty()).then(|| Self {
            axis,
            name,
            bars: if category {
                Bars::new(surface, node, &candidates, has("row-guide"))
            } else {
                None
            },
            candidates: Rc::new(candidates),
            bounds: Rc::default(),
            fit: drawing.fit,
            shared_x,
            highlight: if radial || matches!(axis, Axis::Samples) {
                surface
                    .drawing_clocks
                    .highlight(node)
                    .map(|effect| effect.with_radial(radial))
            } else {
                None
            },
        })
    }

    pub(super) fn bounds(&self) -> Rc<Cell<Option<Bounds<Pixels>>>> {
        self.bounds.clone()
    }

    pub(super) fn selected(&self, surface: &Surface) -> Option<Datum> {
        let choice = surface.plot_guides.get(&self.name)?;
        let mut selected = self
            .candidates
            .iter()
            .find(|datum| datum.name == choice.name)
            .cloned()?;
        if selected.band.is_some() {
            for datum in self
                .candidates
                .iter()
                .filter(|d| (d.location[0] - selected.location[0]).abs() < f32::EPSILON)
            {
                if selected.dots.is_empty() {
                    selected.label.clone_from(&datum.label);
                }
                selected.dots.push((datum.location, datum.ink));
            }
        } else if self.shared_x {
            let mut parts = Vec::new();
            for datum in self
                .candidates
                .iter()
                .filter(|d| (d.location[0] - selected.location[0]).abs() < f32::EPSILON)
            {
                selected.dots.push((
                    datum.location,
                    if datum.series && datum.ink.to_be_bytes()[3] == 0 {
                        datum.ink | 0xff
                    } else {
                        datum.ink
                    },
                ));
                if let Some((series, detail)) = datum.label.split_once(" · ") {
                    if let Some((date, value)) = detail.rsplit_once(": ") {
                        if parts.is_empty() {
                            parts.push(date.to_owned());
                        }
                        parts.push(format!("{series} {value}"));
                        continue;
                    }
                }
                // A single comparison label can describe every line at this position.
                if !datum.series || !parts.contains(&datum.label) {
                    parts.push(datum.label.clone());
                }
            }
            selected.label = parts.join("\n");
        }
        Some(selected)
    }

    fn panel(&self, datum: Datum, surface: &Surface, dark: bool) -> gpui::AnyElement {
        if datum.category || datum.band.is_some() {
            let panel = bar_popover_panel(dark);
            let content = if datum.band.is_some() {
                super::stack::panel(panel, &datum.label, &datum.dots, dark)
            } else if datum.series {
                bar_series_panel(panel, &datum, dark, surface, &self.name)
            } else {
                panel.child(datum.label.clone())
            };
            let pointer = surface
                .plot_guides
                .get(&self.name)
                .filter(|choice| choice.source == Source::Pointer)
                .and_then(|choice| choice.pointer);
            return deferred_tooltip(
                content,
                self.fit,
                self.bounds.clone(),
                datum.location,
                pointer,
            );
        }
        let (background, foreground) = if dark {
            (0x001C_2030, 0x00FF_FFFF)
        } else {
            (0x00FF_FFFF, 0x0022_2534)
        };
        let panel = div()
            .absolute()
            .px_2()
            .py_1()
            .rounded_md()
            .bg(gpui::rgb(background))
            .text_color(gpui::rgb(foreground));
        if let Some(effect) = self.highlight.clone() {
            let content = if datum.series {
                series_panel(panel, &datum, dark, surface, &self.name)
            } else {
                panel.child(datum.label.clone())
            };
            effect
                .panel(content, datum.dots, self.fit)
                .into_any_element()
        } else {
            let panel = if datum.node.is_some() {
                super::flow::panel(panel, &datum.label, datum.ink, datum.location)
            } else if datum.series {
                series_panel(
                    series_position(panel, &datum),
                    &datum,
                    dark,
                    surface,
                    &self.name,
                )
            } else {
                panel.top_1().right_1().child(datum.label.clone())
            };
            panel.into_any_element()
        }
    }

    pub(super) fn attach(
        self,
        mut view: Stateful<Div>,
        node: &DesktopNode,
        surface: &Surface,
        cx: &Context<Surface>,
        dark: bool,
    ) -> Stateful<Div> {
        if let Some(datum) = self.selected(surface) {
            let label = datum.label.clone();
            let panel = self.panel(datum, surface, dark);
            view = view.aria_description(label).child(panel);
        }
        let mouse_name = self.name.clone();
        let keyboard_name = self.name.clone();
        let hover_name = self.name;
        let mouse_candidates = self.candidates.clone();
        let keyboard_candidates = self.candidates;
        let bounds = self.bounds;
        let fit = self.fit;
        let cursor_tracking =
            self.bars.is_some() || mouse_candidates.first().is_some_and(|d| d.band.is_some());
        let mut view = view
            .relative()
            .on_mouse_move(
                cx.listener(move |surface, event: &gpui::MouseMoveEvent, _, cx| {
                    let Some(bounds) = bounds.get() else {
                        return;
                    };
                    let bounds = drawing_bounds(bounds, fit);
                    if let Some(nearest) =
                        nearest(&mouse_candidates, bounds, event.position, self.axis)
                    {
                        let pointer = cursor_tracking.then_some(event.position);
                        if set_selection(surface, &mouse_name, nearest, Source::Pointer, pointer) {
                            cx.notify();
                        }
                    } else if clear_pointer(surface, &mouse_name) {
                        cx.notify();
                    }
                }),
            )
            .on_hover(cx.listener(move |surface, hovered: &bool, _, cx| {
                if !hovered && clear_pointer(surface, &hover_name) {
                    cx.notify();
                }
            }));
        if let Some(focus) = surface.button_focus.get(&ButtonFocusKey::from(node)) {
            view = view.focusable().track_focus(focus).on_key_down(cx.listener(
                move |surface, event: &gpui::KeyDownEvent, _, cx| {
                    if event.keystroke.modifiers.modified() {
                        return;
                    }
                    let name = keyboard_name.as_str();
                    let key = event.keystroke.key.as_str();
                    if key == "escape" {
                        if surface.plot_guides.remove(name).is_some() {
                            cx.notify();
                            cx.stop_propagation();
                        }
                        return;
                    }
                    let last = keyboard_candidates.len() - 1;
                    let current = surface.plot_guides.get(name).and_then(|selected| {
                        keyboard_candidates
                            .iter()
                            .position(|datum| datum.name == selected.name)
                    });
                    let next = match key {
                        "left" | "up" => current.map_or(last, |index| index.saturating_sub(1)),
                        "right" | "down" => current.map_or(0, |index| (index + 1).min(last)),
                        "home" => 0,
                        "end" => last,
                        _ => return,
                    };
                    if set_selection(
                        surface,
                        name,
                        &keyboard_candidates[next],
                        Source::Keyboard,
                        None,
                    ) {
                        cx.notify();
                    }
                    cx.stop_propagation();
                },
            ));
        }
        view
    }
}

/// Build a tooltip container that matches gpui-kit popover styling.
fn bar_popover_panel(dark: bool) -> Div {
    let (background, foreground, ring) = if dark {
        (0x000A_0A0A, 0x00FA_FAFA, 0xFAFA_FA1A)
    } else {
        (0x00FF_FFFF, 0x000A_0A0A, 0x0A0A_0A1A)
    };
    let ink = gpui::hsla(0., 0., 0., 0.1);
    div()
        .min_w(px(150.))
        .p(px(8.))
        .rounded(px(6.))
        .bg(gpui::rgb(background))
        .text_color(gpui::rgb(foreground))
        .shadow(vec![
            gpui::BoxShadow {
                color: gpui::rgba(ring).into(),
                offset: point(px(0.), px(0.)),
                blur_radius: px(0.),
                spread_radius: px(1.),
                inset: false,
            },
            gpui::BoxShadow {
                color: ink,
                offset: point(px(0.), px(4.)),
                blur_radius: px(3.),
                spread_radius: px(-1.),
                inset: false,
            },
            gpui::BoxShadow {
                color: ink,
                offset: point(px(0.), px(2.)),
                blur_radius: px(2.),
                spread_radius: px(-2.),
                inset: false,
            },
        ])
}

/// Start a vertical bar tooltip stack with a semibold title.
pub(super) fn bar_tooltip_shell(panel: Div, heading: String) -> Div {
    panel
        .flex()
        .flex_col()
        .gap(px(4.))
        .text_size(px(12.))
        .child(div().font_weight(gpui::FontWeight::SEMIBOLD).child(heading))
}

/// Build one tooltip row with an 8-pixel rounded-square swatch slot, muted label, and value.
pub(super) fn bar_tooltip_row(
    swatch_ink: Option<u32>,
    label: String,
    value: gpui::AnyElement,
    dark: bool,
) -> Div {
    let muted = if dark { 0x00A3_A3A3 } else { 0x0073_7373 };
    // Keep an empty 8-pixel swatch slot on plain rows so all labels align.
    let mut swatch = div().size(px(8.)).rounded(px(3.));
    if let Some(color) = swatch_ink {
        swatch = swatch.bg(gpui::rgba(color));
    }
    let key = div()
        .flex()
        .items_center()
        .gap(px(6.))
        .child(swatch)
        .child(div().text_color(gpui::rgb(muted)).child(label));
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(12.))
        .child(key)
        .child(value)
}

/// Format a bar series tooltip with an 8-pixel rounded-square swatch and right-aligned value.
fn bar_series_panel(
    panel: Div,
    datum: &Datum,
    dark: bool,
    surface: &Surface,
    plot: &str,
) -> Div {
    #[cfg(not(feature = "desktop-headless-tests"))]
    let _ = (surface, plot);
    let mut lines = datum.label.lines();
    let heading = lines.next().unwrap_or_default().to_owned();
    let swatch_ink = if datum.ink.trailing_zeros() >= 8 {
        datum.ink | 0xff
    } else {
        datum.ink
    };
    let mut panel = bar_tooltip_shell(panel, heading);
    for row in lines {
        let Some((label, value)) = row.rsplit_once(' ') else {
            panel = panel.child(row.to_owned());
            continue;
        };
        let amount = if datum.color_value {
            let amount = div()
                .text_color(gpui::rgba(datum.ink))
                .child(value.to_owned());
            #[cfg(feature = "desktop-headless-tests")]
            let amount = measure_ink(amount, surface, plot, "$guide-value");
            amount.into_any_element()
        } else {
            div().child(value.to_owned()).into_any_element()
        };
        panel = panel.child(bar_tooltip_row(
            Some(swatch_ink),
            label.to_owned(),
            amount,
            dark,
        ));
    }
    panel
}

/// Defer bar tooltip drawing above sibling layers and flip near plot midpoints.
fn deferred_tooltip(
    panel: Div,
    fit: DrawingFit,
    tracked_bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    location: [f32; 2],
    pointer: Option<Point<Pixels>>,
) -> gpui::AnyElement {
    use gpui::{AvailableSpace, IntoElement};
    gpui::canvas(
        move |bounds, window, cx| {
            let plot = drawing_bounds(tracked_bounds.get().unwrap_or(bounds), fit);
            let mut content = panel.into_any_element();
            let extent = content.layout_as_root(
                size(AvailableSpace::MaxContent, AvailableSpace::MaxContent),
                window,
                cx,
            );
            let cursor = pointer.map_or_else(
                || project(plot, location) - plot.origin,
                |at| {
                    point(
                        (at.x - plot.left()).clamp(px(0.), plot.size.width),
                        (at.y - plot.top()).clamp(px(0.), plot.size.height),
                    )
                },
            );
            let gap = px(8.);
            let x = if cursor.x < plot.size.width * 0.5 {
                plot.left() + cursor.x + gap
            } else {
                plot.left() + cursor.x - gap - extent.width
            };
            let y = if cursor.y < plot.size.height * 0.5 {
                plot.top() + cursor.y + gap
            } else {
                plot.top() + cursor.y - gap - extent.height
            };
            let viewport = window.viewport_size();
            let max_x = (viewport.width - extent.width).max(px(0.));
            let max_y = (viewport.height - extent.height).max(px(0.));
            let origin = point(x.clamp(px(0.), max_x), y.clamp(px(0.), max_y));
            window.defer_draw(content, origin, 1, None);
        },
        |_, (), _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
    .into_any_element()
}

fn series_position(panel: Div, datum: &Datum) -> Div {
    let panel = if datum.location[0] > 0.5 {
        panel.right(gpui::relative(1. - datum.location[0] + 0.03))
    } else {
        panel.left(gpui::relative(datum.location[0] + 0.03))
    };
    if datum.location[1] < 0.5 {
        panel.top(gpui::relative(datum.location[1] + 0.03))
    } else {
        panel.bottom(gpui::relative(1. - datum.location[1] + 0.03))
    }
}

// A series guide has a heading and one label and value per row.
fn series_panel(panel: Div, datum: &Datum, dark: bool, surface: &Surface, plot: &str) -> Div {
    #[cfg(not(feature = "desktop-headless-tests"))]
    let _ = (surface, plot);
    let mut lines = datum.label.lines();
    let heading = lines.next().unwrap_or_default().to_owned();
    let muted = if dark { 0x00a3_a3a3 } else { 0x0073_7373 };
    let mut panel = panel
        .flex()
        .flex_col()
        .gap(px(4.))
        .shadow_sm()
        .text_xs()
        .child(div().font_weight(gpui::FontWeight::SEMIBOLD).child(heading));
    for row in lines {
        let Some((label, value)) = row.rsplit_once(' ') else {
            panel = panel.child(row.to_owned());
            continue;
        };
        let mut line = div().flex().items_center().justify_between().gap(px(16.));
        let mut key = div()
            .flex()
            .items_center()
            .gap(px(6.))
            .text_color(gpui::rgb(muted));
        if value.starts_with(['+', '-']) && value.ends_with('%') {
            let tint = if value.starts_with('-') {
                0x00dc_2626
            } else {
                0x0016_a34a
            };
            line = line.text_color(gpui::rgb(tint));
            key = key.text_color(gpui::rgb(tint));
            #[cfg(feature = "desktop-headless-tests")]
            {
                line = measure_ink(line, surface, plot, "$guide-change");
            }
        } else if datum.dots.len() == 1 {
            key = key.child(
                div()
                    .size(px(8.))
                    .rounded_full()
                    .bg(gpui::rgba(datum.ink | 0xff)),
            );
        }
        let line = line.child(key.child(label.to_owned()));
        panel = panel.child(if datum.color_value {
            let amount = div()
                .text_color(gpui::rgba(datum.ink))
                .child(value.to_owned());
            #[cfg(feature = "desktop-headless-tests")]
            let amount = measure_ink(amount, surface, plot, "$guide-value");
            line.child(amount)
        } else {
            line.child(value.to_owned())
        });
    }
    panel
}

// The test font can omit glyph sprites. Read the inherited foreground inside the actual row.
#[cfg(feature = "desktop-headless-tests")]
fn measure_ink(line: Div, surface: &Surface, plot: &str, key: &'static str) -> Div {
    let plots = surface.painted_plots.clone();
    let name = plot.to_owned();
    line.relative().child(
        gpui::canvas(
            |_, window, _| window.text_style().color,
            move |bounds, foreground, _, _| {
                let color = foreground.to_rgb();
                let channel = |v: f32| (v * 255.).round() / 255.;
                let rounded = gpui::Rgba {
                    r: channel(color.r),
                    g: channel(color.g),
                    b: channel(color.b),
                    a: channel(color.a),
                };
                plots.borrow_mut().insert(
                    (name, key.into()),
                    super::PaintedMark {
                        stroke: gpui::Pixels::default(),
                        gradient: None,
                        points: vec![bounds.center()],
                        color: Some(rounded.into()),
                        tooltip: None,
                        paint_width: bounds.size.width,
                    },
                );
            },
        )
        .absolute()
        .size_full(),
    )
}

pub(super) fn paint(
    window: &mut gpui::Window,
    cx: &gpui::App,
    bounds: Bounds<Pixels>,
    selected: Option<&Datum>,
    highlight: Option<&super::highlight::Highlight>,
    dark: bool,
) -> Vec<Point<Pixels>> {
    if let Some(effect) = highlight {
        let dots = selected.map_or(&[][..], |d| d.dots.as_slice());
        effect.paint(dots, bounds, dark, window, cx);
        // The logical reading changes at once. The painted markers glide to it.
        return dots.iter().map(|(at, _)| project(bounds, *at)).collect();
    }
    let Some(datum) = selected else {
        return Vec::new();
    };
    let at = datum
        .node
        .as_ref()
        .and_then(|node| node.painted.get())
        .map_or_else(|| project(bounds, datum.location), |rect| rect.center());
    if let Some(pitch) = datum.session_pitch {
        // Kit reserves 40 percent of each session for the gap, regardless of body width.
        let width = (bounds.size.width * (pitch * 0.6)).min(px(30.));
        let left = (at.x - width / 2.).max(bounds.left());
        let right = (at.x + width / 2.).min(bounds.right());
        let band = Bounds::new(
            point(left, bounds.top()),
            size(right - left, bounds.size.height),
        );
        let foreground = gpui::rgb(if dark { 0x00FA_FAFA } else { 0x0017_1717 });
        window.paint_quad(gpui::fill(band, foreground.opacity(0.08)));
        return vec![at];
    }
    if let Some(band) = datum.band {
        band.paint(window, bounds, dark);
        return vec![at];
    }
    if datum.category || datum.node.is_some() || datum.sector.is_some() {
        return vec![at];
    }
    let color = if dark {
        gpui::rgba(0xE4EA_F4AA)
    } else {
        gpui::rgba(0x2536_4CAA)
    };
    let vertical = Bounds::new(point(at.x, bounds.top()), size(px(1.0), bounds.size.height));
    let horizontal = Bounds::new(point(bounds.left(), at.y), size(bounds.size.width, px(1.0)));
    window.paint_quad(gpui::fill(vertical, color));
    if datum.dots.is_empty() {
        window.paint_quad(gpui::fill(horizontal, color));
        return vec![at];
    }
    datum
        .dots
        .iter()
        .map(|(location, _)| project(bounds, *location))
        .collect()
}

fn set_selection(
    surface: &mut Surface,
    plot: &str,
    datum: &Datum,
    source: Source,
    pointer: Option<Point<Pixels>>,
) -> bool {
    let selection = Selection {
        name: datum.name.clone(),
        source,
        pointer,
    };
    if surface.plot_guides.get(plot) == Some(&selection) {
        return false;
    }
    surface.plot_guides.insert(plot.to_owned(), selection);
    true
}

fn distance(point: Point<Pixels>, target: Point<Pixels>, axis: Axis) -> f32 {
    let dx: f32 = (point.x - target.x).into();
    let dy: f32 = (point.y - target.y).into();
    match axis {
        Axis::Both | Axis::Nodes => dx * dx + dy * dy,
        Axis::Horizontal | Axis::Samples => dx.abs(),
        Axis::Vertical => dy.abs(),
    }
}

pub(in crate::desktop::host) fn collect_text<'a>(
    node: &'a DesktopNode,
    labels: &mut BTreeMap<&'a str, &'a str>,
) {
    if node.is_hidden() {
        return;
    }
    if let (Some(name), Some(text)) = (node.name(), node.text()) {
        labels.insert(name, text);
    }
    for child in node.children() {
        collect_text(child, labels);
    }
}

// Clipping can hide one side of a sample. Read each coordinate on the other axis.
fn sample_center(commands: &[DrawingCommand], point_guides: bool) -> Option<[f32; 2]> {
    use DrawingCommand::{Close, Line, Move};
    if point_guides {
        match commands {
            [Move(left), Line(top), Line(_), Line(_), Close] => return Some([top[0], left[1]]),
            [Move(right), _, _, Line(bottom), _, _, Line(left), _, _, Line(top), _, _, Close] => {
                return Some([
                    f32::midpoint(top[0], bottom[0]),
                    f32::midpoint(left[1], right[1]),
                ])
            }
            _ => {}
        }
    }
    mark_center(commands)
}

fn mark_center(commands: &[DrawingCommand]) -> Option<[f32; 2]> {
    let mut left = 1.0_f32;
    let mut top = 1.0_f32;
    let mut right = 0.0_f32;
    let mut bottom = 0.0_f32;
    for command in commands {
        let [x, y] = match *command {
            DrawingCommand::Move(to)
            | DrawingCommand::Line(to)
            | DrawingCommand::Cubic(_, _, to) => to,
            DrawingCommand::Close => continue,
        };
        left = left.min(x);
        top = top.min(y);
        right = right.max(x);
        bottom = bottom.max(y);
    }
    (right >= left && bottom >= top).then_some([left.midpoint(right), top.midpoint(bottom)])
}

// The first series sets keyboard order. Keep each additional reading on the same spoke.
fn spokes(candidates: Vec<Datum>, drawing: &Drawing) -> Vec<Datum> {
    let mut groups = Vec::<Datum>::new();
    let limit = drawing
        .marks
        .iter()
        .filter(|mark| mark.name.contains("-axis-"))
        .filter_map(|mark| match mark.commands.get(1)? {
            DrawingCommand::Line([x, y]) => Some((x - 0.5).hypot(y - 0.5)),
            _ => None,
        })
        .max_by(f32::total_cmp);
    for mut datum in candidates {
        let Some((_, axis)) = datum.name.rsplit_once('-') else {
            continue;
        };
        let dot = (datum.location, datum.ink | 0xff);
        if let Some(group) = groups
            .iter_mut()
            .find(|item| item.name.rsplit_once('-').is_some_and(|(_, id)| id == axis))
        {
            group.dots.push(dot);
        } else {
            datum.radial_limit = limit;
            datum.dots.push(dot);
            groups.push(datum);
        }
    }
    groups
}
fn nearest(
    candidates: &[Datum],
    bounds: Bounds<Pixels>,
    at: Point<Pixels>,
    axis: Axis,
) -> Option<&Datum> {
    if !bounds.contains(&at) {
        return None;
    }
    if matches!(axis, Axis::Nodes) {
        return candidates.iter().find(|datum| {
            datum
                .node
                .as_ref()
                .is_some_and(|node| node.contains(bounds, at))
        });
    }
    if let Some(limit) = candidates.first()?.radial_limit {
        let delta = at - bounds.center();
        let x = f32::from(delta.x);
        let y = f32::from(delta.y);
        if x.hypot(y) > limit * f32::from(bounds.size.width) + 10. {
            return None;
        }
        let angle = y.atan2(x);
        let alignment =
            |d: &Datum| ((d.location[1] - 0.5).atan2(d.location[0] - 0.5) - angle).cos();
        return candidates
            .iter()
            .max_by(|a, b| alignment(a).total_cmp(&alignment(b)));
    }
    if candidates.first()?.sector.is_some() {
        return candidates
            .iter()
            .find(|d| d.sector.is_some_and(|s| s.includes(bounds, at)));
    }
    if matches!(axis, Axis::Samples) {
        // Match Kit's half-step rounding. Compare once at the rendered midpoint
        // so rounding each distance separately cannot change the chosen side.
        return candidates.iter().reduce(|a, b| {
            let ax = project(bounds, a.location).x;
            let bx = project(bounds, b.location).x;
            let mid = px(f32::from(ax).midpoint(f32::from(bx)));
            if (bx > ax && at.x >= mid) || (bx < ax && at.x < mid) {
                b
            } else {
                a
            }
        });
    }
    let separation = |d: &Datum| distance(project(bounds, d.location), at, axis);
    candidates
        .iter()
        .min_by(|a, b| separation(a).total_cmp(&separation(b)))
}
fn clear_pointer(surface: &mut Surface, name: &str) -> bool {
    if !surface
        .plot_guides
        .get(name)
        .is_some_and(|g| g.source == Source::Pointer)
    {
        return false;
    }
    surface.plot_guides.remove(name).is_some()
}
