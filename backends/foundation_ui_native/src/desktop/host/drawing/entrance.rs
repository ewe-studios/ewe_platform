//! Animate only drawings with an explicit sequence and reveal style.
use super::DesktopNode;
use foundation_ui_wire::drawing::{Drawing, DrawingCommand};
use gpui::{Bounds, ContentMask, Pixels, Window};
use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
    rc::Rc,
    time::Instant,
};

// Sibling text can precede the drawing. Both use its first visible frame.
type Start = Rc<Cell<Option<Instant>>>;
#[derive(Clone, Default)]
struct Cycle {
    start: Start,
    highlight: super::highlight::Highlight,
    sectors: super::sector::Motion,
}
type Starts = BTreeMap<(String, u64), Cycle>;

#[derive(Default)]
pub(in crate::desktop::host) struct Clocks {
    previous: Starts,
    current: RefCell<Starts>,
}
impl Clocks {
    pub(in crate::desktop::host) fn begin_frame(&mut self) {
        self.previous = std::mem::take(self.current.get_mut());
    }
    fn start(&self, name: &str, cycle: u64) -> Start {
        self.state(name, cycle).start
    }
    pub(super) fn highlight(&self, node: &DesktopNode) -> Option<super::highlight::Highlight> {
        Some(
            self.state(node.name()?, cycle(node).unwrap_or_default())
                .highlight,
        )
    }
    pub(super) fn sectors(
        &self,
        node: &DesktopNode,
        guides: &super::guide::Guides,
    ) -> Option<super::sector::Motion> {
        if !guides.candidates.iter().any(|d| d.sector.is_some()) {
            return None;
        }
        Some(
            self.state(node.name()?, cycle(node).unwrap_or_default())
                .sectors,
        )
    }
    fn state(&self, name: &str, cycle: u64) -> Cycle {
        let key = (name.to_owned(), cycle);
        self.current
            .borrow_mut()
            .entry(key.clone())
            .or_insert_with(|| self.previous.get(&key).cloned().unwrap_or_default())
            .clone()
    }
    pub(in crate::desktop::host) fn label_opacity(
        &self,
        node: &DesktopNode,
        cx: &gpui::App,
    ) -> Option<f32> {
        let classes = node.classes();
        let name = classes
            .split_ascii_whitespace()
            .find_map(|s| s.strip_prefix("draw-with-"))?;
        let start = self.start(name, cycle(node)?);
        let fraction = progress(start.get(), cx);
        Some(
            if classes.split_ascii_whitespace().any(|s| s == "draw-late") {
                late(fraction)
            } else {
                fraction
            },
        )
    }
}

fn cycle(node: &DesktopNode) -> Option<u64> {
    node.classes()
        .split_ascii_whitespace()
        .find_map(|s| s.strip_prefix("draw-cycle-"))?
        .parse()
        .ok()
}
fn progress(start: Option<Instant>, cx: &gpui::App) -> f32 {
    if cx.reduce_motion() {
        return 1.;
    }
    let Some(start) = start else {
        return 0.;
    };
    let elapsed = cx
        .background_executor()
        .now()
        .saturating_duration_since(start)
        .as_secs_f32();
    1. - (1. - elapsed.min(1.)).powi(4)
}
// Kit starts the leader and outer label fade at 70 percent of the sweep.
fn late(progress: f32) -> f32 {
    ((progress - 0.7) / 0.3).clamp(0., 1.)
}

pub(super) struct Entrance {
    start: Start,
    style: Style,
}
#[derive(Clone, Copy)]
enum Style {
    Vertical(f32),
    Horizontal(f32),
    Radial,
    Sweep,
    Reveal,
}

impl Entrance {
    pub(super) fn new(node: &DesktopNode, drawing: &Drawing, clocks: &Clocks) -> Option<Self> {
        let cycle = cycle(node)?;
        let origin = drawing
            .marks
            .iter()
            .find_map(|m| match m.commands.first() {
                Some(DrawingCommand::Move(p)) => Some(*p),
                _ => None,
            })?;
        let style = node.classes().split_ascii_whitespace().find_map(|class| {
            Some(match class {
                "draw-bottom" => Style::Vertical(if origin[1] > 0.95 { 1. } else { origin[1] }),
                "draw-top" => Style::Vertical(0.),
                "draw-left" => Style::Horizontal(origin[0]),
                "draw-right" => Style::Horizontal(1.),
                "draw-sweep" => Style::Sweep,
                "draw-radial" => Style::Radial,
                "draw-reveal" => Style::Reveal,
                _ => return None,
            })
        })?;
        Some(Self {
            start: clocks.start(node.name()?, cycle),
            style,
        })
    }
    pub(super) fn frame(
        &self,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &gpui::App,
    ) -> Frame {
        let visible = bounds.intersects(&window.content_mask().bounds);
        if visible && self.start.get().is_none() {
            self.start.set(Some(cx.background_executor().now()));
        }
        let progress = progress(self.start.get(), cx);
        if visible && progress < 1. {
            window.request_animation_frame();
        }
        Frame {
            style: self.style,
            progress,
        }
    }
}
pub(super) struct Frame {
    style: Style,
    progress: f32,
}
impl Frame {
    pub(super) fn moves(&self, name: &str) -> bool {
        match self.style {
            Style::Radial => !super::grid_mark(name),
            Style::Sweep => !name.ends_with("-leader"),
            _ => true,
        }
    }
    pub(super) fn color(&self, name: &str, ink: u32) -> u32 {
        if matches!(self.style, Style::Sweep) && name.ends_with("-leader") && self.progress < 1. {
            gpui::rgba(ink).opacity(late(self.progress)).into()
        } else {
            ink
        }
    }
    pub(super) fn mask(&self, mut bounds: Bounds<Pixels>) -> Option<ContentMask<Pixels>> {
        if !matches!(self.style, Style::Reveal) || self.progress >= 1. {
            return None;
        }
        bounds.size.width *= self.progress;
        Some(ContentMask { bounds })
    }
    fn point(&self, [x, y]: [f32; 2]) -> [f32; 2] {
        let progress = self.progress;
        if progress >= 1. {
            return [x, y];
        }
        match self.style {
            Style::Vertical(origin) => [x, origin + (y - origin) * progress],
            Style::Horizontal(origin) => [origin + (x - origin) * progress, y],
            Style::Radial => [0.5 + (x - 0.5) * progress, 0.5 + (y - 0.5) * progress],
            Style::Sweep => {
                let (x, y) = (x - 0.5, y - 0.5);
                let angle = x.atan2(-y).rem_euclid(std::f32::consts::TAU);
                let limit = std::f32::consts::TAU * progress;
                if angle <= limit {
                    [x + 0.5, y + 0.5]
                } else {
                    let radius = x.hypot(y);
                    [0.5 + limit.sin() * radius, 0.5 - limit.cos() * radius]
                }
            }
            Style::Reveal => [x, y],
        }
    }
    pub(super) fn transform(&self, command: DrawingCommand) -> DrawingCommand {
        match command {
            DrawingCommand::Move(p) => DrawingCommand::Move(self.point(p)),
            DrawingCommand::Line(p) => DrawingCommand::Line(self.point(p)),
            DrawingCommand::Cubic(a, b, p) => {
                DrawingCommand::Cubic(self.point(a), self.point(b), self.point(p))
            }
            DrawingCommand::Close => DrawingCommand::Close,
        }
    }
}
