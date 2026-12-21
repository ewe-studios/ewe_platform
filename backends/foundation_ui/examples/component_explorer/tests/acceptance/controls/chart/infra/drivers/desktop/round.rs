//! Read the settled sectors and point inside a measured sector.
use super::{plot_name, Example, Pixels, Point, SimulatedChart};
use crate::chart::protocol::{ChannelMove, ChannelPaint, RoundCard, Wedge};
use crate::simulated_chart::example_name;
use gpui::{point, px};
use num_traits::ToPrimitive;
use std::f32::consts::TAU;

fn polar(center: Point<Pixels>, at: Point<Pixels>) -> (f32, f32) {
    let dx = f32::from(at.x - center.x);
    let dy = f32::from(at.y - center.y);
    (dx.atan2(-dy).rem_euclid(TAU), dx.hypot(dy))
}

impl SimulatedChart {
    pub(super) fn swatch_ink(&mut self, name: &str) -> Option<u32> {
        let bounds = self
            .host
            .named_bounds(name)?
            .scale(self.host.scale_factor());
        self.host
            .painted_quads()
            .into_iter()
            .filter(|q| q.bounds == bounds)
            .filter_map(|q| q.background.as_solid())
            .find(|c| c.a > 0.)
            .map(|color| {
                let c = color.to_rgb();
                u32::from_be_bytes(
                    [c.r, c.g, c.b, c.a]
                        .map(|v| (v * 255.).round().to_u8().expect("Read a channel")),
                )
            })
    }
    pub(super) fn round_label(&mut self, id: &str) -> Option<String> {
        let b = self.host.named_bounds(id)?;
        let pane = self.host.named_bounds("panel-detail-scroll")?;
        if b.is_empty() || !pane.contains(&b.center()) {
            return None;
        }
        self.host.named_text(id)
    }
    pub(super) fn round_wedge(
        &mut self,
        plot: &str,
        key: &str,
        center: Point<Pixels>,
    ) -> Option<Wedge> {
        let path = self.host.plot_mark_points(plot, key)?;
        let (start, outer) = polar(center, *path.first()?);
        let inner = polar(center, *path.last()?).1;
        let mut sweep = 0.;
        let mut last = start;
        for &p in path.iter().skip(1) {
            let (angle, radius) = polar(center, p);
            if (radius - outer).abs() > 0.01 {
                break;
            }
            sweep += (angle - last).rem_euclid(TAU);
            last = angle;
        }
        Some(Wedge {
            start,
            inner,
            outer,
            sweep,
            reading: self.host.named_text(key),
            fill: self.host.plot_mark_color(plot, key),
            legend: self.round_label(&format!("{key}-label")),
            swatch: self.swatch_ink(&format!("{key}-swatch")),
            leader: self
                .host
                .plot_mark_points(plot, &format!("{key}-leader"))
                .map_or(0, |v| v.len()),
        })
    }
    fn channel_paint(&mut self, origin: Point<Pixels>) -> Result<Vec<ChannelPaint>, String> {
        let plot = plot_name(Example::Pie);
        let key = format!("chart-{}", example_name(Example::Pie));
        (0..)
            .map_while(|index| self.round_wedge(&plot, &format!("{key}-{index}"), origin))
            .map(|sector| {
                Ok(ChannelPaint {
                    channel: sector.legend.ok_or("Missing channel label")?,
                    radius: sector.outer,
                    opacity: sector.fill.ok_or("Missing sector fill")?.to_be_bytes()[3],
                })
            })
            .collect()
    }

    pub(super) fn move_to_channel(&mut self, channel: &str) -> Result<ChannelMove, String> {
        let plot = plot_name(Example::Pie);
        let origin = self
            .host
            .named_bounds(&plot)
            .ok_or("Missing Traffic Sources")?
            .center();
        let before = self.channel_paint(origin)?;
        let index = before
            .iter()
            .position(|item| item.channel == channel)
            .ok_or("Cannot find channel")?;
        let name = format!("chart-{}-{index}", example_name(Example::Pie));
        let sector = self
            .round_wedge(&plot, &name, origin)
            .ok_or("Missing sector")?;
        let angle = sector.start + sector.sweep / 2.;
        let radius = sector.outer.midpoint(sector.inner);
        let hit = origin + point(px(radius * angle.sin()), px(-radius * angle.cos()));
        if !self
            .host
            .named_bounds("panel-detail-scroll")
            .ok_or("Missing detail")?
            .contains(&hit)
        {
            return Err("Sector outside the visible detail".into());
        }
        self.host.pointer_hover(hit);
        self.host.redraw();
        Ok(ChannelMove {
            visitors_box: self
                .host
                .painted_plot_tooltip(&plot_name(Example::StackedArea)),
            traffic_box: self.host.painted_plot_tooltip(&plot),
            before,
            after: self.channel_paint(origin)?,
        })
    }

    pub(super) fn round_card(&mut self, example: Example) -> Result<RoundCard, String> {
        if !self.reveal_plot(example)? {
            return Err(format!("Cannot reveal {example:?}"));
        }
        let key = format!("chart-{}", example_name(example));
        let plot = plot_name(example);
        let origin = self
            .host
            .named_bounds(&plot)
            .ok_or("Missing plot")?
            .center();
        let wedges = (0..)
            .map_while(|index| self.round_wedge(&plot, &format!("{key}-{index}"), origin))
            .collect::<Vec<_>>();
        let first = wedges.first().ok_or("No sectors")?;
        let angle = first.start + first.sweep / 2.;
        let radius = first.outer.midpoint(first.inner);
        let hit = origin + point(px(radius * angle.sin()), px(-radius * angle.cos()));
        self.host.pointer_hover(hit);
        self.host.redraw();
        let focused = self
            .host
            .plot_mark_points(&plot, &format!("{key}-0"))
            .ok_or("Missing active sector")?;
        let lift = polar(origin, *focused.first().ok_or("Empty outline")?).1 - first.outer;
        let neighbor = self.host.plot_mark_color(&plot, &format!("{key}-1"));
        let pointer = self.host.painted_plot_tooltip(&plot);
        let mut center = ["value", "name"]
            .into_iter()
            .filter_map(|part| {
                let name = format!("{key}-center-{part}");
                let b = self.host.named_bounds(&name)?;
                Some((b.center().y, self.round_label(&name)?))
            })
            .collect::<Vec<_>>();
        center.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        self.host.pointer_hover(origin);
        self.host.redraw();
        Ok(RoundCard {
            center_tooltip: self.host.painted_plot_tooltip(&plot),
            wedges,
            pointer,
            lift,
            neighbor,
            center: center.into_iter().map(|(_, s)| s).collect(),
            title: self.round_label(&format!("{key}-heading")),
            finding: self.round_label(&format!("{key}-finding")),
            period: self.round_label(&format!("{key}-period")),
            note: self.round_label(&format!("{key}-note")),
        })
    }
}
