//! Observe the visible bars, their category order and their common scale.
use super::{geometry::direction, plot_name, summary_name, Example, SimulatedChart};
use crate::chart::protocol::{SolidBar, SolidCard};
use crate::simulated_chart::example_name;

impl SimulatedChart {
    pub(super) fn solid_card(&mut self, example: Example) -> Result<SolidCard, String> {
        if !self.reveal_plot(example)? {
            return Err(format!("Cannot reveal {example:?}"));
        }
        let key = format!("chart-{}", example_name(example));
        let plot = plot_name(example);
        let mut bars = Vec::new();
        let mut pointer = None;
        let bounds = self.host.named_bounds(&plot).ok_or("Missing plot bounds")?;
        for (id, _) in self.host.displayed_descendants(&key) {
            let Some(points) = self.host.plot_mark_points(&plot, &id) else {
                continue;
            };
            let [start, next, ..] = points.as_slice() else {
                return Err(format!("No bar edge in {id}"));
            };
            let vertical = (next.y - start.y).abs() > (next.x - start.x).abs();
            let mut left = start.x;
            let mut right = start.x;
            let mut top = start.y;
            let mut bottom = start.y;
            for p in &points {
                left = left.min(p.x);
                right = right.max(p.x);
                top = top.min(p.y);
                bottom = bottom.max(p.y);
            }
            if bars.is_empty() {
                self.host
                    .pointer_hover(gpui::point((left + right) / 2., (top + bottom) / 2.));
                self.host.redraw();
                pointer = self.host.plot_guide_label(&plot);
            }
            let (delta, baseline, length, band) = if vertical {
                (next.y - start.y, start.y, bottom - top, left)
            } else {
                (next.x - start.x, start.x, right - left, top)
            };
            let axis = if vertical {
                bounds.size.height
            } else {
                bounds.size.width
            };
            bars.push(SolidBar {
                reading: self.host.named_text(&id),
                axis_label: self.round_label(&format!("{id}-category")),
                value_label: self.round_label(&format!("{id}-value")),
                legend: self
                    .round_label(&format!("{id}-label"))
                    .zip(self.swatch_ink(&format!("{id}-swatch"))),
                color: self.host.plot_mark_color(&plot, &id),
                direction: direction(delta.into(), vertical),
                fraction: f32::from(length) / f32::from(axis),
                band: band.into(),
                baseline: baseline.into(),
                outline_size: points.len(),
            });
        }
        Ok(SolidCard {
            title: self.round_label(&format!("{key}-heading")),
            period: self.round_label(&format!("{key}-period")),
            finding: self.round_label(&format!("{key}-finding")),
            note: self.round_label(&format!("{key}-note")),
            summary: self.host.named_text(&summary_name(example)),
            bars,
            tooltip: self.host.painted_plot_tooltip(&plot),
            pointer,
        })
    }
}
