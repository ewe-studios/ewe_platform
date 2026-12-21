//! Paint optional horizontal rules and two-color fills inside the plot.
use super::{entrance::Frame, Bounds, DesktopNode, Pixels, Surface};
use gpui::{fill, linear_color_stop, linear_gradient, point, px, rgba, size, Background, Window};

#[derive(Clone, Copy)]
pub(super) struct Brush {
    pub(super) start: u32,
    pub(super) gradient: Option<(f32, u32, u32)>,
}
impl Brush {
    pub(super) fn solid(start: u32) -> Self {
        Self {
            start,
            gradient: None,
        }
    }
    pub(super) fn gradient(start: u32, end: u32, angle: f32) -> Self {
        Self {
            start,
            gradient: Some((angle, start, end)),
        }
    }
    pub(super) fn animate(self, frame: Option<&Frame>, name: &str) -> Self {
        match (frame, self.gradient) {
            (Some(frame), None) => Self::solid(frame.color(name, self.start)),
            _ => self,
        }
    }
    pub(super) fn background(self) -> Background {
        match self.gradient {
            Some((angle, a, b)) => linear_gradient(
                angle,
                linear_color_stop(rgba(a), 0.),
                linear_color_stop(rgba(b), 1.),
            ),
            None => rgba(self.start).into(),
        }
    }
}

pub(super) struct Grid {
    intervals: u16,
    top: Pixels,
    bottom: Pixels,
    color: u32,
    dashed: bool,
}
impl Grid {
    pub(super) fn new(node: &DesktopNode, surface: &Surface, dark: bool) -> Option<Self> {
        let read = |name| super::super::style::value(node, &surface.utilities, name, dark);
        let padding = |name| {
            px(read(name)
                .and_then(|s| s.parse::<f32>().ok())
                .unwrap_or_default()
                .max(0.))
        };
        Some(Self {
            intervals: read("plot-grid-intervals")?
                .parse::<u16>()
                .ok()
                .filter(|n| *n > 0)?,
            top: padding("plot-grid-top"),
            bottom: padding("plot-grid-bottom"),
            color: super::drawing_tint(node, surface, dark, "plot-grid-color")?,
            dashed: read("plot-grid-dashed") == Some("true"),
        })
    }
    pub(super) fn paint(&self, bounds: Bounds<Pixels>, window: &mut Window) {
        let height = bounds.size.height - self.top - self.bottom;
        if height <= px(0.) || bounds.size.width <= px(0.) {
            return;
        }
        for i in 0..=self.intervals {
            let y = bounds.top() + self.top + height * (f32::from(i) / f32::from(self.intervals));
            let mut x = bounds.left();
            let width = if self.dashed && i < self.intervals {
                px(4.)
            } else {
                bounds.size.width
            };
            while x < bounds.right() {
                let rect = Bounds::new(point(x, y), size(width.min(bounds.right() - x), px(1.)));
                window.paint_quad(fill(rect, rgba(self.color)));
                x += width + px(2.);
            }
        }
    }
}

pub(super) fn dot_radius(node: &DesktopNode, surface: &Surface, dark: bool) -> Option<f32> {
    super::super::style::value(node, &surface.utilities, "plot-dot-radius", dark)?
        .parse::<f32>()
        .ok()
        .filter(|v| v.is_finite() && *v > 0.)
}

/// Project the twelve-point sample polygon in screen units so it stays round at every aspect ratio.
pub(super) fn size_dot(
    mark: &mut std::borrow::Cow<'_, super::DrawingMark>,
    bounds: Bounds<Pixels>,
    radius: Option<f32>,
) {
    use super::DrawingCommand::{Close, Line, Move};
    let Some(radius) = radius else { return };
    if bounds.is_empty() || mark.stroke_width > 0. {
        return;
    }
    let [Move(right), _, _, Line(bottom), _, _, Line(left), _, _, Line(top), _, _, Close] =
        mark.commands.as_slice()
    else {
        return;
    };
    let x = f32::midpoint(right[0], left[0]);
    let y = f32::midpoint(top[1], bottom[1]);
    for (index, command) in (0_u8..12).zip(&mut mark.to_mut().commands) {
        let (sin, cos) = (f32::from(index) * std::f32::consts::TAU / 12.).sin_cos();
        let point = [
            x + radius * cos / f32::from(bounds.size.width),
            y + radius * sin / f32::from(bounds.size.height),
        ];
        *command = if index == 0 { Move(point) } else { Line(point) };
    }
}
