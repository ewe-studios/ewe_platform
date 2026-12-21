//! Observe the two curves and their guide in the visible Visitors plot.
use super::{plot_name, Example, SimulatedChart};
use crate::chart::protocol::{Curve, DailyVisits, VisitorGuide};
impl SimulatedChart {
    fn scale_visits(&self) -> Result<(f32, f32), String> {
        let name = plot_name(Example::StackedArea);
        let area = self
            .host
            .plot_mark_points(&name, "chart-area-stacked-series")
            .ok_or("Missing desktop area")?;
        let zero = f32::from(area.last().ok_or("Empty area")?.y);
        let highest = area
            .iter()
            .map(|p| f32::from(p.y))
            .reduce(f32::min)
            .ok_or("No recorded points")?;
        Ok((zero, zero - highest))
    }
    fn visit_curve(&mut self, key: &str) -> Result<Curve, String> {
        let plot = plot_name(Example::StackedArea);
        let root = format!("chart-area-stacked-{key}");
        let (zero, range) = self.scale_visits()?;
        let painted = self
            .host
            .plot_mark_points(&plot, &root)
            .ok_or("No plotted series")?;
        let relative_heights = painted[..painted.len() / 2]
            .iter()
            .step_by(8)
            .map(|p| (zero - f32::from(p.y)) / range)
            .collect();
        let label = self.visible_visitor_text(&format!("visitor-label-{key}"));
        let swatch = self
            .host
            .named_bounds(&format!("visitor-swatch-{key}"))
            .and_then(|rect| {
                let bounds = rect.scale(self.host.scale_factor());
                self.host
                    .painted_quads()
                    .into_iter()
                    .filter(|q| q.bounds == bounds)
                    .filter_map(|q| q.background.as_solid())
                    .find(|c| c.a > 0.)
                    .map(|color| {
                        use num_traits::ToPrimitive;
                        let c = color.to_rgb();
                        let [r, g, b] = [c.r, c.g, c.b]
                            .map(|v| (v * 255.).round().to_u8().expect("Read color channel"));
                        u32::from_be_bytes([0, r, g, b])
                    })
            });
        let color = |part: &str| self.host.plot_mark_color(&plot, &format!("{root}-{part}"));
        Ok(Curve {
            label,
            swatch,
            stroke: color("stroke"),
            fill: color("band-0"),
            fade: color("band-15"),
            relative_heights,
        })
    }
    fn visible_visitor_text(&mut self, id: &str) -> Option<String> {
        let bounds = self.host.named_bounds(id)?;
        let card = self.host.named_bounds("chart-area-stacked-card")?;
        let pane = self.host.named_bounds("panel-detail-scroll")?;
        if bounds.is_empty() || !card.contains(&bounds.center()) || !pane.contains(&bounds.center())
        {
            return None;
        }
        self.host.named_text(id)
    }
    pub(super) fn observe_days(&mut self) -> Result<DailyVisits, String> {
        let ticks = self
            .host
            .displayed_descendants("chart-area-stacked-card")
            .into_iter()
            .filter(|(k, _)| k.starts_with("visitor-tick-"))
            .filter_map(|(k, _)| self.visible_visitor_text(&k))
            .collect();
        let follows = self
            .host
            .named_bounds("chart-area-stacked-finding")
            .zip(self.host.named_bounds("visitor-trend-icon"))
            .is_some_and(|(text, icon)| {
                text.right() <= icon.left()
                    && text.top() <= icon.center().y
                    && icon.center().y <= text.bottom()
            });
        Ok(DailyVisits {
            desktop: self.visit_curve("series")?,
            mobile: self.visit_curve("mobile")?,
            ticks,
            title: self.visible_visitor_text("chart-area-stacked-heading"),
            period: self.visible_visitor_text("chart-area-stacked-period"),
            trend: self.visible_visitor_text("chart-area-stacked-finding"),
            note: self.visible_visitor_text("chart-area-stacked-note"),
            icon: self.host.image_source("visitor-trend-icon"),
            follows,
        })
    }
    pub(super) fn point_to_day(&mut self, date: &str) -> Result<VisitorGuide, String> {
        let plot = plot_name(Example::StackedArea);
        let mark = format!("chart-area-stacked-series-{}", date.replace(' ', "-"));
        let points = self
            .host
            .plot_mark_points(&plot, &mark)
            .ok_or("Missing date")?;
        let target = points.first().ok_or("No painted date")?;
        let mut center = *target;
        center.x = points.get(1).ok_or("Missing upper point")?.x;
        self.host.pointer_hover(center);
        self.host.redraw();
        let (zero, range) = self.scale_visits()?;
        let dots = self
            .host
            .plot_mark_points(&plot, "$guide")
            .ok_or("No pointer guide")?;
        let horizontal_spread = dots
            .windows(2)
            .map(|pair| f32::from(pair[1].x - pair[0].x).abs())
            .fold(0., f32::max);
        let heights = dots
            .iter()
            .map(|p| (zero - f32::from(p.y)) / range)
            .collect();
        Ok(VisitorGuide {
            horizontal_spread,
            heights,
            tooltip: self
                .host
                .painted_plot_tooltip(&plot)
                .ok_or("Missing guide text")?,
        })
    }
}
