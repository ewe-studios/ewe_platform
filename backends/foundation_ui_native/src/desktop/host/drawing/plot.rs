//! Paint optional plot rules and two-color fills inside the plot.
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

/// Keep chart net lines and plot grid rules legible on Light and Dark cards.
pub(super) fn ensure_grid_contrast(color: u32, dark: bool, is_radar: bool) -> u32 {
    let (bg_r, bg_g, bg_b) = if dark {
        (36.0_f32, 36.0_f32, 41.0_f32)
    } else {
        (234.0_f32, 235.0_f32, 240.0_f32)
    };
    let r = ((color >> 24) & 0xFF) as f32;
    let g = ((color >> 16) & 0xFF) as f32;
    let b = ((color >> 8) & 0xFF) as f32;
    let a = (color & 0xFF) as f32 / 255.0;
    let comp_r = r * a + bg_r * (1.0 - a);
    let comp_g = g * a + bg_g * (1.0 - a);
    let comp_b = b * a + bg_b * (1.0 - a);
    let bg_luma = 0.2126 * bg_r + 0.7152 * bg_g + 0.0722 * bg_b;
    let blended_luma = 0.2126 * comp_r + 0.7152 * comp_g + 0.0722 * comp_b;
    let signed_delta = if dark {
        blended_luma - bg_luma
    } else {
        bg_luma - blended_luma
    };
    if is_radar {
        if signed_delta >= 38.0 {
            color
        } else if dark {
            0xF4F4_F75C
        } else {
            0x4755_695C
        }
    } else if signed_delta >= 22.0 {
        color
    } else if dark {
        0xF4F4_F72E
    } else {
        0x4755_692E
    }
}

pub(super) struct Grid {
    intervals: u16,
    top: Pixels,
    bottom: Pixels,
    color: u32,
    dashed: bool,
    vertical: bool,
    axis: u16,
    axis_color: u32,
}
impl Grid {
    pub(super) fn new(node: &DesktopNode, surface: &Surface, dark: bool) -> Option<Self> {
        use foundation_theme::compiled::{KnownProp, StyleKeyword};
        let padding = |key| {
            px(
                super::super::style::number(node, &surface.utilities, key, dark)
                    .unwrap_or_default()
                    .max(0.),
            )
        };
        let intervals =
            super::super::style::int(node, &surface.utilities, KnownProp::PlotGridIntervals, dark)
                .and_then(|n| u16::try_from(n).ok())
                .filter(|n| *n > 0)?;
        let color = ensure_grid_contrast(
            super::drawing_tint(node, surface, dark, KnownProp::PlotGridColor)?,
            dark,
            false,
        );
        let axis_color = ensure_grid_contrast(
            super::drawing_tint(node, surface, dark, KnownProp::PlotGridAxisColor).unwrap_or(color),
            dark,
            false,
        );
        Some(Self {
            intervals,
            top: padding(KnownProp::PlotGridTop),
            bottom: padding(KnownProp::PlotGridBottom),
            color,
            vertical: super::super::style::keyword(
                node,
                &surface.utilities,
                KnownProp::PlotGridDirection,
                dark,
            ) == Some(StyleKeyword::Vertical),
            axis: super::super::style::int(node, &surface.utilities, KnownProp::PlotGridAxis, dark)
                .and_then(|n| u16::try_from(n).ok())
                .unwrap_or(intervals)
                .min(intervals),
            axis_color,
            dashed: super::super::style::flag(
                node,
                &surface.utilities,
                KnownProp::PlotGridDashed,
                dark,
            ),
        })
    }
    pub(super) fn paint(&self, bounds: Bounds<Pixels>, window: &mut Window) {
        let (extent, span) = if self.vertical {
            (bounds.size.width, bounds.size.height)
        } else {
            (bounds.size.height, bounds.size.width)
        };
        let length = extent - self.top - self.bottom;
        if length <= px(0.) || span <= px(0.) {
            return;
        }
        for index in 0..=self.intervals {
            // An interior zero axis replaces its grid line. The minimum has no rule.
            if index == self.intervals && self.axis > 0 && self.axis < self.intervals {
                continue;
            }
            let fraction = f32::from(index) / f32::from(self.intervals);
            let offset = (self.top + length * fraction).min((extent - px(1.)).max(px(0.)));
            let axis = index == self.axis;
            let color = if axis { self.axis_color } else { self.color };
            rule(
                window,
                bounds,
                offset,
                self.vertical,
                self.dashed && !axis,
                rgba(color),
            );
        }
    }
}

pub(super) fn rule(
    window: &mut Window,
    bounds: Bounds<Pixels>,
    offset: Pixels,
    vertical: bool,
    dashed: bool,
    color: gpui::Rgba,
) {
    let span = if vertical {
        bounds.size.height
    } else {
        bounds.size.width
    };
    let dash = if dashed { px(4.) } else { span };
    let mut start = px(0.);
    while start < span {
        let width = dash.min(span - start);
        let (origin, dimensions) = if vertical {
            (
                point(bounds.left() + offset, bounds.top() + start),
                size(px(1.), width),
            )
        } else {
            (
                point(bounds.left() + start, bounds.top() + offset),
                size(width, px(1.)),
            )
        };
        window.paint_quad(fill(Bounds::new(origin, dimensions), color));
        start += dash + px(2.);
    }
}

pub(super) fn dot_radius(node: &DesktopNode, surface: &Surface, dark: bool) -> Option<f32> {
    super::super::style::number(
        node,
        &surface.utilities,
        foundation_theme::compiled::KnownProp::PlotDotRadius,
        dark,
    )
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
    // The drawing format clips samples at the unit square. Use the unaffected coordinate of each pair.
    let x = f32::midpoint(top[0], bottom[0]);
    let y = f32::midpoint(right[1], left[1]);
    for (index, command) in (0_u8..12).zip(&mut mark.to_mut().commands) {
        let (sin, cos) = (f32::from(index) * std::f32::consts::TAU / 12.).sin_cos();
        let point = [
            x + radius * cos / f32::from(bounds.size.width),
            y + radius * sin / f32::from(bounds.size.height),
        ];
        *command = if index == 0 { Move(point) } else { Line(point) };
    }
}
