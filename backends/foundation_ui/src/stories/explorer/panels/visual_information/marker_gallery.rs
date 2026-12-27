//! Render the Kit `Marker` gallery with all ten sections and 34 rows.

use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError},
    view::{template_types::Html, typed_action_reference, RenderPlatform},
};

use crate::{
    components::{
        overlays::{
            Shimmer, ShimmerColor, ShimmerDirection, ShimmerSpread, ShimmerStyle, Spinner,
            SpinnerIcon, SpinnerSize,
        },
        visuals::{Icon, Marker, MarkerAlignment, MarkerVariant},
        Button,
    },
    stories::explorer::{
        document::{input_error, with_state},
        panels::Site,
    },
};

struct LocalMarker;
struct ServerMarker;

#[foundation_ui_runtime::view_defaults(name = "explorer_marker_gallery")]
impl RenderPlatform for LocalMarker {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The marker gallery action completes immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        handle::<false, _>(ctx, "", &event)
    }
}

impl RenderPlatform for ServerMarker {
    type State = String;
    type Input = String;
    const NAME: &'static str = "explorer_marker_gallery";

    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The marker gallery action completes immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
        handle::<true, _>(ctx, &event.state, &event)
    }
}

pub(in super::super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    if SERVER {
        actions.register(ServerMarker)
    } else {
        actions.register(LocalMarker)
    }
}

fn action<const SERVER: bool>() -> String {
    if SERVER {
        typed_action_reference::<ServerMarker, String>()
    } else {
        typed_action_reference::<LocalMarker, String>()
    }
}

fn handle<const SERVER: bool, T>(
    ctx: &Context,
    token: &str,
    event: &Interaction<T>,
) -> ActionResult {
    with_state::<SERVER, _>(ctx, token, |document, _| {
        let _site = Site::for_panel(document, "Marker")?;
        if !matches!(event.event_name.as_str(), "tap" | "click") {
            return Err(input_error("Activate a Marker control"));
        }
        match event.input_value.as_str() {
            "retry-send" | "open-draft" | "Marker/documentation-link" => Ok(()),
            _ => Err(input_error("Choose a Marker gallery control")),
        }
    })?
}

fn glyph(id: &'static str, asset: &'static str, color_class: &'static str) -> Html {
    Icon::new(id, "")
        .with_size(16)
        .with_utility_classes(format!("icon-tint kit-marker-icon {color_class}"))
        .render(asset)
}

fn small_spinner(id: &'static str) -> Html {
    Spinner::new(id, "Loading")
        .with_size(SpinnerSize::XSmall)
        .with_icon(SpinnerIcon::Loader)
        .with_color_class("kit-marker-muted-ink")
        .render()
}

fn shimmer_text(id: &'static str, text: &'static str, style: ShimmerStyle, running: bool) -> Html {
    Shimmer::new(id, text)
        .with_style(style)
        .with_running(running)
        .with_utility_classes("kit-marker-shimmer")
        .render()
}

pub(in super::super) fn render<const SERVER: bool>() -> Html {
    let act = action::<SERVER>();
    let sections = vec![
        render_variants(),
        render_alignment::<SERVER>(&act),
        render_status(),
        render_with_icon(),
        render_loading_styles(),
        render_shimmer_settings(),
        render_separator(),
        render_border(),
        render_links_and_buttons::<SERVER>(&act),
        render_custom_style(),
    ];

    foundation_ui_runtime::html! {
        <Stack id="marker-sample" class="kit-marker-page" spacing="40">
            {sections}
        </Stack>
    }
}

fn render_variants() -> Html {
    let plain = Marker::new("marker-variants-plain", "marker-variants-plain-text")
        .with_appearance(MarkerAlignment::Start, MarkerVariant::Plain)
        .with_utility_classes("kit-marker-row")
        .with_status_classes("kit-marker-muted-ink")
        .render("Plain status update", None, None);
    let separator = Marker::new("marker-variants-separator", "marker-variants-separator-text")
        .with_appearance(MarkerAlignment::Center, MarkerVariant::Separator)
        .with_utility_classes("kit-marker-row")
        .with_status_classes("kit-marker-muted-ink")
        .with_separator_classes("kit-marker-line")
        .render("Earlier messages", None, None);
    let border = Marker::new("marker-variants-border", "marker-variants-border-text")
        .with_appearance(MarkerAlignment::Start, MarkerVariant::Border)
        .with_utility_classes("kit-marker-row kit-marker-border-row")
        .with_status_classes("kit-marker-muted-ink")
        .render("Unread messages", None, None);

    section(
        "marker-variants",
        "Variants",
        "Choose a plain row, a centered separator, or a bordered boundary.",
        "16",
        vec![plain, separator, border],
    )
}

fn render_alignment<const SERVER: bool>(act: &str) -> Html {
    let leading = Marker::new("marker-align-leading", "marker-align-leading-text")
        .with_appearance(MarkerAlignment::Start, MarkerVariant::Plain)
        .with_utility_classes("kit-marker-row")
        .with_status_classes("kit-marker-muted-ink")
        .render("Leading by default", None, None);
    let encrypted = Marker::new("marker-align-encrypted", "marker-align-encrypted-text")
        .with_appearance(MarkerAlignment::Center, MarkerVariant::Plain)
        .with_utility_classes("kit-marker-row")
        .with_status_classes("kit-marker-muted-ink")
        .render(
            "Messages are end-to-end encrypted",
            Some(glyph("marker-align-encrypted-icon", "/explorer-media/info.svg", "kit-marker-muted-ink")),
            None,
        );
    let stopped = Marker::new("marker-align-stopped", "marker-align-stopped-text")
        .with_appearance(MarkerAlignment::Center, MarkerVariant::Plain)
        .with_utility_classes("kit-marker-row kit-marker-wrap-row")
        .with_status_classes("kit-marker-muted-ink kit-marker-center-wrap")
        .render(
            "The answer was stopped before it finished. Edit the question or ask again, and a long notice wraps around its center.",
            None,
            None,
        );

    let mut retry = Button::new("marker-retry-send", "Retry", act.to_owned())
        .with_value("retry-send")
        .with_utility_classes("kit-marker-inline-btn");
    if SERVER {
        retry = retry.with_action_state();
    }
    let failed = Marker::new("marker-align-failed", "marker-align-failed-text")
        .with_appearance(MarkerAlignment::Center, MarkerVariant::Plain)
        .with_utility_classes("kit-marker-row")
        .with_status_classes("kit-marker-muted-ink")
        .with_trailing(retry.render(true))
        .render("The message could not be sent.", None, None);

    let delivered = Marker::new("marker-align-delivered", "marker-align-delivered-text")
        .with_appearance(MarkerAlignment::End, MarkerVariant::Plain)
        .with_utility_classes("kit-marker-row")
        .with_status_classes("kit-marker-muted-ink")
        .render("Delivered", None, None);
    let today = Marker::new("marker-align-today", "marker-align-today-text")
        .with_appearance(MarkerAlignment::End, MarkerVariant::Separator)
        .with_utility_classes("kit-marker-row")
        .with_status_classes("kit-marker-muted-ink")
        .with_separator_classes("kit-marker-line")
        .render("Today", None, None);

    section(
        "marker-alignment",
        "Alignment",
        "Center a system notice or trail a delivery state; Separator centers by default.",
        "12",
        vec![leading, encrypted, stopped, failed, delivered, today],
    )
}

fn render_status() -> Html {
    let online = Marker::new("marker-status-online", "marker-status-online-text")
        .with_utility_classes("kit-marker-row")
        .with_status_classes("kit-marker-success-ink")
        .render(
            "Online",
            Some(glyph("marker-status-online-icon", "/explorer-media/circle-check.svg", "kit-marker-success-ink")),
            None,
        );
    let typing = Marker::new("marker-status-typing", "marker-status-typing-text")
        .with_utility_classes("kit-marker-row")
        .with_status_classes("kit-marker-muted-ink")
        .render(
            "Alice is typing…",
            None,
            Some(small_spinner("marker-status-typing-spinner")),
        );
    let unread = Marker::new("marker-status-unread", "marker-status-unread-text")
        .with_utility_classes("kit-marker-row")
        .with_status_classes("kit-marker-muted-ink")
        .render(
            "Unread notifications",
            Some(glyph("marker-status-unread-icon", "/explorer-media/bell.svg", "kit-marker-muted-ink")),
            None,
        );
    let failed = Marker::new("marker-status-failed", "marker-status-failed-text")
        .with_utility_classes("kit-marker-row")
        .with_status_classes("kit-marker-danger-ink")
        .render(
            "Message could not be delivered",
            Some(glyph("marker-status-failed-icon", "/explorer-media/info.svg", "kit-marker-danger-ink")),
            None,
        );

    section(
        "marker-status-sec",
        "Status",
        "Compose icons, spinners, and labels without a fixed status model.",
        "12",
        vec![online, typing, unread, failed],
    )
}

fn render_with_icon() -> Html {
    let updated = Marker::new("marker-icon-updated", "marker-icon-updated-text")
        .with_utility_classes("kit-marker-row")
        .with_status_classes("kit-marker-muted-ink")
        .render(
            "Conversation details updated",
            Some(glyph("marker-icon-updated-icon", "/explorer-media/info.svg", "kit-marker-muted-ink")),
            None,
        );
    let pinned = Marker::new("marker-icon-pinned", "marker-icon-pinned-text")
        .with_utility_classes("kit-marker-row")
        .with_status_classes("kit-marker-muted-ink")
        .render(
            "Pinned for your team",
            Some(glyph("marker-icon-pinned-icon", "/explorer-media/star.svg", "kit-marker-muted-ink")),
            None,
        );
    let plain = Marker::new("marker-icon-none", "marker-icon-none-text")
        .with_utility_classes("kit-marker-row")
        .with_status_classes("kit-marker-muted-ink")
        .render("No icon is required", None, None);

    section(
        "marker-with-icon",
        "With icon",
        "Icons can communicate sender activity, notices, and saved items.",
        "12",
        vec![updated, pinned, plain],
    )
}

fn render_loading_styles() -> Html {
    let spinner_row = Marker::new("marker-loading-spinner", "marker-loading-spinner-text")
        .with_utility_classes("kit-marker-row")
        .with_status_classes("kit-marker-muted-ink")
        .render(
            "shadcn/ui · Loading messages…",
            None,
            Some(small_spinner("marker-loading-spinner-glyph")),
        );
    let thinking = Marker::new("marker-loading-thinking", "marker-loading-thinking-text")
        .with_utility_classes("kit-marker-row")
        .render_with_content(
            shimmer_text(
                "marker-loading-thinking-text",
                "ChatGPT · Thinking",
                ShimmerStyle::new(),
                true,
            ),
            None,
            None,
        );
    let exploring = Marker::new("marker-loading-exploring", "marker-loading-exploring-text")
        .with_utility_classes("kit-marker-row")
        .render_with_content(
            shimmer_text(
                "marker-loading-exploring-text",
                "正在探索 4 个文件…",
                ShimmerStyle::new(),
                true,
            ),
            Some(glyph(
                "marker-loading-exploring-icon",
                "/explorer-media/info.svg",
                "kit-marker-muted-ink",
            )),
            None,
        );
    let custom = Marker::new("marker-loading-custom", "marker-loading-custom-text")
        .with_utility_classes("kit-marker-row")
        .render_with_content(
            shimmer_text(
                "marker-loading-custom-text",
                "Custom color, width, and direction",
                ShimmerStyle::new()
                    .with_duration_ms(3000)
                    .with_color(ShimmerColor::Primary)
                    .with_spread(ShimmerSpread::Relative(0.45))
                    .with_direction(ShimmerDirection::Reverse),
                true,
            ),
            None,
            None,
        );
    let reusable = shimmer_text(
        "marker-loading-reusable",
        "Reusable shimmer without a Marker",
        ShimmerStyle::new(),
        true,
    );

    section(
        "marker-loading",
        "Loading styles",
        "Choose a spinner or a sweeping, ChatGPT-style text shimmer.",
        "16",
        vec![spinner_row, thinking, exploring, custom, reusable],
    )
}

fn render_shimmer_settings() -> Html {
    let rows = [
        (
            "marker-shimmer-faster",
            "Faster highlight sweep",
            ShimmerStyle::new().with_duration_ms(900),
            true,
        ),
        (
            "marker-shimmer-wider",
            "Wider highlight band",
            ShimmerStyle::new().with_spread(ShimmerSpread::Relative(0.55)),
            true,
        ),
        (
            "marker-shimmer-reverse",
            "Right-to-left sweep",
            ShimmerStyle::new().with_direction(ShimmerDirection::Reverse),
            true,
        ),
        (
            "marker-shimmer-primary",
            "Semantic primary highlight",
            ShimmerStyle::new().with_color(ShimmerColor::Primary),
            true,
        ),
        (
            "marker-shimmer-once",
            "Play the highlight once",
            ShimmerStyle::new().with_once(true),
            true,
        ),
        (
            "marker-shimmer-disabled",
            "Loading is disabled",
            ShimmerStyle::new(),
            false,
        ),
    ]
    .into_iter()
    .map(|(id, label, style, running)| {
        let text_id = format!("{id}-text");
        let content = Shimmer::new(text_id, label)
            .with_style(style)
            .with_running(running)
            .with_utility_classes("kit-marker-shimmer")
            .render();
        Marker::new(id, format!("{id}-status"))
            .with_utility_classes("kit-marker-row")
            .render_with_content(content, None, None)
    })
    .collect();

    section(
        "marker-shimmer-settings",
        "Shimmer settings",
        "Customize timing, highlight width, direction, and playback independently.",
        "12",
        rows,
    )
}

fn render_separator() -> Html {
    let today = Marker::new("marker-sep-today", "marker-sep-today-text")
        .with_appearance(MarkerAlignment::Center, MarkerVariant::Separator)
        .with_utility_classes("kit-marker-row")
        .with_status_classes("kit-marker-muted-ink")
        .with_separator_classes("kit-marker-line")
        .render("Today", None, None);
    let pinned = Marker::new("marker-sep-pinned", "marker-sep-pinned-text")
        .with_appearance(MarkerAlignment::Center, MarkerVariant::Separator)
        .with_utility_classes("kit-marker-row")
        .with_status_classes("kit-marker-muted-ink")
        .with_separator_classes("kit-marker-line-primary-35")
        .render(
            "Pinned messages",
            Some(glyph("marker-sep-pinned-icon", "/explorer-media/star.svg", "kit-marker-muted-ink")),
            None,
        );

    section(
        "marker-separator",
        "Separator",
        "Place a conversation boundary between two semantic lines.",
        "16",
        vec![today, pinned],
    )
}

fn render_border() -> Html {
    let unread = Marker::new("marker-border-unread", "marker-border-unread-text")
        .with_appearance(MarkerAlignment::Start, MarkerVariant::Border)
        .with_utility_classes("kit-marker-row kit-marker-border-row")
        .with_status_classes("kit-marker-muted-ink")
        .render(
            "3 unread messages",
            Some(glyph("marker-border-unread-icon", "/explorer-media/info.svg", "kit-marker-muted-ink")),
            None,
        );
    let replies = Marker::new("marker-border-replies", "marker-border-replies-text")
        .with_appearance(MarkerAlignment::Start, MarkerVariant::Border)
        .with_utility_classes("kit-marker-row kit-marker-border-primary-40")
        .with_status_classes("kit-marker-muted-ink")
        .render("New replies since your last visit", None, None);

    section(
        "marker-border",
        "Border",
        "Use a bottom edge for an unread or section boundary.",
        "12",
        vec![unread, replies],
    )
}

fn render_links_and_buttons<const SERVER: bool>(act: &str) -> Html {
    let mut doc_link = Button::new(
        "marker-documentation-link",
        "Open the component documentation",
        act.to_owned(),
    )
    .as_link("Marker/documentation-link")
    .with_utility_classes("kit-marker-doc-link");
    let mut open_draft = Button::new("marker-open-draft", "Open draft", act.to_owned())
        .with_value("open-draft")
        .with_utility_classes("kit-marker-ghost-btn");
    if SERVER {
        doc_link = doc_link.with_action_state();
        open_draft = open_draft.with_action_state();
    }

    let doc_row = Marker::new("marker-links-doc", "marker-links-doc-text")
        .with_utility_classes("kit-marker-row")
        .render_with_content(
            doc_link.render(true),
            Some(glyph("marker-links-doc-icon", "/explorer-media/info.svg", "kit-marker-muted-ink")),
            None,
        );
    let draft_row = Marker::new("marker-links-draft", "marker-links-draft-text")
        .with_utility_classes("kit-marker-row")
        .with_status_classes("kit-marker-muted-ink")
        .with_trailing(open_draft.render(true))
        .render(
            "A saved draft is ready",
            Some(glyph("marker-links-draft-icon", "/explorer-media/star.svg", "kit-marker-muted-ink")),
            None,
        );

    section(
        "marker-links",
        "Links and buttons",
        "Keep external destinations and in-app commands semantically distinct.",
        "12",
        vec![doc_row, draft_row],
    )
}

fn render_custom_style() -> Html {
    let pinned = Marker::new("marker-custom-pinned", "marker-custom-pinned-text")
        .with_utility_classes("kit-marker-row kit-marker-custom-surface")
        .with_status_classes("kit-marker-accent-ink")
        .render(
            "Pinned message",
            Some(glyph("marker-custom-pinned-icon", "/explorer-media/star.svg", "kit-marker-accent-ink")),
            None,
        );

    section(
        "marker-custom",
        "Custom style",
        "Caller refinements can replace spacing, color, and surface.",
        "12",
        vec![pinned],
    )
}

fn section(
    id: &str,
    title: &str,
    description: &str,
    spacing: &str,
    rows: Vec<Html>,
) -> Html {
    let heading = format!("{id}-heading");
    let caption = format!("{id}-description");
    let frame = format!("{id}-frame");
    let column = format!("{id}-column");
    let title = title.to_owned();
    let description = description.to_owned();
    let spacing = spacing.to_owned();
    foundation_ui_runtime::html! {
        <Stack id={id.to_owned()} class="kit-marker-section" spacing="0">
            <Text id={heading} class="kit-marker-heading">{title}</Text>
            <Text id={caption} class="kit-marker-caption">{description}</Text>
            <Stack id={frame} class="kit-marker-frame" align="center">
                <Stack id={column} class="kit-marker-column" spacing={spacing}>
                    {rows}
                </Stack>
            </Stack>
        </Stack>
    }
}
