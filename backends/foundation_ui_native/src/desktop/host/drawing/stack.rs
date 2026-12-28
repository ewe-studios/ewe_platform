//! Keep a stacked band's bars and pointer highlight the same width.
use super::{Bounds, DesktopNode, DrawingCommand, DrawingMark, Pixels, Surface};
use gpui::{Div, IntoElement, ParentElement, Window, div, point, px, rgba, size};
use std::borrow::Cow;

#[derive(Clone, Copy)]
pub(super) struct Band {
    center: f32,
    span: f32,
    limit: f32,
}

pub(super) fn limit(node: &DesktopNode, surface: &Surface, dark: bool) -> Option<f32> {
    super::super::style::number(
        node,
        &surface.utilities,
        foundation_theme::compiled::KnownProp::StackBandLimit,
        dark,
    )
    .filter(|v| v.is_finite() && *v > 0.)
}

impl Band {
    pub(super) fn read(mark: &DrawingMark, limit: f32) -> Option<Self> {
        let [
            DrawingCommand::Move([x, _]),
            DrawingCommand::Line([end, _]),
            DrawingCommand::Line(_),
            DrawingCommand::Line(_),
            DrawingCommand::Close,
        ] = mark.commands.as_slice()
        else {
            return None;
        };
        Some(Self {
            center: x.midpoint(*end),
            span: (end - x).abs(),
            limit,
        })
    }
    fn width(self, plot: Pixels) -> f32 {
        (self.span * f32::from(plot)).min(self.limit)
    }
    pub(super) fn paint(self, window: &mut Window, plot: Bounds<Pixels>, dark: bool) {
        let width = px(self.width(plot.size.width));
        let origin = point(
            plot.left() + plot.size.width * self.center - width / 2.,
            plot.top(),
        );
        window.paint_quad(gpui::fill(
            Bounds::new(origin, size(width, plot.size.height)),
            rgba(if dark { 0xffff_ff20 } else { 0x0000_0010 }),
        ));
    }
}

pub(super) fn constrain(mark: &mut Cow<'_, DrawingMark>, plot: Pixels, limit: Option<f32>) {
    let Some(band) = limit.and_then(|value| Band::read(mark, value)) else {
        return;
    };
    let width = f32::from(plot);
    if width * band.span <= band.limit {
        return;
    }
    let half = band.limit / width / 2.;
    for command in &mut mark.to_mut().commands {
        if let DrawingCommand::Move([x, _]) | DrawingCommand::Line([x, _]) = command {
            *x = x.clamp(band.center - half, band.center + half);
        }
    }
}

pub(super) fn panel(panel: Div, label: &str, colors: &[([f32; 2], u32)], dark: bool) -> Div {
    let mut lines = label.lines();
    let heading = lines.next().unwrap_or_default().to_owned();
    let mut panel = super::guide::bar_tooltip_shell(panel, heading);
    for (i, line) in lines.enumerate() {
        let (name, value) = line.rsplit_once(' ').unwrap_or((line, ""));
        let color = colors.get(i).map(|(_, color)| *color);
        panel = panel.child(super::guide::bar_tooltip_row(
            color,
            name.to_owned(),
            div().child(value.to_owned()).into_any_element(),
            dark,
        ));
    }
    panel
}
