//! Read projected coordinates and visible price guides from the desktop.
use super::{plot_name, Example, SimulatedChart};
use crate::chart::protocol::{Prices, Session, SessionBand};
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
    fn session_bands(&mut self, plot: Bounds<Pixels>) -> Vec<SessionBand> {
        let scale = self.host.scale_factor();
        let frame = plot.scale(scale);
        self.host
            .painted_quads()
            .into_iter()
            .filter_map(|quad| {
                let fill = quad.background.as_solid()?;
                let rect = quad.bounds;
                if (rect.top().0 - frame.top().0).abs() > scale
                    || (rect.bottom().0 - frame.bottom().0).abs() > scale
                    || rect.left().0 < frame.left().0
                    || rect.right().0 > frame.right().0
                    || rect.size.width.0 >= frame.size.width.0
                    || fill.a <= 0.
                {
                    return None;
                }
                Some(SessionBand {
                    center: (rect.center().x.0 - frame.left().0) / scale,
                    width: rect.size.width.0 / scale,
                    opacity: fill.a,
                    foreground: fill.to_rgb().r,
                })
            })
            .collect()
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
        let grid = self.horizontal_grid(bounds, bounds.top());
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
        let resting_alpha = (0..line.len())
            .map(|i| {
                self.host
                    .plot_mark_color(&plot, &format!("{root}-series-{i}"))
                    .map(|color| color.to_be_bytes()[3])
                    .ok_or_else(|| format!("Missing price sample {i}"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let sessions = (0..)
            .map_while(|i| self.session(&plot, &format!("{root}-{i}"), bounds))
            .collect::<Vec<_>>();
        let opening = match line.as_slice() {
            [first, next, ..] => first.0 + (next.0 - first.0) / 4.,
            _ => sessions.first().ok_or("Missing first price")?.center,
        };
        let first = self.point_at_price(&plot, bounds, opening);
        let first_band = self.session_bands(bounds);
        let between = sessions
            .get(4)
            .and_then(|day| self.point_at_price(&plot, bounds, day.center));
        let between_band = self.session_bands(bounds);
        let last = self.point_at_price(&plot, bounds, 0.99);
        let last_band = self.session_bands(bounds);
        let final_guide_x = self
            .host
            .plot_mark_points(&plot, "$guide")
            .and_then(|dots| dots.first().map(|p| x(bounds, p.x)));
        self.host
            .pointer_hover(point(bounds.center().x, bounds.top() - px(1.)));
        let grid_bottom = grid
            .last()
            .map_or(f32::NAN, |(top, _)| f32::from(bounds.size.height) - top);
        Ok(Prices {
            plot_width: bounds.size.width.into(),
            bands: [
                first_band,
                between_band,
                last_band,
                self.session_bands(bounds),
            ],
            card_ink: self.swatch_ink(&format!("{root}-card")),
            dark: self.host.is_dark(),
            tick_gap: self
                .host
                .named_bounds(&format!("{root}-tick-0"))
                .map(|tick| f32::from(tick.top() - bounds.bottom()) + grid_bottom),
            width: self
                .host
                .plot_stroke_width(&plot, &format!("{root}-series-stroke"))
                .map(f32::from),
            trend: self.host.image_source(&format!("{root}-trend")),
            grid_bottom,
            grid_pitch_difference: grid
                .windows(3)
                .map(|batch| ((batch[1].0 - batch[0].0) - (batch[2].0 - batch[1].0)).abs())
                .fold(0., f32::max),
            grid,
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
            resting_alpha,
        })
    }
}
