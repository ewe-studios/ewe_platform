//! Plot the twelve monthly observations in the line and area examples.
use super::{chart_card::take_plot, CartesianChart, ChartCategory, ChartSeries, Html, LineShape};

#[derive(serde::Deserialize)]
pub(super) struct Observation {
    month: String,
    mrr: f64,
    conversion: f64,
    subscriptions: f64,
    deploys: f64,
    active_users: f64,
    sessions: f64,
    revenue: f64,
    last_year: f64,
}

pub(super) fn months() -> [Observation; 12] {
    let source=include_str!("../../../../../../../.workbenches/foundation_ui_platforms/checks/desktop-chart-review/fixtures/monthly-metrics.json");
    serde_json::from_str(source).expect("Read the twelve months of 2025")
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Metric {
    Recurring,
    Conversion,
    Subscriptions,
    Deploys,
    Users,
    Sessions,
    Comparison,
}

fn change(value: f64, previous: f64) -> f64 {
    (value / previous - 1.) * 100.
}
fn money(value: f64) -> String {
    format!("${:.0}K", value / 1000.)
}
impl Metric {
    fn labels(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Recurring => ("line", "Monthly Recurring Revenue", "MRR"),
            Self::Conversion => ("line-linear", "Conversion Rate", "Conversion %"),
            Self::Subscriptions => ("line-step-after", "Active Subscriptions", "Subscriptions"),
            Self::Deploys => ("line-dots", "Deploys", "Deploys"),
            Self::Users => ("area", "Active Users", "Active users"),
            Self::Sessions => ("area-linear", "Sessions", "Sessions"),
            Self::Comparison => ("area-gradient", "Revenue vs Last Year", "2025"),
        }
    }
    fn value(self, m: &Observation) -> f64 {
        match self {
            Self::Recurring => m.mrr,
            Self::Conversion => m.conversion,
            Self::Subscriptions => m.subscriptions,
            Self::Deploys => m.deploys,
            Self::Users => m.active_users,
            Self::Sessions => m.sessions,
            Self::Comparison => m.revenue,
        }
    }
    fn note(self, months: &[Observation; 12]) -> String {
        match self {
            Self::Recurring => format!(
                "{} MRR in December, up from {} in January",
                money(months[11].mrr),
                money(months[0].mrr)
            ),
            Self::Conversion => "Visitors who signed up; straight segments".into(),
            Self::Subscriptions => "Counts change on renewal day; step after".into(),
            Self::Deploys => format!(
                "{} production deploys this year",
                months.iter().map(|m| m.deploys).sum::<f64>()
            ),
            Self::Users => "Monthly active users; a flat fill".into(),
            Self::Sessions => "Straight segments between months".into(),
            Self::Comparison => "Gradient fills fade to the baseline".into(),
        }
    }
    fn trend(self, months: &[Observation; 12]) -> (String, bool) {
        let (rate, period) = if self == Self::Comparison {
            let current = months.iter().map(|m| m.revenue).sum();
            let prior = months.iter().map(|m| m.last_year).sum();
            (change(current, prior), "year over year")
        } else {
            (
                change(self.value(&months[11]), self.value(&months[10])),
                "this month",
            )
        };
        let direction = if rate < 0. { "down" } else { "up" };
        (
            format!("Trending {direction} by {:.1}% {period}", rate.abs()),
            rate >= 0.,
        )
    }
    fn tip(self, m: &Observation) -> String {
        let (_, _, series) = self.labels();
        let reading = match self {
            Self::Recurring => format!("{series} {}", money(m.mrr)),
            Self::Comparison => format!(
                "2025 {}\n2024 {}\nChange {:+.1}%",
                money(m.revenue),
                money(m.last_year),
                change(m.revenue, m.last_year)
            ),
            _ => format!("{series} {}", self.value(m)),
        };
        format!("{}\n{reading}", m.month)
    }
    fn plot(self, id: &str, months: &[Observation; 12]) -> Html {
        let (_, title, label) = self.labels();
        let categories = months
            .iter()
            .map(|m| ChartCategory::new(m.month.to_ascii_lowercase(), m.month.clone()))
            .collect();
        let chart = CartesianChart::new(id.to_owned(), title, categories);
        let values: Vec<_> = months.iter().map(|m| self.value(m)).collect();
        let max = if self == Self::Recurring {
            56000.
        } else {
            values.iter().copied().fold(0., f64::max)
        };
        let current = ChartSeries::new(format!("{id}-series"), label, values);
        match self {
            Self::Users => chart
                .with_hover_points()
                .with_area_palette(vec![0x3b82_f64d])
                .with_smoothing()
                .area(&[current], false),
            Self::Sessions => chart
                .with_hover_points()
                .with_area_palette(vec![0x1d4e_d84d])
                .area(&[current], false),
            Self::Comparison => {
                let prior = ChartSeries::new(
                    format!("{id}-prior"),
                    "2024",
                    months.iter().map(|m| m.last_year).collect(),
                );
                chart
                    .with_hover_points()
                    .with_area_palette(vec![0x93c5_fd73, 0x3b82_f673])
                    .with_smoothing()
                    .with_full_width_area()
                    .with_line_frame(26. / 240., 238. / 240., 1. / 240.)
                    .expect("Use the value frame above the month labels")
                    .area(&[prior, current], false)
            }
            _ => {
                let chart = chart
                    .with_line_range(0., max)
                    .expect("Monthly line values have a positive maximum");
                let (chart, ink, shape) = match self {
                    Self::Conversion => {
                        (chart.with_hover_points(), 0x1d4e_d8ff, LineShape::Straight)
                    }
                    Self::Subscriptions => {
                        (chart.with_hover_points(), 0x3b82_f6ff, LineShape::Stepped)
                    }
                    Self::Deploys => (
                        chart.with_smoothing().with_dots(),
                        0x1e40_afff,
                        LineShape::Straight,
                    ),
                    _ => (
                        chart.with_smoothing().with_hover_points(),
                        0x3b82_f6ff,
                        LineShape::Straight,
                    ),
                };
                let chart = if matches!(self, Self::Deploys | Self::Subscriptions) {
                    chart
                        .with_line_frame(26. / 240., 238. / 240., 2. / 240.)
                        .expect("The monthly plot has room for its stroke")
                } else {
                    chart
                };
                chart.with_line_palette(vec![ink]).line(&[current], shape)
            }
        }
        .expect("All monthly series use the same dates")
    }
    pub(super) fn render(self, months: &[Observation; 12]) -> Html {
        let (key, title, _) = self.labels();
        let id = format!("chart-{key}");
        let mut sample = self.plot(&id, months);
        let drawing = take_plot(&mut sample, "240");
        let mut readings = std::mem::take(&mut sample.children);
        for m in months {
            for series in ["series", "prior"] {
                if series == "prior" && self != Self::Comparison {
                    continue;
                }
                let tooltip = format!("{id}-{series}-{}-tooltip", m.month.to_ascii_lowercase());
                let tip = self.tip(m);
                readings.push(foundation_ui_runtime::html! {<Text id={tooltip}>{tip}</Text>});
            }
        }
        let aligned = matches!(self, Self::Subscriptions | Self::Deploys | Self::Comparison);
        let field = if aligned {
            point_field(&id, drawing, months)
        } else {
            field(&id, drawing, months, self == Self::Recurring)
        };
        let note_class = if aligned {
            "chart-card-note visitor-note"
        } else {
            "chart-card-note"
        };
        let title_class = if aligned {
            "month-title month-line-title"
        } else {
            "month-title"
        };
        let legend = (self == Self::Comparison).then(|| years(&id));
        let period = if self == Self::Deploys {
            "Per month, 2025"
        } else {
            "2025"
        };
        let (finding, rising) = self.trend(months);
        let (icon, class) = if rising {
            (
                "/explorer-media/trending-up.svg",
                "decorative-icon icon-tint month-rise",
            )
        } else {
            (
                "/explorer-media/trending-down.svg",
                "decorative-icon icon-tint visitor-danger",
            )
        };
        let note = self.note(months);
        let body = foundation_ui_runtime::html! {<Stack>
        <Stack axis="horizontal" width="100%" height="48">
        <Stack class={title_class}>
        <Text id={format!("{id}-heading")} class="chart-card-title">{title.to_owned()}</Text>
        <Text id={format!("{id}-period")} class="chart-card-note">{period.to_owned()}</Text>
        </Stack>{legend}
        </Stack>
        {field}
        <Stack axis="horizontal" spacing="6" align="center">
        <Text id={format!("{id}-finding")} class="chart-card-finding">{finding}</Text>
        <Image id={format!("{id}-trend")} class={class.to_owned()} source={icon.to_owned()} width="16" height="16"/>
        </Stack>
        <Text id={format!("{id}-note")} class={note_class}>{note}</Text>
        <Stack class="chart-readings">{readings}</Stack>
        </Stack>};
        sample.children = body.children;
        foundation_ui_runtime::html! {<Stack id={format!("{id}-card")} class="explorer-chart-case">{sample}</Stack>}
    }
}

fn years(id: &str) -> Html {
    foundation_ui_runtime::html! {
    <Stack axis="horizontal" class="visitor-legend year-key" spacing="12">
    <Stack axis="horizontal" align="center" spacing="6">
    <Stack id={format!("{id}-series-swatch")} class="visitor-swatch visitor-desktop"/>
    <Text id={format!("{id}-series-label")} class="visitor-key">"2025"</Text>
    </Stack>
    <Stack axis="horizontal" align="center" spacing="6">
    <Stack id={format!("{id}-prior-swatch")} class="visitor-swatch month-prior"/>
    <Text id={format!("{id}-prior-label")} class="visitor-key">"2024"</Text>
    </Stack>
    </Stack>}
}

fn field(id: &str, drawing: Html, months: &[Observation; 12], money_axis: bool) -> Html {
    let ticks = months.iter().enumerate().map(|(i,m)| {
        let name = (!money_axis || matches!(i,0|4|7|11)).then(|| {
            let month = m.month.clone();
            foundation_ui_runtime::html! {
                <Text id={format!("{id}-tick-{i}")} class="solid-category solid-center">{month}</Text>
            }
        });
        foundation_ui_runtime::html! {<Stack class="solid-column">{name}</Stack>}
    }).collect::<Vec<_>>();
    let axis =
        money_axis.then(|| {
            let labels = (0..=4).rev().map(|i| {
            let label = if i==0 { "$0".to_owned() } else { format!("${}K",14*i) };
            let class = if i==0 { "solid-category" } else { "month-unit" };
            foundation_ui_runtime::html! {
                <Text id={format!("{id}-amount-{i}")} class={class.to_owned()}>{label}</Text>
            }
        }).collect::<Vec<_>>();
            foundation_ui_runtime::html! {
                <Stack width="32" height="240"><Stack class="month-top"/>{labels}</Stack>
            }
        });
    let rules = (0..4)
        .map(|_| {
            foundation_ui_runtime::html! {
                <Stack class="month-grid-row"><Stack class="month-grid"/></Stack>
            }
        })
        .collect::<Vec<_>>();
    foundation_ui_runtime::html! {
        <Stack width="100%" axis="horizontal" height="264">
            {axis}
            <Stack class="solid-column">
                <Stack width="100%" height="240">
                    <Stack class="solid-overlay"><Stack class="month-plot-top"/>{rules}<Stack class="month-grid"/></Stack>
                    {drawing}
                </Stack>
                <Stack class="visitor-axis" axis="horizontal">{ticks}</Stack>
            </Stack>
        </Stack>
    }
}

fn point_field(id: &str, drawing: Html, months: &[Observation; 12]) -> Html {
    let ticks = months
        .iter()
        .enumerate()
        .map(|(i, observation)| {
            let month = observation.month.clone();
            let tick = format!("{id}-tick-{i}");
            match i {
                0 => foundation_ui_runtime::html! {
                    <Stack class="month-edge" align="start">
                        <Text id={tick} class="month-edge-label">{month}</Text>
                    </Stack>
                },
                11 => foundation_ui_runtime::html! {
                    <Stack class="month-edge" align="end">
                        <Text id={tick} class="month-edge-label solid-end">{month}</Text>
                    </Stack>
                },
                _ => foundation_ui_runtime::html! {
                    <Stack class="solid-column">
                        <Text id={tick} class="solid-category solid-center">{month}</Text>
                    </Stack>
                },
            }
        })
        .collect::<Vec<_>>();
    foundation_ui_runtime::html! {
        <Stack width="100%" class="month-line-field">
            {drawing}
            <Stack class="visitor-axis" axis="horizontal">{ticks}</Stack>
        </Stack>
    }
}
