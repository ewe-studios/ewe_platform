//! Inspect the named radar marks and move along each visible spoke.
use super::{plot_name, Example, Pixels, Point, SimulatedChart};
use crate::chart::protocol::{Profile, RadarCard, Spoke};
use crate::simulated_chart::example_name;
use gpui::{point, px};

fn polar(center: Point<Pixels>, at: Point<Pixels>) -> (f32, f32) {
    let dx = f32::from(at.x - center.x);
    let dy = f32::from(at.y - center.y);
    (dx.atan2(-dy).to_degrees(), dx.hypot(dy))
}
impl SimulatedChart {
    fn profile(&mut self, plot: &str, prefix: &str, center: Point<Pixels>) -> Option<Profile> {
        let marks = self.host.plot_mark_points(plot, prefix)?;
        Some(Profile {
            legend: self.round_label(&format!("{prefix}-legend")),
            swatch: self.swatch_ink(&format!("{prefix}-ink")),
            outline: self.host.plot_mark_color(plot, prefix),
            fill: self.host.plot_mark_color(plot, &format!("{prefix}-fill")),
            scores: marks.into_iter().map(|p| polar(center, p)).collect(),
        })
    }
    fn spoke(
        &mut self,
        plot: &str,
        key: &str,
        index: usize,
        center: Point<Pixels>,
    ) -> Option<Spoke> {
        let line = self
            .host
            .plot_mark_points(plot, &format!("{key}-axis-{index}"))?;
        let end = *line.last()?;
        let angle = polar(center, end).0;
        let name = format!("{key}-label-{index}");
        let badge_name = format!("{key}-badge-{index}");
        let badge = self
            .host
            .named_bounds(&badge_name)
            .zip(self.host.named_bounds(&name))
            .map(|(b, n)| {
                (
                    b.size.width.into(),
                    b.size.height.into(),
                    (b.top() - n.bottom()).into(),
                )
            });
        let marker = self
            .host
            .plot_mark_points(plot, &format!("{key}-alpha-{index}"))
            .and_then(|vertices| {
                let left = vertices
                    .iter()
                    .map(|v| f32::from(v.x))
                    .min_by(f32::total_cmp)?;
                let right = vertices
                    .iter()
                    .map(|v| f32::from(v.x))
                    .max_by(f32::total_cmp)?;
                Some(right - left)
            });
        let offset = end - center;
        let approach = center
            + point(
                px(f32::from(offset.x) * 0.35),
                px(f32::from(offset.y) * 0.35),
            );
        self.host.pointer_hover(approach);
        self.host.redraw();
        Some(Spoke {
            label: self.round_label(&name),
            grade: self.round_label(&format!("{key}-grade-{index}")),
            badge,
            angle,
            marker,
            guide: self.host.painted_plot_tooltip(plot),
            dots: self
                .host
                .plot_mark_points(plot, "$guide")
                .unwrap_or_default()
                .into_iter()
                .map(|p| polar(center, p))
                .collect(),
        })
    }
    pub(super) fn radar_card(&mut self, example: Example) -> Result<RadarCard, String> {
        if !self.reveal_plot(example)? {
            return Err(format!("Cannot reveal {example:?}"));
        }
        let plot = plot_name(example);
        let center = self
            .host
            .named_bounds(&plot)
            .ok_or("Missing plot")?
            .center();
        let key = format!("chart-{}", example_name(example));
        let rings = (0..)
            .map_while(|i| {
                let p = self
                    .host
                    .plot_mark_points(&plot, &format!("{key}-ring-{i}"))?;
                Some(polar(center, *p.first()?).1)
            })
            .collect();
        let mut series = ["alpha", "beta"]
            .into_iter()
            .filter_map(|name| {
                let prefix = format!("{key}-{name}");
                let position = self
                    .host
                    .named_bounds(&format!("{prefix}-legend"))
                    .map(|b| f32::from(b.center().x));
                Some((position, self.profile(&plot, &prefix, center)?))
            })
            .collect::<Vec<_>>();
        series.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        let series = series.into_iter().map(|(_, s)| s).collect();
        let spokes = (0..)
            .map_while(|i| self.spoke(&plot, &key, i, center))
            .collect();
        Ok(RadarCard {
            rings,
            series,
            spokes,
            title: self.round_label(&format!("{key}-heading")),
            finding: self.round_label(&format!("{key}-finding")),
            period: self.round_label(&format!("{key}-period")),
            note: self.round_label(&format!("{key}-note")),
        })
    }
}

use crate::chart::protocol::{GridInks, GridPalette};

impl SimulatedChart {
    pub(super) fn radar_palette(&mut self) -> Result<GridPalette, String> {
        let dark = self.host.is_dark();
        let mut charts = Vec::new();
        for example in [
            Example::Radar,
            Example::TwoWeekRadar,
            Example::RadarWithDots,
            Example::RadarWithLines,
        ] {
            if !self.reveal_plot(example)? {
                return Err(format!("Cannot reveal {example:?}"));
            }
            let key = format!("chart-{}", example_name(example));
            let plot = plot_name(example);
            let mut ink = |mark: &str| self.host.plot_mark_color(&plot, &format!("{key}-{mark}"));
            let rings = (0..).map_while(|i| ink(&format!("ring-{i}"))).collect();
            let spokes = (0..).map_while(|i| ink(&format!("axis-{i}"))).collect();
            let outlines = ["alpha", "beta"].into_iter().filter_map(&mut ink).collect();
            let fills = ["alpha-fill", "beta-fill"]
                .into_iter()
                .filter_map(ink)
                .collect();
            charts.push(GridInks {
                example,
                rings,
                spokes,
                outlines,
                fills,
            });
        }
        Ok(GridPalette { dark, charts })
    }
}
