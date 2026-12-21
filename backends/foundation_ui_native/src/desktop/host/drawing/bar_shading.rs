//! Paint a linear color transition on rectangular bars.
use super::{
    entrance::Frame, project, Bounds, DesktopNode, DrawingCommand, DrawingMark, Pixels, Surface,
};
use gpui::{fill, linear_color_stop, linear_gradient, point, px, rgba, Hsla, PaintQuad, Rgba};

enum Axis {
    Across,
    Down,
    Diagonal(Hsla),
}

pub(super) struct Shading {
    axis: Axis,
    radius: Pixels,
}

impl Shading {
    pub(super) fn new(node: &DesktopNode, surface: &Surface, dark: bool) -> Option<Self> {
        let value = |name| super::super::style::value(node, &surface.utilities, name, dark);
        let axis = match value("bar-gradient")? {
            "across" => Axis::Across,
            "down" => Axis::Down,
            "diagonal" => Axis::Diagonal(Rgba::try_from(value("bar-end-color")?).ok()?.into()),
            _ => return None,
        };
        let radius = px(value("bar-radius")
            .and_then(|v| v.parse().ok())
            .unwrap_or_default());
        Some(Self { axis, radius })
    }

    pub(super) fn quad(
        &self,
        mark: &DrawingMark,
        plot: Bounds<Pixels>,
        frame: Option<&Frame>,
        color: u32,
    ) -> Option<PaintQuad> {
        let transform = |cmd| frame.map_or(cmd, |f| f.transform(cmd));
        let [first, _, opposite, _, DrawingCommand::Close] = mark.commands.as_slice() else {
            return None;
        };
        let (DrawingCommand::Move(a), DrawingCommand::Line(b)) =
            (transform(*first), transform(*opposite))
        else {
            return None;
        };
        let a = project(plot, a);
        let b = project(plot, b);
        let mut bar = Bounds::from_corners(
            point(a.x.min(b.x), a.y.min(b.y)),
            point(a.x.max(b.x), a.y.max(b.y)),
        );
        let start: Hsla = rgba(color).into();
        let (position, extent) = if matches!(self.axis, Axis::Down) {
            (&mut bar.origin.y, &mut bar.size.height)
        } else {
            (&mut bar.origin.x, &mut bar.size.width)
        };
        let capped = (*extent).min(px(30.));
        *position += (*extent - capped) / 2.;
        *extent = capped;
        let (angle, lo, hi) = match self.axis {
            Axis::Across => (90., start, start.opacity(0.7)),
            Axis::Down => (0., start, start.opacity(0.7)),
            Axis::Diagonal(end) => {
                let stop = |p| diagonal_color(start, end, plot, p);
                (45., stop(bar.bottom_left()), stop(bar.top_right()))
            }
        };
        let gradient = linear_gradient(angle, linear_color_stop(lo, 0.), linear_color_stop(hi, 1.));
        Some(fill(bar, gradient).corner_radii(self.radius))
    }
}

// Project each corner on the diagonal of the whole plot.
fn diagonal_color(
    start: Hsla,
    end: Hsla,
    plot: Bounds<Pixels>,
    corner: gpui::Point<Pixels>,
) -> Hsla {
    let local = corner - plot.origin;
    let w = f32::from(plot.size.width).max(f32::EPSILON);
    let h = f32::from(plot.size.height).max(f32::EPSILON);
    let t = (f32::from(local.x) * w + (h - f32::from(local.y)) * h) / (w * w + h * h);
    let mix = |a: f32, b: f32| a + (b - a) * t;
    Hsla {
        h: mix(start.h, end.h),
        s: mix(start.s, end.s),
        l: mix(start.l, end.l),
        a: mix(start.a, end.a),
    }
}
