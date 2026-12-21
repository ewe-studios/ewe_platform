//! Read projected coordinates and visible price guides from the desktop.
use super::{plot_name, Example, SimulatedChart};
use crate::chart::protocol::{Prices, Session};
use crate::simulated_chart::example_name;
use gpui::{point, px, Bounds, Pixels};

fn y(bounds: Bounds<Pixels>, value: Pixels) -> f32 {
    f32::from(value - bounds.top()) / f32::from(bounds.size.height)
}
fn x(bounds: Bounds<Pixels>, value: Pixels) -> f32 {
    f32::from(value - bounds.left()) / f32::from(bounds.size.width)
}

impl SimulatedChart {
    fn price_text(&mut self, id: &str) -> Option<String> {
        let bounds = self.host.named_bounds(id)?;
        let viewport = self.host.named_bounds("panel-detail-scroll")?;
        if bounds.is_empty() || !viewport.contains(&bounds.center()) {
            return None;
        }
        self.host.named_text(id)
    }
    fn session(&self, plot: &str, mark: &str, bounds: Bounds<Pixels>) -> Option<Session> {
        let body = self.host.plot_mark_points(plot, mark)?;
        let wick = self.host.plot_mark_points(plot, &format!("{mark}-wick"))?;
        let left = body.first()?;
        let right = body.get(1)?;
        Some(Session {
            center: x(bounds, wick.first()?.x),
            width: x(bounds, right.x) - x(bounds, left.x),
            open: y(bounds, left.y),
            close: y(bounds, body.get(2)?.y),
            high: y(bounds, wick.first()?.y),
            low: y(bounds, wick.get(1)?.y),
            color: self.host.plot_mark_color(plot, mark),
        })
    }
    fn point_at_price(&mut self, plot: &str, bounds: Bounds<Pixels>, ratio: f32) -> Option<String> {
        let position = point(bounds.left() + bounds.size.width * ratio, bounds.center().y);
        self.host.pointer_hover(position);
        self.host.painted_plot_tooltip(plot)
    }
    pub(super) fn observe_prices(&mut self, example: Example) -> Result<Prices, String> {
        if !self.reveal_plot(example)? {
            return Err(format!("Cannot reveal {example:?}"));
        }
        let plot = plot_name(example);
        let root = format!("chart-{}", example_name(example));
        let bounds = self.host.named_bounds(&plot).ok_or("Missing price plot")?;
        let ticks = (0..)
            .map_while(|i| self.price_text(&format!("{root}-tick-{i}")))
            .collect();
        let line = self
            .host
            .plot_mark_points(&plot, &format!("{root}-series-stroke"))
            .unwrap_or_default()
            .into_iter()
            .map(|p| (x(bounds, p.x), y(bounds, p.y)))
            .collect::<Vec<_>>();
        let sessions = (0..)
            .map_while(|i| self.session(&plot, &format!("{root}-{i}"), bounds))
            .collect::<Vec<_>>();
        let first = self.point_at_price(&plot, bounds, 0.01);
        let between = sessions
            .get(4)
            .and_then(|day| self.point_at_price(&plot, bounds, day.center));
        let last = self.point_at_price(&plot, bounds, 0.99);
        let final_guide_x = self
            .host
            .plot_mark_points(&plot, "$guide")
            .and_then(|dots| dots.first().map(|p| x(bounds, p.x)));
        self.host
            .pointer_hover(point(bounds.center().x, bounds.top() - px(1.)));
        Ok(Prices {
            heading: self.price_text(&format!("{root}-heading")),
            period: self.price_text(&format!("{root}-period")),
            finding: self.price_text(&format!("{root}-finding")),
            note: self.price_text(&format!("{root}-note")),
            ticks,
            line,
            sessions,
            first,
            last,
            between,
            final_guide_x,
        })
    }
}
