//! Observe the two curves and their guide in the visible Visitors plot.
use super::{plot_name, Example, SimulatedChart};
use crate::chart::protocol::{Curve, DailyVisits, VisitorGuide};
impl SimulatedChart {
    pub(super) fn horizontal_grid(
        &mut self,
        rect: gpui::Bounds<gpui::Pixels>,
        origin: gpui::Pixels,
    ) -> Vec<(f32, usize)> {
        self.grid_lines(rect, origin, false)
    }

    pub(super) fn grid_lines(
        &mut self,
        rect: gpui::Bounds<gpui::Pixels>,
        origin: gpui::Pixels,
        vertical: bool,
    ) -> Vec<(f32, usize)> {
        let scale = self.host.scale_factor();
        let mut grid = Vec::<(f32, usize)>::new();
        for q in self.host.painted_quads() {
            let b = q.bounds;
            let (thickness, position) = if vertical {
                (b.size.width, b.left())
            } else {
                (b.size.height, b.top())
            };
            if thickness.0 <= scale && rect.scale(scale).contains(&b.center()) {
                let offset = position.0 / scale - f32::from(origin);
                if let Some(row) = grid.iter_mut().find(|(at, _)| (*at - offset).abs() < 0.5) {
                    row.1 += 1;
                } else {
                    grid.push((offset, 1));
                }
            }
        }
        grid.sort_by(|a, b| a.0.total_cmp(&b.0));
        grid
    }

    fn scale_visits(&self) -> Result<(f32, f32), String> {
        let name = plot_name(Example::StackedArea);
        let area = self
            .host
            .plot_mark_points(&name, "chart-area-stacked-series")
            .ok_or("Missing desktop area")?;
        let zero = f32::from(area.last().ok_or("Empty area")?.y);
        let highest = area[..area.len() / 2]
            .iter()
            .step_by(8)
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
        let mut radius = 0_f32;
        let scale = self.host.scale_factor();
        let swatch = self
            .host
            .named_bounds(&format!("visitor-swatch-{key}"))
            .and_then(|rect| {
                let bounds = rect.scale(self.host.scale_factor());
                self.host
                    .painted_quads()
                    .into_iter()
                    .filter(|q| q.bounds == bounds)
                    .inspect(|q| radius = radius.max(q.corner_radii.top_left.0 / scale))
                    .filter_map(|q| q.background.as_solid())
                    .filter(|c| c.a > 0.)
                    .reduce(|_, color| color)
                    .map(|color| {
                        use num_traits::ToPrimitive;
                        let c = color.to_rgb();
                        let [r, g, b] = [c.r, c.g, c.b]
                            .map(|v| (v * 255.).round().to_u8().expect("Read color channel"));
                        u32::from_be_bytes([0, r, g, b])
                    })
            });
        let color = |part: &str| self.host.plot_mark_color(&plot, &format!("{root}-{part}"));
        let marker_colors = self
            .host
            .displayed_descendants("chart-area-stacked-card")
            .into_iter()
            .filter(|(id, _)| id.starts_with(&format!("{root}-")))
            .filter_map(|(id, _)| self.host.plot_mark_color(&plot, &id))
            .collect();
        let width = f32::from(painted[painted.len() / 2 - 1].x - painted[0].x)
            / f32::from(
                self.host
                    .named_bounds(&plot)
                    .ok_or("Missing plot")?
                    .size
                    .width,
            );
        let (angle, fill, fade) = self
            .host
            .plot_mark_gradient(&plot, &root)
            .ok_or("Missing vertical fade")?;
        Ok(Curve {
            angle,
            width,
            marker_colors,
            radius,
            label,
            swatch,
            stroke: color("stroke"),
            fill: Some(fill),
            fade: Some(fade),
            stroke_points: self
                .host
                .plot_stroke_width(&plot, &format!("{root}-stroke"))
                .map(f32::from)
                .ok_or("Missing outline")?,
            first_midpoint: (zero - f32::from(painted[4].y)) / range,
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
        let plot = plot_name(Example::StackedArea);
        let rect = self.host.named_bounds(&plot).ok_or("Missing plot")?;
        let card = self
            .host
            .named_bounds("chart-area-stacked-card")
            .ok_or("Missing card")?;
        let grid = self.horizontal_grid(rect, card.top());
        let tick_errors = self
            .host
            .displayed_descendants("chart-area-stacked-card")
            .into_iter()
            .filter_map(|(id, _)| {
                let day = id.strip_prefix("visitor-tick-")?;
                let points = self
                    .host
                    .plot_mark_points(&plot, &format!("chart-area-stacked-series-{day}"))?;
                Some(f32::from(
                    self.host.named_bounds(&id)?.center().x - points.get(1)?.x,
                ))
            })
            .collect();
        let card_ink = self.swatch_ink("chart-area-stacked-card");
        let top = |suffix: &str| {
            self.host
                .named_bounds(&format!("chart-area-stacked-{suffix}"))
                .map(|b| f32::from(b.top() - card.top()))
                .ok_or("Missing label")
        };
        let tick = self
            .host
            .named_bounds("visitor-tick-Apr-8")
            .ok_or("Missing April label")?;
        Ok(DailyVisits {
            card_ink,
            range: self.scale_visits()?.1,
            tick_gap: f32::from(tick.top() - card.top()) - grid.last().ok_or("No baseline")?.0,
            period_top: top("period")?,
            trend_top: top("finding")?,
            note_top: top("note")?,
            grid,
            tick_errors,
            dark: self.host.is_dark(),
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
        let scale = self.host.scale_factor();
        let quads = self.host.painted_quads();
        let visible_dots = dots
            .iter()
            .filter(|point| {
                let center = point.scale(scale);
                quads.iter().any(|q| {
                    (q.bounds.center().x.0 - center.x.0).abs() <= 0.51
                        && (q.bounds.center().y.0 - center.y.0).abs() <= 0.51
                        && q.corner_radii.top_left.0 > 0.
                        && q.background.as_solid().is_some_and(|c| c.a >= 1.)
                })
            })
            .count();
        Ok(VisitorGuide {
            visible_dots,
            guide_offset: f32::from(dots.first().ok_or("Missing dot")?.x - center.x),
            horizontal_spread,
            heights,
            tooltip: self
                .host
                .painted_plot_tooltip(&plot)
                .ok_or("Missing guide text")?,
        })
    }
}
