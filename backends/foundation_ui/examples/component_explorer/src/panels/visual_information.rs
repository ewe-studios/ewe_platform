//! Demonstrate native visual information with local sample data.

use std::num::{NonZeroU32, NonZeroUsize};

use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;
use foundation_ui::components::{
    charts::{
        Candle, CandlestickChart, CartesianChart, ChartCategory, ChartSeries, LineShape, PieChart,
        PieSlice, SankeyChart, SankeyLink, SankeyNode,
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
    foundation_ui_runtime::html! { <Stack spacing="8">{picture}<Stack axis="horizontal" spacing="8">{fail}{retry}</Stack></Stack> }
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

fn chart_families(tuesday: u32, signed: Html, update: Html) -> Html {
    let categories = || {
        vec![
            ChartCategory::new("mon", "Monday"),
            ChartCategory::new("tue", "Tuesday"),
        ]
    };
    let tuesday_f = f64::from(tuesday);
    let series = |name| [ChartSeries::new(name, "Current", vec![4., tuesday_f])];
    let line = CartesianChart::new("chart-line", "Traffic line", categories())
        .line(&series("chart-line-series"), LineShape::Stepped);
    let area = CartesianChart::new("chart-area", "Traffic area", categories())
        .area(&series("chart-area-series"), true);
    let stacked = CartesianChart::new("chart-stacked", "Traffic totals", categories())
        .stacked_bars(&series("chart-stacked-series"));
    let pie = PieChart::new("chart-pie", "Sources")
        .with_inner_radius(0.5)
        .expect("Valid donut radius")
        .render(&[
            PieSlice::new("chart-direct", "Direct", 1.),
            PieSlice::new("chart-referred", "Referred", 3.),
        ]);
    let candles = CandlestickChart::new("chart-candles", "Prices").render(&[Candle::new(
        "chart-period",
        "Monday",
        3.,
        9.,
        1.,
        7.,
    )
    .expect("Valid price range")]);
    let sankey = SankeyChart::new("chart-flows", "Traffic flow").render(
        &[
            SankeyNode::new("chart-inbound", "Inbound"),
            SankeyNode::new("chart-outbound", "Outbound"),
        ],
        &[SankeyLink::new(
            "chart-transfer",
            "chart-inbound",
            "chart-outbound",
            6.,
        )],
    );
    let max = NonZeroU32::new(10).unwrap();
    let radar = RadarChart::new(
        "chart-radar",
        vec![
            RadarAxis::new("chart-radar-mon", "Monday", [0., -1.], max).expect("Valid Monday axis"),
            RadarAxis::new("chart-radar-tue", "Tuesday", [0.86, 0.5], max)
                .expect("Valid Tuesday axis"),
            RadarAxis::new("chart-radar-wed", "Wednesday", [-0.86, 0.5], max)
                .expect("Valid Wednesday axis"),
        ],
    )
    .render(&[RadarSeries::new(
        "chart-week",
        "Current week",
        vec![4, tuesday, 5],
    )]);
    let cards = [Some(radar), line, area, stacked, pie, candles, sankey]
        .into_iter()
        .map(|chart| {
            let chart = chart.expect("Render the valid chart sample data");
            foundation_ui_runtime::html! { <Stack class="explorer-chart-case" spacing="8">{chart}</Stack> }
        })
        .collect::<Vec<_>>();
    foundation_ui_runtime::html! {
        <Stack class="explorer-chart-cases">
            <Stack class="explorer-chart-case" spacing="8">{signed}{update}</Stack>
            {cards}
        </Stack>
    }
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
