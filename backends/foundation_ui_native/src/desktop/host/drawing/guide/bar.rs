//! Slide the category band and transfer emphasis as it passes each bar.
use super::{Datum, DesktopNode, Surface};
use crate::desktop::host::drawing::highlight::Highlight;
use foundation_ui_wire::drawing::DrawingMark;
use gpui::{fill, point, px, rgb, rgba, size, App, Bounds, Pixels, Window};
use std::borrow::Cow;

#[derive(Clone)]
pub(in crate::desktop::host::drawing) struct Bars {
    motion: Highlight,
    rows: bool,
    pitch: f32,
}

impl Bars {
    pub(super) fn new(
        surface: &Surface,
        node: &DesktopNode,
        candidates: &[Datum],
        rows: bool,
    ) -> Option<Self> {
        let axis = usize::from(rows);
        let pitch = candidates
            .windows(2)
            .map(|pair| (pair[0].location[axis] - pair[1].location[axis]).abs())
            .filter(|step| *step > f32::EPSILON)
            .reduce(f32::min)
            .unwrap_or(1.);
        Some(Self {
            motion: surface.drawing_clocks.highlight(node)?,
            rows,
            pitch,
        })
    }

    pub(in crate::desktop::host::drawing) fn frame(
        &self,
        selected: Option<&Datum>,
        bounds: Bounds<Pixels>,
        dark: bool,
        window: &mut Window,
        cx: &App,
    ) -> Option<Category> {
        let target = selected.map(|d| {
            let mut position = d.location;
            position[usize::from(!self.rows)] = 0.5;
            (position, d.ink)
        });
        let mut category = None;
        self.motion.sample(
            target.as_slice(),
            bounds,
            window,
            cx,
            |window, _, at, _, focus| {
                let (origin, extent, center) = if self.rows {
                    (bounds.top(), bounds.size.height, at.y)
                } else {
                    (bounds.left(), bounds.size.width, at.x)
                };
                if extent <= px(0.) {
                    return;
                }
                let width = (extent * (0.6 * self.pitch)).min(px(30.));
                let start = center - width / 2.;
                let band = if self.rows {
                    Bounds::new(point(bounds.left(), start), size(bounds.size.width, width))
                } else {
                    Bounds::new(point(start, bounds.top()), size(width, bounds.size.height))
                };
                let foreground = rgb(if dark { 0x00FA_FAFA } else { 0x0017_1717 });
                window.paint_quad(fill(
                    band.intersect(&bounds),
                    foreground.opacity(0.08 * focus),
                ));
                category = Some(Category {
                    axis: usize::from(self.rows),
                    center: f32::from(center - origin) / f32::from(extent),
                    pitch: self.pitch,
                    focus,
                });
            },
        );
        category
    }
}

pub(in crate::desktop::host::drawing) struct Category {
    axis: usize,
    center: f32,
    pitch: f32,
    focus: f32,
}

impl Category {
    pub(in crate::desktop::host::drawing) fn dim(&self, mark: &mut Cow<'_, DrawingMark>) {
        let Some(position) = super::mark_center(&mark.commands) else {
            return;
        };
        let distance = ((position[self.axis] - self.center).abs() / self.pitch).min(1.);
        if distance > 0.0001 {
            let opacity = 1. - 0.45 * self.focus * distance;
            mark.to_mut().color = rgba(mark.color).opacity(opacity).into();
        }
    }
}
