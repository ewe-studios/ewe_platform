//! Paint solid and shaded columns inside the plot area.
use super::{
    Bounds, DesktopNode, DrawingCommand, DrawingMark, Pixels, Surface, entrance::Frame, project,
};
use foundation_theme::compiled::{KnownProp, StyleKeyword};
use gpui::{Hsla, PaintQuad, fill, linear_color_stop, linear_gradient, point, px, rgba};

// Reserve the gutter for axis labels. Keep the full drawing surface by default.
pub(super) fn plot_inset(
    node: &DesktopNode,
    surface: &Surface,
    dark: bool,
) -> impl Fn(Bounds<Pixels>) -> Bounds<Pixels> + 'static {
    let inset = |key| {
        px(
            super::super::style::number(node, &surface.utilities, key, dark)
                .unwrap_or_default()
                .max(0.),
        )
    };
    let (left, top, bottom) = (
        inset(KnownProp::PlotInsetLeft),
        inset(KnownProp::PlotInsetTop),
        inset(KnownProp::PlotInsetBottom),
    );
    move |mut area| {
        let x = left.min(area.size.width);
        let y = top.min(area.size.height);
        area.origin += point(x, y);
        area.size.width -= x;
        area.size.height = (area.size.height - y - bottom).max(px(0.));
        area
    }
}
enum Axis {
    Solid { all: bool },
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
        let axis = match super::super::style::keyword(
            node,
            &surface.utilities,
            KnownProp::BarCorners,
            dark,
        ) {
            Some(StyleKeyword::Top) => Axis::Solid { all: false },
            Some(StyleKeyword::All) => Axis::Solid { all: true },
            _ => match super::super::style::keyword(
                node,
                &surface.utilities,
                KnownProp::BarGradient,
                dark,
            )? {
                StyleKeyword::Across => Axis::Across,
                StyleKeyword::Down => Axis::Down,
                StyleKeyword::Diagonal => Axis::Diagonal(
                    super::super::style::color(
                        node,
                        &surface.utilities,
                        KnownProp::BarEndColor,
                        dark,
                    )?
                    .into(),
                ),
                _ => return None,
            },
        };
        let radius =
            px(
                super::super::style::number(node, &surface.utilities, KnownProp::BarRadius, dark)
                    .unwrap_or_default(),
            );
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
        if let Axis::Solid { all } = self.axis {
            let mut corners = mark
                .commands
                .iter()
                .filter_map(|cmd| match transform(*cmd) {
                    DrawingCommand::Move(p)
                    | DrawingCommand::Line(p)
                    | DrawingCommand::Cubic(_, _, p) => Some(project(plot, p)),
                    DrawingCommand::Close => None,
                });
            let mut start = corners.next()?;
            let mut end = start;
            for p in corners {
                start.x = start.x.min(p.x);
                start.y = start.y.min(p.y);
                end.x = end.x.max(p.x);
                end.y = end.y.max(p.y);
            }
            let bounds = Bounds::from_corners(start, end);
            let top = self
                .radius
                .min(bounds.size.width / 2.)
                .min(bounds.size.height / 2.);
            let bottom = if all { top } else { px(0.) };
            return Some(fill(bounds, rgba(color)).corner_radii(gpui::Corners {
                top_left: top,
                top_right: top,
                bottom_left: bottom,
                bottom_right: bottom,
            }));
        }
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
            Axis::Solid { .. } => return None,
            Axis::Across => (90., start, start.opacity(0.7)),
            Axis::Down => (0., start, start.opacity(0.7)),
            Axis::Diagonal(mut end) => {
                end.a *= start.a;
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
