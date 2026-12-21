//! Show the observed minutes and the same trading sessions at four widths.
use super::{
    chart_card::take_plot, Candle, CandlestickChart, CartesianChart, ChartCategory, ChartSeries,
    Html,
};

#[derive(serde::Deserialize)]
struct Minute {
    time: String,
    price: f64,
}

#[derive(serde::Deserialize)]
struct Day {
    date: String,
    open: f64,
    high: f64,
    low: f64,
    close: f64,
}

enum Axis {
    Minutes,
    Sessions,
}

struct Card {
    id: String,
    title: &'static str,
    period: String,
    finding: String,
    note: String,
    axis: Axis,
    ticks: Vec<String>,
    values: Vec<(String, String)>,
}

impl Card {
    fn render(self, mut sample: Html) -> Html {
        let id = self.id;
        let partial = matches!(self.axis, Axis::Minutes);
        let height = if partial { "234" } else { "240" };
        let axis = if partial {
            "visitor-axis area-ticks"
        } else {
            "visitor-axis"
        };
        let drawing =
            super::sample_actions::with_class(take_plot(&mut sample, height), "chart-flex-plot");
        let summary = std::iter::once(self.title)
            .chain(self.values.iter().map(|(_, text)| text.as_str()))
            .collect::<Vec<_>>()
            .join(". ");
        let mut readings = Vec::new();
        for (name, text) in self.values {
            if matches!(self.axis, Axis::Sessions) {
                let tip = text.replacen(": ", "\n", 1).replace(", ", "\n");
                readings.push(foundation_ui_runtime::html! {
                    <Text id={format!("{name}-tooltip")}>{tip}</Text>
                });
            }
            readings.push(foundation_ui_runtime::html! { <Text id={name}>{text}</Text> });
        }
        let ticks = price_ticks(&id, &self.axis, self.ticks);
        let period = if partial {
            "chart-card-note visitor-period"
        } else {
            "chart-card-note"
        };
        let frame = if partial {
            "explorer-chart-case chart-point-frame"
        } else {
            "explorer-chart-case"
        };
        let note = if partial {
            "chart-card-note visitor-note chart-point-note"
        } else {
            "chart-card-note"
        };
        let trend = if partial {
            foundation_ui_runtime::html! {
                <Stack axis="horizontal" spacing="6" align="center">
                  <Text id={format!("{id}-finding")} class="chart-card-finding">{self.finding}</Text>
                  <Image id={format!("{id}-trend")} class="decorative-icon icon-tint month-rise" source="/explorer-media/trending-up.svg" width="16" height="16"/>
                </Stack>
            }
        } else {
            foundation_ui_runtime::html! {<Text id={format!("{id}-finding")} class="chart-card-finding">{self.finding}</Text>}
        };
        let body = foundation_ui_runtime::html! {
          <Stack>
           <Text id={format!("{id}-heading")} class="chart-card-title">{self.title}</Text>
           <Text id={format!("{id}-period")} class={period}>{self.period}</Text>
           {drawing}
           <Stack axis="horizontal" class={axis}>{ticks}</Stack>
           {trend}
           <Text id={format!("{id}-note")} class={note}>{self.note}</Text>
           <Stack class="chart-readings">
             <Text id={format!("{id}-summary")}>{summary}</Text>
             {readings}
           </Stack>
          </Stack>
        };
        sample.children = body.children;
        let sample = super::sample_actions::with_class(sample, "chart-body");
        foundation_ui_runtime::html! {<Stack id={format!("{id}-card")} class={frame}>{sample}</Stack>}
    }
}

fn price_ticks(id: &str, axis: &Axis, values: Vec<String>) -> Vec<Html> {
    let mut ticks = Vec::new();
    for (i, label) in values.into_iter().enumerate() {
        let name = format!("{id}-tick-{i}");
        let tick = match axis {
            Axis::Minutes => {
                let cell = if i == 0 { "month-edge" } else { "solid-column" };
                let class = if i == 0 {
                    "solid-category"
                } else {
                    "solid-category solid-center"
                };
                foundation_ui_runtime::html! {<Stack class={cell}><Text id={name} class={class}>{label}</Text></Stack>}
            }
            Axis::Sessions => {
                foundation_ui_runtime::html! {<Text id={name} class="visitor-tick price-day">{label}</Text>}
            }
        };
        ticks.push(tick);
    }
    if matches!(axis, Axis::Minutes) {
        let blank = foundation_ui_runtime::html! {<Stack class="month-edge"/>};
        ticks.push(blank);
    }
    ticks
}

fn trend(open: f64, last: f64, period: &str) -> String {
    let percent = (last / open - 1.) * 100.;
    let direction = if percent < 0. { "down" } else { "up" };
    format!("Trending {direction} by {:.1}% {period}", percent.abs())
}

pub(super) fn intraday() -> Html {
    let source=include_str!("../../../../../../../.workbenches/foundation_ui_platforms/checks/desktop-chart-review/fixtures/intraday-prices.json");
    let all: Vec<Minute> = serde_json::from_str(source).expect("Read the trading day");
    let minutes = &all[..all.len() * 4 / 5];
    let first = minutes.first().expect("Opening price");
    let last = minutes.last().expect("Current price");
    let low = minutes
        .iter()
        .map(|m| m.price)
        .fold(f64::INFINITY, f64::min);
    let high = minutes
        .iter()
        .map(|m| m.price)
        .fold(f64::NEG_INFINITY, f64::max);
    // Express each height above the fixed lower bound. The guide keeps the actual price.
    let floor = low - (high - low) / 4.;
    let series = "chart-area-in-progress-series";
    let prices = ChartSeries::new(
        series,
        "Price",
        minutes.iter().map(|m| m.price - floor).collect(),
    );
    let dates = minutes
        .iter()
        .enumerate()
        .map(|(i, m)| ChartCategory::new(i.to_string(), m.time.clone()))
        .collect();
    let id = "chart-area-in-progress";
    let title = "Intraday Price";
    let intervals =
        |len: usize| f32::from(u16::try_from(len - 1).expect("Minute intervals in one day"));
    let area = CartesianChart::new(id, title, dates)
        .with_extent(intervals(minutes.len()) / intervals(all.len()))
        .expect("Fraction of trading day")
        .with_full_width_area()
        .with_line_frame(19. / 234., 231. / 234., 1. / 234.)
        .expect("Use the area frame above the time labels")
        .with_hover_points()
        .with_area_palette(vec![0x3b82_f673])
        .area(&[prices], false)
        .expect("Intraday series");
    Card {
        id: id.into(),
        title,
        period: "Today, in progress".into(),
        finding: trend(first.price, last.price, "since the open"),
        note: "A pinned y axis, and room for the minutes still to come".into(),
        axis: Axis::Minutes,
        ticks: minutes
            .iter()
            .step_by((all.len() - 1) / 3)
            .map(|m| m.time.clone())
            .collect(),
        values: minutes
            .iter()
            .enumerate()
            .map(|(i, m)| {
                (
                    format!("{series}-{i}"),
                    format!("Price · {}: {}", m.time, m.price),
                )
            })
            .collect(),
    }
    .render(area)
}

pub(super) fn daily() -> Vec<Html> {
    let source=include_str!("../../../../../../../.workbenches/foundation_ui_platforms/checks/desktop-chart-review/fixtures/stock-prices.json");
    let days: Vec<Day> = serde_json::from_str(source).expect("Read daily prices");
    [
        ("candles", "Daily", 0.8, 5),
        ("candles-narrow", "Narrow bodies", 0.5, 5),
        ("candles-wide", "Wide bodies", 1., 5),
        ("candles-tick-margin", "Every tenth label", 0.8, 10),
    ]
    .into_iter()
    .map(|(key, variant, width, stride)| sessions(&days, key, variant, width, stride))
    .collect()
}

fn sessions(days: &[Day], key: &str, variant: &str, width: f32, stride: usize) -> Html {
    let id = format!("chart-{key}");
    let title = "ACME Daily";
    let first = days.first().expect("First session");
    let last = days.last().expect("Last session");
    let low = days.iter().map(|d| d.low).fold(f64::INFINITY, f64::min);
    let high = days
        .iter()
        .map(|d| d.high)
        .fold(f64::NEG_INFINITY, f64::max);
    let candles = days
        .iter()
        .enumerate()
        .map(|(i, d)| {
            Candle::new(
                format!("{id}-{i}"),
                d.date.clone(),
                d.open,
                d.high,
                d.low,
                d.close,
            )
            .expect("Valid daily prices")
        })
        .collect::<Vec<_>>();
    let chart = CandlestickChart::new(id.clone(), title)
        .with_spacing(width, 0.)
        .expect("Body width within the trading slot")
        .render(&candles)
        .expect("Daily price series");
    Card {
        title,
        period: format!("{} – {} 2025 · {variant}", first.date, last.date),
        finding: trend(
            first.open,
            last.close,
            &format!("over {} sessions", days.len()),
        ),
        note: format!(
            "Closed at ${:.2}; ranged ${low:.2} – ${high:.2}",
            last.close
        ),
        axis: Axis::Sessions,
        ticks: days
            .iter()
            .skip(stride - 1)
            .step_by(stride)
            .map(|d| d.date.clone())
            .collect(),
        values: days
            .iter()
            .enumerate()
            .map(|(i, d)| {
                (
                    format!("{id}-{i}"),
                    format!(
                        "{}: Open ${:.2}, High ${:.2}, Low ${:.2}, Close ${:.2}",
                        d.date, d.open, d.high, d.low, d.close
                    ),
                )
            })
            .collect(),
        id,
    }
    .render(chart)
}
