//! Keep a fixed reading order and a common drawing area across the gallery.
use super::Html;
use crate::components::charts::{ChartCard, ChartCardHeaderLayout};

struct Caption<'a> {
    title: &'a str,
    period: &'a str,
    finding: &'a str,
    note: &'a str,
}

fn caption<'a>(key: &str, title: &'a str, net: Option<&'a str>) -> Caption<'a> {
    let (title, period, finding, note) = match key {
        "flows" => (
            "TSLA Income Statement",
            "FY 2025",
            "$82056.0M of revenue, down 6.3% year over year",
            "How revenue flows into profit and expenses",
        ),
        "flows-2024" => (
            "TSLA Income Statement",
            "FY 2024",
            "$87604.0M of revenue, down 3.5% year over year",
            "How revenue flows into profit and expenses",
        ),
        "bar" => (
            title,
            "2025",
            "Trending up by 6.6% this month",
            "$582K recognized this year",
        ),
        "bar-rounded" => (
            title,
            "2025",
            "Trending down by 15.5% this month",
            "5.3K new accounts this year; fully rounded bars",
        ),
        "bar-negative" => (
            title,
            "2025",
            net.expect("Net Cash Flow includes the annual sum"),
            "Revenue less expenses; the axis sits at zero",
        ),
        _ => unreachable!("The annual statement and monthly bar cards have captions"),
    };
    Caption {
        title,
        period,
        finding,
        note,
    }
}

pub(super) fn take_plot(sample: &mut Html, pixels: &str) -> Html {
    ChartCard::extract_plot(sample, pixels).expect("A gallery chart has a drawing")
}

pub(super) fn chart_card(
    key: &str,
    sample: Html,
    cash: Option<(&str, super::chart_replay::cash::CashFlow)>,
) -> Html {
    let title = ChartCard::summary_title(&sample)
        .expect("A summary starts with the chart title")
        .to_owned();
    let caption = caption(key, &title, cash.as_ref().map(|(finding, _)| *finding));
    let legend = cash.as_ref().map(|_| super::chart_replay::cash::legend());
    let annual = matches!(key, "flows" | "flows-2024");
    let mut card = ChartCard::new(
        format!("chart-{key}-card"),
        format!("chart-{key}-heading"),
        caption.title.to_owned(),
        format!("chart-{key}-period"),
        caption.period.to_owned(),
        format!("chart-{key}-finding"),
        caption.finding.to_owned(),
        format!("chart-{key}-note"),
        caption.note.to_owned(),
    )
    .with_card_classes("explorer-chart-case")
    .with_header_width("100%")
    .with_body_classes("chart-body")
    .with_plot_height(if cash.is_some() { "212" } else { "264" });
    if cash.is_none() {
        card = card.with_plot_classes(if annual {
            "chart-statement-plot"
        } else {
            "chart-flex-plot"
        });
    }
    if let Some(legend) = legend {
        card = card.with_legend(legend);
    }
    if annual {
        card = card
            .with_card_classes("explorer-chart-case chart-statement")
            .with_before_plot(
                foundation_ui_runtime::html! {<Stack class="chart-statement-before"/>},
            )
            .with_after_plot(foundation_ui_runtime::html! {<Stack class="chart-statement-after"/>})
            .with_before_note(
                foundation_ui_runtime::html! {<Stack class="chart-statement-separation"/>},
            )
            .with_edge_spacer_class("chart-statement-edge");
    }
    match cash {
        Some((_, field)) => card
            .render_chart_with_plot(sample, |drawing| field.field(drawing))
            .expect("A gallery chart has a drawing"),
        None => card
            .render_chart(sample)
            .expect("A gallery chart has a drawing"),
    }
}

pub(super) fn daily(
    sample: Html,
    dates: impl Iterator<Item = String>,
    trend: String,
    note: String,
) -> Html {
    let ticks = dates
        .enumerate()
        .flat_map(|(index, date)| {
            let id = format!("visitor-tick-{}", date.replace(' ', "-"));
            let gap = if index == 0 {
                "visitor-offset"
            } else {
                "visitor-gap"
            };
            [
                foundation_ui_runtime::html! {<Stack class={gap}/>},
                foundation_ui_runtime::html! {<Text id={id} class="visitor-tick">{date}</Text>},
            ]
        })
        .collect::<Vec<_>>();
    let legend = foundation_ui_runtime::html! {
        <Stack axis="horizontal" class="visitor-legend" spacing="12">
            <Stack axis="horizontal" align="center" spacing="6">
                <Stack id="visitor-swatch-series" class="visitor-swatch visitor-desktop"/>
                <Text id="visitor-label-series" class="visitor-key">"Desktop"</Text>
            </Stack>
            <Stack axis="horizontal" align="center" spacing="6">
                <Stack id="visitor-swatch-mobile" class="visitor-swatch visitor-mobile"/>
                <Text id="visitor-label-mobile" class="visitor-key">"Mobile"</Text>
            </Stack>
        </Stack>
    };
    let axis = foundation_ui_runtime::html! {
        <Stack axis="horizontal" class="visitor-axis area-ticks">{ticks}</Stack>
    };
    let trend_icon = foundation_ui_runtime::html! {
        <Image id="visitor-trend-icon" class="decorative-icon icon-tint visitor-danger" source="/explorer-media/trending-down.svg" width="16" height="16"/>
    };
    ChartCard::new(
        "chart-area-stacked-card",
        "chart-area-stacked-heading",
        "Visitors",
        "chart-area-stacked-period",
        "April – June 2025",
        "chart-area-stacked-finding",
        trend,
        "chart-area-stacked-note",
        note,
    )
    .with_card_classes("explorer-chart-case")
    .with_header_classes("visitor-header")
    .with_header_align("center")
    .with_period_classes("chart-card-note visitor-period")
    .with_note_classes("chart-card-note visitor-note")
    .with_plot_height("234")
    .with_plot_classes("visitor-plot")
    .with_legend(legend)
    .with_axis(axis)
    .with_finding_icon(trend_icon)
    .render_chart(sample)
    .expect("A gallery chart has a drawing")
}

pub(super) fn device_card(sample: Html, ticks: Vec<Html>, headline: String) -> Html {
    let legend_items = ["Desktop", "Mobile", "Tablet", "Watch"]
        .into_iter()
        .map(|label| {
            let key = label.to_lowercase();
            foundation_ui_runtime::html! {
                <Stack axis="horizontal" align="center" spacing="6" class="round-item">
                    <Stack id={format!("device-swatch-{key}")} class={format!("visitor-swatch device-{key}")}/>
                    <Text id={format!("device-label-{key}")} class="visitor-key device-key">{label.to_owned()}</Text>
                </Stack>
            }
        })
        .collect::<Vec<_>>();
    let legend = foundation_ui_runtime::html! {
        <Stack axis="horizontal" class="solid-column visitor-legend" spacing="12">{legend_items}</Stack>
    };
    let axis = foundation_ui_runtime::html! {
        <Stack class="visitor-axis" axis="horizontal">{ticks}</Stack>
    };
    ChartCard::new(
        "chart-stacked-card",
        "chart-stacked-heading",
        "Visitors by Device",
        "chart-stacked-period",
        "First week of April",
        "chart-stacked-finding",
        headline,
        "chart-stacked-note",
        "Stacked by device, a custom Plot",
    )
    .with_card_classes("explorer-chart-case")
    .with_body_classes("chart-body")
    .with_header_layout(ChartCardHeaderLayout::Stacked)
    .with_header_classes("visitor-header")
    .with_header_title_group_classes("round-item")
    .with_plot_height("220")
    .with_plot_classes("column-guide device-bands chart-flex-plot")
    .with_legend(legend)
    .with_axis(axis)
    .render_chart(sample)
    .expect("A gallery chart has a drawing")
}

/// Keep axis labels in the plot inset and away from the hover surface.
pub(super) fn labelled_bars(
    key: &str,
    title: &str,
    sample: Html,
    months: [&str; 12],
    signups: Option<&[i64; 12]>,
) -> Html {
    let caption = caption(key, title, None);
    let id = format!("chart-{key}");
    let (icon, tint) = if signups.is_some() {
        (
            "/explorer-media/trending-down.svg",
            "decorative-icon icon-tint visitor-danger",
        )
    } else {
        (
            "/explorer-media/trending-up.svg",
            "decorative-icon icon-tint month-rise",
        )
    };
    let labels = bar_labels(&id, months, signups);
    let trend_icon = foundation_ui_runtime::html! {
        <Image id={format!("{id}-trend")} class={tint} source={icon} width="16" height="16"/>
    };
    ChartCard::new(
        format!("{id}-card"),
        format!("{id}-heading"),
        title.to_owned(),
        format!("{id}-period"),
        caption.period.to_owned(),
        format!("{id}-finding"),
        caption.finding.to_owned(),
        format!("{id}-note"),
        caption.note.to_owned(),
    )
    .with_card_classes("explorer-chart-case")
    .with_header_layout(ChartCardHeaderLayout::Plain)
    .with_body_classes("chart-body")
    .with_plot_height("264")
    .with_before_finding(foundation_ui_runtime::html! {<Stack class="metric-trend"/>})
    .with_finding_icon(trend_icon)
    .with_before_note(foundation_ui_runtime::html! {<Stack class="metric-note"/>})
    .render_chart_with_plot(sample, |drawing| {
        foundation_ui_runtime::html! {
            <Stack class="solid-field metric-plot">{drawing}{labels}</Stack>
        }
    })
    .expect("A gallery chart has a drawing")
}

fn bar_labels(id: &str, months: [&str; 12], signups: Option<&[i64; 12]>) -> Html {
    let axis=signups.is_none().then(||{
        let amounts=["$100K","$50K","$0"].into_iter().enumerate().map(|(i,value)|{
            foundation_ui_runtime::html!{<Text id={format!("{id}-money-{i}")} class="solid-category solid-end">{value.to_owned()}</Text>}
        }).collect::<Vec<_>>();
        foundation_ui_runtime::html!{<Stack class="metric-money">{amounts}</Stack>}
    });
    let ticks=months.into_iter().enumerate().map(|(i,month)|{
        let label=(signups.is_some() || matches!(i,0|2|4|7|9|11)).then(||{
            foundation_ui_runtime::html!{<Text id={format!("{id}-month-{i}")} class="month-label solid-center">{month.to_owned()}</Text>}
        });
        foundation_ui_runtime::html!{<Stack class="solid-column" align="center">{label}</Stack>}
    }).collect::<Vec<_>>();
    let counts=signups.map(|values|{
        let cells=values.iter().enumerate().map(|(i,amount)|{
            let count=u16::try_from(*amount).expect("A monthly signup count fits in sixteen bits");
            let extent=format!("{}%",f32::from(count)*100./800.);
            foundation_ui_runtime::html!{
              <Stack class="solid-column solid-trailing" align="center">
                <Text id={format!("{id}-amount-{i}")} class={format!("solid-value draw-with-{id}-plot")}>{amount.to_string()}</Text>
                <Stack height={extent}/>
              </Stack>
            }
        }).collect::<Vec<_>>();
        foundation_ui_runtime::html!{<Stack height="208" axis="horizontal" width="100%">{cells}</Stack>}
    });
    foundation_ui_runtime::html! {
        <Stack class="solid-overlay" axis="horizontal">
            {axis}
            <Stack class="solid-column">
                <Stack height="244" class="solid-trailing">{counts}</Stack>
                <Stack axis="horizontal">{ticks}</Stack>
            </Stack>
        </Stack>
    }
}
