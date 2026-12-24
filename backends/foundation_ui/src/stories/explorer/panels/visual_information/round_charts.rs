//! Keep the Kit sector order in the drawing, legend and text equivalent.
use super::{chart_card::take_plot, Html, PieChart, PieSlice};

#[derive(serde::Deserialize)]
struct Category {
    #[serde(alias = "source", alias = "browser", alias = "plan", alias = "region")]
    name: String,
    #[serde(
        alias = "visitors",
        alias = "share",
        alias = "accounts",
        alias = "revenue"
    )]
    value: f64,
}

pub(super) fn cards() -> Vec<Html> {
    let traffic=include_str!("../../../../../../../.workbenches/foundation_ui_platforms/checks/desktop-chart-review/fixtures/traffic-sources.json");
    let browsers=include_str!("../../../../../../../.workbenches/foundation_ui_platforms/checks/desktop-chart-review/fixtures/browsers.json");
    let plans=include_str!("../../../../../../../.workbenches/foundation_ui_platforms/checks/desktop-chart-review/fixtures/plans.json");
    let regions=include_str!("../../../../../../../.workbenches/foundation_ui_platforms/checks/desktop-chart-review/fixtures/regions.json");
    vec![
        round(
            "pie",
            "Traffic Sources",
            "Visitors",
            traffic,
            "Organic Search brings 42% of traffic",
            "16K visitors across five channels",
        ),
        round(
            "pie-donut",
            "Browser Share",
            "Share",
            browsers,
            "Chrome leads by 44 points",
            "Share of sessions by browser family",
        ),
        round(
            "pie-pad-angle",
            "Plan Mix",
            "Accounts",
            plans,
            "31% of accounts are on a paid plan",
            "9.3K accounts in total",
        ),
        round(
            "pie-label",
            "Revenue by Region",
            "Revenue",
            regions,
            "$225K of $334K comes from the two largest regions",
            "Recognized revenue, in US dollars",
        ),
    ]
}

fn chart(key: &str, id: &str, title: &'static str) -> PieChart {
    let pie = PieChart::new(id.to_owned(), title).with_sector_colors(vec![
        0x2563_ebff,
        0x2563_ebdb,
        0x2563_ebb8,
        0x2563_eb94,
        0x2563_eb70,
    ]);
    match key {
        "pie-donut" => pie.with_inner_radius(58. / 90.),
        "pie-pad-angle" => pie
            .with_inner_radius(56. / 90.)
            .and_then(|p| p.with_pad_angle(0.04)),
        "pie-label" => pie
            .with_inner_radius(48. / 76.)
            .and_then(|p| p.with_outside_labels(76. / 200.)),
        _ => Some(pie),
    }
    .expect("Valid ring dimensions")
}

pub(super) fn legend_item(id: &str, index: usize, label: &str, label_class: &str) -> Html {
    foundation_ui_runtime::html! {
    <Stack axis="horizontal" align="center" spacing="6" class="round-item">
    <Stack id={format!("{id}-{index}-swatch")} class={format!("visitor-swatch round-ink-{index}")}/>
    <Text id={format!("{id}-{index}-label")} class={label_class.to_owned()}>{label.to_owned()}</Text>
    </Stack>}
}

fn round(
    key: &str,
    title: &'static str,
    quantity: &str,
    json: &str,
    finding: &str,
    note: &str,
) -> Html {
    let id = format!("chart-{key}");
    let rows: Vec<Category> = serde_json::from_str(json).expect("Read chart data");
    let total = rows.iter().map(|r| r.value).sum::<f64>();
    let sectors = rows
        .iter()
        .enumerate()
        .map(|(i, r)| PieSlice::new(format!("{id}-{i}"), r.name.clone(), r.value))
        .collect::<Vec<_>>();
    let mut sample = chart(key, &id, title)
        .render(&sectors)
        .expect("Positive shares");
    let plot = take_plot(&mut sample, "200");
    let regional = key == "pie-label";
    let period = if regional { "Q2 2025" } else { "June 2025" };
    let mut readings = std::mem::take(&mut sample.children);
    let mut labels = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        let value = row.value;
        let unit = if regional {
            row.name.as_str()
        } else {
            quantity
        };
        let description = format!("{unit} {value} ({:.1}%)", 100. * value / total);
        let tip = foundation_ui_runtime::html! {<Text id={format!("{id}-{index}-tooltip")}>{description}</Text>};
        readings.push(tip);
        let label = if regional {
            let position = if index == 0 {
                "round-slot round-edge-0".to_owned()
            } else {
                format!("round-slot round-edge-{index} round-end")
            };
            let gap = foundation_ui_runtime::html! {<Stack class="round-label-space"/>};
            let name = foundation_ui_runtime::html! {<Text id={format!("{id}-{index}-label")} class={format!("round-name draw-with-{id}-plot draw-late")}>{row.name.clone()}</Text>};
            let contents = if index == 0 {
                vec![gap, name]
            } else {
                vec![name, gap]
            };
            foundation_ui_runtime::html! {<Stack axis="horizontal" class={position}>{contents}</Stack>}
        } else {
            legend_item(&id, index, &row.name, "round-key")
        };
        labels.push(label);
    }
    let legend = (!regional).then(|| {
        let items = std::mem::take(&mut labels);
        foundation_ui_runtime::html! {<Stack axis="horizontal" class="round-legend">{items}</Stack>}
    });
    let center=(key=="pie-donut").then(||{
    let leader=&rows[0];
    foundation_ui_runtime::html!{<Stack class="round-center">
    <Text id={format!("{id}-center-value")} class="round-percent">{format!("{:.0}%",leader.value)}</Text>
    <Text id={format!("{id}-center-name")} class="round-key">{leader.name.clone()}</Text>
    </Stack>}
 });
    let body = foundation_ui_runtime::html! {<Stack>
    <Text id={format!("{id}-heading")} class="chart-card-title chart-card-center">{title.to_owned()}</Text>
    <Text id={format!("{id}-period")} class="chart-card-note chart-card-center">{period.to_owned()}</Text>
    <Stack class="round-field">
    {legend}
    <Stack class="round-label-plane"><Stack class="round-plot">{plot}{center}</Stack>{labels}</Stack>
    </Stack>
    <Text id={format!("{id}-finding")} class="chart-card-finding chart-card-center">{finding.to_owned()}</Text>
    <Text id={format!("{id}-note")} class="chart-card-note chart-card-center">{note.to_owned()}</Text>
    <Stack class="chart-readings">{readings}</Stack>
    </Stack>};
    sample.children = body.children;
    foundation_ui_runtime::html! {<Stack id={format!("{id}-card")} class="explorer-chart-case">{sample}</Stack>}
}
