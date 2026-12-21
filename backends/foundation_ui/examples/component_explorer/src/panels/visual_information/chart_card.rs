//! Keep a fixed reading order and a common drawing area across the gallery.
use super::Html;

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

fn name(node: &Html) -> Option<&str> {
    node.attributes
        .iter()
        .find(|(key, _)| key.name() == Some("id"))
        .map(|(_, value)| value.as_ref())
}

pub(super) fn take_plot(sample: &mut Html, pixels: &str) -> Html {
    let plot = sample
        .children
        .iter()
        .position(|child| child.tag.as_ref().and_then(|t| t.name()) == Some("DrawingSurface"))
        .expect("A gallery chart has a drawing");
    let mut drawing = sample.children.remove(plot);
    let height = drawing
        .attributes
        .iter_mut()
        .find(|(key, _)| key.name() == Some("height"))
        .expect("The drawing has a height");
    height.1 = pixels.to_owned().into();
    drawing
}
pub(super) fn chart_card(
    key: &str,
    mut sample: Html,
    cash: Option<(&str, super::chart_replay::cash::CashFlow)>,
) -> Html {
    let id = format!("chart-{key}-card");
    let drawing = take_plot(&mut sample, if cash.is_some() { "212" } else { "264" });
    let title = sample
        .children
        .iter()
        .find(|child| name(child).is_some_and(|id| id.ends_with("-summary")))
        .and_then(|summary| summary.children.first())
        .and_then(|child| child.text.as_deref())
        .expect("A summary starts with the chart title");
    let caption = caption(key, title, cash.as_ref().map(|(finding, _)| *finding));
    let legend = cash.as_ref().map(|_| super::chart_replay::cash::legend());
    let annual = matches!(key, "flows" | "flows-2024");
    let drawing = match cash {
        Some((_, field)) => field.field(drawing),
        None if annual => super::sample_actions::with_class(drawing, "chart-statement-plot"),
        None => super::sample_actions::with_class(drawing, "chart-flex-plot"),
    };
    let space = |style: &str| annual.then(|| foundation_ui_runtime::html! {<Stack class={style}/>});
    let before_plot = space("chart-statement-before");
    let after_plot = space("chart-statement-after");
    let before_note = space("chart-statement-separation");
    // The shared charts include a complete text table for assistive technology.
    let body = foundation_ui_runtime::html! {
        <Stack>
            <Stack axis="horizontal" width="100%">
                <Text id={format!("chart-{key}-heading")} class="chart-card-title">{caption.title.to_owned()}</Text>
                {legend}
            </Stack>
            <Text id={format!("chart-{key}-period")} class="chart-card-note">{caption.period.to_owned()}</Text>
            {before_plot}
            {drawing}
            {after_plot}
            <Text id={format!("chart-{key}-finding")} class="chart-card-finding">{caption.finding.to_owned()}</Text>
            {before_note}
            <Text id={format!("chart-{key}-note")} class="chart-card-note">{caption.note.to_owned()}</Text>
            <Stack class="chart-readings">{sample.children}</Stack>
        </Stack>
    };
    sample.children = body.children;
    // Keep the annual node centers and gaps fixed. Wrapped text consumes the edge space first.
    let frame = if annual {
        let edge = foundation_ui_runtime::html! {<Stack class="chart-statement-edge"/>};
        sample.children.insert(0, edge.clone());
        sample.children.push(edge);
        "explorer-chart-case chart-statement"
    } else {
        "explorer-chart-case"
    };
    let sample = super::sample_actions::with_class(sample, "chart-body");
    foundation_ui_runtime::html! {<Stack id={id} class={frame}>{sample}</Stack>}
}

pub(super) fn daily(
    mut sample: Html,
    dates: impl Iterator<Item = String>,
    trend: String,
    note: String,
) -> Html {
    let drawing = take_plot(&mut sample, "234");
    let readings = std::mem::take(&mut sample.children);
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
    let body = foundation_ui_runtime::html! {
    <Stack>
    <Stack axis="horizontal" align="center" class="visitor-header">
    <Text id="chart-area-stacked-heading" class="chart-card-title">"Visitors"</Text>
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
    </Stack>
    <Text id="chart-area-stacked-period" class="chart-card-note visitor-period">"April – June 2025"</Text>
    {drawing}
    <Stack axis="horizontal" class="visitor-axis area-ticks">{ticks}</Stack>
    <Stack axis="horizontal" spacing="6" align="center">
    <Text id="chart-area-stacked-finding" class="chart-card-finding">{trend}</Text>
    <Image id="visitor-trend-icon" class="decorative-icon icon-tint visitor-danger" source="/explorer-media/trending-down.svg" width="16" height="16"/>
    </Stack>
    <Text id="chart-area-stacked-note" class="chart-card-note visitor-note">{note}</Text>
    <Stack class="chart-readings">{readings}</Stack>
    </Stack>
    };
    sample.children = body.children;
    foundation_ui_runtime::html! {<Stack id="chart-area-stacked-card" class="explorer-chart-case">{sample}</Stack>}
}

pub(super) fn device_card(mut sample: Html, ticks: Vec<Html>, headline: String) -> Html {
    let mut drawing = take_plot(&mut sample, "220");
    drawing
        .attributes
        .push(("class".into(), "column-guide device-bands".into()));
    let readings = std::mem::take(&mut sample.children);
    let legend=["Desktop","Mobile","Tablet","Watch"].into_iter().map(|label|{
        let key=label.to_lowercase();
        foundation_ui_runtime::html!{
        <Stack axis="horizontal" align="center" spacing="6" class="round-item">
            <Stack id={format!("device-swatch-{key}")} class={format!("visitor-swatch device-{key}")}/>
            <Text id={format!("device-label-{key}")} class="visitor-key device-key">{label.to_owned()}</Text>
        </Stack>}
    }).collect::<Vec<_>>();
    let body = foundation_ui_runtime::html! {
    <Stack>
        <Stack axis="horizontal" class="visitor-header">
            <Stack class="round-item">
                <Text id="chart-stacked-heading" class="chart-card-title">"Visitors by Device"</Text>
                <Text id="chart-stacked-period" class="chart-card-note">"First week of April"</Text>
            </Stack>
            <Stack axis="horizontal" class="solid-column visitor-legend" spacing="12">{legend}</Stack>
        </Stack>
        {drawing}
        <Stack class="visitor-axis" axis="horizontal">{ticks}</Stack>
        <Text id="chart-stacked-finding" class="chart-card-finding">{headline}</Text>
        <Text id="chart-stacked-note" class="chart-card-note">"Stacked by device, a custom Plot"</Text>
        <Stack class="chart-readings">{readings}</Stack>
    </Stack>};
    sample.children = body.children;
    foundation_ui_runtime::html! {<Stack id="chart-stacked-card" class="explorer-chart-case">{sample}</Stack>}
}

/// Keep axis labels in the plot inset and away from the hover surface.
pub(super) fn labelled_bars(
    key: &str,
    title: &str,
    mut sample: Html,
    months: [&str; 12],
    signups: Option<&[i64; 12]>,
) -> Html {
    let caption = caption(key, title, None);
    let id = format!("chart-{key}");
    let drawing = take_plot(&mut sample, "264");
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
    let body = foundation_ui_runtime::html! {
        <Stack>
          <Text id={format!("{id}-heading")} class="chart-card-title">{title.to_owned()}</Text>
          <Text id={format!("{id}-period")} class="chart-card-note">{caption.period.to_owned()}</Text>
          <Stack class="solid-field metric-plot">{drawing}{labels}</Stack>
          <Stack class="metric-trend"/>
          <Stack axis="horizontal" spacing="6" align="center">
            <Text id={format!("{id}-finding")} class="chart-card-finding">{caption.finding.to_owned()}</Text>
            <Image id={format!("{id}-trend")} class={tint} source={icon} width="16" height="16"/>
          </Stack>
          <Stack class="metric-note"/>
          <Text id={format!("{id}-note")} class="chart-card-note">{caption.note.to_owned()}</Text>
          <Stack class="chart-readings">{sample.children}</Stack>
        </Stack>
    };
    sample.children = body.children;
    let sample = super::sample_actions::with_class(sample, "chart-body");
    foundation_ui_runtime::html! {<Stack id={format!("{id}-card")} class="explorer-chart-case">{sample}</Stack>}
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
