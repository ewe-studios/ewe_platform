//! Read the visible device stacks, pointer feedback and legend.
use super::{plot_name, px, size, Example, SimulatedChart};
use crate::chart::protocol::{DeviceKey, DeviceLegend, DeviceReading, DeviceSegment, DeviceStack};

use gpui::{Bounds, Pixels};

fn clearance(item: Bounds<Pixels>, others: &[Bounds<Pixels>], frame: Bounds<Pixels>) -> f32 {
    let margin = (item.left() - frame.left())
        .min(frame.right() - item.right())
        .min(item.top() - frame.top())
        .min(frame.bottom() - item.bottom());
    f32::from(others.iter().fold(margin, |gap, other| {
        let horizontal = (item.left() - other.right()).max(other.left() - item.right());
        let vertical = (item.top() - other.bottom()).max(other.top() - item.bottom());
        gap.min(horizontal.max(vertical))
    }))
}
impl SimulatedChart {
    pub(super) fn inspect_device_band(
        &mut self,
        date_strip: bool,
    ) -> Result<DeviceReading, String> {
        if !date_strip && !self.reveal_plot(Example::StackedBar)? {
            return Err("Device plot is outside the pane".into());
        }
        self.point_inside_band("Apr-1", date_strip)
    }
    pub(super) fn inspect_last_stack(&mut self) -> Result<DeviceReading, String> {
        self.point_inside_band("Apr-8", false)
    }
    fn point_inside_band(&mut self, date: &str, date_strip: bool) -> Result<DeviceReading, String> {
        let plot = plot_name(Example::StackedBar);
        let points = self
            .host
            .plot_mark_points(&plot, &format!("chart-stacked-desktop-{date}"))
            .ok_or_else(|| format!("Missing desktop segment for {date}"))?;
        let a = points.first().ok_or("No desktop corner")?;
        let b = points.get(points.len() / 2).ok_or("No opposite corner")?;
        let center = (a.x + b.x) / 2.;
        let target = if date_strip {
            self.host
                .named_bounds("chart-stacked-tick-0")
                .ok_or("No date strip")?
                .center()
        } else {
            gpui::point((center + a.x) / 2., (a.y + b.y) / 2.)
        };
        let pane = self
            .host
            .named_bounds("panel-detail-scroll")
            .ok_or("No detail pane")?;
        if !pane.contains(&target) {
            return Err("Device pointer target outside viewport".into());
        }
        self.host.pointer_hover(target);
        self.host.redraw();
        Ok(DeviceReading {
            tooltip: self.host.painted_plot_tooltip(&plot),
            guide_offsets: self
                .host
                .plot_mark_points(&plot, "$guide")
                .unwrap_or_default()
                .iter()
                .map(|p| f32::from(p.x - center))
                .collect(),
        })
    }
    pub(super) fn device_week(&mut self) -> Result<Vec<DeviceStack>, String> {
        if !self.reveal_plot(Example::StackedBar)? {
            return Err("Device plot is outside the pane".into());
        }
        let plot = plot_name(Example::StackedBar);
        let dates = self.axis_labels("chart-stacked", "tick");
        let mut records = Vec::new();
        let mut tallest = 0_f32;
        let mut left = None;
        for date in dates {
            let key = date.replace(' ', "-");
            let reading = self.point_inside_band(&key, false)?;
            let mut parts = Vec::new();
            let mut base = None;
            let mut column = None;
            let mut height = 0.;
            for label in ["desktop", "mobile", "tablet", "watch"] {
                let name = format!("chart-stacked-{label}-{key}");
                let pts = self
                    .host
                    .plot_mark_points(&plot, &name)
                    .ok_or_else(|| format!("No mark for {name}"))?;
                let [start, _, end, _] = pts.as_slice() else {
                    return Err(format!("Incomplete stack part {name}"));
                };
                let center = f32::from((start.x + end.x) / 2.);
                let top = f32::from(end.y);
                let bottom = f32::from(start.y);
                let offset = center - *column.get_or_insert(center);
                let gap = bottom - *base.get_or_insert(bottom);
                base = Some(top);
                height += bottom - top;
                parts.push(DeviceSegment {
                    height_fraction: bottom - top,
                    color: self.host.plot_mark_color(&plot, &name),
                    base_gap: gap,
                    center_offset: offset,
                });
            }
            tallest = tallest.max(height);
            let x = column.ok_or("Missing band")?;
            let advance = left.map(|prior: f32| x - prior);
            left = Some(x);
            records.push(DeviceStack {
                date,
                advance,
                parts,
                reading,
            });
        }
        for record in &mut records {
            for part in &mut record.parts {
                part.height_fraction /= tallest;
            }
        }
        Ok(records)
    }
    pub(super) fn inspect_device_legend(&mut self, narrow: bool) -> Result<DeviceLegend, String> {
        self.host
            .resize(size(px(if narrow { 430. } else { 600. }), px(1399.)));
        self.host.redraw();
        if !self.reveal_plot(Example::StackedBar)? {
            return Err("Device plot is outside the pane".into());
        }
        let heading = self
            .host
            .named_bounds("chart-stacked-heading")
            .ok_or("Missing device heading")?;
        let frame = self
            .host
            .named_bounds("chart-stacked-card")
            .ok_or("Missing stack card")?;
        let mut occupied = vec![
            heading,
            self.host
                .named_bounds("chart-stacked-period")
                .ok_or("Missing period")?,
            self.host
                .named_bounds(&plot_name(Example::StackedBar))
                .ok_or("Missing plot")?,
        ];
        let mut keys = Vec::new();
        for (id, _) in self.host.displayed_descendants("chart-stacked") {
            let Some(key) = id.strip_prefix("device-label-") else {
                continue;
            };
            let name = format!("device-swatch-{key}");
            let label = self.host.named_bounds(&id).ok_or("Missing label")?;
            let dot = self.host.named_bounds(&name).ok_or("Missing dot")?;
            let spacing = clearance(dot, &occupied, frame).min(clearance(label, &occupied, frame));
            occupied.extend([dot, label]);
            keys.push(DeviceKey {
                spacing,
                text: self.round_label(&id).ok_or("Hidden legend")?,
                swatch: self.swatch_ink(&name),
                segment: self.host.plot_mark_color(
                    &plot_name(Example::StackedBar),
                    &format!("chart-stacked-{key}-Apr-1"),
                ),
                row: f32::from(label.center().y),
                left: f32::from(dot.left()),
                gap: f32::from(label.left() - dot.right()),
                rise: f32::from(label.center().y - dot.center().y),
            });
        }
        keys.sort_by(|a, b| a.row.total_cmp(&b.row).then(a.left.total_cmp(&b.left)));
        let points = self
            .host
            .plot_mark_points(
                &plot_name(Example::StackedBar),
                "chart-stacked-desktop-Apr-1",
            )
            .ok_or("Missing first column")?;
        let width = f32::from(
            points.get(1).ok_or("Missing right edge")?.x
                - points.first().ok_or("Missing left edge")?.x,
        );
        Ok(DeviceLegend {
            card_width: f32::from(frame.size.width),
            width,
            dates: self.axis_labels("chart-stacked", "tick"),
            heading: f32::from(heading.size.width),
            keys,
        })
    }
}
