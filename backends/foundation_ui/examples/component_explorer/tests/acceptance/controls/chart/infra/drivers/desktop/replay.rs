//! Measure the painted columns and fixed control without modifying the report.
use super::{plot_name, Example, ReplayControl, ReplayFrame, SimulatedChart};
use crate::chart::protocol::{AnnualReport, Statement};
use crate::simulated_chart::example_name;

impl SimulatedChart {
    pub(super) fn toolbar(&mut self) -> Option<ReplayControl> {
        let area = self.host.named_bounds("panel-detail-main")?;
        let button = self.host.named_bounds("chart-replay")?;
        let label = self.host.named_bounds("chart-replay-label")?;
        let icon = self.host.named_bounds("chart-replay-icon")?;
        if !area.contains(&button.center()) {
            return None;
        }
        Some(ReplayControl {
            label: self.host.named_text("chart-replay-label"),
            icon: self.host.image_source("chart-replay-icon"),
            icon_leads: icon.right() <= label.left(),
            center: (button.center().x.into(), button.center().y.into()),
        })
    }
    fn span(&self, plot: &str, mark: &str) -> Result<f32, String> {
        let points = self
            .host
            .plot_mark_points(plot, mark)
            .ok_or_else(|| format!("No mark for {plot} {mark}"))?;
        let y = points.iter().map(|p| f32::from(p.y));
        let high = y.clone().reduce(f32::min).ok_or("Empty path")?;
        let low = y.reduce(f32::max).ok_or("Empty path")?;
        let first = points.first().ok_or("Missing baseline")?;
        let next = points.get(1).ok_or("Missing bar tip")?;
        Ok(if first.y > next.y {
            low - high
        } else {
            high - low
        })
    }
    fn devices(&self) -> Result<Vec<f32>, String> {
        let plot = plot_name(Example::StackedBar);
        let mut bars = Vec::new();
        for day in 1..=8 {
            for key in ["desktop", "mobile", "tablet", "watch"] {
                let mark = format!("chart-stacked-{key}-Apr-{day}");
                bars.push(self.span(&plot, &mark)?.abs());
            }
        }
        Ok(bars)
    }
    fn statement(&mut self, year: AnnualReport) -> Result<Statement, String> {
        let example = Example::Annual(year);
        let plot = plot_name(example);
        let bounds = self.host.named_bounds(&plot).ok_or("Missing statement")?;
        let viewport = self
            .host
            .named_bounds("panel-detail-scroll")
            .ok_or("Missing gallery")?;
        if !viewport.contains(&bounds.center()) {
            return Err(format!(
                "Statement outside viewport: {bounds:?} {viewport:?}"
            ));
        }
        let width = f32::from(bounds.size.width);
        let painted = f32::from(
            self.host
                .plot_paint_width(&plot)
                .ok_or("Missing statement paths")?,
        );
        Ok(Statement {
            summary: self.summary(example).ok_or("Missing statement summary")?,
            location: (bounds.left().into(), bounds.top().into()),
            width,
            revealed: painted / width,
        })
    }

    pub(super) fn read_frame(&mut self, chart: Example) -> Result<ReplayFrame, String> {
        if let Some(error) = self.host.surface_error() {
            return Err(error);
        }
        let control = self.toolbar().ok_or("Replay is missing")?;
        let observe_card = matches!(chart, Example::Annual(_))
            && matches!(self.viewport, super::Viewport::Default);
        let plot = plot_name(chart);
        let target = if observe_card {
            format!("chart-{}-card", example_name(chart))
        } else {
            plot.clone()
        };
        let bounds = self
            .host
            .named_bounds(&target)
            .ok_or("Missing chart target")?;
        let viewport = self
            .host
            .named_bounds("panel-detail-scroll")
            .ok_or("Missing gallery")?;
        // A statement card exceeds the short viewport. Track its visible lower edge.
        let anchor = if observe_card {
            gpui::point(bounds.center().x, bounds.bottom())
        } else {
            bounds.center()
        };
        if !viewport.contains(&anchor) {
            return Err(format!(
                "Target {target} outside gallery: {bounds:?} {viewport:?}"
            ));
        }
        let offset = self
            .host
            .vertical_scroll_offset("panel-detail-scroll")
            .ok_or("Missing offset")?
            .into();
        let (columns, reports) = if observe_card {
            (Vec::new(), Vec::new())
        } else if matches!(chart, Example::Annual(_)) {
            (
                Vec::new(),
                vec![
                    self.statement(AnnualReport::Year2025)?,
                    self.statement(AnnualReport::Year2024)?,
                ],
            )
        } else {
            let columns = [
                "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
            ]
            .map(|m| self.span(&plot, &format!("chart-{}-{m}", example_name(chart))))
            .into_iter()
            .collect::<Result<_, _>>()?;
            (columns, Vec::new())
        };
        let stack = if chart == Example::RoundedBar {
            self.devices()?
        } else {
            Vec::new()
        };
        Ok(ReplayFrame {
            control,
            offset,
            location: (anchor.x.into(), anchor.y.into()),
            summary: self.summary(chart).ok_or("Missing summary")?,
            columns,
            reports,
            stack,
            total: self.host.named_text("chart-yearly-net"),
        })
    }
}

impl ReplayFrame {
    pub(in crate::chart) fn relative_heights(&self, reference: &Self) -> Vec<f32> {
        self.columns
            .iter()
            .zip(&reference.columns)
            .map(|(current, full)| current / full)
            .collect()
    }
    pub(in crate::chart) fn scroll_change(&self, reference: &Self) -> f32 {
        (self.offset - reference.offset).abs()
    }
}
