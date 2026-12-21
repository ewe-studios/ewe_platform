//! Read the product review scores independently of the editable visits example.
use super::{chart_card::take_plot, Html, RadarAxis, RadarChart, RadarSeries, RadarStyle};
use std::num::NonZeroU32;
#[derive(serde::Deserialize)]
struct Review {
    dimension: String,
    alpha: u32,
    beta: u32,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Score,
    Compare,
    Grades,
    Beta,
}

pub(super) fn cards() -> Vec<Html> {
    let data=include_str!("../../../../../../../.workbenches/foundation_ui_platforms/checks/desktop-chart-review/fixtures/product-scores.json");
    let rows: [Review; 6] = serde_json::from_str(data).expect("Read the six review dimensions");
    [View::Score, View::Compare, View::Grades, View::Beta]
        .into_iter()
        .map(|view| view.card(&rows))
        .collect()
}

impl View {
    fn key(self) -> &'static str {
        match self {
            Self::Score => "radar",
            Self::Compare => "radar-multiple",
            Self::Grades => "radar-dots",
            Self::Beta => "radar-lines-only",
        }
    }
    fn caption(self, rows: &[Review; 6]) -> (&'static str, String, &'static str) {
        let alpha = rows.iter().map(|r| r.alpha).sum::<u32>();
        let beta = rows.iter().map(|r| r.beta).sum::<u32>();
        match self {
            Self::Score => (
                "Product Score",
                format!("Scores {:.0} on average", f64::from(alpha) / 6.),
                "Six review dimensions, scored out of 100",
            ),
            Self::Compare => (
                "Alpha vs Beta",
                format!("Beta leads by {} points overall", beta - alpha),
                "Alpha wins on usability, Beta on reliability",
            ),
            Self::Grades => (
                "Review Grades",
                "Two dimensions graded A".into(),
                "A from 85, B from 70, C below",
            ),
            Self::Beta => (
                "Beta Profile",
                "Strongest on reliability and support".into(),
                "Outline only, five grid rings",
            ),
        }
    }
    fn drawing(self, id: &str, rows: &[Review; 6]) -> (Html, u16) {
        let (side, radius) = match self {
            Self::Score => (232, 92.8),
            Self::Grades => (232, 64.),
            _ => (204, 81.6),
        };
        let axes = rows
            .iter()
            .enumerate()
            .map(|(i, r)| {
                let angle =
                    f64::from(u8::try_from(i).expect("Six spokes")) * std::f64::consts::FRAC_PI_3;
                RadarAxis::new(
                    i.to_string(),
                    r.dimension.clone(),
                    [angle.sin(), -angle.cos()],
                    NonZeroU32::new(100).unwrap(),
                )
                .expect("A unit direction")
            })
            .collect();
        let style = match self {
            Self::Beta => RadarStyle::LinesOnly,
            Self::Grades => RadarStyle::Dots,
            _ => RadarStyle::Filled,
        };
        let radar = RadarChart::new(id.to_owned(), axes)
            .with_style(style)
            .with_grid(
                side,
                radius,
                if self == Self::Beta { 5 } else { 4 },
                0xE5E5_E599,
            )
            .expect("The review grid fits");
        let mut series = Vec::new();
        if self != Self::Beta {
            let fill = if self == Self::Score {
                0x3B82_F64D
            } else {
                0x3B82_F640
            };
            series.push(
                RadarSeries::new(
                    format!("{id}-alpha"),
                    "Alpha",
                    rows.iter().map(|r| r.alpha).collect(),
                )
                .with_colors(0x3B82_F6FF, Some(fill)),
            );
        }
        if self.has_legend() {
            series.push(
                RadarSeries::new(
                    format!("{id}-beta"),
                    "Beta",
                    rows.iter().map(|r| r.beta).collect(),
                )
                .with_colors(0x1D4E_D8FF, (self == Self::Compare).then_some(0x1D4E_D840)),
            );
        }
        (radar.render(&series), side)
    }
    fn has_legend(self) -> bool {
        matches!(self, Self::Beta | Self::Compare)
    }
    fn dimension(self, id: &str, i: usize, r: &Review) -> Html {
        let badge = (self == Self::Grades).then(|| {
            let letter = match r.alpha {
                85.. => "A",
                70.. => "B",
                _ => "C",
            };
            foundation_ui_runtime::html! {
                <Stack id={format!("{id}-badge-{i}")} class="radar-badge">
                    <Text class="radar-grade" id={format!("{id}-grade-{i}")}>{letter.to_owned()}</Text>
                </Stack>
            }
        });
        let layout = match self {
            Self::Score => "score",
            Self::Grades => "grades",
            _ => "pair",
        };
        let position = format!("radar-slot radar-{layout}-{i}");
        foundation_ui_runtime::html! {
            <Stack class={position} spacing="4">
                <Text id={format!("{id}-label-{i}")} class="radar-name">{r.dimension.clone()}</Text>
                {badge}
            </Stack>
        }
    }
    fn tooltip(self, id: &str, i: usize, r: &Review) -> Html {
        let name = &r.dimension;
        let (series, tip) = match self {
            Self::Score => ("alpha", format!("{name}\nAlpha {} / 100", r.alpha)),
            Self::Compare => (
                "alpha",
                format!("{name}\nAlpha {}\nBeta {}", r.alpha, r.beta),
            ),
            Self::Grades => ("alpha", format!("Alpha {}", r.alpha)),
            Self::Beta => ("beta", format!("{name}\nBeta {}", r.beta)),
        };
        foundation_ui_runtime::html! {<Text id={format!("{id}-{series}-{i}-tooltip")}>{tip}</Text>}
    }
    fn card(self, rows: &[Review; 6]) -> Html {
        let id = format!("chart-{}", self.key());
        let (title, finding, note) = self.caption(rows);
        let period = if self.has_legend() {
            "Q2 review"
        } else {
            "Alpha, Q2 review"
        };
        let (mut sample, side) = self.drawing(&id, rows);
        let plot = take_plot(&mut sample, &side.to_string());
        let mut readings = std::mem::take(&mut sample.children);
        let labels = rows
            .iter()
            .enumerate()
            .map(|(i, r)| {
                readings.push(self.tooltip(&id, i, r));
                self.dimension(&id, i, r)
            })
            .collect::<Vec<_>>();
        let legend = self.has_legend().then(|| {
            let alpha = (self == Self::Compare).then(|| legend_item(&id, "alpha", "Alpha"));
            let beta = legend_item(&id, "beta", "Beta");
            foundation_ui_runtime::html! {
                <Stack axis="horizontal" class="round-legend">{alpha}{beta}</Stack>
            }
        });
        let body = foundation_ui_runtime::html! {<Stack>
        <Text id={format!("{id}-heading")} class="chart-card-title chart-card-center">{title.to_owned()}</Text>
        <Text id={format!("{id}-period")} class="chart-card-note chart-card-center">{period.to_owned()}</Text>
        <Stack class="round-field">{legend}<Stack class={format!("radar-plot-{side}")}>{plot}{labels}</Stack></Stack>
        <Text id={format!("{id}-finding")} class="chart-card-finding chart-card-center">{finding}</Text>
        <Text id={format!("{id}-note")} class="chart-card-note chart-card-center">{note.to_owned()}</Text>
        <Stack class="chart-readings">{readings}</Stack>
        </Stack>};
        sample.children = body.children;
        foundation_ui_runtime::html! {<Stack id={format!("{id}-card")} class="explorer-chart-case">{sample}</Stack>}
    }
}
fn legend_item(id: &str, series: &str, label: &str) -> Html {
    foundation_ui_runtime::html! {<Stack axis="horizontal" align="center" spacing="6" class="round-item">
    <Stack id={format!("{id}-{series}-ink")} class={format!("visitor-swatch radar-{series}")}/>
    <Text id={format!("{id}-{series}-legend")} class="round-key">{label.to_owned()}</Text>
    </Stack>}
}
