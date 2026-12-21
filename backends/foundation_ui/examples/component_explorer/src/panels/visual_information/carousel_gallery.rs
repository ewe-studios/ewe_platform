//! Keep each gallery example independent of the chart preview.
use super::{
    sample_actions, Carousel, CarouselAxis, CarouselDirection, CarouselState, Ctx, Html,
    NonZeroUsize, Site,
};
use crate::document::{input_error, with_state};
use foundation_ui::components::Button;
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError},
    view::{typed_action_reference, RenderPlatform},
};
use std::borrow::Cow;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Group {
    Basic,
    Custom,
    Multiple,
    Vertical,
    Looping,
    Controlled,
}

impl Group {
    const ALL: [Self; 6] = [
        Self::Basic,
        Self::Custom,
        Self::Multiple,
        Self::Vertical,
        Self::Looping,
        Self::Controlled,
    ];
    const fn id(self) -> &'static str {
        match self {
            Self::Basic => "carousel-horizontal",
            Self::Custom => "carousel-custom-controls",
            Self::Multiple => "carousel-multiple",
            Self::Vertical => "carousel-vertical",
            Self::Looping => "carousel-looped",
            Self::Controlled => "carousel-controlled",
        }
    }
    fn copy(self, ctx: &Ctx) -> (Cow<'static, str>, Cow<'static, str>) {
        match self {
            Self::Basic => (
                foundation_i18n::text!(ctx, "Basic"),
                foundation_i18n::text!(ctx, "Browse one full-width item at a time with Left and Right."),
            ),
            Self::Custom => (
                foundation_i18n::text!(ctx, "Custom controls"),
                foundation_i18n::text!(ctx, "Replace control content and accessibility labels while retaining navigation behavior."),
            ),
            Self::Multiple => (
                foundation_i18n::text!(ctx, "Multiple items"),
                foundation_i18n::text!(ctx, "A fractional flex basis shows several items at once. Pair the content's negative margin with matching item padding to tune the gap between them."),
            ),
            Self::Vertical => (
                foundation_i18n::text!(ctx, "Vertical"),
                foundation_i18n::text!(ctx, "Use Up and Down to navigate a vertical carousel."),
            ),
            Self::Looping => (
                foundation_i18n::text!(ctx, "Looping"),
                foundation_i18n::text!(ctx, "Looping navigation wraps from the last slide to the first."),
            ),
            Self::Controlled => (
                foundation_i18n::text!(ctx, "Controlled"),
                foundation_i18n::text!(ctx, "The selected index is owned by application state and can be changed programmatically."),
            ),
        }
    }
    const fn count(self) -> usize {
        match self {
            Self::Looping => 4,
            Self::Multiple => 5,
            _ => 3,
        }
    }
    const fn visible(self) -> usize {
        match self {
            Self::Multiple => 3,
            Self::Vertical => 2,
            _ => 1,
        }
    }
    const fn positions(self) -> usize {
        self.count() - self.visible() + 1
    }
    const fn extent(self) -> &'static str {
        match self {
            Self::Vertical => "kit-carousel-tall",
            Self::Multiple => "kit-carousel-row",
            _ => "kit-carousel-square",
        }
    }
    fn card(self, n: usize) -> Html {
        let name = format!("{}-slide-{n}", self.id());
        let label = format!("{name}-label");
        let text = n.to_string();
        let (card, number) = match self {
            Self::Vertical => ("kit-carousel-tall-item", "kit-carousel-tall-number"),
            Self::Multiple => ("kit-carousel-small-item", "kit-carousel-small-number"),
            _ => ("kit-carousel-square", "kit-carousel-number"),
        };
        let class = format!("kit-carousel-card {card}");
        foundation_ui_runtime::html! {
            <Stack id={name} class={class} align="center">
                <Text id={label} class={number}>{text}</Text>
            </Stack>
        }
    }
    fn viewport(self, state: CarouselState) -> Html {
        let axis = if self == Self::Vertical {
            CarouselAxis::Vertical
        } else {
            CarouselAxis::Horizontal
        };
        let gap = match self {
            Self::Multiple => 4,
            Self::Vertical => 16,
            _ => 0,
        };
        let items = (1..=self.count()).map(|index| self.card(index)).collect();
        let viewport = Carousel::viewport(
            self.id(),
            axis,
            state,
            NonZeroUsize::new(self.visible()).expect("Show at least one card"),
            gap,
            self == Self::Looping,
            items,
        );
        sample_actions::with_class(viewport, self.extent())
    }
}

#[derive(Debug)]
pub(super) struct Gallery {
    positions: [CarouselState; 6],
    size: usize,
    menu: bool,
}

impl Default for Gallery {
    fn default() -> Self {
        let mut positions = [CarouselState::default(); 6];
        positions[Group::Controlled as usize].select(1, Group::Controlled.positions());
        Self {
            positions,
            size: 2,
            menu: false,
        }
    }
}

const SIZES: [(&str, &str, &str); 4] = [
    ("carousel-size-xsmall", "XSmall", "kit-carousel-xs"),
    ("carousel-size-small", "Small", "kit-carousel-small"),
    ("carousel-size-medium", "Medium", "kit-carousel-medium"),
    ("carousel-size-large", "Large", "kit-carousel-large"),
];

impl Gallery {
    fn activate(&mut self, name: &str, event: &str) -> Option<()> {
        if event == "tap" {
            if name == "story-size" {
                self.menu = !self.menu;
                return Some(());
            }
            if let Some(index) = SIZES.iter().position(|size| size.0 == name) {
                if !self.menu {
                    return None;
                }
                self.size = index;
                self.menu = false;
                return Some(());
            }
        }
        let (group, command) = match name {
            "controlled-first" => (Group::Controlled, "first"),
            "controlled-last" => (Group::Controlled, "last"),
            _ => Group::ALL.into_iter().find_map(|item| {
                let command = name.strip_prefix(item.id())?.strip_prefix('-')?;
                Some((item, command))
            })?,
        };
        let count = group.positions();
        let position = &mut self.positions[group as usize];
        let destination = match (event, command) {
            ("carousel-first", "previous") | ("tap", "first") => 0,
            ("carousel-last", "next") | ("tap", "last") => count - 1,
            ("tap", "previous" | "next") => {
                let direction = if command == "next" {
                    CarouselDirection::Next
                } else {
                    CarouselDirection::Previous
                };
                position.destination(count, direction, group == Group::Looping)?
            }
            ("tap", value) if group == Group::Basic => {
                let page = value.strip_prefix("page-")?.parse::<usize>().ok()?;
                (1..=count).contains(&page).then(|| page - 1)?
            }
            _ => return None,
        };
        position.select(destination, count);
        self.menu = false;
        Some(())
    }

    fn size_menu<const SERVER: bool>(&self, ctx: &Ctx) -> Html {
        let size = SIZES[self.size].1;
        let caption = foundation_i18n::text!(ctx, "Size: {size}", size = size);
        let trigger = button::<SERVER>("story-size", caption)
            .with_utility_classes("accordion-tool button-tool kit-carousel-tool center-face menu-trigger selected-face")
            .with_selected(self.menu)
            .render(true);
        let choices = self.menu.then(|| {
            let items = SIZES.iter().enumerate().map(|(index, &(id, label, _))| {
                button::<SERVER>(id, label)
                    .with_selected(index == self.size)
                    .with_utility_classes("menu-item accordion-option avatar-choice selected-face")
                    .render(true)
            }).collect::<Vec<_>>();
            foundation_ui_runtime::html! {
                <Stack id="carousel-size-menu" class="menu-entries button-demo-menu popup-anchor-story-size popup-top-right">{items}</Stack>
            }
        });
        foundation_ui_runtime::html! {
            <Stack class="accordion-end" axis="horizontal" spacing="0">
                <Stack class="menu" spacing="0">{trigger}{choices}</Stack>
            </Stack>
        }
    }

    fn arrow<const SERVER: bool>(&self, ctx: &Ctx, group: Group, next: bool) -> Html {
        let action = if next { "next" } else { "previous" };
        let id = format!("{}-{action}", group.id());
        let enabled = self.positions[group as usize]
            .destination(
                group.positions(),
                if next {
                    CarouselDirection::Next
                } else {
                    CarouselDirection::Previous
                },
                group == Group::Looping,
            )
            .is_some();
        let direction = match (group, next) {
            (Group::Vertical, false) => "top",
            (Group::Vertical, true) => "bottom",
            (_, false) => "left",
            (_, true) => "right",
        };
        let size = SIZES[self.size].2;
        let custom = group == Group::Custom;
        let shape = if custom {
            format!("{size}-pill")
        } else {
            format!("{size}-icon")
        };
        let dim = if enabled { "" } else { " kit-carousel-dim" };
        let classes = format!("kit-carousel-button center-face carousel-{action} kit-carousel-round {shape} {size}{dim}");
        let wrapper = format!("carousel-arrow-{direction} kit-carousel-offset hover-group");
        let tooltip = format!("{id}-tooltip");
        if custom {
            let caption = if next {
                foundation_i18n::text!(ctx, "Forward")
            } else {
                foundation_i18n::text!(ctx, "Back")
            };
            let tip = if next {
                foundation_i18n::text!(ctx, "Next project")
            } else {
                foundation_i18n::text!(ctx, "Previous project")
            };
            let control = button::<SERVER>(id, caption)
                .with_utility_classes(classes)
                .render(enabled);
            let control = with_label(control, tip.clone());
            return foundation_ui_runtime::html! {
                <Stack class={wrapper}>{control}<Text id={tooltip} class="hover-tooltip">{tip}</Text></Stack>
            };
        }
        let glyph = match (group, next) {
            (Group::Vertical, false) => "/explorer-media/chevron-up.svg",
            (Group::Vertical, true) => "/explorer-media/chevron-down.svg",
            (_, false) => "/explorer-media/chevron-left.svg",
            (_, true) => "/explorer-media/chevron-right.svg",
        };
        let label = if next {
            foundation_i18n::text!(ctx, "Next slide")
        } else {
            foundation_i18n::text!(ctx, "Previous slide")
        };
        let icon_id = format!("{id}-icon");
        let span = ["12", "14", "16", "24"][self.size];
        let icon = foundation_ui_runtime::html! {
            <Image id={icon_id} source={glyph} class="icon-tint decorative-icon kit-carousel-glyph" width={span} height={span}/>
        };
        let control = button::<SERVER>(id, label.clone())
            .with_utility_classes(classes)
            .render_with_content(icon, enabled);
        foundation_ui_runtime::html! {<Stack class={wrapper}>{control}<Text id={tooltip} class="hover-tooltip">{label}</Text></Stack>}
    }

    fn footer<const SERVER: bool>(&self, ctx: &Ctx, group: Group) -> Option<Html> {
        let first = self.positions[group as usize].current(group.positions())? + 1;
        match group {
            Group::Basic => {
                let pages = (1..=3).map(|number| {
                    let id = format!("carousel-horizontal-page-{number}");
                    let edge = match number {
                        1 => "carousel-first",
                        3 => "carousel-last",
                        _ => "",
                    };
                    let selected = number == first;
                    let fill = if selected { "kit-carousel-current" } else { "" };
                    let size = SIZES[self.size].2;
                    let class = format!("kit-carousel-button {size}-icon selected-face center-face {size} {edge} {fill}");
                    let label = foundation_i18n::text!(ctx, "Go to slide {number}", number = number);
                    let control = button::<SERVER>(id, number.to_string())
                        .with_selected(selected)
                        .with_utility_classes(class)
                        .render(true);
                    with_label(control, label)
                }).collect::<Vec<_>>();
                Some(
                    foundation_ui_runtime::html! { <Stack axis="horizontal" spacing="8">{pages}</Stack> },
                )
            }
            Group::Controlled => {
                let status = foundation_i18n::text!(ctx, "Selected slide: {first}", first = first);
                let start = button::<SERVER>("controlled-first", foundation_i18n::text!(ctx, "Go to first"))
                    .with_utility_classes(
                        "kit-carousel-button kit-carousel-medium kit-carousel-pill center-face carousel-first",
                    )
                    .render(true);
                let end = button::<SERVER>("controlled-last", foundation_i18n::text!(ctx, "Go to last"))
                    .with_utility_classes(
                        "kit-carousel-button kit-carousel-medium kit-carousel-pill center-face carousel-last",
                    )
                    .render(true);
                Some(foundation_ui_runtime::html! {
                    <Stack axis="horizontal" spacing="8" align="center">
                        <Text id="carousel-controlled-report" class="kit-carousel-report">{status}</Text>{start}{end}
                    </Stack>
                })
            }
            _ => None,
        }
    }

    fn section<const SERVER: bool>(&self, ctx: &Ctx, group: Group) -> Html {
        let id = group.id();
        let frame = format!("{id}-frame");
        let region = format!("{id}-group");
        let title = format!("{id}-title");
        let caption = format!("{id}-description");
        let (heading, copy) = group.copy(ctx);
        let (axis, direction, layout) = if group == Group::Vertical {
            ("vertical", "carousel-vertical", "carousel-controls-y")
        } else {
            ("horizontal", "carousel-horizontal", "carousel-controls-x")
        };
        let class = format!("kit-carousel-frame carousel-clip {direction}");
        let layout = format!("{layout} {}", group.extent());
        let spacing = if group == Group::Controlled {
            "12"
        } else {
            "16"
        };
        let viewport = group.viewport(self.positions[group as usize]);
        let previous = self.arrow::<SERVER>(ctx, group, false);
        let next = self.arrow::<SERVER>(ctx, group, true);
        let footer = self.footer::<SERVER>(ctx, group);
        foundation_ui_runtime::html! {
            <Stack class="kit-carousel-section" spacing="0">
                <Text id={title} class="kit-carousel-heading">{heading}</Text>
                <Text id={caption} class="kit-carousel-description">{copy}</Text>
                <Stack id={frame} class={class} align="center" spacing={spacing}>
                    <Stack id={region} class={layout} axis={axis} align="center" spacing="0">
                        {viewport}{previous}{next}
                    </Stack>
                    {footer}
                </Stack>
            </Stack>
        }
    }

    pub(super) fn render<const SERVER: bool>(&self, ctx: &Ctx) -> Html {
        let size = self.size_menu::<SERVER>(ctx);
        let sections = Group::ALL
            .into_iter()
            .map(|group| self.section::<SERVER>(ctx, group))
            .collect::<Vec<_>>();
        foundation_ui_runtime::html! {
            <Stack id="carousel-demo" class="kit-carousel-section" spacing="16">
                {size}
                <Stack class="kit-carousel-section" spacing="40">{sections}</Stack>
            </Stack>
        }
    }
}

fn with_label(mut control: Html, label: Cow<'static, str>) -> Html {
    if let Some((_, value)) = control
        .attributes
        .iter_mut()
        .find(|(key, _)| key.name() == Some("a11y_label"))
    {
        *value = label.into();
    }
    control
}

fn button<const SERVER: bool>(
    id: impl Into<String>,
    label: impl Into<foundation_ui_runtime::view::template_types::HtmlText>,
) -> Button {
    let id = id.into();
    let action = if SERVER {
        typed_action_reference::<Remote, String>()
    } else {
        typed_action_reference::<Local, String>()
    };
    let control = Button::new(id.clone(), label, action).with_value(id);
    if SERVER {
        control.with_action_state()
    } else {
        control
    }
}

fn activate<const SERVER: bool, T>(
    ctx: &Context,
    token: &str,
    event: &Interaction<T>,
) -> ActionResult {
    with_state::<SERVER, _>(ctx, token, |document, _| {
        let site = Site::for_panel(document, "Carousel")?;
        let id = event.input_value.as_str();
        if !matches!(site, Site::Detail) || !site.owns(document, id, event) {
            return Err(input_error("Use a visible Carousel control"));
        }
        document
            .panel_state
            .visuals
            .examples
            .activate(id, &event.event_name)
            .ok_or_else(|| input_error("Choose an available slide"))?;
        site.replace::<SERVER>(ctx, document, "Carousel")
    })?
}

struct Local;
struct Remote;

#[foundation_ui_runtime::view_defaults(name = "browse_explorer_carousel")]
impl RenderPlatform for Local {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The selected group updates immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        activate::<false, _>(ctx, "", &event)
    }
}

impl RenderPlatform for Remote {
    type State = String;
    type Input = String;
    const NAME: &'static str = "browse_explorer_carousel";
    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The selected group updates immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
        activate::<true, _>(ctx, &event.state, &event)
    }
}
pub(super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    if SERVER {
        actions.register(Remote)
    } else {
        actions.register(Local)
    }
}
