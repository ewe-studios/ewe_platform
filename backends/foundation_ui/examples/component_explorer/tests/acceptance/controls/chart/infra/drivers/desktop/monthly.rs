//! Measure the visible monthly charts and point at the first and last months.
use super::{plot_name, Example, Pixels, Point, SimulatedChart};
use crate::chart::protocol::{MonthlyCard, MonthlyCurve};
use crate::simulated_chart::example_name;

impl SimulatedChart {
    pub(super) fn monthly_card(&mut self, example: Example) -> Result<MonthlyCard, String> {
        if !self.reveal_plot(example)? {
            return Err(format!("Cannot reveal {example:?}"));
        }
        let id = format!("chart-{}", example_name(example));
        let plot = plot_name(example);
        let mut curves = Vec::new();
        for series in ["series", "prior"] {
            let root = format!("{id}-{series}");
            if self.host.plot_mark_color(&plot, &root).is_some() {
                curves.push(self.monthly_curve(&plot, &root)?);
            }
        }
        let mut read = |suffix: &str| self.round_label(&format!("{id}-{suffix}"));
        let title = read("heading");
        let period = read("period");
        let trend = read("finding");
        let note = read("note");
        let ticks = self.axis_labels(&id, "tick");
        let amounts = self.axis_labels(&id, "amount");
        let trend_icon = self.host.image_source(&format!("{id}-trend"));
        let years = ["series", "prior"]
            .into_iter()
            .filter_map(|key| {
                self.round_label(&format!("{id}-{key}-label"))
                    .zip(self.swatch_ink(&format!("{id}-{key}-swatch")))
            })
            .collect();
        let mut point_to = |month: &str| {
            let mut center = self.month_center(&plot, &format!("{id}-series-{month}"))?;
            // An endpoint lies on the plot edge. Point inside the visible part of its marker.
            let frame = self.host.named_bounds(&plot)?;
            center.x = center
                .x
                .clamp(frame.left() + gpui::px(0.5), frame.right() - gpui::px(0.5));
            self.host.pointer_hover(center);
            self.host.redraw();
            self.host.painted_plot_tooltip(&plot)
        };
        let january = point_to("jan");
        let december = point_to("dec");
        let december_x = self
            .host
            .plot_mark_points(&plot, "$guide")
            .zip(self.host.named_bounds(&plot))
            .and_then(|(points, rect)| {
                points
                    .first()
                    .map(|point| f32::from(point.x - rect.left()) / f32::from(rect.size.width))
            });
        let note_gap = self
            .host
            .named_bounds(&format!("{id}-finding"))
            .zip(self.host.named_bounds(&format!("{id}-note")))
            .map(|(finding, note)| f32::from(note.top() - finding.bottom()));
        Ok(MonthlyCard {
            note_gap,
            trend_icon,
            title,
            period,
            trend,
            note,
            ticks,
            amounts,
            years,
            curves,
            january,
            december,
            december_x,
            footer_after: self.round_label(&format!("{id}-finding")),
            icon_after: self.host.image_source(&format!("{id}-trend")),
            icon_color: self.host.named_text_color(&format!("{id}-trend")),
            change_ink: self.host.plot_mark_color(&plot, "$guide-change"),
            december_dots: self
                .host
                .plot_mark_points(&plot, "$guide")
                .map_or(0, |dots| dots.len()),
        })
    }
    pub(super) fn axis_labels(&mut self, id: &str, axis: &str) -> Vec<String> {
        let prefix = format!("{id}-{axis}-");
        let mut labels: Vec<_> = self
            .host
            .displayed_descendants(id)
            .into_iter()
            .filter_map(|(key, _)| {
                Some((
                    key.strip_prefix(&prefix)?.parse::<usize>().ok()?,
                    self.round_label(&key)?,
                ))
            })
            .collect();
        labels.sort_by_key(|(i, _)| *i);
        labels.into_iter().map(|(_, text)| text).collect()
    }
    fn month_center(&mut self, plot: &str, name: &str) -> Option<Point<Pixels>> {
        let points = self.host.plot_mark_points(plot, name)?;
        if let [left, top, _, _] = points.as_slice() {
            // Hidden diamond edges can clip. Its two axes still meet at the sample.
            return Some(gpui::point(top.x, left.y));
        }
        let (a, b) = (points.first()?, points.get(points.len() / 2)?);
        Some(gpui::point((a.x + b.x) / 2., (a.y + b.y) / 2.))
    }
    fn monthly_curve(&mut self, plot: &str, root: &str) -> Result<MonthlyCurve, String> {
        let bounds = self.host.named_bounds(plot).ok_or("Missing monthly plot")?;
        let mut values = Vec::new();
        let mut heights = Vec::new();
        let mut point_sizes = Vec::new();
        let mut point_extents = Vec::new();
        let mut point_centers = Vec::new();
        for (name, _) in self
            .host
            .displayed_descendants(root.trim_end_matches("-series").trim_end_matches("-prior"))
        {
            if !name.starts_with(&format!("{root}-")) {
                continue;
            }
            let Some(value) = self.host.named_text(&name) else {
                continue;
            };
            let Some(center) = self.month_center(plot, &name) else {
                continue;
            };
            heights.push(f32::from(bounds.bottom() - center.y) / f32::from(bounds.size.height));
            point_centers.push(f32::from(center.x - bounds.left()) / f32::from(bounds.size.width));
            values.push(value);
            let mark = self
                .host
                .plot_mark_points(plot, &name)
                .ok_or("Missing sample")?;
            point_sizes.push(mark.len());
            let (x, y) = mark.iter().fold((0_f32, 0_f32), |(x, y), p| {
                (
                    x.max(f32::from(p.x - center.x).abs()),
                    y.max(f32::from(p.y - center.y).abs()),
                )
            });
            point_extents.push((2. * x, 2. * y));
        }
        let stroke = format!("{root}-stroke");
        let ink = self.host.plot_mark_color(plot, root);
        let edge = self.host.plot_mark_color(plot, &stroke);
        let points = self
            .host
            .plot_mark_points(plot, root)
            .ok_or("Missing monthly curve")?;
        let baseline = edge
            .and_then(|_| points.last())
            .map(|p| f32::from(bounds.bottom() - p.y) / f32::from(bounds.size.height));
        let fade = self.host.plot_mark_gradient(plot, root);
        let gradient = fade.map_or_else(Vec::new, |(_, start, end)| vec![start, end]);
        let card = root.trim_end_matches("-series").trim_end_matches("-prior");
        let last_tick_height = self
            .host
            .named_bounds(&format!("{card}-tick-11"))
            .map(|rect| f32::from(rect.size.height));
        let (left, right) = points
            .iter()
            .fold((bounds.right(), bounds.left()), |(left, right), p| {
                (left.min(p.x), right.max(p.x))
            });
        let stroke_offsets = point_centers
            .iter()
            .filter_map(|x| {
                let sample = bounds.left() + bounds.size.width * *x;
                points
                    .iter()
                    .find(|point| f32::from(point.x - sample).abs() < 0.01)
                    .map(|point| f32::from(point.y - bounds.top()))
            })
            .collect();
        Ok(MonthlyCurve {
            stroke_offsets,
            span: f32::from(right - left) / f32::from(bounds.size.width),
            point_centers,
            last_tick_height,

            fade_angle: fade.map(|(angle, _, _)| angle),
            stroke: self
                .host
                .plot_stroke_width(plot, if edge.is_some() { &stroke } else { root })
                .map(f32::from),
            grid: self.horizontal_grid(bounds, bounds.top()),
            values,
            heights,
            point_sizes,
            point_extents,
            path: points
                .iter()
                .map(|p| {
                    (
                        f32::from(p.x - bounds.left()) / f32::from(bounds.size.width),
                        f32::from(p.y - bounds.top()),
                    )
                })
                .collect(),
            gradient,
            baseline,
            outline: edge.or(ink),
            fill: edge.and(ink),
            vertices: points.len(),
        })
    }
}
