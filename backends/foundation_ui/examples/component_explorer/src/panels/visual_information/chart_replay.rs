//! Keep Replay separate from the scrolling gallery and the editable visits preview.
pub(super) mod cash;
use super::{
    chart_card, sample_actions, BarChart, BarFill, BarOrigin, BarValue, CartesianChart,
    ChartCategory, ChartSeries, Ctx, Html, Visuals,
};

pub(crate) fn chart_toolbar<const SERVER: bool>(ctx: &Ctx) -> Html {
    let label = foundation_i18n::text!(ctx, "Replay");
    let face = foundation_ui_runtime::html! {
        <Stack axis="horizontal" spacing="4" align="center">
            <Image id="chart-replay-icon" class="decorative-icon icon-tint chart-action-ink" source="/explorer-media/rotate-cw.svg" width="14" height="14"/>
            <Text id="chart-replay-label" class="chart-action-ink">{label.clone()}</Text>
        </Stack>
    };
    let button = sample_actions::button::<SERVER, Visuals>("Chart", "replay", label)
        .with_utility_classes("center-face chart-action")
        .render_with_content(face, true);
    foundation_ui_runtime::html! {<Stack axis="horizontal" id="chart-toolbar" class="chart-toolbar">{button}</Stack>}
}

// Each drawing restarts when its generation changes. The custom stack stays fully drawn.
pub(super) fn animate(tree: &mut Html, generation: u64) {
    if tree
        .attributes
        .iter()
        .any(|(k, _)| k.name() == Some("drawing"))
    {
        let id = tree
            .attributes
            .iter()
            .find(|(k, _)| k.name() == Some("id"))
            .map_or("", |(_, v)| v.as_ref());
        let kind = match id.trim_start_matches("chart-").trim_end_matches("-plot") {
            "stacked" => {
                super::sample_actions::add_classes(tree, "session-grid");
                return;
            }
            id if id.starts_with("pie") => "sweep",
            id if id.starts_with("radar") => "radial",
            "bar"
            | "bar-regions"
            | "bar-negative"
            | "bar-rounded"
            | "bar-bottom"
            | "bar-gradient-bottom"
            | "bar-gradient-per-bar"
            | "bar-gradient-diagonal" => "bottom",
            "bar-top" | "bar-gradient-top" => "top",
            "bar-left" | "bar-gradient-left" => "left",
            "bar-right" | "bar-gradient-right" => "right",
            _ => "reveal",
        };
        let guide = match id {
            "chart-bar-negative-plot" => " column-guide series-guide mark-color-value",
            "chart-flows-plot" | "chart-flows-2024-plot" => " flow-guide",
            "chart-area-plot" | "chart-area-linear-plot" => {
                " shared-x-guide series-guide point-guides month-line-grid area-outline"
            }
            "chart-area-gradient-plot" => {
                " shared-x-guide series-guide area-fade month-line-grid area-outline"
            }
            "chart-area-stacked-plot" | "chart-area-in-progress-plot" => {
                " shared-x-guide area-fade visitor-grid"
            }
            "chart-line-plot" | "chart-line-linear-plot" | "chart-line-step-after-plot" => {
                " shared-x-guide series-guide point-guides month-line-grid"
            }
            "chart-line-dots-plot" => {
                " shared-x-guide series-guide point-guides month-line-grid deploy-dots"
            }
            name if name.starts_with("chart-candles") => " shared-x-guide",
            "chart-bar-regions-plot" | "chart-bar-top-plot" | "chart-bar-bottom-plot" => {
                " column-guide"
            }
            "chart-bar-left-plot" | "chart-bar-right-plot" => " row-guide",
            "chart-bar-plot" => " revenue-bars column-guide",
            "chart-bar-rounded-plot" => " signup-bars column-guide",
            "chart-bar-gradient-top-plot" | "chart-bar-gradient-bottom-plot" => {
                " shade-across column-guide"
            }
            "chart-bar-gradient-left-plot" | "chart-bar-gradient-right-plot" => {
                " shade-down row-guide"
            }
            "chart-bar-gradient-per-bar-plot" => " shade-round column-guide",
            "chart-bar-gradient-diagonal-plot" => " shade-diagonal column-guide",
            _ if kind == "radial" => " spoke-guide",
            _ => "",
        };
        let grid = match id {
            "chart-bar-negative-plot" => " bar-grid cash-axis-grid",
            "chart-bar-regions-plot"
            | "chart-bar-bottom-plot"
            | "chart-bar-gradient-bottom-plot"
            | "chart-bar-gradient-diagonal-plot"
            | "chart-bar-gradient-per-bar-plot" => " bar-grid",
            "chart-bar-top-plot" | "chart-bar-gradient-top-plot" => " bar-grid start-axis-grid",
            "chart-bar-left-plot" | "chart-bar-gradient-left-plot" => {
                " bar-grid vertical-grid start-axis-grid"
            }
            "chart-bar-right-plot" | "chart-bar-gradient-right-plot" => " bar-grid vertical-grid",
            name if name.starts_with("chart-candles") => " session-grid",
            _ => "",
        };
        let animation = format!("draw-{kind} draw-cycle-{generation}{guide}{grid}");
        super::sample_actions::add_classes(tree, &animation);
    }
    if let Some((_, classes)) = tree
        .attributes
        .iter_mut()
        .find(|(key, _)| key.name() == Some("class"))
    {
        if classes
            .as_ref()
            .split_ascii_whitespace()
            .any(|class| class.starts_with("draw-with-"))
        {
            *classes = format!("{} draw-cycle-{generation}", classes.as_ref()).into();
        }
    }
    for child in &mut tree.children {
        animate(child, generation);
    }
}

pub(super) fn monthly(key: &str) -> Html {
    let revenue = [
        38400, 40100, 43600, 46000, 47200, 47200, 45700, 47900, 52200, 54800, 57700, 61500,
    ];
    let expenses = [
        29400, 35700, 35300, 41900, 41700, 48100, 36700, 48500, 44900, 42400, 43800, 45500,
    ];
    let signups = [437, 384, 409, 456, 493, 394, 438, 411, 462, 439, 524, 443];
    let title = match key {
        "bar" => "Monthly Revenue",
        "bar-rounded" => "Signups",
        "bar-negative" => "Net Cash Flow",
        _ => unreachable!("The three monthly cards have a registered series"),
    };
    let id = format!("chart-{key}");
    let mut cash = cash::CashFlow::default();
    let mut tooltips = Vec::new();
    let months = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let values = months
        .into_iter()
        .enumerate()
        .map(|(i, month)| {
            let amount = match key {
                "bar-rounded" => signups[i],
                "bar-negative" => revenue[i] - expenses[i],
                _ => revenue[i],
            };
            let caption = if key == "bar-negative" {
                format!("{month} {}", money(amount))
            } else {
                month.to_owned()
            };
            let name = format!("{id}-{}", month.to_ascii_lowercase());
            let reading = match key {
                "bar" => format!("{month}\nRevenue {amount}"),
                "bar-rounded" => format!("{month}\nSignups {amount}"),
                "bar-negative" => {
                    let absolute = u32::try_from(amount.unsigned_abs())
                        .expect("Monthly net fits a 32-bit amount");
                    let magnitude = super::solid_bars::compact(absolute);
                    let sign = if amount < 0 { "-" } else { "" };
                    let text = format!("{sign}${magnitude}");
                    cash.column(&name, month, amount, &text);
                    format!("{month} 2025\nNet {text}")
                }
                _ => unreachable!("Known monthly series"),
            };
            let tooltip = foundation_ui_runtime::html! {
                <Text id={format!("{name}-tooltip")}>{reading}</Text>
            };
            tooltips.push(tooltip);
            BarValue::new(name, caption, amount)
        })
        .collect::<Vec<_>>();
    let chart = BarChart::new(id.clone(), format!("{id}-summary"), title).with_style(
        BarOrigin::Bottom,
        BarFill::Solid,
        key == "bar-rounded",
    );
    let chart = if key == "bar-negative" {
        cash.apply(chart)
    } else if key == "bar" {
        chart
            .with_bar_palette(vec![0x3b82_f6ff])
            .with_axis_maximum(100_000)
    } else {
        chart
            .with_bar_palette(vec![0x3b82_f6ff])
            .with_axis_maximum(800)
    };
    let mut sample = chart.render(&values);
    sample.children.extend(tooltips);
    if key != "bar-negative" {
        return chart_card::labelled_bars(
            key,
            title,
            sample,
            months,
            (key == "bar-rounded").then_some(&signups),
        );
    }
    let net = revenue
        .into_iter()
        .zip(expenses)
        .map(|(income, cost)| income - cost)
        .sum::<i64>();
    let caption = format!("${}K", (net + 500) / 1000);
    let finding = format!("{caption} net for the year");
    sample
        .children
        .push(foundation_ui_runtime::html! {<Text id="chart-yearly-net">{caption}</Text>});
    chart_card(key, sample, Some((&finding, cash)))
}

fn money(value: i64) -> String {
    let sign = if value < 0 { "-" } else { "" };
    format!("{sign}${}", value.unsigned_abs())
}

pub(super) fn devices() -> Html {
    #[derive(serde::Deserialize)]
    struct Device {
        date: String,
        desktop: u32,
        mobile: u32,
        tablet: u32,
        watch: u32,
    }
    let days:Vec<Device>=serde_json::from_slice(include_bytes!("../../../../../../../.workbenches/foundation_ui_platforms/checks/desktop-chart-review/fixtures/daily-devices.json").as_slice()).expect("Read the daily device counts");
    let week = &days[..8];
    let dates = week
        .iter()
        .map(|day| ChartCategory::new(day.date.replace(' ', "-"), day.date.clone()))
        .collect();
    let series = ["Desktop", "Mobile", "Tablet", "Watch"].map(|name| {
        let data = week
            .iter()
            .map(|day| {
                f64::from(match name {
                    "Desktop" => day.desktop,
                    "Mobile" => day.mobile,
                    "Tablet" => day.tablet,
                    _ => day.watch,
                })
            })
            .collect();
        ChartSeries::new(
            format!("chart-stacked-{}", name.to_ascii_lowercase()),
            name,
            data,
        )
    });
    let mut sample = CartesianChart::new("chart-stacked", "Visitors by Device", dates)
        .with_stack_palette(vec![0x1d4e_d8ff, 0x2563_ebff, 0x3b82_f6ff, 0x93c5_fdff])
        .stacked_bars(&series)
        .expect("Draw all four device types");
    let mut ticks = Vec::new();
    let mut visitors = 0;
    for (index, day) in week.iter().enumerate() {
        let Device {
            date,
            desktop,
            mobile,
            tablet,
            watch,
        } = day;
        let total = desktop + mobile + tablet + watch;
        visitors += total;
        let reading=format!("{date}\ndesktop {desktop}\nmobile {mobile}\ntablet {tablet}\nwatch {watch}\ntotal {total}");
        let name = format!("chart-stacked-desktop-{}-tooltip", date.replace(' ', "-"));
        sample
            .children
            .push(foundation_ui_runtime::html! {<Text id={name}>{reading}</Text>});
        ticks.push(foundation_ui_runtime::html!{
        <Stack class="solid-column"><Text class="solid-category solid-center" id={format!("chart-stacked-tick-{index}")}>{day.date.clone()}</Text></Stack>});
    }
    let headline = format!("{:.1}K visitors in eight days", f64::from(visitors) / 1000.);
    super::chart_card::device_card(sample, ticks, headline)
}
