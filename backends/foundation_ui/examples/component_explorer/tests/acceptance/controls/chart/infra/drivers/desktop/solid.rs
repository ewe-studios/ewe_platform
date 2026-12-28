//! Observe the visible bars, their category order and their common scale.
use super::{geometry::direction, plot_name, summary_name, Example, SimulatedChart};
use crate::chart::protocol::Shade;
use crate::chart::protocol::{SolidBar, SolidCard};
use crate::simulated_chart::example_name;
use num_traits::ToPrimitive;

#[derive(serde::Deserialize)]
struct Paint {
    gradient_angle_or_pattern_height: f32,
    colors: [gpui::LinearColorStop; 2],
}

impl SimulatedChart {
    pub(super) fn shading(
        &mut self,
        center: gpui::Point<gpui::Pixels>,
        vertical: bool,
    ) -> Option<Shade> {
        let scale = self.host.scale_factor();
        let center = center.scale(scale);
        let painted = self.host.painted_quads();
        let quad = painted.iter().find(|q| {
            q.content_mask.bounds.contains(&center)
                && q.bounds.contains(&center)
                && q.background.as_solid().is_none()
        })?;
        let gradient: Paint =
            serde_json::from_value(serde_json::to_value(quad.background).ok()?).ok()?;
        // GPUI paints a square interior and four masked edge strips for a rounded rectangle.
        let mut radii = [0_f32; 4];
        for fragment in painted.iter().filter(|q| {
            q.bounds == quad.bounds
                && q.background == quad.background
                && !q.content_mask.bounds.is_empty()
        }) {
            let r = fragment.corner_radii;
            for (visible, corner) in
                radii
                    .iter_mut()
                    .zip([r.top_left, r.top_right, r.bottom_right, r.bottom_left])
            {
                *visible = visible.max(corner.0 / scale);
            }
        }
        Some(Shade {
            angle: gradient.gradient_angle_or_pattern_height,
            lightness: gradient.colors.map(|stop| stop.color.l),
            hue: gradient.colors.map(|stop| stop.color.h * 360.),
            stops: gradient.colors.map(|stop| {
                let c = stop.color.to_rgb();
                u32::from_be_bytes(
                    [c.r, c.g, c.b, c.a]
                        .map(|v| (v * 255.).round().to_u8().expect("Read a channel")),
                )
            }),
            radii,
            length: if vertical {
                quad.bounds.size.height.0
            } else {
                quad.bounds.size.width.0
            } / scale,
            breadth: if vertical {
                quad.bounds.size.width.0
            } else {
                quad.bounds.size.height.0
            } / scale,
        })
    }
    pub(super) fn first_angle(&mut self, example: Example) -> Result<Option<f32>, String> {
        let card = self.solid_card(example)?;
        Ok(card
            .bars
            .first()
            .and_then(|b| b.shade.as_ref())
            .map(|s| s.angle))
    }
}

impl SimulatedChart {
    pub(super) fn solid_card(&mut self, example: Example) -> Result<SolidCard, String> {
        if !self.reveal_plot(example)? {
            return Err(format!("Cannot reveal {example:?}"));
        }
        let key = format!("chart-{}", example_name(example));
        let plot = plot_name(example);
        let mut centers = Vec::new();
        let mut bars = Vec::new();
        let mut pointer = None;
        let mut tooltip = None;
        let mut second_tooltip = None;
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
            let shade = self.shading(
                gpui::point((left + right) / 2., (top + bottom) / 2.),
                vertical,
            );
            centers.push(gpui::point((left + right) / 2., (top + bottom) / 2.));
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
            let measured_length = shade
                .as_ref()
                .map_or_else(|| f32::from(length), |paint| paint.length);
            bars.push(SolidBar {
                shade,
                reading: self.host.named_text(&id),
                axis_label: self.round_label(&format!("{id}-category")),
                value_label: self.round_label(&format!("{id}-value")),
                legend: self
                    .round_label(&format!("{id}-label"))
                    .zip(self.swatch_ink(&format!("{id}-swatch"))),
                color: self.host.plot_mark_color(&plot, &id),
                direction: direction(delta.into(), vertical),
                fraction: measured_length / f32::from(axis),
                band: band.into(),
                baseline: baseline.into(),
                outline_size: points.len(),
            });
        }
        // Read every gradient before hover changes the opacity of its neighbors.
        if let Some(first) = centers.first() {
            self.host.pointer_hover(*first);
            self.host.redraw();
            pointer = self.host.plot_guide_label(&plot);
            tooltip = self.host.painted_plot_tooltip(&plot);
        }
        if let Some(second) = centers.get(1).filter(|_| {
            matches!(
                example,
                Example::GradientBarFromBottom | Example::PerBarGradient
            )
        }) {
            self.host
                .pointer_hover(gpui::point(second.x, bounds.top() + gpui::px(8.)));
            self.host.redraw();
            second_tooltip = self.host.painted_plot_tooltip(&plot);
        }
        let note_position = self
            .host
            .named_bounds(&format!("{key}-finding"))
            .zip(self.host.named_bounds(&format!("{key}-note")))
            .map(|(finding, note)| crate::chart::protocol::NotePosition {
                left_offset: (note.left() - finding.left()).into(),
                gap_below: (note.top() - finding.bottom()).into(),
            });
        Ok(SolidCard {
            note_position,
            title: self.round_label(&format!("{key}-heading")),
            period: self.round_label(&format!("{key}-period")),
            finding: self.round_label(&format!("{key}-finding")),
            note: self.round_label(&format!("{key}-note")),
            summary: self.host.named_text(&summary_name(example)),
            bars,
            tooltip,
            second_tooltip,
            pointer,
        })
    }
}
