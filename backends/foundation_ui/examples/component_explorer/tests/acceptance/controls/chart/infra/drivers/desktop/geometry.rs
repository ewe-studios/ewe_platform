//! Measure plot marks relative to the chart origin.
use super::{flow_name, node_name, plot_name, px, size, Example, SimulatedChart};
use crate::chart::protocol::{CardPosition, ChartGeometry, Mark, Position};
use crate::simulated_chart::example_name;
fn mark_name(example: Example, mark: Mark) -> String {
    let suffix = match mark {
        Mark::Slice => "0",
        Mark::Leader => "0-leader",
        Mark::Fill => "current-fill",
        Mark::CurrentMonday => "current-mon",
        Mark::Current => "current",
        Mark::Monday => "mon",
        Mark::Tuesday => "tue",
        Mark::MondayBand => "mon-band-1",
        Mark::TuesdayBand => "tue-band-1",
        Mark::Series => "series",
        Mark::SeriesMonday => "series-mon",
        Mark::SeriesBand => "series-band-1",
        Mark::Wick => "mon-wick",
        Mark::Positive => return "chart-monday".into(),
        Mark::Adjustment => return "chart-adjustment".into(),
        Mark::ThisWeek => return "chart-week".into(),
        Mark::LastWeek => return "chart-prior".into(),

        Mark::Node(report, item) => return node_name(report, item),
        Mark::Ribbon(report, flow) => return flow_name(report, flow),
    };
    format!("chart-{}-{suffix}", example_name(example))
}
impl ChartGeometry for SimulatedChart {
    fn change_width(&mut self, width: f32) {
        self.host.resize(size(px(width), px(760.)));
    }
    fn card_position(&mut self, group: Example, example: Example) -> Option<CardPosition> {
        let group = self
            .host
            .named_bounds(&format!("chart-{}-group", example_name(group)))?;
        let plot = self.host.named_bounds(&plot_name(example))?;
        let card = self
            .host
            .named_bounds(&format!("chart-{}-card", example_name(example)))?;
        Some(CardPosition {
            height: plot.size.height.into(),
            width: plot.size.width.into(),
            top: card.top().into(),
            bottom: card.bottom().into(),
            left: card.left().into(),
            group_top: group.top().into(),
            group_bottom: group.bottom().into(),
        })
    }
    fn shape(&mut self, example: Example, mark: Mark) -> Option<Vec<Position>> {
        let plot = plot_name(example);
        let origin = self.host.named_bounds(&plot)?.origin;
        let points = self
            .host
            .plot_mark_points(&plot, &mark_name(example, mark))?;
        Some(
            points
                .into_iter()
                .map(|p| {
                    let delta = p - origin;
                    Position {
                        x: delta.x.into(),
                        y: delta.y.into(),
                    }
                })
                .collect(),
        )
    }
}
