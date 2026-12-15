//! Demonstrate native visual information with local sample data.

use std::num::{NonZeroU32, NonZeroUsize};

use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;
use foundation_ui::components::{
    charts::{
        BarFill, BarOrigin, Candle, CandlestickChart, CartesianChart, ChartCategory, ChartSeries,
        LineShape, PieChart, PieSlice, RadarStyle, SankeyChart, SankeyLink, SankeyNode,
    },
    overlays::{Shimmer, Spinner},
    visuals::{
        Avatar, AvatarGroup, Badge, BadgeContent, BarChart, BarValue, DescriptionEntry,
        DescriptionList, DrawingCommand, DrawingMark, Icon, Marker, MarkerAlignment, MarkerVariant,
        RadarAxis, RadarChart, RadarSeries, Tag, TagShape, TagStyle, TagVariant,
    },
    Carousel, CarouselAxis, Picture, Tab,
};
use foundation_ui::shared::carousel::{CarouselDirection, CarouselState};
use foundation_ui_runtime::{
    action::{ActionError, ActionRegistry, RegistrationError},
    view::template_types::Html,
};
use foundation_ui_wire::MountSurface;

use crate::document::{input_error, Document};

use super::{
    sample_actions::{self, Family, Update},
    Category, Panel, Site,
};

#[path = "image.rs"]
mod image;

const VISITS: &str = "/explorer-media/visits.png";
const TREND: &str = "/explorer-media/trend.png";
const SHARES: &str = "/explorer-media/shares.png";
const UNAVAILABLE: &str = "/explorer-media/unavailable.png";
const INVALID_PORTRAIT: &str = "/explorer-media/invalid-portrait.png";
const PORTRAIT: &str = "/explorer-media/avatar-jason.png";

#[derive(Clone, Copy, Debug, Default)]
enum Loading {
    #[default]
    Idle,
    Spinner,
    Shimmer,
}

#[derive(Debug, Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "The controls store independent sample choices"
)]
pub(super) struct State {
    image_failed: Option<usize>,
    image_position: CarouselState,
    avatar_failed: bool,
    avatar_overflow: bool,
    badge_large: bool,
    carousel: CarouselState,
    looping: bool,
    vertical_carousel: bool,
    multiple: bool,
    chart_increased: bool,
    description_vertical: bool,
    description_bordered: bool,
    icon_alternate: bool,
    searched: bool,
    loading: Loading,
    tag_outline: bool,
}

struct Visuals;

impl Family for Visuals {
    const ACTION: &'static str = "change_explorer_visual_sample";

    fn change(
        doc: &mut Document,
        key: &str,
        command: &str,
    ) -> Result<Update, ErrorTrace<ActionError>> {
        let state = &mut doc.panel_state.visuals;
        match (key, command) {
            ("Image", "fail") => state.image_failed = state.image_position.current(3),
            ("Image", "retry") => state.image_failed = None,
            ("Image", "next") => {
                state.image_position.next(3);
            }
            ("Image", "previous") => {
                state.image_position.previous();
            }
            ("Image", "reset") => {
                state.image_failed = None;
                state.image_position = CarouselState::default();
            }
            ("Avatar", "fail") => state.avatar_failed = !state.avatar_failed,
            ("Avatar", "overflow") => state.avatar_overflow = !state.avatar_overflow,
            ("Avatar", "reset") => {
                state.avatar_failed = false;
                state.avatar_overflow = false;
            }
            ("Badge", "count") => state.badge_large = !state.badge_large,
            ("Badge", "reset") => state.badge_large = false,
            ("Carousel", "next" | "previous") => {
                let direction = if command == "next" {
                    CarouselDirection::Next
                } else {
                    CarouselDirection::Previous
                };
                if let Some(index) = state.carousel.destination(3, direction, state.looping) {
                    state.carousel.select(index, 3);
                }
            }
            ("Carousel", "page-one") => {
                state.carousel.select(0, 3);
            }
            ("Carousel", "page-two") => {
                state.carousel.select(1, 3);
            }
            ("Carousel", "page-three") => {
                state.carousel.select(2, 3);
            }
            ("Carousel", "loop") => state.looping = !state.looping,
            ("Carousel", "vertical") => state.vertical_carousel = !state.vertical_carousel,
            ("Carousel", "multiple") => state.multiple = !state.multiple,
            ("Carousel", "reset") => {
                state.carousel = CarouselState::default();
                state.looping = false;
                state.vertical_carousel = false;
                state.multiple = false;
            }
            ("Chart", "update") => state.chart_increased = true,
            ("Chart", "reset") => state.chart_increased = false,
            ("DescriptionList", "vertical") => {
                state.description_vertical = !state.description_vertical;
            }
            ("DescriptionList", "bordered") => {
                state.description_bordered = !state.description_bordered;
            }
            ("DescriptionList", "reset") => {
                state.description_vertical = false;
                state.description_bordered = false;
            }
            ("Icon", "replace") => state.icon_alternate = !state.icon_alternate,
            ("Icon", "search") => state.searched = true,
            ("Icon", "reset") => {
                state.icon_alternate = false;
                state.searched = false;
            }
            ("Marker", "spinner") => state.loading = Loading::Spinner,
            ("Marker", "shimmer") => state.loading = Loading::Shimmer,
            ("Marker", "reset") => state.loading = Loading::Idle,
            ("Tag", "appearance") => state.tag_outline = !state.tag_outline,
            ("Tag", "reset") => state.tag_outline = false,
            _ => return Err(input_error("Choose a visual sample command")),
        }
        Ok(Update::Replace)
    }
}

pub(super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    sample_actions::register::<SERVER, Visuals>(actions)
}

fn b<const SERVER: bool>(
    key: &str,
    command: &str,
    text: impl Into<foundation_ui_runtime::view::template_types::HtmlText>,
) -> Html {
    sample_actions::button::<SERVER, Visuals>(key, command, text).render(true)
}

fn render<const SERVER: bool>(
    doc: &Document,
    ctx: &Ctx,
    _: MountSurface,
    site: Site,
    key: &'static str,
) -> Html {
    let state = &doc.panel_state.visuals;
    let detail = matches!(site, Site::Detail);
    let sample = match key {
        "Avatar" => avatar::<SERVER>(state, ctx, detail),
        "Badge" => badge::<SERVER>(state, ctx, detail),
        "Carousel" => carousel::<SERVER>(state, ctx, detail),
        "Chart" => chart::<SERVER>(state, ctx, detail),
        "DescriptionList" => descriptions::<SERVER>(state, ctx, detail),
        "Icon" => icon::<SERVER>(state, ctx, detail),
        "Image" => picture::<SERVER>(state, ctx, detail),
        "Marker" => marker::<SERVER>(state, ctx, detail),
        "Tag" => tag::<SERVER>(state, ctx),
        _ => unreachable!("An active visual panel has a registered renderer"),
    };
    let reset = detail.then(|| b::<SERVER>(key, "reset", foundation_i18n::text!(ctx, "Reset")));
    let id = sample_actions::name(key, "demo");
    foundation_ui_runtime::html! { <Stack id={id} align="start" spacing="8">{sample}{reset}</Stack> }
}

fn picture<const SERVER: bool>(state: &State, ctx: &Ctx, detail: bool) -> Html {
    let samples = [
        (
            VISITS,
            foundation_i18n::text!(ctx, "Visits by day. Monday 4, Tuesday 7, Wednesday 5."),
        ),
        (
            TREND,
            foundation_i18n::text!(ctx, "An upward trend across five days."),
        ),
        (
            SHARES,
            foundation_i18n::text!(ctx, "Three stacked bars compare the two traffic sources."),
        ),
    ];
    let current = state
        .image_position
        .current(samples.len())
        .unwrap_or_default();
    let size = if detail {
        "explorer-case-picture"
    } else {
        "explorer-carousel-preview-image"
    };
    let sample = |index: usize| {
        let (source, description) = &samples[index];
        if state.image_failed == Some(index) {
            let description = foundation_i18n::text!(
                ctx,
                "Image unavailable. {description}",
                description = description
            );
            image::picture_with_source(description, UNAVAILABLE, size)
        } else {
            image::picture_with_source(description.clone(), source, size)
        }
    };
    let picture = if detail {
        let items = (0..samples.len()).map(sample).collect::<Vec<_>>();
        let displayed = current + 1;
        let total = samples.len();
        let position = foundation_i18n::text!(
            ctx,
            "Image {displayed} of {total}",
            displayed = displayed,
            total = total
        );
        Carousel::new(
            "image-carousel",
            foundation_i18n::text!(ctx, "Three chart images"),
            sample_actions::button::<SERVER, Visuals>(
                "Image",
                "previous",
                foundation_i18n::text!(ctx, "Previous"),
            ),
            sample_actions::button::<SERVER, Visuals>(
                "Image",
                "next",
                foundation_i18n::text!(ctx, "Next"),
            ),
        )
        .render(
            state.image_position,
            &items,
            foundation_ui_runtime::html! { <Text id="image-position">{position}</Text> },
        )
    } else {
        sample(current)
    };
    let fail = b::<SERVER>("Image", "fail", foundation_i18n::text!(ctx, "Fail image"));
    let retry = b::<SERVER>("Image", "retry", foundation_i18n::text!(ctx, "Retry"));
    let vector = detail.then(|| image::vector_example(ctx));
    foundation_ui_runtime::html! {
        <Stack spacing="8">
            {vector}
            {picture}
            <Stack axis="horizontal" spacing="8">{fail}{retry}</Stack>
        </Stack>
    }
}

fn avatar<const SERVER: bool>(state: &State, ctx: &Ctx, detail: bool) -> Html {
    let avatar = Avatar::new("avatar-jason", "Jason Lee").render(Some(
        if state.avatar_failed {
            INVALID_PORTRAIT
        } else {
            PORTRAIT
        }
        .into(),
    ));
    let fail = b::<SERVER>(
        "Avatar",
        "fail",
        foundation_i18n::text!(ctx, "Change portrait"),
    );
    let group = detail.then(|| {
        let group = AvatarGroup::new("avatar-group", NonZeroUsize::new(3).unwrap());
        let group = if state.avatar_overflow {
            group.with_overflow("avatar-overflow-count")
        } else {
            group
        };
        group.render(&[
            (Avatar::new("avatar-ana", "Ana Martins"), None),
            (Avatar::new("avatar-lee", "Jason Lee"), None),
            (Avatar::new("avatar-singh", "Simran Kaur"), None),
            (Avatar::new("avatar-han", "Ji Han"), None),
            (Avatar::new("avatar-yamada", "Hana Yamada"), None),
            (Avatar::new("avatar-malik", "Sana Malik"), None),
        ])
    });
    let overflow = detail.then(|| {
        b::<SERVER>(
            "Avatar",
            "overflow",
            foundation_i18n::text!(ctx, "Toggle overflow"),
        )
    });
    foundation_ui_runtime::html! { <Stack spacing="8">{avatar}{fail}{group}{overflow}</Stack> }
}

fn badge<const SERVER: bool>(state: &State, ctx: &Ctx, detail: bool) -> Html {
    let count = if state.badge_large { 103 } else { 3 };
    let label = foundation_i18n::text!(ctx, "{count} unread messages", count = count);
    let inbox = b::<SERVER>("Badge", "count", foundation_i18n::text!(ctx, "Inbox"));
    let badge = Badge::new("badge-unread", label).render(
        inbox,
        BadgeContent::Count {
            value: count,
            maximum: 99,
        },
    );
    let variants = detail.then(|| {
        let dot = Badge::new("badge-available", "Available").render(
            Avatar::new("badge-portrait", "Sara Li").render(None),
            BadgeContent::Dot,
        );
        let pin = Badge::new("badge-pinned", "Pinned").render(
            foundation_ui_runtime::html! { <Text id="badge-document">Document</Text> },
            BadgeContent::Icon(pin_glyph()),
        );
        foundation_ui_runtime::html! { <Stack axis="horizontal" spacing="12">{dot}{pin}</Stack> }
    });
    foundation_ui_runtime::html! { <Stack spacing="8">{badge}{variants}</Stack> }
}

fn carousel<const SERVER: bool>(state: &State, ctx: &Ctx, detail: bool) -> Html {
    let direction = if state.vertical_carousel {
        CarouselAxis::Vertical
    } else {
        CarouselAxis::Horizontal
    };
    let mut control = Carousel::new(
        "carousel-items",
        foundation_i18n::text!(ctx, "Three charts"),
        sample_actions::button::<SERVER, Visuals>(
            "Carousel",
            "previous",
            foundation_i18n::text!(ctx, "Previous"),
        ),
        sample_actions::button::<SERVER, Visuals>(
            "Carousel",
            "next",
            foundation_i18n::text!(ctx, "Next"),
        ),
    )
    .with_looping(state.looping)
    .with_items(
        direction,
        NonZeroUsize::new(if state.multiple { 2 } else { 1 }).unwrap(),
    );
    if detail {
        control = control.with_pagination(
            [("page-one", "1"), ("page-two", "2"), ("page-three", "3")]
                .into_iter()
                .map(|(key, label)| {
                    let mut tab = Tab::new(
                        sample_actions::name("Carousel", key),
                        label,
                        sample_actions::action::<SERVER, Visuals>(),
                    );
                    if SERVER {
                        tab = tab.with_action_state();
                    }
                    (tab, sample_actions::value("Carousel", key).into())
                })
                .collect(),
        );
    }
    let image_class = if detail {
        "explorer-carousel-image"
    } else {
        "explorer-carousel-preview-image"
    };
    let items = [
        Picture::new("carousel-visits", "Daily visits")
            .with_utility_classes(image_class)
            .render_with_description(Some(VISITS.into()), "carousel-visits-description"),
        Picture::new("carousel-trend", "An upward trend")
            .with_utility_classes(image_class)
            .render_with_description(Some(TREND.into()), "carousel-trend-description"),
        Picture::new("carousel-shares", "Visits by source")
            .with_utility_classes(image_class)
            .render_with_description(Some(SHARES.into()), "carousel-shares-description"),
    ];
    let page = state.carousel.current(3).unwrap_or_default() + 1;
    let status = foundation_i18n::text!(ctx, "Image {page} of 3", page = page);
    let sample = control.render(
        state.carousel,
        &items,
        foundation_ui_runtime::html! { <Text id="carousel-position">{status}</Text> },
    );
    let options = detail.then(|| {
        let looping = b::<SERVER>(
            "Carousel",
            "loop",
            foundation_i18n::text!(ctx, "Toggle looping"),
        );
        let vertical = b::<SERVER>(
            "Carousel",
            "vertical",
            foundation_i18n::text!(ctx, "Toggle direction"),
        );
        let multiple = b::<SERVER>(
            "Carousel",
            "multiple",
            foundation_i18n::text!(ctx, "Toggle multiple items"),
        );
        foundation_ui_runtime::html! { <Stack axis="horizontal" spacing="8">{looping}{vertical}{multiple}</Stack> }
    });
    foundation_ui_runtime::html! { <Stack spacing="8">{sample}{options}</Stack> }
}

fn chart<const SERVER: bool>(state: &State, ctx: &Ctx, detail: bool) -> Html {
    let tuesday: u32 = if state.chart_increased { 9 } else { 7 };
    let signed = BarChart::new("chart-signed", "chart-visit-summary", "Daily visits").render(&[
        BarValue::new("chart-monday", "Monday", 4),
        BarValue::new("chart-tuesday", "Tuesday", i64::from(tuesday)),
        BarValue::new("chart-adjustment", "Adjustment", -3),
    ]);
    let update = b::<SERVER>(
        "Chart",
        "update",
        foundation_i18n::text!(ctx, "Increase Tuesday visits"),
    );
    if detail {
        chart_families(tuesday, signed, update)
    } else {
        foundation_ui_runtime::html! { <Stack spacing="8">{signed}{update}</Stack> }
    }
}

fn chart_card(key: &str, sample: Html) -> Html {
    let id = format!("chart-{key}-card");
    foundation_ui_runtime::html! { <Stack id={id} class="explorer-chart-case" spacing="8">{sample}</Stack> }
}

fn chart_group(first: &str, cards: Vec<Html>) -> Html {
    let id = format!("chart-{first}-group");
    let class = if cards.len() == 1 {
        "explorer-story-group"
    } else {
        "explorer-chart-cases"
    };
    foundation_ui_runtime::html! { <Stack id={id} class={class}>{cards}</Stack> }
}

fn chart_families(tuesday: u32, signed: Html, update: Html) -> Html {
    let stacked = chart_group(
        "area-stacked",
        vec![traffic_card("area-stacked", "Visitors", tuesday)],
    );
    let pies = chart_group(
        "pie",
        vec![
            pie_card(
                "pie",
                "Traffic Sources",
                [
                    ("Direct", 28.),
                    ("Organic Search", 42.),
                    ("Social", 12.),
                    ("Referral", 10.),
                    ("Email", 8.),
                ],
            ),
            pie_card(
                "pie-donut",
                "Browser Share",
                [
                    ("Chrome", 63.),
                    ("Safari", 19.),
                    ("Edge", 9.),
                    ("Firefox", 6.),
                    ("Other", 3.),
                ],
            ),
            pie_card(
                "pie-pad-angle",
                "Plan Mix",
                [
                    ("Free", 66.),
                    ("Starter", 19.),
                    ("Pro", 11.),
                    ("Enterprise", 4.),
                ],
            ),
            pie_card(
                "pie-label",
                "Revenue by Region",
                [
                    ("N. America", 38.),
                    ("Europe", 27.),
                    ("APAC", 20.),
                    ("LatAm", 10.),
                    ("Middle East", 5.),
                ],
            ),
        ],
    );
    let radars = chart_group(
        "radar",
        vec![
            radar_card("radar", RadarStyle::Filled, tuesday),
            radar_card("radar-multiple", RadarStyle::Filled, tuesday),
            radar_card("radar-dots", RadarStyle::Dots, tuesday),
            radar_card("radar-lines-only", RadarStyle::LinesOnly, tuesday),
        ],
    );
    let bars = bar_cards(tuesday, signed);
    let lines = chart_group(
        "line",
        vec![
            traffic_card("line", "Smooth line", tuesday),
            traffic_card("line-linear", "Straight line", tuesday),
            traffic_card("line-step-after", "Stepped line", tuesday),
            traffic_card("line-dots", "Line with points", tuesday),
        ],
    );
    let areas = chart_group(
        "area",
        vec![
            traffic_card("area", "Smooth area", tuesday),
            traffic_card("area-linear", "Linear area", tuesday),
            traffic_card("area-gradient", "Area gradient", tuesday),
            traffic_card("area-in-progress", "Week in progress", tuesday),
        ],
    );
    let candles = chart_group(
        "candles",
        [
            ("candles", "Prices", 0.56, 0.),
            ("candles-narrow", "Narrow candles", 0.25, 0.),
            ("candles-wide", "Wide candles", 0.85, 0.),
            ("candles-tick-margin", "Inset ticks", 0.56, 0.12),
        ]
        .into_iter()
        .map(|(key, title, width, margin)| {
            let id = format!("chart-{key}");
            let sample = CandlestickChart::new(id.clone(), title)
                .with_spacing(width, margin)
                .expect("Valid candle dimensions")
                .render(&[
                    Candle::new(format!("{id}-mon"), "Monday", 3., 9., 1., 7.)
                        .expect("Valid Monday prices"),
                    Candle::new(format!("{id}-tue"), "Tuesday", 7., 8., 2., 4.)
                        .expect("Valid Tuesday prices"),
                    Candle::new(format!("{id}-wed"), "Wednesday", 4., 7., 3., 6.)
                        .expect("Valid Wednesday prices"),
                ])
                .expect("Valid prices");
            chart_card(key, sample)
        })
        .collect(),
    );
    let flows = annual_charts();
    foundation_ui_runtime::html! {
        <Stack class="explorer-story-group" spacing="16">
            {update}{stacked}{pies}{radars}{bars}{lines}{areas}{candles}{flows}
        </Stack>
    }
}

fn traffic_card(key: &str, title: &str, tuesday: u32) -> Html {
    let id = format!("chart-{key}");
    let mut chart = CartesianChart::new(
        id.clone(),
        title.to_owned(),
        vec![
            ChartCategory::new("mon", "Monday"),
            ChartCategory::new("tue", "Tuesday"),
            ChartCategory::new("wed", "Wednesday"),
        ],
    );
    let current = ChartSeries::new(
        format!("{id}-series"),
        "Desktop",
        vec![4., f64::from(tuesday), 5.],
    );
    let mobile = ChartSeries::new(format!("{id}-mobile"), "Mobile", vec![3., 2., 4.]);
    let sample = match key {
        "area-stacked" => chart
            .with_smoothing()
            .with_gradient()
            .area(&[current, mobile], true),
        "stacked" => chart.stacked_bars(&[current, mobile]),
        "line" => chart.with_smoothing().line(&[current], LineShape::Straight),
        "line-linear" => chart.line(&[current], LineShape::Straight),
        "line-step-after" => chart.line(&[current], LineShape::Stepped),
        "line-dots" => chart.with_dots().line(&[current], LineShape::Straight),
        _ => {
            chart = match key {
                "area" => chart.with_smoothing(),
                "area-gradient" => chart.with_gradient(),
                "area-in-progress" => chart.with_extent(0.6).expect("Partial week"),
                "area-linear" => chart,
                _ => unreachable!("Known traffic chart"),
            };
            chart.area(&[current], false)
        }
    };
    chart_card(key, sample.expect("Valid traffic series"))
}

fn pie_card<const N: usize>(key: &str, title: &str, values: [(&str, f64); N]) -> Html {
    let id = format!("chart-{key}");
    let mut chart = PieChart::new(id.clone(), title.to_owned());
    if key != "pie" {
        chart = chart.with_inner_radius(0.6).expect("Valid inner radius");
    }
    if key == "pie-pad-angle" {
        chart = chart.with_pad_angle(0.055).expect("Valid angle");
    }
    if key == "pie-label" {
        chart = chart.with_leaders();
    }
    let slices = values
        .into_iter()
        .enumerate()
        .map(|(index, (label, value))| {
            PieSlice::new(format!("{id}-{index}"), label.to_owned(), value)
        })
        .collect::<Vec<_>>();
    chart_card(key, chart.render(&slices).expect("Positive pie shares"))
}

fn radar_card(key: &str, style: RadarStyle, tuesday: u32) -> Html {
    let id = format!("chart-{key}");
    let max = NonZeroU32::new(10).unwrap();
    let radar = RadarChart::new(
        id.clone(),
        vec![
            RadarAxis::new("mon", "Monday", [0., -1.], max).expect("Monday axis"),
            RadarAxis::new("tue", "Tuesday", [0.86, 0.5], max).expect("Tuesday axis"),
            RadarAxis::new("wed", "Wednesday", [-0.86, 0.5], max).expect("Wednesday axis"),
        ],
    )
    .with_style(style);
    let multiple = key == "radar-multiple";
    let name = if multiple {
        "chart-week".to_owned()
    } else {
        format!("{id}-current")
    };
    let label = match key {
        "radar-dots" => "Current week with points",
        "radar-lines-only" => "Current week outline",
        _ => "Current week",
    };
    let mut series = vec![RadarSeries::new(name, label, vec![4, tuesday, 5])];
    if multiple {
        series.push(RadarSeries::new("chart-prior", "Prior week", vec![7, 3, 8]));
    }
    chart_card(key, radar.render(&series))
}

fn bar_cards(tuesday: u32, signed: Html) -> Html {
    use BarFill::{Diagonal, Gradient, PerBar, Solid};
    use BarOrigin::{Bottom, Left, Right, Top};
    let bar = |key: &str, title: &str, origin, fill| {
        let id = format!("chart-{key}");
        let sign = if key == "bar-negative" { -1 } else { 1 };
        let sample = BarChart::new(id.clone(), format!("{id}-summary"), title.to_owned())
            .with_style(origin, fill, key == "bar-rounded")
            .render(&[
                BarValue::new(format!("{id}-mon"), "Monday", sign * 4),
                BarValue::new(format!("{id}-tue"), "Tuesday", sign * i64::from(tuesday)),
                BarValue::new(format!("{id}-wed"), "Wednesday", sign * 5),
            ]);
        chart_card(key, sample)
    };
    chart_group(
        "bar",
        vec![
            bar("bar", "Daily visits", Left, Solid),
            chart_card("signed", signed),
            traffic_card("stacked", "Stacked visits", tuesday),
            bar("bar-rounded", "Rounded bars", Bottom, Solid),
            bar("bar-bottom", "Bottom aligned", Bottom, Solid),
            bar("bar-top", "Top aligned", Top, Solid),
            bar("bar-left", "Left aligned", Left, Solid),
            bar("bar-right", "Right aligned", Right, Solid),
            bar("bar-negative", "Negative adjustments", Left, Solid),
            bar("bar-gradient-bottom", "Bottom gradient", Bottom, Gradient),
            bar("bar-gradient-top", "Top gradient", Top, Gradient),
            bar("bar-gradient-left", "Left gradient", Left, Gradient),
            bar("bar-gradient-right", "Right gradient", Right, Gradient),
            bar(
                "bar-gradient-per-bar",
                "Individual gradients",
                Bottom,
                PerBar,
            ),
            bar(
                "bar-gradient-diagonal",
                "Diagonal gradient",
                Bottom,
                Diagonal,
            ),
        ],
    )
}

fn annual_charts() -> Html {
    #[derive(serde::Deserialize)]
    struct Reports {
        list: [Report; 2],
    }
    #[derive(serde::Deserialize)]
    struct Report {
        fiscal_year: u16,
        report: String,
        period: String,
        currency: String,
        nodes: Vec<Node>,
        links: Vec<Link>,
    }
    #[derive(serde::Deserialize)]
    struct Node {
        key: String,
        name: String,
    }
    #[derive(serde::Deserialize)]
    struct Link {
        source: String,
        target: String,
        value: String,
    }
    let reports:Reports=serde_json::from_str(include_str!("../../../../../../.workbenches/foundation_ui_platforms/checks/desktop-chart-review/fixtures/tsla-income-statement.json")).expect("Read both annual reports");
    let cards = reports
        .list
        .into_iter()
        .map(|report| {
            let key = match report.fiscal_year {
                2025 => "flows",
                2024 => "flows-2024",
                _ => unreachable!("Known reporting year"),
            };
            let id = format!("chart-{key}");
            let title = format!(
                "{} ({}) · {}",
                report.report, report.period, report.currency
            );
            let nodes = report
                .nodes
                .into_iter()
                .map(|node| SankeyNode::new(format!("{id}-{}", node.key), node.name))
                .collect::<Vec<_>>();
            let links = report
                .links
                .into_iter()
                .enumerate()
                .map(|(index, link)| {
                    SankeyLink::new(
                        format!("{id}-flow-{index}"),
                        format!("{id}-{}", link.source),
                        format!("{id}-{}", link.target),
                        link.value.parse().expect("Numeric flow amount"),
                    )
                })
                .collect::<Vec<_>>();
            chart_card(
                key,
                SankeyChart::new(id, title)
                    .render(&nodes, &links)
                    .expect("Valid annual income data"),
            )
        })
        .collect();
    chart_group("flows", cards)
}

fn descriptions<const SERVER: bool>(state: &State, ctx: &Ctx, detail: bool) -> Html {
    let sample = DescriptionList::new("description-list-sample", NonZeroUsize::new(3).unwrap())
        .with_appearance(state.description_vertical, state.description_bordered)
        .render(&[
            DescriptionEntry::Pair {
                name: "description-list-owner".into(),
                label: "Owner".into(),
                value: "Research group".into(),
                span: NonZeroUsize::new(3).unwrap(),
            },
            DescriptionEntry::Separator(
                foundation_ui_runtime::html! { <Text id="description-list-separator">File details</Text> },
            ),
            DescriptionEntry::Pair {
                name: "description-list-size".into(),
                label: "Size".into(),
                value: "3 MB".into(),
                span: NonZeroUsize::MIN,
            },
        ]);
    let vertical = b::<SERVER>(
        "DescriptionList",
        "vertical",
        foundation_i18n::text!(ctx, "Vertical"),
    );
    let bordered = detail.then(|| {
        b::<SERVER>(
            "DescriptionList",
            "bordered",
            foundation_i18n::text!(ctx, "Bordered"),
        )
    });
    foundation_ui_runtime::html! { <Stack spacing="8">{sample}<Stack axis="horizontal" spacing="8">{vertical}{bordered}</Stack></Stack> }
}

fn pin_glyph() -> Html {
    Icon::new("badge-pin", "")
        .render_inline(vec![DrawingMark {
            name: "pin".into(),
            color: 0xFFFF_FFFF,
            stroke_width: 0.09,
            commands: vec![
                DrawingCommand::Move([0.37, 0.18]),
                DrawingCommand::Line([0.76, 0.54]),
                DrawingCommand::Line([0.57, 0.62]),
                DrawingCommand::Line([0.43, 0.76]),
                DrawingCommand::Line([0.22, 0.55]),
                DrawingCommand::Line([0.36, 0.41]),
                DrawingCommand::Line([0.37, 0.18]),
                DrawingCommand::Move([0.43, 0.60]),
                DrawingCommand::Line([0.18, 0.86]),
            ],
        }])
        .expect("Use a finite badge pin")
}

fn glyph(name: &'static str, alternate: bool) -> Html {
    let point = if alternate { [0.8, 0.2] } else { [0.8, 0.8] };
    Icon::new(name, "")
        .render_inline(vec![DrawingMark {
            name: "search-lens".into(),
            color: 0x2457_C5FF,
            stroke_width: 0.08,
            commands: vec![
                DrawingCommand::Move([0.2, 0.4]),
                DrawingCommand::Line([0.4, 0.2]),
                DrawingCommand::Line([0.6, 0.4]),
                DrawingCommand::Line([0.4, 0.6]),
                DrawingCommand::Line([0.2, 0.4]),
                DrawingCommand::Move([0.5, 0.5]),
                DrawingCommand::Line(point),
            ],
        }])
        .expect("Use a finite inline glyph")
}

fn icon<const SERVER: bool>(state: &State, ctx: &Ctx, detail: bool) -> Html {
    let search = sample_actions::button::<SERVER, Visuals>(
        "Icon",
        "search",
        foundation_i18n::text!(ctx, "Search"),
    )
    .render_with_content(glyph("icon-search-glyph", state.icon_alternate), true);
    let replace = b::<SERVER>(
        "Icon",
        "replace",
        foundation_i18n::text!(ctx, "Replace glyph"),
    );
    let result = if state.searched {
        foundation_i18n::text!(ctx, "Search opened")
    } else {
        foundation_i18n::text!(ctx, "Ready")
    };
    let asset = detail.then(|| {
        Icon::new("icon-named-search", "Search icon")
            .with_utility_classes("explorer-sample-icon")
            .render("/explorer-media/search.svg")
    });
    foundation_ui_runtime::html! { <Stack spacing="8"><Stack axis="horizontal" spacing="8">{search}{replace}</Stack><Text id="icon-result">{result}</Text>{asset}</Stack> }
}

fn marker<const SERVER: bool>(state: &State, ctx: &Ctx, detail: bool) -> Html {
    let label = foundation_i18n::text!(ctx, "Project files");
    let marker = Marker::new("marker-sample", "marker-status");
    let sample = match state.loading {
        Loading::Idle => marker.render(label, None, None),
        Loading::Spinner => marker
            .with_appearance(MarkerAlignment::Center, MarkerVariant::Separator)
            .render(
                label,
                None,
                Some(
                    Spinner::new("marker-busy-indicator", "Loading")
                        .compact()
                        .render(),
                ),
            ),
        Loading::Shimmer => {
            let mut shimmer = Shimmer::new("marker-status", label);
            shimmer.replay();
            marker
                .with_appearance(MarkerAlignment::End, MarkerVariant::Border)
                .render_with_content(shimmer.render(), None, None)
        }
    };
    let spinner = b::<SERVER>(
        "Marker",
        "spinner",
        foundation_i18n::text!(ctx, "Start loading"),
    );
    let shimmer =
        detail.then(|| b::<SERVER>("Marker", "shimmer", foundation_i18n::text!(ctx, "Shimmer")));
    foundation_ui_runtime::html! { <Stack spacing="8">{sample}<Stack axis="horizontal" spacing="8">{spinner}{shimmer}</Stack></Stack> }
}

fn tag<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let style = if state.tag_outline {
        TagStyle::Outline
    } else {
        TagStyle::Filled
    };
    let shape = if state.tag_outline {
        TagShape::Square
    } else {
        TagShape::Rounded
    };
    let danger = Tag::new("tag-danger", "Danger", TagVariant::Danger)
        .with_appearance(style, shape)
        .render();
    let appearance = b::<SERVER>(
        "Tag",
        "appearance",
        foundation_i18n::text!(ctx, "Toggle outline"),
    );
    foundation_ui_runtime::html! { <Stack axis="horizontal" spacing="8">{danger}{appearance}</Stack> }
}

pub(super) const PANELS: &[Panel] = &[
    Panel::new(
        "Avatar",
        |ctx| foundation_i18n::text!(ctx, "Avatar"),
        |ctx| {
            foundation_i18n::text!(
                ctx,
                "Read a person's name and initials when their picture is unavailable."
            )
        },
        "visual-description",
        Category::Visuals,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Badge",
        |ctx| foundation_i18n::text!(ctx, "Badge"),
        |ctx| {
            foundation_i18n::text!(
                ctx,
                "Keep the Inbox command while its unread count changes."
            )
        },
        "visual-next-image",
        Category::Visuals,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Carousel",
        |ctx| foundation_i18n::text!(ctx, "Carousel"),
        |ctx| {
            foundation_i18n::text!(
                ctx,
                "Move through three named charts with buttons and keyboard controls."
            )
        },
        "visual-next-image",
        Category::Visuals,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Chart",
        |ctx| foundation_i18n::text!(ctx, "Chart"),
        |ctx| foundation_i18n::text!(ctx, "Update a series and read the new chart summary."),
        "visual-next-image",
        Category::Visuals,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "DescriptionList",
        |ctx| foundation_i18n::text!(ctx, "DescriptionList"),
        |ctx| {
            foundation_i18n::text!(
                ctx,
                "Change the layout while the description pairs keep their order."
            )
        },
        "visual-description",
        Category::Visuals,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Icon",
        |ctx| foundation_i18n::text!(ctx, "Icon"),
        |ctx| foundation_i18n::text!(ctx, "Use a named Search action while its glyph changes."),
        "visual-next-image",
        Category::Visuals,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Image",
        image::title,
        |ctx| {
            foundation_i18n::text!(
                ctx,
                "Read a chart description and retry an unavailable image."
            )
        },
        "visual-recovery",
        Category::Visuals,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Marker",
        |ctx| foundation_i18n::text!(ctx, "Marker"),
        |ctx| foundation_i18n::text!(ctx, "Read the status in its idle and loading states."),
        "visual-recovery",
        Category::Visuals,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Tag",
        |ctx| foundation_i18n::text!(ctx, "Tag"),
        |ctx| foundation_i18n::text!(ctx, "Keep the Danger label while its style changes."),
        "visual-description",
        Category::Visuals,
        [render::<false>, render::<true>],
    ),
];
