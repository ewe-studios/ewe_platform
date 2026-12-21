//! Match plot guides to the values available in the named view.

use std::{cell::Cell, collections::BTreeMap, rc::Rc};

use foundation_ui_wire::drawing::{Drawing, DrawingCommand, DrawingFit};
use gpui::{
    div, point, px, size, Bounds, Context, Div, InteractiveElement, ParentElement, Pixels, Point,
    Stateful, StatefulInteractiveElement, Styled,
};

use super::super::{ButtonFocusKey, DesktopNode, Surface};
use super::{drawing_bounds, project, sector::Sector};

#[derive(Clone)]
pub(super) struct Datum {
    pub(super) name: String,
    pub(super) label: String,
    pub(super) location: [f32; 2],
    pub(super) sector: Option<Sector>,
    radial_limit: Option<f32>,
    ink: u32,
    dots: Vec<([f32; 2], u32)>,
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Source {
    Pointer,
    Keyboard,
}

#[derive(Eq, PartialEq)]
pub(in crate::desktop::host) struct Selection {
    pub(in crate::desktop::host) name: String,
    source: Source,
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

pub(super) struct Guides {
    name: String,
    candidates: Rc<Vec<Datum>>,
    bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    fit: DrawingFit,
    shared_x: bool,
}

impl Guides {
    pub(super) fn new(node: &DesktopNode, drawing: &Drawing, surface: &Surface) -> Option<Self> {
        let name = node.name()?.to_owned();
        let mut labels = BTreeMap::new();
        collect_text(surface.view.root(), &mut labels);
        let radial = super::super::super::keyboard::has_class(node, "spoke-guide");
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
                    sector,
                    name: mark.name.clone(),
                    label: tip.copied().unwrap_or(source).to_owned(),
                    location: sector
                        .map(Sector::middle)
                        .or_else(|| mark_center(&mark.commands))?,
                    radial_limit: None,
                    ink: mark.color,
                    dots: Vec::new(),
                })
            })
            .collect::<Vec<_>>();
        if radial {
            candidates = spokes(candidates, drawing);
        }
        (!candidates.is_empty()).then(|| Self {
            name,
            candidates: Rc::new(candidates),
            bounds: Rc::default(),
            fit: drawing.fit,
            shared_x: super::super::super::keyboard::has_class(node, "shared-x-guide"),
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
        if self.shared_x {
            let mut parts = Vec::new();
            for datum in self
                .candidates
                .iter()
                .filter(|d| (d.location[0] - selected.location[0]).abs() < f32::EPSILON)
            {
                selected.dots.push((datum.location, datum.ink));
                if let Some((series, detail)) = datum.label.split_once(" · ") {
                    if let Some((date, value)) = detail.rsplit_once(": ") {
                        if parts.is_empty() {
                            parts.push(date.to_owned());
                        }
                        parts.push(format!("{series} {value}"));
                        continue;
                    }
                }
                parts.push(datum.label.clone());
            }
            selected.label = parts.join("\n");
        }
        Some(selected)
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
            let (background, foreground) = if dark {
                (0x001C_2030, 0x00FF_FFFF)
            } else {
                (0x00FF_FFFF, 0x0022_2534)
            };
            view = view.aria_description(datum.label.clone()).child(
                div()
                    .absolute()
                    .top_1()
                    .right_1()
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .bg(gpui::rgb(background))
                    .text_color(gpui::rgb(foreground))
                    .child(datum.label),
            );
        }
        let mouse_name = self.name.clone();
        let keyboard_name = self.name.clone();
        let hover_name = self.name;
        let mouse_candidates = self.candidates.clone();
        let keyboard_candidates = self.candidates;
        let bounds = self.bounds;
        let fit = self.fit;
        let mut view = view
            .relative()
            .on_mouse_move(
                cx.listener(move |surface, event: &gpui::MouseMoveEvent, _, cx| {
                    let Some(bounds) = bounds.get() else {
                        return;
                    };
                    let bounds = drawing_bounds(bounds, fit);
                    if let Some(nearest) =
                        nearest(&mouse_candidates, bounds, event.position, self.shared_x)
                    {
                        if set_selection(surface, &mouse_name, nearest, Source::Pointer) {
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
                    if set_selection(surface, name, &keyboard_candidates[next], Source::Keyboard) {
                        cx.notify();
                    }
                    cx.stop_propagation();
                },
            ));
        }
        view
    }
}

pub(super) fn paint(
    window: &mut gpui::Window,
    bounds: Bounds<Pixels>,
    datum: &Datum,
    dark: bool,
) -> Vec<Point<Pixels>> {
    let at = project(bounds, datum.location);
    if datum.sector.is_some() {
        return vec![at];
    }
    let color = if dark {
        gpui::rgba(0xE4EA_F4AA)
    } else {
        gpui::rgba(0x2536_4CAA)
    };
    let vertical = Bounds::new(point(at.x, bounds.top()), size(px(1.0), bounds.size.height));
    let horizontal = Bounds::new(point(bounds.left(), at.y), size(bounds.size.width, px(1.0)));
    if datum.radial_limit.is_none() {
        window.paint_quad(gpui::fill(vertical, color));
    }
    if datum.dots.is_empty() {
        window.paint_quad(gpui::fill(horizontal, color));
        return vec![at];
    }
    datum
        .dots
        .iter()
        .map(|(location, ink)| {
            let center = project(bounds, *location);
            let dot = Bounds::new(
                point(center.x - px(3.), center.y - px(3.)),
                size(px(6.), px(6.)),
            );
            window.paint_quad(gpui::fill(dot, gpui::rgba(*ink)).corner_radii(px(3.)));
            center
        })
        .collect()
}

fn set_selection(surface: &mut Surface, plot: &str, datum: &Datum, source: Source) -> bool {
    let selection = Selection {
        name: datum.name.clone(),
        source,
    };
    if surface.plot_guides.get(plot) == Some(&selection) {
        return false;
    }
    surface.plot_guides.insert(plot.to_owned(), selection);
    true
}

fn distance(point: Point<Pixels>, target: Point<Pixels>, shared_x: bool) -> f32 {
    let dx: f32 = (point.x - target.x).into();
    let dy: f32 = (point.y - target.y).into();
    if shared_x {
        dx.abs()
    } else {
        dx * dx + dy * dy
    }
}

fn collect_text<'a>(node: &'a DesktopNode, labels: &mut BTreeMap<&'a str, &'a str>) {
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
    shared_x: bool,
) -> Option<&Datum> {
    if !bounds.contains(&at) {
        return None;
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
    let separation = |d: &Datum| distance(project(bounds, d.location), at, shared_x);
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
