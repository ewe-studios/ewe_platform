//! Demonstrate native visual information with local sample data.

use std::num::{NonZeroU32, NonZeroUsize};

use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;
use foundation_ui::components::{
    charts::{
        BarFill, BarOrigin, Candle, CandlestickChart, CartesianChart, ChartCategory, ChartSeries,
        LineShape, PieChart, PieSlice, RadarStyle, SankeyChart, SankeyLink, SankeyNode,
    },
    menus::{Menu, MenuCommand, MenuEntry},
    overlays::{Shimmer, Spinner},
    visuals::{
        Avatar, AvatarGroup, Badge, BadgeColor, BadgeContent, BadgeSize, BarChart, BarValue,
        DescriptionEntry, DescriptionList, DrawingCommand, DrawingMark, Icon, Marker,
        MarkerAlignment, MarkerVariant, RadarAxis, RadarChart, RadarSeries, Tag, TagShape,
        TagStyle, TagVariant,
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

mod carousel_gallery;
mod chart_card;
mod chart_replay;
pub(crate) use chart_replay::chart_toolbar;

#[path = "image.rs"]
mod image;
#[path = "tag_examples.rs"]
mod tag_examples;

const VISITS: &str = "/explorer-media/visits.png";
const TREND: &str = "/explorer-media/trend.png";
const SHARES: &str = "/explorer-media/shares.png";
const UNAVAILABLE: &str = "/explorer-media/unavailable.png";
const INVALID_PORTRAIT: &str = "/explorer-media/invalid-portrait.png";
// The gallery shows at most five portraits. Keep the remaining Kit identities in source order.
const PORTRAITS: [(&str, Option<&str>); 11] = [
    ("5518", Some("/explorer-media/avatar-jason.png")),
    ("28998859", Some("/explorer-media/avatar-28998859.png")),
    ("20092316", Some("/explorer-media/avatar-20092316.jpg")),
    ("22312482", Some("/explorer-media/avatar-22312482.jpg")),
    ("150917089", Some("/explorer-media/avatar-150917089.png")),
    ("20337280", None),
    ("629429", None),
    ("583231", None),
    ("1264109", None),
    ("2936367", None),
    ("1253486", None),
];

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
    portrait: Portrait,
    avatar_size: AvatarSize,
    avatar_menu_open: bool,
    badge_count: Option<usize>,
    badge_size: BadgeSize,
    badge_menu_open: bool,
    carousel: CarouselState,
    examples: carousel_gallery::Gallery,
    looping: bool,
    vertical_carousel: bool,
    multiple: bool,
    chart_increased: bool,
    chart_generation: u64,
    description_vertical: bool,
    description_bordered: bool,
    icon_alternate: bool,
    searched: bool,
    loading: Loading,
    tag_size: tag_examples::Size,
    tag_menu: bool,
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
            ("Avatar", "fail") => state.portrait = state.portrait.toggle(Portrait::Failed),
            ("Avatar", "remove") => state.portrait = state.portrait.toggle(Portrait::Removed),
            ("Avatar", "current-size") => state.avatar_menu_open = !state.avatar_menu_open,
            ("Avatar", "reset") => {
                state.avatar_menu_open = false;
                state.portrait = Portrait::Loaded;
                state.avatar_size = AvatarSize::Medium;
            }
            ("Avatar", choice) => {
                state.avatar_size = AVATAR_SIZES
                    .into_iter()
                    .find(|(id, _)| *id == choice)
                    .ok_or_else(|| input_error("Choose an avatar size"))?
                    .1;
                state.avatar_menu_open = false;
            }
            ("Badge", choice) => state.change_badge(choice)?,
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
            ("Chart", "replay") => state.chart_generation = state.chart_generation.wrapping_add(1),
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
            ("Tag", "size") => state.tag_menu = !state.tag_menu,
            ("Tag", command) if state.tag_size.change(command) => state.tag_menu = false,
            _ => return Err(input_error("Choose a visual sample command")),
        }
        Ok(Update::Replace)
    }
}

pub(super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    carousel_gallery::register::<SERVER>(actions)?;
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
    surface: MountSurface,
    site: Site,
    key: &'static str,
) -> Html {
    let state = &doc.panel_state.visuals;
    let detail = matches!(site, Site::Detail);
    let sample = match key {
        "Avatar" => avatar::<SERVER>(state, ctx, detail, surface),
        "Badge" => badge::<SERVER>(state, ctx, detail),
        "Carousel" if detail => return state.examples.render::<SERVER>(ctx),
        "Carousel" => carousel_preview::<SERVER>(state, ctx),
        "Chart" if detail => return chart::<SERVER>(state, ctx, true),
        "Chart" => chart::<SERVER>(state, ctx, false),
        "DescriptionList" => descriptions::<SERVER>(state, ctx, detail),
        "Icon" => icon::<SERVER>(state, ctx, detail),
        "Image" => picture::<SERVER>(state, ctx, detail),
        "Marker" => marker::<SERVER>(state, ctx, detail),
        "Tag" => tag_examples::render::<SERVER>(state.tag_size, state.tag_menu),
        _ => unreachable!("An active visual panel has a registered renderer"),
    };
    let reset = (detail && !matches!(key, "Avatar" | "Badge" | "Chart"))
        .then(|| b::<SERVER>(key, "reset", foundation_i18n::text!(ctx, "Reset")));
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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Portrait {
    #[default]
    Loaded,
    Failed,
    Removed,
}

impl Portrait {
    fn toggle(self, next: Self) -> Self {
        if self == next {
            Self::Loaded
        } else {
            next
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum AvatarSize {
    XSmall,
    Small,
    #[default]
    Medium,
    Large,
}

const AVATAR_SIZES: [(&str, AvatarSize); 4] = [
    ("size-xsmall", AvatarSize::XSmall),
    ("size-small", AvatarSize::Small),
    ("size-medium", AvatarSize::Medium),
    ("size-large", AvatarSize::Large),
];

impl AvatarSize {
    fn class(self) -> &'static str {
        match self {
            Self::XSmall => "avatar-xs",
            Self::Small => "avatar-sm",
            Self::Medium => "avatar-md",
            Self::Large => "avatar-lg",
        }
    }
}

fn size_toolbar<const SERVER: bool>(
    key: &'static str,
    size: AvatarSize,
    open: bool,
    ctx: &Ctx,
) -> Html {
    let label = |option| match option {
        AvatarSize::XSmall => foundation_i18n::text!(ctx, "XSmall"),
        AvatarSize::Small => foundation_i18n::text!(ctx, "Small"),
        AvatarSize::Medium => foundation_i18n::text!(ctx, "Medium"),
        AvatarSize::Large => foundation_i18n::text!(ctx, "Large"),
    };
    let size_label = foundation_i18n::text!(ctx, "Size");
    let current = format!("{size_label}: {}", label(size));
    let choices = AVATAR_SIZES
        .into_iter()
        .map(|(command, option)| {
            let item = MenuCommand::new(
                sample_actions::name(key, command),
                label(option),
                sample_actions::action::<SERVER, Visuals>(),
                sample_actions::value(key, command),
            )
            .with_checked(size == option);
            MenuEntry::Command(if SERVER {
                item.with_action_state()
            } else {
                item
            })
        })
        .collect();
    let trigger = sample_actions::button::<SERVER, Visuals>(key, "current-size", current)
        .with_utility_classes("kit-alert-trigger avatar-size-trigger");
    let mut menu = Menu::new(
        sample_actions::name(key, "size-menu"),
        size_label,
        trigger,
        choices,
    )
    .render(open);
    if let Some(entries) = menu.children.get_mut(1) {
        for choice in &mut entries.children {
            crate::catalog::sample_class(choice, "accordion-option avatar-choice");
        }
        crate::catalog::sample_class(
            entries,
            &format!(
                "accordion-menu popup-anchor-{} popup-top-right",
                sample_actions::name(key, "current-size")
            ),
        );
    }
    foundation_ui_runtime::html! {
        <Stack axis="horizontal" class="avatar-toolbar">{menu}</Stack>
    }
}

fn avatar_placeholders(size: AvatarSize) -> Html {
    use DrawingCommand::{Close, Cubic, Line, Move};
    // Center the Kit User and Building2 outlines at 60 percent of the portrait diameter.
    let p = |x: f32, y: f32| [0.2 + x / 40., 0.2 + y / 40.];
    let icon = |id: &'static str, label: &'static str, commands| {
        Icon::new(id, label)
            .with_utility_classes(format!("avatar-placeholder {}", size.class()))
            .render_inline(vec![DrawingMark {
                name: id.to_owned(),
                color: 0xFFFF_FFFF,
                stroke_width: 0.05,
                commands,
            }])
            .expect("Avatar placeholders use finite coordinates")
    };
    // A quarter circle uses control points 0.552285 radii from its endpoints.
    let user = icon(
        "avatar-user",
        "User",
        vec![
            Move(p(19., 21.)),
            Line(p(19., 19.)),
            Cubic(p(19., 16.791), p(17.209, 15.), p(15., 15.)),
            Line(p(9., 15.)),
            Cubic(p(6.791, 15.), p(5., 16.791), p(5., 19.)),
            Line(p(5., 21.)),
            Move(p(12., 3.)),
            Cubic(p(14.209, 3.), p(16., 4.791), p(16., 7.)),
            Cubic(p(16., 9.209), p(14.209, 11.), p(12., 11.)),
            Cubic(p(9.791, 11.), p(8., 9.209), p(8., 7.)),
            Cubic(p(8., 4.791), p(9.791, 3.), p(12., 3.)),
            Close,
        ],
    );
    let building = icon(
        "avatar-building",
        "Building",
        vec![
            Move(p(10., 12.)),
            Line(p(14., 12.)),
            Move(p(10., 8.)),
            Line(p(14., 8.)),
            Move(p(14., 21.)),
            Line(p(14., 18.)),
            Cubic(p(14., 16.895), p(13.105, 16.), p(12., 16.)),
            Cubic(p(10.895, 16.), p(10., 16.895), p(10., 18.)),
            Line(p(10., 21.)),
            Move(p(6., 10.)),
            Line(p(4., 10.)),
            Cubic(p(2.895, 10.), p(2., 10.895), p(2., 12.)),
            Line(p(2., 19.)),
            Cubic(p(2., 20.105), p(2.895, 21.), p(4., 21.)),
            Line(p(20., 21.)),
            Cubic(p(21.105, 21.), p(22., 20.105), p(22., 19.)),
            Line(p(22., 9.)),
            Cubic(p(22., 7.895), p(21.105, 7.), p(20., 7.)),
            Line(p(18., 7.)),
            Move(p(6., 21.)),
            Line(p(6., 5.)),
            Cubic(p(6., 3.895), p(6.895, 3.), p(8., 3.)),
            Line(p(16., 3.)),
            Cubic(p(17.105, 3.), p(18., 3.895), p(18., 5.)),
            Line(p(18., 21.)),
        ],
    );
    let initials = sample_actions::with_class(
        Avatar::new("avatar-initials", "Jason Lee").render(None),
        &format!("avatar-initials {}", size.class()),
    );
    foundation_ui_runtime::html! {
        <Stack id="avatar-fallback-frame" axis="horizontal" spacing="16" class="avatar-portrait-frame avatar-row">{initials}{user}{building}</Stack>
    }
}

fn portrait_group(
    group: &'static str,
    total: usize,
    limit: usize,
    ellipsis: bool,
    size: AvatarSize,
) -> Html {
    let members = PORTRAITS[..total]
        .iter()
        .enumerate()
        .map(|(index, &(_, source))| {
            (
                Avatar::new(format!("avatar-{group}-{}", index + 1), ""),
                source.map(Into::into),
            )
        })
        .collect::<Vec<_>>();
    let mut row = AvatarGroup::new(
        format!("avatar-{group}"),
        NonZeroUsize::new(limit).expect("Show at least one portrait"),
    )
    .render(&members);
    let overlap = match size {
        AvatarSize::XSmall => "avatar-overlap-xs",
        AvatarSize::Small => "avatar-overlap-sm",
        AvatarSize::Medium => "avatar-overlap-md",
        AvatarSize::Large => "avatar-overlap-lg",
    };
    row.children = row
        .children
        .into_iter()
        .enumerate()
        .map(|(index, member)| {
            let member = sample_actions::with_class(member, size.class());
            if index == 0 {
                member
            } else {
                sample_actions::with_class(member, overlap)
            }
        })
        .collect();
    if ellipsis && total > limit {
        row.children.push(sample_actions::with_class(
            Avatar::new("avatar-ellipsis", "⋯").render(None),
            &format!("avatar-dots {}", size.class()),
        ));
    }
    // Paint the first portrait last. Reverse the layout to preserve the reading order.
    row.children.reverse();
    sample_actions::with_class(row, "avatar-portraits")
}

fn portrait_preview<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let size = AvatarSize::Medium;
    let source = match state.portrait {
        Portrait::Loaded => PORTRAITS[0].1,
        Portrait::Failed => Some(INVALID_PORTRAIT),
        Portrait::Removed => None,
    };
    let avatar = sample_actions::with_class(
        Avatar::new("avatar-jason", "Jason Lee").render(source.map(Into::into)),
        size.class(),
    );
    let avatar = if state.portrait == Portrait::Loaded {
        avatar
    } else {
        sample_actions::with_class(avatar, "avatar-initials")
    };
    let remove_label = if state.portrait == Portrait::Removed {
        foundation_i18n::text!(ctx, "Restore image")
    } else {
        foundation_i18n::text!(ctx, "Remove image")
    };
    let remove = b::<SERVER>("Avatar", "remove", remove_label);
    let fail = b::<SERVER>(
        "Avatar",
        "fail",
        foundation_i18n::text!(ctx, "Change portrait"),
    );
    let reset = b::<SERVER>("Avatar", "reset", foundation_i18n::text!(ctx, "Reset"));
    let anonymous = sample_actions::with_class(
        Avatar::new("avatar-anonymous", "").render(PORTRAITS[1].1.map(Into::into)),
        size.class(),
    );
    let initials = sample_actions::with_class(
        Avatar::new("avatar-initials", "Jason Lee").render(None),
        "avatar-initials avatar-md",
    );
    foundation_ui_runtime::html! {
        <Stack spacing="8" class="avatar-preview">
            <Stack axis="horizontal" spacing="8" class="avatar-row">{avatar}{anonymous}{initials}</Stack>
            <Stack axis="horizontal" spacing="6" class="avatar-row">{remove}{fail}{reset}</Stack>
        </Stack>
    }
}

fn avatar<const SERVER: bool>(
    state: &State,
    ctx: &Ctx,
    detail: bool,
    surface: MountSurface,
) -> Html {
    if !detail {
        return portrait_preview::<SERVER>(state, ctx);
    }
    let size = state.avatar_size;
    let avatar = sample_actions::with_class(
        Avatar::new("avatar-jason", "Jason Lee").render(PORTRAITS[0].1.map(Into::into)),
        size.class(),
    );
    let toolbar = size_toolbar::<SERVER>("Avatar", size, state.avatar_menu_open, ctx);
    let picture = |id: &'static str, index: usize, class| {
        sample_actions::with_class(
            Avatar::new(id, "").render(PORTRAITS[index].1.map(Into::into)),
            class,
        )
    };
    let anonymous = picture("avatar-anonymous", 1, size.class());
    let placeholders = avatar_placeholders(size);
    let upper = portrait_group("default", 6, 3, false, size);
    let lower = portrait_group("limited", 11, 5, true, size);
    let lower = if surface == MountSurface::Native && size == AvatarSize::Large {
        // Five overlapping portraits span 304 points. Leave four points before the 80-point overflow indicator.
        let row = sample_actions::with_class(lower, "avatar-large-row");
        foundation_ui_runtime::html! {
            <Scroll id="avatar-limited-scroll" class="avatar-group-scroll">{row}</Scroll>
        }
    } else {
        lower
    };
    let shape = picture("avatar-shape", 0, "avatar-shape");
    let style = picture("avatar-style", 2, "avatar-style");
    let image_title = foundation_i18n::text!(ctx, "Image");
    let fallback_title = foundation_i18n::text!(ctx, "Fallback");
    let group_title = foundation_i18n::text!(ctx, "Group");
    let shape_title = foundation_i18n::text!(ctx, "Custom shape");
    let style_title = foundation_i18n::text!(ctx, "Custom style");
    let image_help = foundation_i18n::text!(ctx, "Use an image when one is available.");
    let fallback_help =
        foundation_i18n::text!(ctx, "Show initials or an icon when no image is available.");
    let group_help =
        foundation_i18n::text!(ctx, "Groups can limit visible avatars and show overflow.");
    let shape_help = foundation_i18n::text!(ctx, "Set an explicit size and corner radius.");
    let style_help = foundation_i18n::text!(ctx, "Add borders and shadows to the image.");
    foundation_ui_runtime::html! {
        <Stack class="avatar-examples">
            {toolbar}
            <Text id="avatar-image-heading" class="avatar-heading">{image_title}</Text>
            <Text id="avatar-image-description" class="avatar-description">{image_help}</Text>
            <Stack id="avatar-image-frame" axis="horizontal" spacing="16" class="avatar-portrait-frame avatar-row">{avatar}{anonymous}</Stack>
            <Text id="avatar-fallback-heading" class="avatar-heading">{fallback_title}</Text>
            <Text id="avatar-fallback-description" class="avatar-description">{fallback_help}</Text>
            {placeholders}
            <Text id="avatar-group-heading" class="avatar-heading">{group_title}</Text>
            <Text id="avatar-group-description" class="avatar-description">{group_help}</Text>
            <Stack id="avatar-group-frame" spacing="20" align="center" class="avatar-portrait-frame">{upper}{lower}</Stack>
            <Text id="avatar-shape-heading" class="avatar-heading">{shape_title}</Text>
            <Text id="avatar-shape-description" class="avatar-description">{shape_help}</Text>
            <Stack id="avatar-shape-frame" class="avatar-portrait-frame">{shape}</Stack>
            <Text id="avatar-style-heading" class="avatar-heading">{style_title}</Text>
            <Text id="avatar-style-description" class="avatar-description">{style_help}</Text>
            <Stack id="avatar-style-frame" class="avatar-portrait-frame">{style}</Stack>
        </Stack>
    }
}

const BADGE_SIZES: [(&str, BadgeSize); 4] = [
    ("size-xsmall", BadgeSize::XSmall),
    ("size-small", BadgeSize::Small),
    ("size-medium", BadgeSize::Medium),
    ("size-large", BadgeSize::Large),
];

impl State {
    fn change_badge(&mut self, command: &str) -> Result<(), ErrorTrace<ActionError>> {
        match command {
            "count" => {
                self.badge_count = Some(if self.unread() == 3 { 103 } else { 3 });
            }
            "clear" => self.badge_count = Some(0),
            "current-size" => self.badge_menu_open = !self.badge_menu_open,
            "reset" => {
                self.badge_menu_open = false;
                self.badge_count = None;
                self.badge_size = BadgeSize::Medium;
            }
            choice => {
                self.badge_menu_open = false;
                self.badge_size = BADGE_SIZES
                    .into_iter()
                    .find(|(id, _)| *id == choice)
                    .ok_or_else(|| input_error("Choose a badge size"))?
                    .1;
            }
        }
        Ok(())
    }

    fn unread(&self) -> usize {
        self.badge_count.unwrap_or(3)
    }
}

fn badge_count(value: usize) -> BadgeContent {
    BadgeContent::Count { value, maximum: 99 }
}

fn badge<const SERVER: bool>(state: &State, ctx: &Ctx, detail: bool) -> Html {
    if detail {
        let size = match state.badge_size {
            BadgeSize::XSmall => AvatarSize::XSmall,
            BadgeSize::Small => AvatarSize::Small,
            BadgeSize::Medium => AvatarSize::Medium,
            BadgeSize::Large => AvatarSize::Large,
        };
        let toolbar = size_toolbar::<SERVER>("Badge", size, state.badge_menu_open, ctx);
        let examples = badge_examples(state.badge_size);
        return foundation_ui_runtime::html! {
            <Stack class="avatar-examples">{toolbar}{examples}</Stack>
        };
    }
    let count = state.unread();
    let label = foundation_i18n::text!(ctx, "{count} unread messages", count = count);
    let inbox = b::<SERVER>("Badge", "count", foundation_i18n::text!(ctx, "Inbox"));
    let badge = Badge::new("badge-unread", label).render(inbox, badge_count(count));
    let clear = b::<SERVER>("Badge", "clear", foundation_i18n::text!(ctx, "Clear"));
    let reset = b::<SERVER>("Badge", "reset", foundation_i18n::text!(ctx, "Reset"));
    let pin = Badge::new("badge-pinned", "Pinned").render(
        foundation_ui_runtime::html! { <Text id="badge-document">Document</Text> },
        BadgeContent::Icon(pin_glyph()),
    );
    let available = Badge::new("badge-available", "Available").render(
        badge_avatar("badge-portrait", "Sara Li", 0, BadgeSize::Small),
        BadgeContent::Dot,
    );
    foundation_ui_runtime::html! {
        <Stack spacing="8" align="start">
            <Stack axis="horizontal" spacing="16" class="avatar-row" align="center">{badge}{available}{pin}</Stack>
            <Stack axis="horizontal" spacing="8" class="avatar-row">{clear}{reset}</Stack>
        </Stack>
    }
}

fn badge_avatar(id: &'static str, person: &'static str, index: usize, size: BadgeSize) -> Html {
    let class = match size {
        BadgeSize::XSmall => "avatar-xs",
        BadgeSize::Small => "avatar-sm",
        BadgeSize::Medium => "avatar-md",
        BadgeSize::Large => "avatar-lg",
    };
    sample_actions::with_class(
        Avatar::new(id, person).render(PORTRAITS[index].1.map(Into::into)),
        class,
    )
}

fn badge_symbol(id: &str, symbol: &str, size: BadgeSize) -> Html {
    let dimension = match size {
        BadgeSize::XSmall | BadgeSize::Small => "8",
        BadgeSize::Medium => "10",
        BadgeSize::Large => "14",
    };
    let name = format!("{id}-glyph");
    let source = format!("/explorer-media/{symbol}.svg");
    foundation_ui_runtime::html! {<Image id={name} class="icon-tint badge-symbol" source={source} width={dimension} height={dimension}/>}
}

fn notification_icon(key: &str, label: &'static str, size: BadgeSize) -> Html {
    let dimension = match size {
        BadgeSize::XSmall => "12",
        BadgeSize::Small => "14",
        BadgeSize::Medium => "16",
        BadgeSize::Large => "24",
    };
    let id = format!("badge-{key}-glyph");
    let name = format!("badge-{key}-art");
    let source = format!("/explorer-media/{key}.svg");
    foundation_ui_runtime::html! {
        <Stack id={id}>
            <Image id={name} class="icon-tint badge-ink" a11y_label={label} source={source} width={dimension} height={dimension}/>
        </Stack>
    }
}

fn badge_examples(size: BadgeSize) -> Html {
    use BadgeColor::{Blue, Cyan, Green, Red, Yellow};
    let indicator = |id: &'static str, label: &'static str, color| {
        Badge::new(id, label).with_size(size).with_color(color)
    };
    let sara = |id| badge_avatar(id, "Sara Li", 0, size);
    let status = |id, label, color, symbol, portrait| {
        indicator(id, label, color)
            .with_icon_overlay()
            .render(portrait, BadgeContent::Icon(badge_symbol(id, symbol, size)))
    };
    let (bell, inbox) = notification_badges(size);
    let first = indicator("badge-first-count", "3 messages for Sara Li", Red)
        .render(sara("badge-first-avatar"), badge_count(3));
    let second = indicator("badge-second-count", "103 messages for Alex Kim", Red).render(
        badge_avatar("badge-second-avatar", "Alex Kim", 1, size),
        badge_count(103),
    );
    let check = status(
        "badge-check",
        "Verified",
        Cyan,
        "check",
        sara("badge-check-avatar"),
    );
    let star = status(
        "badge-star",
        "Favorite",
        Yellow,
        "star",
        badge_avatar("badge-star-avatar", "Mia Chen", 2, size),
    );
    let dot = indicator("badge-available", "Available", Red)
        .render(sara("badge-portrait"), BadgeContent::Dot);
    let blue = indicator("badge-blue-count", "3 new updates", Blue)
        .render(sara("badge-blue-avatar"), badge_count(3));
    let green = indicator("badge-green-dot", "Active", Green)
        .render(sara("badge-green-avatar"), BadgeContent::Dot);
    let nested_check = indicator("badge-nested-check-count", "212 messages", Red)
        .with_size(BadgeSize::Large)
        .render(
            status(
                "badge-nested-check",
                "Verified account",
                Cyan,
                "check",
                sara("badge-verified-avatar"),
            ),
            badge_count(212),
        );
    let nested_star = indicator("badge-nested-star-count", "2 messages", Green)
        .with_size(BadgeSize::Large)
        .render(
            status(
                "badge-nested-star",
                "Favorite account",
                Yellow,
                "star",
                badge_avatar("badge-favorite-avatar", "Mia Chen", 2, BadgeSize::Large),
            ),
            badge_count(2),
        );
    let nested_asterisk = indicator("badge-nested-asterisk-count", "3 messages", Green).render(
        status(
            "badge-nested-asterisk",
            "Important account",
            Green,
            "asterisk",
            badge_avatar("badge-important-avatar", "Sam Lee", 3, size),
        ),
        badge_count(3),
    );
    let nested_sun = indicator("badge-nested-sun-dot", "Online", Red).render(
        status(
            "badge-nested-sun",
            "Daytime",
            Red,
            "sun",
            badge_avatar("badge-day-avatar", "Jo Park", 4, BadgeSize::Small),
        ),
        BadgeContent::Dot,
    );
    foundation_ui_runtime::html! {
        <Stack class="avatar-examples">
            <Text id="badge-icon-heading" class="avatar-heading">Icon</Text>
            <Stack id="badge-icon-box" axis="horizontal" spacing="16" class="avatar-portrait-frame avatar-row">{bell}{inbox}</Stack>
            <Text id="badge-count-heading" class="avatar-heading">Count</Text>
            <Stack id="badge-count-box" axis="horizontal" spacing="16" class="avatar-portrait-frame avatar-row">{first}{second}</Stack>
            <Text id="badge-badge-icon-heading" class="avatar-heading">Badge icon</Text>
            <Stack id="badge-badge-icon-box" axis="horizontal" spacing="16" class="avatar-portrait-frame avatar-row">{check}{star}</Stack>
            <Text id="badge-dot-heading" class="avatar-heading">Dot</Text>
            <Stack id="badge-dot-box" axis="horizontal" spacing="16" class="avatar-portrait-frame avatar-row">{dot}</Stack>
            <Text id="badge-color-heading" class="avatar-heading">Color</Text>
            <Stack id="badge-color-box" axis="horizontal" spacing="16" class="avatar-portrait-frame avatar-row">{blue}{green}</Stack>
            <Text id="badge-nested-heading" class="avatar-heading">Nested</Text>
            <Stack id="badge-nested-box" axis="horizontal" spacing="16" class="avatar-portrait-frame avatar-row">{nested_check}{nested_star}{nested_asterisk}{nested_sun}</Stack>
        </Stack>
    }
}

fn carousel_preview<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let direction = if state.vertical_carousel {
        CarouselAxis::Vertical
    } else {
        CarouselAxis::Horizontal
    };
    let control = Carousel::new(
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
    let control = control.with_pagination(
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
    let image_class = "explorer-carousel-preview-image";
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
    let options = {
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
        let reset = b::<SERVER>("Carousel", "reset", foundation_i18n::text!(ctx, "Reset"));
        foundation_ui_runtime::html! { <Stack class="kit-carousel-options" axis="horizontal" spacing="8">{looping}{vertical}{multiple}{reset}</Stack> }
    };
    foundation_ui_runtime::html! { <Stack spacing="8">{sample}{options}</Stack> }
}

fn chart<const SERVER: bool>(state: &State, ctx: &Ctx, detail: bool) -> Html {
    let tuesday: u32 = if !detail && state.chart_increased {
        9
    } else {
        7
    };
    let signed = BarChart::new("chart-signed", "chart-visit-summary", "Daily visits").render(&[
        BarValue::new("chart-monday", "Monday", 4),
        BarValue::new("chart-tuesday", "Tuesday", i64::from(tuesday)),
        BarValue::new("chart-adjustment", "Adjustment", -3),
    ]);
    if detail {
        let mut gallery = chart_families(tuesday, signed);
        chart_replay::animate(&mut gallery, state.chart_generation);
        return gallery;
    }
    let update = b::<SERVER>(
        "Chart",
        "update",
        foundation_i18n::text!(ctx, "Increase Tuesday visits"),
    );
    let reset = b::<SERVER>("Chart", "reset", foundation_i18n::text!(ctx, "Reset"));
    foundation_ui_runtime::html! { <Stack spacing="8">{signed}{update}{reset}</Stack> }
}

use chart_card::chart_card;

fn chart_group(first: &str, cards: Vec<Html>) -> Html {
    let id = format!("chart-{first}-group");
    foundation_ui_runtime::html! { <Stack id={id} class="explorer-chart-cases" axis="horizontal">{cards}</Stack> }
}

fn chart_families(tuesday: u32, signed: Html) -> Html {
    let stacked = chart_group("area-stacked", vec![visitors_card()]);
    let pies = pie_charts();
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
        <Stack class="chart-families" spacing="16">
            {stacked}{pies}
            <Stack class="chart-rule"/>{radars}
            <Stack class="chart-rule"/>{bars}
            <Stack class="chart-rule"/>{lines}
            <Stack class="chart-rule"/>{areas}
            <Stack class="chart-rule"/>{candles}
            <Stack class="chart-rule"/>{flows}
        </Stack>
    }
}

fn visitors_card() -> Html {
    #[derive(serde::Deserialize)]
    struct Day {
        date: String,
        desktop: u32,
        mobile: u32,
    }

    let days: Vec<Day> = serde_json::from_str(include_str!(
        "../../../../../../.workbenches/foundation_ui_platforms/checks/desktop-chart-review/fixtures/daily-devices.json"
    ))
    .expect("Read daily visitor counts");
    let dates = days
        .iter()
        .map(|day| ChartCategory::new(day.date.replace(' ', "-"), day.date.clone()))
        .collect();
    let desktop = ChartSeries::new(
        "chart-area-stacked-series",
        "Desktop",
        days.iter().map(|day| f64::from(day.desktop)).collect(),
    );
    let mobile = ChartSeries::new(
        "chart-area-stacked-mobile",
        "Mobile",
        days.iter().map(|day| f64::from(day.mobile)).collect(),
    );
    // Both series measure visitors from zero even though the card name includes "stacked".
    let visitors = CartesianChart::new("chart-area-stacked", "Visitors", dates)
        .with_smoothing()
        .with_gradient()
        .with_area_palette(vec![0x3b82_f673, 0x1d4e_d873])
        .area(&[desktop, mobile], false)
        .expect("Draw daily visits for both devices");
    let week = |slice: &[Day]| {
        slice
            .iter()
            .map(|day| day.desktop + day.mobile)
            .sum::<u32>()
    };
    let latest = days.len() - 7;
    let previous = week(&days[latest - 7..latest]);
    let drop = 100. * (1. - f64::from(week(&days[latest..])) / f64::from(previous));
    let ticks = days.iter().skip(7).step_by(8).map(|day| day.date.clone());
    chart_card::daily(
        visitors,
        ticks,
        format!("Trending down by {drop:.1}% this week"),
        format!(
            "{}K visitors over the last three months",
            (week(&days) + 500) / 1000
        ),
    )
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
        let sample = BarChart::new(id.clone(), format!("{id}-summary"), title.to_owned())
            .with_style(origin, fill, key == "bar-rounded")
            .render(&[
                BarValue::new(format!("{id}-mon"), "Monday", 4),
                BarValue::new(format!("{id}-tue"), "Tuesday", i64::from(tuesday)),
                BarValue::new(format!("{id}-wed"), "Wednesday", 5),
            ]);
        chart_card(key, sample)
    };
    chart_group(
        "bar",
        vec![
            chart_replay::monthly("bar"),
            chart_card("signed", signed),
            chart_replay::devices(),
            chart_replay::monthly("bar-rounded"),
            bar("bar-bottom", "Bottom aligned", Bottom, Solid),
            bar("bar-top", "Top aligned", Top, Solid),
            bar("bar-left", "Left aligned", Left, Solid),
            bar("bar-right", "Right aligned", Right, Solid),
            chart_replay::monthly("bar-negative"),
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
        list: [AnnualStatement; 2],
    }
    #[derive(serde::Deserialize)]
    struct AnnualStatement {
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

pub(super) const PANELS: &[Panel] = &[
    Panel::new(
        "Avatar",
        |ctx| foundation_i18n::text!(ctx, "Avatar"),
        |ctx| {
            foundation_i18n::text!(
                ctx,
                "Represent a person or organization with an image or fallback."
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
                "A red dot that indicates the number of unread messages."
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
                "A carousel for browsing a set of related items with keyboard and pointer navigation."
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
        |ctx| {
            foundation_i18n::text!(
                ctx,
                "A short item that can be used to categorize or label content."
            )
        },
        "visual-description",
        Category::Visuals,
        [render::<false>, render::<true>],
    ),
];

fn pie_charts() -> Html {
    chart_group(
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
    )
}

fn notification_badges(size: BadgeSize) -> (Html, Html) {
    use BadgeColor::Red;
    let indicator = |id: &'static str, label: &'static str, color| {
        Badge::new(id, label).with_size(size).with_color(color)
    };
    let bell = indicator("badge-bell-count", "3 notifications", Red)
        .render(notification_icon("bell", "Bell", size), badge_count(3));
    let inbox = indicator("badge-inbox-count", "103 inbox messages", Red).render(
        notification_icon("inbox", "Inbox tray", size),
        badge_count(103),
    );

    (bell, inbox)
}
