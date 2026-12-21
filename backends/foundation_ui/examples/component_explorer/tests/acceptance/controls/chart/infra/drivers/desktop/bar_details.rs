//! Measure the displayed columns and collect the stops after each pointer move.
use super::{plot_name, Example, SimulatedChart};
use crate::chart::protocol::{BarDetails, ColumnReading, DownloadMoves, DownloadPaint};
use crate::simulated_chart::example_name;
use gpui::{point, Bounds, Pixels};

impl SimulatedChart {
    fn column_bounds(&self, example: Example, suffix: &str) -> Result<Bounds<Pixels>, String> {
        let id = format!("chart-{}-{suffix}", example_name(example));
        let points = self
            .host
            .plot_mark_points(&plot_name(example), &id)
            .ok_or_else(|| format!("Missing mark {id}"))?;
        let start = points.first().ok_or("Empty mark")?;
        let (mut left, mut right, mut top, mut bottom) = (start.x, start.x, start.y, start.y);
        for p in &points {
            left = left.min(p.x);
            right = right.max(p.x);
            top = top.min(p.y);
            bottom = bottom.max(p.y);
        }
        Ok(Bounds::from_corners(point(left, top), point(right, bottom)))
    }

    fn read_column(&mut self, example: Example, month: &str) -> Result<ColumnReading, String> {
        let bounds = self.column_bounds(example, month)?;
        let scale = self.host.scale_factor();
        // Match the four projected edges after the renderer rounds each to a device pixel.
        let snap = |v: Pixels| {
            let raw = f32::from(v) * scale;
            gpui::ScaledPixels((raw.abs() - 0.5).ceil().copysign(raw))
        };
        let projected = Bounds::from_corners(
            point(snap(bounds.left()), snap(bounds.top())),
            point(snap(bounds.right()), snap(bounds.bottom())),
        );
        let mut height = f32::from(bounds.size.height);
        let mut baseline = f32::from(bounds.bottom());
        let mut radii = None;
        for q in self
            .host
            .painted_quads()
            .iter()
            .filter(|q| !q.content_mask.bounds.is_empty() && q.bounds == projected)
        {
            height = q.bounds.size.height.0 / scale;
            baseline = q.bounds.bottom().0 / scale;
            let r = q.corner_radii;
            for (m, c) in radii.get_or_insert([0_f32; 4]).iter_mut().zip([
                r.top_left,
                r.top_right,
                r.bottom_left,
                r.bottom_right,
            ]) {
                *m = m.max(c.0 / scale);
            }
        }
        self.host.pointer_hover(bounds.center());
        self.host.redraw();
        self.host.surface_error().map_or(Ok(()), Err)?;
        Ok(ColumnReading {
            tooltip: self.host.painted_plot_tooltip(&plot_name(example)),
            baseline,
            center: bounds.center().x.into(),
            height,
            radii,
        })
    }

    fn downloads_paint(&mut self, month: Option<&str>) -> Result<DownloadPaint, String> {
        let example = Example::GradientBarFromBottom;
        let plot = plot_name(example);
        let target = if let Some(suffix) = month {
            self.column_bounds(example, suffix)?.center()
        } else {
            let bounds = self.host.named_bounds(&plot).ok_or("Missing Downloads")?;
            point(bounds.left(), bounds.top() - gpui::px(4.))
        };
        self.host.pointer_hover(target);
        self.host.redraw();
        self.host.surface_error().map_or(Ok(()), Err)?;
        let mut stops = Vec::new();
        let key = format!("chart-{}", example_name(example));
        for (id, _) in self.host.displayed_descendants(&key) {
            if self.host.plot_mark_points(&plot, &id).is_some() {
                let suffix = id.strip_prefix(&format!("{key}-")).ok_or("Missing month")?;
                let center = self.column_bounds(example, suffix)?.center();
                stops.push(
                    self.shading(center, true)
                        .ok_or_else(|| format!("Missing gradient for {id}"))?
                        .stops,
                );
            }
        }
        Ok(DownloadPaint {
            stops,
            tooltip: self.host.painted_plot_tooltip(&plot),
        })
    }
}

impl BarDetails for SimulatedChart {
    fn revenue_pair(&mut self) -> Result<Vec<ColumnReading>, String> {
        if !self.reveal_plot(Example::Bar)? {
            return Err("Cannot expose Revenue".into());
        }
        ["jan", "feb"]
            .into_iter()
            .map(|month| self.read_column(Example::Bar, month))
            .collect()
    }
    fn signup_columns(&mut self) -> Result<Vec<ColumnReading>, String> {
        if !self.reveal_plot(Example::RoundedBar)? {
            return Err("Cannot expose Signups".into());
        }
        [
            "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
        ]
        .into_iter()
        .map(|month| self.read_column(Example::RoundedBar, month))
        .collect()
    }
    fn january_signup(&mut self) -> Result<ColumnReading, String> {
        if !self.reveal_plot(Example::RoundedBar)? {
            return Err("Cannot expose Signups".into());
        }
        self.read_column(Example::RoundedBar, "jan")
    }
    fn start_downloads(&mut self) -> Result<DownloadMoves, String> {
        if !self.reveal_plot(Example::GradientBarFromBottom)? {
            return Err("Cannot expose Downloads".into());
        }
        Ok(DownloadMoves {
            resting: self.downloads_paint(None)?,
            january: self.downloads_paint(Some("0"))?,
            february: None,
        })
    }
    fn move_to_february(&mut self) -> Result<DownloadPaint, String> {
        self.downloads_paint(Some("1"))
    }
}
