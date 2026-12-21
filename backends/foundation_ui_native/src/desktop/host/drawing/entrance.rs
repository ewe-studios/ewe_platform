//! Animate only drawings with an explicit sequence and reveal style.
use super::DesktopNode;
use foundation_ui_wire::drawing::{Drawing, DrawingCommand};
use gpui::{Bounds, ContentMask, Pixels, SharedString, Window};
use std::time::Instant;

pub(super) struct Entrance {
    id: SharedString,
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
    pub(super) fn new(node: &DesktopNode, drawing: &Drawing) -> Option<Self> {
        let mut tokens = node.classes().split_ascii_whitespace();
        let cycle = tokens
            .find_map(|t| t.strip_prefix("draw-cycle-"))?
            .parse::<u64>()
            .ok()?;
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
            id: format!("draw:{}:{cycle}", node.name()?).into(),
            style,
        })
    }
    pub(super) fn frame(
        &self,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &gpui::App,
    ) -> Frame {
        let now = cx.background_executor().now();
        let visible = bounds.intersects(&window.content_mask().bounds);
        let elapsed = window.with_global_id(self.id.clone().into(), |id, w| {
            w.with_element_state(id, |start: Option<Option<Instant>>, _| {
                let start = start.flatten().or_else(|| visible.then_some(now));
                (
                    start.map(|s| now.saturating_duration_since(s).as_secs_f32()),
                    start,
                )
            })
        });
        let progress = if cx.reduce_motion() {
            1.
        } else if let Some(t) = elapsed {
            if t < 1. && visible {
                window.request_animation_frame();
            }
            1. - (1. - t.min(1.)).powi(4)
        } else {
            1.
        };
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
