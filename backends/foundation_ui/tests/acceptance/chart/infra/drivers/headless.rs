//! Read the public component summaries before any pointer event.
use crate::chart::protocol::{Inputs, Reading, Report};
use foundation_ui::components::visuals::{BarChart, BarValue, RadarAxis, RadarChart, RadarSeries};
use foundation_ui_traits::Html;
use std::num::NonZeroU32;

#[derive(Default)]
pub(in crate::chart) struct HeadlessReport {
    report: Option<Inputs>,
    dimensions: [&'static str; 6],
    months: [&'static str; 3],
}

impl HeadlessReport {
    fn bars(&self, source: &Inputs) -> Vec<BarValue> {
        self.months
            .into_iter()
            .zip(source.accounts)
            .map(|(label, (revenue, expenses))| {
                BarValue::new(label.to_ascii_lowercase(), label, revenue - expenses)
            })
            .collect::<Vec<_>>()
    }
}

impl Report for HeadlessReport {
    fn cash_columns(
        &self,
        axis: Option<(i64, i64)>,
    ) -> Option<Vec<crate::chart::protocol::Column>> {
        use foundation_ui_traits::drawing::{Drawing, DrawingCommand};
        let chart = BarChart::new("cash", "cash-summary", "Net Cash Flow");
        let chart = if let Some((lo, hi)) = axis {
            chart.with_signed_axis(lo, hi)?
        } else {
            chart
        };
        let output = chart.render(&self.bars(self.report.as_ref().expect("Load the report")));
        let drawing = output
            .children
            .iter()
            .flat_map(|n| &n.attributes)
            .find_map(|(key, data)| {
                (key.name() == Some("drawing"))
                    .then(|| Drawing::from_attribute(data))
                    .flatten()
            })
            .expect("Read the bar drawing");
        Some(
            drawing
                .marks
                .iter()
                .map(|mark| {
                    let [DrawingCommand::Move([start, _]), DrawingCommand::Line([end, _]), ..] =
                        mark.commands.as_slice()
                    else {
                        panic!("Incomplete signed column")
                    };
                    crate::chart::protocol::Column {
                        start: *start,
                        end: *end,
                        ink: mark.color,
                    }
                })
                .collect(),
        )
    }

    fn load_report(&mut self) -> Inputs {
        let mut rows = include_str!("../../../../infra/fixtures/chart_report.csv")
            .lines()
            .map(|row| {
                let [label, left, right]: [&str; 3] = row
                    .split(',')
                    .collect::<Vec<_>>()
                    .try_into()
                    .expect("Read a report row");
                (label, left, right)
            });
        let mut alpha = [0; 6];
        let mut beta = [0; 6];
        for (i, label) in self.dimensions.iter_mut().enumerate() {
            let (dimension, a, b) = rows.next().expect("Read a dimension");
            *label = dimension;
            alpha[i] = a.parse().expect("Read the Alpha score");
            beta[i] = b.parse().expect("Read the Beta score");
        }
        let mut accounts = [(0, 0); 3];
        for (i, label) in self.months.iter_mut().enumerate() {
            let (month, revenue, expenses) = rows.next().expect("Read a month");
            *label = month;
            accounts[i] = (
                revenue.parse().expect("Read revenue"),
                expenses.parse().expect("Read expenses"),
            );
        }
        let source = Inputs {
            alpha,
            beta,
            accounts,
        };
        self.report = Some(source.clone());
        source
    }

    fn update_performance(&mut self, score: u32) {
        self.report.as_mut().expect("Load the report").alpha[0] = score;
    }

    fn read_summaries(&self) -> Reading {
        let source = self.report.as_ref().expect("Load the report");
        let axes = self
            .dimensions
            .into_iter()
            .enumerate()
            .map(|(i, label)| {
                let angle = f64::from(u8::try_from(i).expect("A spoke index"))
                    * std::f64::consts::FRAC_PI_3;
                RadarAxis::new(
                    label.to_ascii_lowercase(),
                    label,
                    [angle.sin(), -angle.cos()],
                    NonZeroU32::new(100).expect("A percentage"),
                )
                .expect("Make a product axis")
            })
            .collect();
        let products = RadarChart::new("products", axes).render(&[
            RadarSeries::new("alpha", "Alpha", source.alpha.to_vec()),
            RadarSeries::new("beta", "Beta", source.beta.to_vec()),
        ]);
        let bars = self.bars(source);
        let cash = BarChart::new("cash", "cash-summary", "Net Cash Flow").render(&bars);
        Reading {
            products: summary(&products, "products-summary"),
            cash: summary(&cash, "cash-summary"),
            source: source.clone(),
        }
    }
}

fn summary(chart: &Html, name: &str) -> String {
    chart
        .children
        .iter()
        .find(|child| {
            child
                .attributes
                .iter()
                .any(|(key, value)| key.name() == Some("id") && value.as_ref() == name)
        })
        .unwrap_or_else(|| panic!("Missing {name}"))
        .children
        .iter()
        .filter_map(|fragment| fragment.text.as_deref())
        .collect::<String>()
        .trim_end()
        .into()
}
