//! Show solid and shaded bar examples in their original category order.
use super::{
    chart_card::take_plot, round_charts::legend_item, BarChart, BarFill, BarOrigin, BarValue, Html,
};

#[derive(serde::Deserialize)]
struct Category {
    #[serde(alias = "region", alias = "product", alias = "page")]
    name: String,
    #[serde(alias = "revenue", alias = "sales", alias = "views")]
    amount: u32,
}
#[derive(serde::Deserialize)]
struct MonthlyMetrics {
    month: String,
    orders: u32,
    refunds: u32,
    downloads: u32,
    sessions: u32,
}

struct Series {
    key: &'static str,
    title: &'static str,
    quantity: &'static str,
    period: &'static str,
    origin: BarOrigin,
    shades: Vec<u32>,
    limit: u32,
    rows: Vec<Category>,
    finding: String,
    note: &'static str,
}

pub(super) fn regions() -> Html {
    let source=include_str!("../../../../../../../.workbenches/foundation_ui_platforms/checks/desktop-chart-review/fixtures/regions.json");
    let rows: Vec<Category> = serde_json::from_str(source).expect("Read regional revenue");
    let finding = format!(
        "{} ahead of {} by ${}",
        rows[0].name,
        rows[1].name,
        compact(rows[0].amount - rows[1].amount)
    );
    Series {
        key: "bar-regions",
        title: "Revenue by Region",
        quantity: "Revenue",
        period: "Q2 2025",
        origin: BarOrigin::Bottom,
        shades: vec![
            0x2563_ebff,
            0x2563_ebdb,
            0x2563_ebb8,
            0x2563_eb94,
            0x2563_eb70,
        ],
        limit: 200_000,
        rows,
        finding,
        note: "One shade per region",
    }
    .render()
}
fn months(read: fn(&MonthlyMetrics) -> u32) -> Vec<Category> {
    let source=include_str!("../../../../../../../.workbenches/foundation_ui_platforms/checks/desktop-chart-review/fixtures/monthly-metrics.json");
    let months: Vec<MonthlyMetrics> =
        serde_json::from_str(source).expect("Read the monthly metrics");
    months
        .into_iter()
        .map(|m| Category {
            amount: read(&m),
            name: m.month,
        })
        .collect()
}
fn trend(rows: &[Category]) -> String {
    let [.., previous, current] = rows else {
        unreachable!("The 2025 fixture has twelve months")
    };
    let change = (f64::from(current.amount) / f64::from(previous.amount) - 1.) * 100.;
    let direction = if change < 0. { "down" } else { "up" };
    format!("Trending {direction} by {:.1}% this month", change.abs())
}
pub(super) fn monthly(refunds: bool) -> Html {
    let rows = months(if refunds { |m| m.refunds } else { |m| m.orders });
    let finding = trend(&rows);
    let (key, title, origin, color, limit, note) = if refunds {
        (
            "bar-top",
            "Refunds",
            BarOrigin::Top,
            0x2563_ebff,
            80,
            "Top aligned: bars hang from the axis",
        )
    } else {
        (
            "bar-bottom",
            "Orders",
            BarOrigin::Bottom,
            0x3b82_f6ff,
            4000,
            "Bottom aligned: bars grow up from the axis",
        )
    };
    Series {
        key,
        title,
        quantity: title,
        period: "2025",
        origin,
        shades: vec![color],
        limit,
        rows,
        finding,
        note,
    }
    .render()
}
pub(super) fn products() -> Html {
    products_series().render()
}
fn products_series() -> Series {
    let source=include_str!("../../../../../../../.workbenches/foundation_ui_platforms/checks/desktop-chart-review/fixtures/products.json");
    let rows: Vec<Category> = serde_json::from_str(source).expect("Read product sales");
    let finding = format!(
        "{} outsells the next product by {}",
        rows[0].name,
        compact(rows[0].amount - rows[1].amount)
    );
    Series {
        key: "bar-left",
        title: "Top Products",
        quantity: "Units",
        period: "Units sold, Q2 2025",
        origin: BarOrigin::Left,
        shades: vec![0x3b82_f6ff],
        limit: 4000,
        rows,
        finding,
        note: "Left aligned: labels beside horizontal bars",
    }
}
pub(super) fn pages() -> Html {
    pages_series().render()
}
fn pages_series() -> Series {
    let source=include_str!("../../../../../../../.workbenches/foundation_ui_platforms/checks/desktop-chart-review/fixtures/pages.json");
    let rows: Vec<Category> = serde_json::from_str(source).expect("Read page views");
    let finding = format!("{} is the most visited page", rows[0].name);
    Series {
        key: "bar-right",
        title: "Page Views",
        quantity: "Views",
        period: "June 2025",
        origin: BarOrigin::Right,
        shades: vec![0x1d4e_d8ff],
        limit: 20_000,
        rows,
        finding,
        note: "Right aligned: bars grow leftward",
    }
}
pub(super) fn compact(value: u32) -> String {
    let thousands = f64::from(value) / 1000.;
    match value {
        10_000.. => format!("{thousands:.0}K"),
        1000.. => format!("{thousands:.1}K"),
        _ => value.to_string(),
    }
}

impl Series {
    fn render(self) -> Html {
        let id = format!("chart-{}", self.key);
        let regional = self.shades.len() > 1;
        let values = self
            .rows
            .iter()
            .enumerate()
            .map(|(i, row)| {
                BarValue::new(format!("{id}-{i}"), row.name.clone(), i64::from(row.amount))
            })
            .collect::<Vec<_>>();
        let mut chart = BarChart::new(id.clone(), format!("{id}-summary"), self.title)
            .with_bar_palette(self.shades.clone())
            .with_axis_maximum(i64::from(self.limit))
            .with_style(self.origin, BarFill::Solid, false);
        let height = if matches!(self.origin, BarOrigin::Left | BarOrigin::Right) {
            "240"
        } else {
            "210"
        };
        if regional {
            chart = chart.with_round_tips(6. / 210., 6. / 385.);
        }
        let mut sample = chart.render(&values);
        let drawing = take_plot(&mut sample, height);
        let mut readings = std::mem::take(&mut sample.children);
        for (i, row) in self.rows.iter().enumerate() {
            let tip = format!("{}\n{} {}", row.name, self.quantity, row.amount);
            readings.push(
                foundation_ui_runtime::html! {<Text id={format!("{id}-{i}-tooltip")}>{tip}</Text>},
            );
        }
        let field = self.field(&id, drawing, height);
        let title = self.title.to_owned();
        let period = self.period.to_owned();
        let legend = regional.then(|| {
            let items = self.rows.iter().enumerate()
                .map(|(index,row)|legend_item(&id,index,&row.name,"round-key regional-key"))
                .collect::<Vec<_>>();
            foundation_ui_runtime::html! {<Stack axis="horizontal" class="solid-legend">{items}</Stack>}
        });
        let finding = self.finding;
        let note = self.note.to_owned();
        let (frame, header, caption) = if regional {
            (
                "explorer-chart-case chart-point-frame",
                "regional-header",
                "chart-card-finding chart-point-note",
            )
        } else {
            ("explorer-chart-case", "solid-header", "chart-card-finding")
        };
        let body = foundation_ui_runtime::html! {<Stack>
            <Stack axis="horizontal" width="100%" class={header.to_owned()}>
            <Stack>
            <Text id={format!("{id}-heading")} class="chart-card-title">{title}</Text>
            <Text id={format!("{id}-period")} class="chart-card-note">{period}</Text>
            </Stack>
            {legend}
            </Stack>
            <Stack class="solid-field">{field}</Stack>
            <Text id={format!("{id}-finding")} class={caption.to_owned()}>{finding}</Text>
            <Text id={format!("{id}-note")} class="chart-card-note">{note}</Text>
            <Stack class="chart-readings">{readings}</Stack>
        </Stack>};
        sample.children = body.children;
        let sample = super::sample_actions::with_class(sample, "chart-body");
        foundation_ui_runtime::html! {<Stack id={format!("{id}-card")} class={frame.to_owned()}>{sample}</Stack>}
    }

    fn field(&self, id: &str, drawing: Html, height: &str) -> Html {
        let height = height.to_owned();
        let regional = self.shades.len() > 1;
        let horizontal = matches!(self.origin, BarOrigin::Left | BarOrigin::Right);
        let mut categories = Vec::new();
        let mut labels = Vec::new();
        for (index, row) in self.rows.iter().enumerate() {
            let key = format!("{id}-{index}");
            let category = row.name.clone();
            let category_class = match self.origin {
                BarOrigin::Left => "solid-category solid-end",
                BarOrigin::Right => "solid-category",
                _ => "solid-category solid-center",
            };
            let category = foundation_ui_runtime::html! {<Text id={format!("{key}-category")} class={category_class}>{category}</Text>};
            categories.push(
                if self.key == "bar-gradient-bottom" && !matches!(index, 0 | 4 | 7 | 11) {
                    foundation_ui_runtime::html! {<Stack class="solid-column"/>}
                } else if horizontal {
                    foundation_ui_runtime::html! {<Stack class="solid-row">{category}</Stack>}
                } else {
                    foundation_ui_runtime::html! {<Stack class="solid-column">{category}</Stack>}
                },
            );
            let price = if regional { "$" } else { "" };
            let text = format!("{price}{}", compact(row.amount));
            let label = foundation_ui_runtime::html! {<Text id={format!("{key}-value")} class={format!("solid-value draw-with-{id}-plot")}>{text}</Text>};
            let extent = format!(
                "{:.4}%",
                100. * f64::from(row.amount) / f64::from(self.limit)
            );
            labels.push(match self.origin{
                BarOrigin::Left=>foundation_ui_runtime::html!{<Stack axis="horizontal" class="solid-lane" align="center"><Stack width={extent}/>{label}</Stack>},
                BarOrigin::Right=>foundation_ui_runtime::html!{<Stack axis="horizontal" class="solid-row solid-trailing" align="center">{label}<Stack width={extent}/></Stack>},
                BarOrigin::Top=>foundation_ui_runtime::html!{<Stack class="solid-column" align="center"><Stack height={extent}/>{label}</Stack>},
                BarOrigin::Bottom=>foundation_ui_runtime::html!{<Stack class="solid-column solid-trailing" align="center">{label}<Stack height={extent}/></Stack>},
            });
        }
        if horizontal {
            let axis =
                foundation_ui_runtime::html! {<Stack class="solid-names">{categories}</Stack>};
            let body = foundation_ui_runtime::html! {<Stack class="solid-canvas"><Stack class="solid-overlay">{labels}</Stack>{drawing}</Stack>};
            let children = if matches!(self.origin, BarOrigin::Left) {
                vec![axis, body]
            } else {
                vec![body, axis]
            };
            return foundation_ui_runtime::html! {<Stack height={height} width="100%" axis="horizontal">{children}</Stack>};
        }
        let axis = foundation_ui_runtime::html! {<Stack width="100%" axis="horizontal">{categories}</Stack>};
        let plot = foundation_ui_runtime::html! {<Stack width="100%" height={height}><Stack axis="horizontal" class="solid-overlay">{labels}</Stack>{drawing}</Stack>};
        let parts = if matches!(self.origin, BarOrigin::Top) {
            vec![axis, plot]
        } else {
            vec![plot, axis]
        };
        foundation_ui_runtime::html! {<Stack width="100%">{parts}</Stack>}
    }
}

pub(super) fn shaded_products() -> Html {
    let mut series = products_series();
    let total = series.rows.iter().map(|row| row.amount).sum();
    series.key = "bar-gradient-right";
    series.origin = BarOrigin::Right;
    series.shades = vec![0x1d4e_d8ff];
    series.finding = format!("{} units across the catalogue", compact(total));
    series.note = "The same shading on right-aligned bars";
    series.render()
}

pub(super) fn shaded_pages() -> Html {
    let mut series = pages_series();
    let total = series.rows.iter().map(|row| row.amount).sum();
    series.key = "bar-gradient-left";
    series.origin = BarOrigin::Left;
    series.shades = vec![0x3b82_f6ff];
    series.finding = format!("{} views across the top five pages", compact(total));
    series.note = "Horizontal bars shade top to bottom";
    series.render()
}
pub(super) fn downloads() -> Html {
    let rows = months(|m| m.downloads);
    Series {
        key: "bar-gradient-bottom",
        title: "Downloads",
        quantity: "Downloads",
        period: "2025",
        origin: BarOrigin::Bottom,
        shades: vec![0x3b82_f6ff],
        limit: 4000,
        finding: trend(&rows),
        rows,
        note: "Shaded across the width, not along the length",
    }
    .render()
}
pub(super) fn refunds() -> Html {
    let rows = months(|m| m.refunds);
    Series {
        key: "bar-gradient-top",
        title: "Refunds",
        quantity: "Refunds",
        period: "2025",
        origin: BarOrigin::Top,
        shades: vec![0x1d4e_d8ff],
        limit: 80,
        finding: trend(&rows),
        rows,
        note: "The shading stays with the bar as it hangs",
    }
    .render()
}
pub(super) fn sessions() -> Html {
    let rows = months(|m| m.sessions);
    Series {
        key: "bar-gradient-per-bar",
        title: "Sessions",
        quantity: "Sessions",
        period: "2025",
        origin: BarOrigin::Bottom,
        shades: vec![0x2563_ebff],
        limit: 80_000,
        finding: trend(&rows),
        rows,
        note: "Fully rounded bars keep their shading",
    }
    .render()
}
pub(super) fn orders() -> Html {
    let rows = months(|m| m.orders);
    Series {
        key: "bar-gradient-diagonal",
        title: "Orders",
        quantity: "Orders",
        period: "2025",
        origin: BarOrigin::Bottom,
        shades: vec![0x93c5_fdff],
        limit: 4000,
        finding: trend(&rows),
        rows,
        note: "One diagonal gradient across all bars",
    }
    .render()
}
