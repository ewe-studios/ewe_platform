//! Keep a fixed reading order and a common drawing area across the gallery.
use super::Html;

struct Caption<'a> {
    title: &'a str,
    period: &'a str,
    finding: &'a str,
    note: &'a str,
}

fn caption<'a>(key: &str, title: &'a str) -> Caption<'a> {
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
            "Trending up by 6.6%",
            "$582K recognized this year",
        ),
        "bar-rounded" => (
            title,
            "2025",
            "Trending down by 15.5%",
            "5.3K new accounts this year, fully rounded bars",
        ),
        _ => (title, "", "", ""),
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
pub(super) fn chart_card(key: &str, mut sample: Html) -> Html {
    let id = format!("chart-{key}-card");
    let drawing = take_plot(&mut sample, "264");
    let summary = sample
        .children
        .iter()
        .position(|child| name(child).is_some_and(|id| id.ends_with("-summary")))
        .expect("A gallery chart has a text summary");
    let mut summary = sample.children.remove(summary);
    let title = summary
        .children
        .first()
        .and_then(|child| child.text.as_ref())
        .expect("A summary starts with the chart title")
        .to_string();
    let caption = caption(key, &title);
    let center = if key.starts_with("radar") {
        " chart-card-center"
    } else {
        ""
    };
    let title_class = format!("chart-card-title{center}");
    let note_class = format!("chart-card-note{center}");
    let finding_class = format!("chart-card-finding{center}");
    let total = sample
        .children
        .iter()
        .position(|child| name(child) == Some("chart-yearly-net"))
        .map(|index| sample.children.remove(index));
    let finding = if caption.finding.is_empty() {
        summary
            .attributes
            .push(("class".into(), note_class.clone().into()));
        summary
    } else {
        sample.children.insert(0, summary);
        foundation_ui_runtime::html! {<Text id={format!("chart-{key}-finding")} class={finding_class}>{caption.finding.to_owned()}</Text>}
    };
    // The shared charts include a complete text table for assistive technology.
    let readings = std::mem::take(&mut sample.children);
    let body = foundation_ui_runtime::html! {
        <Stack>
            <Text id={format!("chart-{key}-heading")} class={title_class}>{caption.title.to_owned()}</Text>
            <Text id={format!("chart-{key}-period")} class={note_class.clone()}>{caption.period.to_owned()}</Text>
            {drawing}
            {finding}
            <Text id={format!("chart-{key}-note")} class={note_class}>{caption.note.to_owned()}</Text>
            {total}
            <Stack class="chart-readings">{readings}</Stack>
        </Stack>
    };
    sample.children = body.children;
    foundation_ui_runtime::html! {<Stack id={id} class="explorer-chart-case">{sample}</Stack>}
}

pub(super) fn daily(
    mut sample: Html,
    dates: impl Iterator<Item = String>,
    trend: String,
    note: String,
) -> Html {
    let drawing = take_plot(&mut sample, "240");
    let readings = std::mem::take(&mut sample.children);
    let ticks = dates
        .map(|date| {
            let id = format!("visitor-tick-{}", date.replace(' ', "-"));
            foundation_ui_runtime::html! {<Text id={id} class="visitor-tick">{date}</Text>}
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
    <Text id="chart-area-stacked-period" class="chart-card-note">"April – June 2025"</Text>
    {drawing}
    <Stack axis="horizontal" class="visitor-axis"><Stack class="visitor-offset"/>{ticks}<Stack class="visitor-tail"/></Stack>
    <Stack axis="horizontal" spacing="6" align="center">
    <Text id="chart-area-stacked-finding" class="chart-card-finding">{trend}</Text>
    <Image id="visitor-trend-icon" class="decorative-icon icon-tint visitor-danger" source="/explorer-media/trending-down.svg" width="16" height="16"/>
    </Stack>
    <Text id="chart-area-stacked-note" class="chart-card-note">{note}</Text>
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
