//! Render the Kit `Icon` gallery with all six sections matching the reference.

use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError},
    view::{template_types::Html, typed_action_reference, RenderPlatform},
};

use crate::{
    components::{
        menus::{Menu, MenuCommand, MenuEntry},
        overlays::{Spinner, SpinnerEasing, SpinnerIcon, SpinnerSize},
        visuals::Icon,
        Button,
    },
    stories::explorer::{
        catalog::replace_sample_target,
        document::{input_error, with_state},
        panels::Site,
    },
};

const INITIAL_REPORT: &str = "Choose a button or menu item to try the icon slots.";

#[derive(Debug)]
pub(in super::super) struct Gallery {
    report: &'static str,
    actions_open: bool,
}

impl Default for Gallery {
    fn default() -> Self {
        Self {
            report: INITIAL_REPORT,
            actions_open: false,
        }
    }
}

struct LocalIcon;
struct ServerIcon;

#[foundation_ui_runtime::view_defaults(name = "explorer_icon_gallery")]
impl RenderPlatform for LocalIcon {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The icon gallery action queues its update immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        handle::<false, _>(ctx, "", &event)
    }
}

impl RenderPlatform for ServerIcon {
    type State = String;
    type Input = String;
    const NAME: &'static str = "explorer_icon_gallery";

    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The icon gallery action queues its update immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
        handle::<true, _>(ctx, &event.state, &event)
    }
}

pub(in super::super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    if SERVER {
        actions.register(ServerIcon)
    } else {
        actions.register(LocalIcon)
    }
}

fn action<const SERVER: bool>() -> String {
    if SERVER {
        typed_action_reference::<ServerIcon, String>()
    } else {
        typed_action_reference::<LocalIcon, String>()
    }
}

fn handle<const SERVER: bool, T>(
    ctx: &Context,
    token: &str,
    event: &Interaction<T>,
) -> ActionResult {
    with_state::<SERVER, _>(ctx, token, |document, _| {
        let site = Site::for_panel(document, "Icon")?;
        if !matches!(event.event_name.as_str(), "tap" | "click") {
            return Err(input_error("Activate an Icon gallery control"));
        }
        let owns_search_btn = site.owns(document, "icon-search", event);
        let owns_actions = site.owns(document, "icon-actions", event);
        let owns_search_menu = site.owns(document, "icon-actions-search", event);
        let owns_searching = site.owns(document, "icon-searching", event);
        let owns_muted = site.owns(document, "icon-btn-muted", event);
        let owns_danger = site.owns(document, "icon-btn-danger", event);
        let owns_success = site.owns(document, "icon-btn-success", event);
        let owns_counter = site.owns(document, "icon-custom-counter", event);
        let gallery = &mut document.panel_state.visuals.icon_gallery;
        match event.input_value.as_str() {
            "search-button" if owns_search_btn => {
                gallery.report = "Search selected from the button.";
                gallery.actions_open = false;
                site.refresh::<SERVER>(ctx, document, "Icon", &["icon-result"])?;
                replace_sample_target::<SERVER>(ctx, document, "Icon", site, "icon-actions-menu")
            }
            "actions" if owns_actions => {
                gallery.actions_open = !gallery.actions_open;
                replace_sample_target::<SERVER>(ctx, document, "Icon", site, "icon-actions-menu")
            }
            "search-menu" if owns_search_menu => {
                gallery.report = "Search selected from the menu.";
                gallery.actions_open = false;
                site.refresh::<SERVER>(ctx, document, "Icon", &["icon-result"])?;
                replace_sample_target::<SERVER>(ctx, document, "Icon", site, "icon-actions-menu")
            }
            "searching" if owns_searching => Ok(()),
            "heart-muted" if owns_muted => Ok(()),
            "heart-danger" if owns_danger => Ok(()),
            "heart-success" if owns_success => Ok(()),
            "custom-counter" if owns_counter => Ok(()),
            _ => Err(input_error("Choose an Icon gallery command")),
        }
    })?
}

impl Gallery {
    pub(in super::super) fn render<const SERVER: bool>(&self) -> Html {
        let act = action::<SERVER>();
        let svg_section = self.render_svg_bytes::<SERVER>(&act);
        let clone_section = render_cloning();
        let set_section = render_icon_set();
        let color_section = render_colors();
        let buttons_section = render_icon_buttons::<SERVER>(&act);
        let custom_section = render_custom_size::<SERVER>(&act);

        foundation_ui_runtime::html! {
            <Stack id="icon-gallery" class="kit-icon-page" spacing="48">
                {svg_section}
                {clone_section}
                {set_section}
                {color_section}
                {buttons_section}
                {custom_section}
            </Stack>
        }
    }

    fn render_svg_bytes<const SERVER: bool>(&self, act: &str) -> Html {
        let small_lens = Icon::new("icon-svg-small", "")
            .with_size(14)
            .with_utility_classes("kit-icon-ink")
            .render_inline(Icon::search_marks(0x1717_17FF))
            .expect("Valid search lens marks");
        let large_lens = Icon::new("icon-svg-large", "")
            .with_size(24)
            .with_utility_classes("kit-icon-primary")
            .render_inline(Icon::search_marks(0x1717_17FF))
            .expect("Valid search lens marks");

        let btn_lens = Icon::new("icon-search-glyph", "")
            .with_size(16)
            .with_utility_classes("kit-icon-ink")
            .render_inline(Icon::search_marks(0x1717_17FF))
            .expect("Valid search lens marks");
        let mut search_btn = Button::new("icon-search", "Search", act.to_owned())
            .with_value("search-button")
            .with_utility_classes("kit-icon-btn");
        if SERVER {
            search_btn = search_btn.with_action_state();
        }
        let search = search_btn.render_with_icons(
            Some(btn_lens),
            None,
            None,
            "8",
            "kit-icon-btn-face",
            true,
        );

        let loader = Spinner::new("icon-searching-spinner", "Searching")
            .with_size(SpinnerSize::Medium)
            .with_icon(SpinnerIcon::LoaderCircle)
            .with_easing(SpinnerEasing::EaseInOut)
            .with_color_class("kit-icon-ink")
            .render();
        let mut searching_btn = Button::new("icon-searching", "Searching", act.to_owned())
            .with_value("searching")
            .with_utility_classes("kit-icon-btn kit-icon-btn-loading");
        if SERVER {
            searching_btn = searching_btn.with_action_state();
        }
        let searching = searching_btn.render_with_icons(
            Some(loader),
            None,
            None,
            "8",
            "kit-icon-btn-face",
            true,
        );

        let actions_trigger = Button::new("icon-actions", "Actions", act.to_owned())
            .with_value("actions")
            .with_utility_classes("kit-icon-btn");
        let actions_trigger = if SERVER {
            actions_trigger.with_action_state()
        } else {
            actions_trigger
        };
        let search_cmd = MenuCommand::new(
            "icon-actions-search",
            "Search",
            act.to_owned(),
            "search-menu",
        )
        .with_icon("/explorer-media/button-search.svg", 16);
        let search_cmd = if SERVER {
            search_cmd.with_action_state()
        } else {
            search_cmd
        };
        let actions_menu = Menu::new(
            "icon-actions-menu",
            "Actions",
            actions_trigger,
            vec![MenuEntry::Command(search_cmd)],
        )
        .with_rich_items(true)
        .with_popup_id("icon-actions-popup")
        .with_popup_anchor("icon-actions")
        .with_popup_classes("kit-icon-actions-popup popover dismiss-on-trigger")
        .render(self.actions_open);

        section(
            "icon-svg",
            "SVG bytes",
            "Embedded icons share the same sizing, colors, and loading behavior.",
            foundation_ui_runtime::html! {
                <Stack class="kit-icon-svg-col" align="start" spacing="12">
                    <Stack id="icon-svg-row" axis="horizontal" align="center" spacing="16" class="kit-icon-row">
                        {small_lens}
                        {large_lens}
                        {search}
                        {searching}
                        {actions_menu}
                    </Stack>
                    <Text id="icon-result" class="kit-icon-result">{self.report}</Text>
                </Stack>
            },
        )
    }
}

fn render_cloning() -> Html {
    let arrow = Icon::arrow_up_marks(0x1717_17FF);
    let clone_arrow = Icon::new("icon-clone-arrow", "")
        .with_size(24)
        .with_rotation_deg(90.0)
        .with_utility_classes("kit-icon-ink")
        .render_inline(arrow.clone())
        .expect("Valid rotated arrow marks");
    let entity_arrow = Icon::new("icon-entity-arrow", "")
        .with_size(24)
        .with_rotation_deg(90.0)
        .with_utility_classes("kit-icon-ink")
        .render_inline(arrow)
        .expect("Valid rotated arrow marks");

    section(
        "icon-clone",
        "Cloning and views",
        "Both arrows retain their SVG bytes and 90° rotation.",
        foundation_ui_runtime::html! {
            <Stack id="icon-clone-row" axis="horizontal" align="center" spacing="16" class="kit-icon-row">
                <Text id="icon-clone-label" class="kit-icon-label">{"Clone"}</Text>
                {clone_arrow}
                <Text id="icon-entity-label" class="kit-icon-label">{"Entity"}</Text>
                {entity_arrow}
            </Stack>
        },
    )
}

fn render_icon_set() -> Html {
    let symbols = [
        ("icon-set-info", "Info", "/explorer-media/info.svg"),
        ("icon-set-map", "Map", "/explorer-media/map.svg"),
        ("icon-set-bot", "Bot", "/explorer-media/bot.svg"),
        ("icon-set-github", "GitHub", "/explorer-media/github.svg"),
        ("icon-set-calendar", "Calendar", "/explorer-media/calendar.svg"),
        ("icon-set-globe", "Globe", "/explorer-media/globe.svg"),
        ("icon-set-heart", "Heart", "/explorer-media/heart.svg"),
    ]
    .map(|(id, label, asset)| {
        Icon::new(id, label)
            .with_size(18)
            .with_utility_classes("icon-tint kit-icon-ink")
            .render(asset)
    })
    .to_vec();

    section(
        "icon-set",
        "Icons",
        "Common interface symbols from the bundled icon set.",
        foundation_ui_runtime::html! {
            <Stack id="icon-set-row" axis="horizontal" align="center" spacing="16" class="kit-icon-row">
                {symbols}
            </Stack>
        },
    )
}

fn render_colors() -> Html {
    let maximize = Icon::new("icon-color-maximize", "Maximize")
        .with_size(24)
        .with_utility_classes("icon-tint kit-icon-green")
        .render("/explorer-media/maximize.svg");
    let minimize = Icon::new("icon-color-minimize", "Minimize")
        .with_size(24)
        .with_utility_classes("icon-tint kit-icon-red")
        .render("/explorer-media/minimize.svg");

    section(
        "icon-color",
        "Color",
        "Icons inherit semantic foreground colors.",
        foundation_ui_runtime::html! {
            <Stack id="icon-color-row" axis="horizontal" align="center" spacing="16" class="kit-icon-row">
                {maximize}
                {minimize}
            </Stack>
        },
    )
}

fn render_icon_buttons<const SERVER: bool>(act: &str) -> Html {
    let items = [
        (
            "icon-btn-muted",
            "Favorite",
            "heart-muted",
            "/explorer-media/heart.svg",
            "kit-icon-muted",
        ),
        (
            "icon-btn-danger",
            "Disabled favorite",
            "heart-danger",
            "/explorer-media/heart-off.svg",
            "kit-icon-red",
        ),
        (
            "icon-btn-success",
            "Active favorite",
            "heart-success",
            "/explorer-media/heart.svg",
            "kit-icon-green",
        ),
    ]
    .map(|(id, label, cmd, asset, color_class)| {
        let icon = Icon::new(format!("{id}-glyph"), "")
            .with_size(24)
            .with_utility_classes(format!("icon-tint {color_class}"))
            .render(asset);
        let mut btn = Button::new(id, label, act.to_owned())
            .with_value(cmd)
            .with_utility_classes("kit-icon-ghost-btn");
        if SERVER {
            btn = btn.with_action_state();
        }
        btn.render_with_content(icon, true)
    })
    .to_vec();

    section(
        "icon-buttons",
        "Icon Buttons",
        "Icons can be used as compact button content.",
        foundation_ui_runtime::html! {
            <Stack id="icon-buttons-row" axis="horizontal" align="center" spacing="16" class="kit-icon-row">
                {items}
            </Stack>
        },
    )
}

fn render_custom_size<const SERVER: bool>(act: &str) -> Html {
    let mut counter = Button::new("icon-custom-counter", "10", act.to_owned())
        .with_value("custom-counter")
        .with_utility_classes("kit-icon-counter-btn");
    if SERVER {
        counter = counter.with_action_state();
    }
    section(
        "icon-custom",
        "Custom Size",
        "Explicit dimensions support dense controls and counters.",
        counter.render(true),
    )
}

fn section(id: &str, title: &str, description: &str, body: Html) -> Html {
    let heading = format!("{id}-heading");
    let caption = format!("{id}-description");
    let frame = format!("{id}-frame");
    let title = title.to_owned();
    let description = description.to_owned();
    foundation_ui_runtime::html! {
        <Stack id={id.to_owned()} class="kit-icon-section" spacing="0">
            <Text id={heading} class="kit-icon-heading">{title}</Text>
            <Text id={caption} class="kit-icon-caption">{description}</Text>
            <Stack id={frame} class="kit-icon-frame" align="center">
                {body}
            </Stack>
        </Stack>
    }
}
