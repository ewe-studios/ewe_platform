//! Render the Kit Message sections using `foundation_ui::components::messages`.

use crate::{
    components::{
        messages::{
            Bubble, BubbleAlignment, BubbleGroupPosition, BubbleReactionEdge, Message, MessageStyle,
        },
        overlays::Tooltip,
        visuals::{Avatar, AvatarSize, Icon},
        Button, Picture,
    },
    stories::explorer::document::{input_error, with_state, Document},
};
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError},
    view::{template_types::Html, typed_action_reference, RenderPlatform},
};

use super::Site;

#[derive(Debug, Default)]
pub(super) struct Gallery {
    failed_retried: bool,
}

impl Gallery {
    pub(super) fn render<const SERVER: bool>(&self) -> Html {
        let sections = vec![
            section(
                1,
                "Alignment",
                "The message owns alignment for all of its named slots.",
                "20",
                alignment(),
            ),
            section(
                2,
                "Avatar",
                "Use sender avatars, initials, or an empty slot to preserve alignment.",
                "20",
                avatar(),
            ),
            section(
                3,
                "Header and footer",
                "Compose sender metadata, timestamps, and delivery status explicitly.",
                "20",
                header_and_footer(),
            ),
            section(
                4,
                "Actions",
                "Keep copy, feedback, and retry actions keyboard-accessible.",
                "20",
                actions::<SERVER>(self.failed_retried),
            ),
            section(
                5,
                "Attachment",
                "Mix image previews, file attachments, and text within one message.",
                "20",
                attachment(),
            ),
            section(
                6,
                "Multiple bubbles",
                "A message can hold multiple surfaces, reactions, and long-form text.",
                "20",
                multiple_bubbles(),
            ),
            section(
                7,
                "Group",
                "Group consecutive messages while keeping each row composable.",
                "0",
                group(),
            ),
            section(
                8,
                "Custom style",
                "Every structural part accepts GPUI style refinements.",
                "0",
                custom_style(),
            ),
            section(
                9,
                "Ghost surface",
                "Typed ghost bubbles automatically remove metadata insets.",
                "0",
                ghost_surface(),
            ),
            section(
                10,
                "iMessage",
                "Cross-platform iMessage bubbles with grouped tail corners and delivery footers.",
                "12",
                imessage(),
            ),
            section(
                11,
                "Android Messages",
                "Cross-platform Material 3 bubbles with grouped inner corners and tonal surfaces.",
                "12",
                android_messages(),
            ),
        ];
        foundation_ui_runtime::html! {
            <Stack id="message-gallery" class="example-block" spacing="40">{sections}</Stack>
        }
    }
}

struct LocalRetry;
struct ServerRetry;

#[foundation_ui_runtime::view_defaults(name = "retry_explorer_message_action")]
impl RenderPlatform for LocalRetry {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The action queues its named update immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        apply_retry::<false, _>(ctx, "", &event)
    }
}

impl RenderPlatform for ServerRetry {
    type State = String;
    type Input = String;
    const NAME: &'static str = "retry_explorer_message_action";

    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The action queues its named update immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
        apply_retry::<true, _>(ctx, &event.state, &event)
    }
}

fn apply_retry<const SERVER: bool, T>(
    ctx: &Context,
    token: &str,
    event: &Interaction<T>,
) -> ActionResult {
    with_state::<SERVER, _>(ctx, token, |document: &mut Document, _| {
        let site = Site::for_panel(document, "Message")?;
        if !matches!(event.event_name.as_str(), "tap" | "click")
            || !site.owns(document, "msg-action-retry", event)
            || event.input_value != "retry"
        {
            return Err(input_error("Activate the message retry action"));
        }
        document.panel_state.messages.message_gallery.failed_retried = true;
        site.replace::<SERVER>(ctx, document, "Message")
    })?
}

fn retry_action<const SERVER: bool>() -> String {
    if SERVER {
        typed_action_reference::<ServerRetry, String>()
    } else {
        typed_action_reference::<LocalRetry, String>()
    }
}

pub(super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    if SERVER {
        actions.register(ServerRetry)
    } else {
        actions.register(LocalRetry)
    }
}

fn section(
    index: usize,
    heading: &'static str,
    caption: &'static str,
    gap: &'static str,
    body: Vec<Html>,
) -> Html {
    foundation_ui_runtime::html! {
        <Stack class="example-block" spacing="0">
            <Text id={format!("message-heading-{index}")} class="att-heading">{heading}</Text>
            <Text id={format!("message-caption-{index}")} class="att-caption">{caption}</Text>
            <Stack id={format!("message-frame-{index}")} class="att-frame" align="center">
                <Stack id={format!("message-column-{index}")} class="bubble-column" spacing={gap}>{body}</Stack>
            </Stack>
        </Stack>
    }
}

fn avatar_initials(
    id: &'static str,
    person: &'static str,
    initials: &'static str,
    tone: &'static str,
) -> Html {
    Avatar::new(id, person)
        .with_initials(initials)
        .with_size(AvatarSize::Small)
        .with_utility_classes(format!("msg-avatar-32 {tone}"))
        .render(None)
}

fn header_pair(
    id: &'static str,
    sender_id: &'static str,
    sender: &'static str,
    time_id: &'static str,
    time: &'static str,
    inset_class: &'static str,
    separator: Option<&'static str>,
) -> Html {
    let sep = separator.map(|dot| {
        foundation_ui_runtime::html! {
            <Text class="msg-meta-muted">{dot}</Text>
        }
    });
    foundation_ui_runtime::html! {
        <Stack id={id} axis="horizontal" align="center" spacing="4" class={inset_class}>
            <Text id={sender_id} class="msg-meta-strong">{sender}</Text>
            {sep}
            <Text id={time_id} class="msg-meta-muted">{time}</Text>
        </Stack>
    }
}

fn footer_text(id: &'static str, label: &'static str, class: &'static str) -> Html {
    foundation_ui_runtime::html! {
        <Text id={id} class={class}>{label}</Text>
    }
}

fn alignment() -> Vec<Html> {
    let incoming = Message::new("msg-align-alice", "Alice")
        .with_alignment(BubbleAlignment::Incoming)
        .with_avatar(avatar_initials(
            "msg-align-alice-avatar",
            "Alice",
            "AL",
            "msg-avatar-al",
        ))
        .with_header(header_pair(
            "msg-align-alice-header",
            "msg-align-alice-sender",
            "Alice",
            "msg-align-alice-time",
            "10:24 AM",
            "msg-meta-inset msg-meta-offset-start",
            None,
        ))
        .with_bubble(
            Bubble::new("msg-align-alice-bubble", "Can you review this?")
                .class("bubble-surface bubble-muted")
                .with_alignment(BubbleAlignment::Incoming)
                .render(),
        )
        .with_footer(footer_text(
            "msg-align-alice-footer",
            "Read",
            "msg-meta-muted msg-meta-inset msg-meta-offset-start",
        ))
        .render();

    let outgoing = Message::new("msg-align-you", "You")
        .with_alignment(BubbleAlignment::Outgoing)
        .with_avatar(avatar_initials(
            "msg-align-you-avatar",
            "You",
            "YO",
            "msg-avatar-yo",
        ))
        .with_header(header_pair(
            "msg-align-you-header",
            "msg-align-you-sender",
            "You",
            "msg-align-you-time",
            "10:25 AM",
            "msg-meta-inset msg-meta-offset-end",
            None,
        ))
        .with_bubble(
            Bubble::new("msg-align-you-bubble", "Sure — I will send notes shortly.")
                .class("bubble-surface bubble-dark")
                .with_alignment(BubbleAlignment::Outgoing)
                .render(),
        )
        .with_footer(footer_text(
            "msg-align-you-footer",
            "Delivered",
            "msg-meta-muted msg-meta-inset msg-meta-offset-end",
        ))
        .render();

    vec![incoming, outgoing]
}

fn avatar() -> Vec<Html> {
    let alice = Message::new("msg-avatar-alice", "Alice Chen")
        .with_alignment(BubbleAlignment::Incoming)
        .with_avatar(
            Avatar::new("msg-avatar-alice-img", "Alice Chen")
                .with_initials("")
                .with_size(AvatarSize::Small)
                .with_utility_classes("msg-avatar-32 msg-avatar-fallback")
                .render(None),
        )
        .with_header(foundation_ui_runtime::html! {
            <Text id="msg-avatar-alice-name" class="msg-meta-strong msg-meta-inset msg-meta-offset-start">{"Alice Chen"}</Text>
        })
        .with_bubble(
            Bubble::new(
                "msg-avatar-alice-bubble",
                "The sender image falls back to initials when unavailable.",
            )
            .class("bubble-surface bubble-muted")
            .render(),
        )
        .render();

    let jordan = Message::new("msg-avatar-jordan", "Jordan Park")
        .with_alignment(BubbleAlignment::Incoming)
        .with_avatar(avatar_initials("msg-avatar-jordan-img", "Jordan Park", "JP", "msg-avatar-jp"))
        .with_header(foundation_ui_runtime::html! {
            <Text id="msg-avatar-jordan-name" class="msg-meta-strong msg-meta-inset msg-meta-offset-start">{"Jordan Park"}</Text>
        })
        .with_bubble(
            Bubble::new(
                "msg-avatar-jordan-bubble",
                "Initials remain available without an image.",
            )
            .class("bubble-surface bubble-muted")
            .render(),
        )
        .render();

    let grouped = Message::new("msg-avatar-empty", "")
        .with_alignment(BubbleAlignment::Incoming)
        .with_empty_avatar("msg-avatar-empty-slot", "msg-avatar-spacer")
        .without_header()
        .with_bubble(
            Bubble::new(
                "msg-avatar-empty-bubble",
                "An empty avatar slot keeps grouped responses aligned.",
            )
            .class("bubble-surface bubble-muted")
            .render(),
        )
        .render();

    vec![alice, jordan, grouped]
}

fn header_and_footer() -> Vec<Html> {
    let support = Message::new("msg-hf-support", "Support")
        .with_alignment(BubbleAlignment::Incoming)
        .with_avatar(
            Avatar::new("msg-hf-support-avatar", "Support team")
                .with_size(AvatarSize::Small)
                .with_utility_classes("msg-avatar-32 msg-avatar-st")
                .render(None),
        )
        .with_header(header_pair(
            "msg-hf-support-header",
            "msg-hf-support-sender",
            "Support",
            "msg-hf-support-time",
            "10:42 AM",
            "msg-meta-inset msg-meta-offset-start",
            Some("·"),
        ))
        .with_bubble(
            Bubble::new(
                "msg-hf-support-bubble",
                "Your issue has been assigned to the team.",
            )
            .class("bubble-surface bubble-muted")
            .render(),
        )
        .with_footer(footer_text(
            "msg-hf-support-footer",
            "Read by 3 people",
            "msg-meta-muted msg-meta-inset msg-meta-offset-start",
        ))
        .render();

    let you = Message::new("msg-hf-you", "You")
        .with_alignment(BubbleAlignment::Outgoing)
        .with_header(foundation_ui_runtime::html! {
            <Text id="msg-hf-you-header" class="msg-meta-muted">{"You · Just now"}</Text>
        })
        .with_bubble(
            Bubble::new("msg-hf-you-bubble", "Thank you for the quick update.")
                .class("bubble-surface bubble-dark")
                .with_alignment(BubbleAlignment::Outgoing)
                .render(),
        )
        .with_footer(footer_text(
            "msg-hf-you-footer",
            "Delivered",
            "msg-meta-muted",
        ))
        .render();

    vec![support, you]
}

fn action_icon_button(
    id: &'static str,
    tip_id: &'static str,
    label: &'static str,
    asset: &'static str,
) -> Html {
    let icon = Button::icon_asset(
        format!("{id}-icon"),
        format!("/explorer-media/{asset}.svg"),
        14,
        "icon-tint bubble-ink",
    );
    let control = Button::passive(id, label)
        .with_utility_classes("msg-icon-btn")
        .render_with_content(icon, true);
    Tooltip::new(tip_id, label)
        .with_desktop_trigger()
        .render(Some(control))
}

fn actions<const SERVER: bool>(failed_retried: bool) -> Vec<Html> {
    let bar = Bubble::reaction_bar(
        "msg-actions-bar",
        "8",
        [
            action_icon_button(
                "msg-action-copy",
                "msg-action-copy-tip",
                "Copy message",
                "copy",
            ),
            action_icon_button(
                "msg-action-like",
                "msg-action-like-tip",
                "Like message",
                "heart",
            ),
            action_icon_button(
                "msg-action-save",
                "msg-action-save-tip",
                "Save message",
                "star",
            ),
        ],
    );
    let actions_row = foundation_ui_runtime::html! {
        <Stack id="msg-actions-row" class="msg-actions-row msg-meta-inset">{bar}</Stack>
    };
    let install = Message::new("msg-actions-install", "")
        .with_alignment(BubbleAlignment::Incoming)
        .without_header()
        .with_bubble(
            Bubble::new(
                "msg-actions-install-bubble",
                "The install failure is coming from the workspace package.",
            )
            .class("bubble-surface bubble-muted")
            .render(),
        )
        .with_action(actions_row)
        .render();

    let retry = (!failed_retried).then(|| {
        let mut button = Button::new("msg-action-retry", "Retry", retry_action::<SERVER>())
            .with_value("retry")
            .with_utility_classes("msg-retry-btn");
        if SERVER {
            button = button.with_action_state();
        }
        button.render(true)
    });
    let (status_class, status_text, bubble_class, bubble_text) = if failed_retried {
        (
            "msg-meta-muted",
            "Delivered",
            "bubble-surface bubble-dark",
            "The response was sent.",
        )
    } else {
        (
            "msg-meta-danger",
            "Failed to send",
            "bubble-surface bubble-error",
            "The response could not be sent.",
        )
    };
    let failed_footer = foundation_ui_runtime::html! {
        <Stack id="msg-actions-failed-footer" axis="horizontal" align="center" spacing="8" class="msg-meta-inset">
            <Text id="msg-failed-status" class={status_class}>{status_text}</Text>
            {retry}
        </Stack>
    };
    let failed = Message::new("msg-actions-failed", "")
        .with_alignment(BubbleAlignment::Outgoing)
        .without_header()
        .with_bubble(
            Bubble::new("msg-actions-failed-bubble", bubble_text)
                .class(bubble_class)
                .with_alignment(BubbleAlignment::Outgoing)
                .render(),
        )
        .with_footer(failed_footer)
        .render();

    vec![install, failed]
}

fn attachment() -> Vec<Html> {
    let preview = Picture::new("msg-att-cover-img", "Cover preview")
        .with_utility_classes("msg-att-preview")
        .render("/explorer-media/sdk.svg");
    let question = Message::new("msg-att-question", "")
        .with_alignment(BubbleAlignment::Outgoing)
        .without_header()
        .with_bubble_gap("8")
        .with_bubble(preview)
        .with_bubble(
            Bubble::new(
                "msg-att-question-bubble",
                "Can you use this image on the cover?",
            )
            .class("bubble-surface bubble-dark")
            .with_alignment(BubbleAlignment::Outgoing)
            .render(),
        )
        .render();

    let mut file_icon = Icon::new("msg-att-file-icon", "")
        .with_utility_classes("icon-tint att-ink")
        .render("/explorer-media/file-text.svg");
    file_icon.attributes.extend([
        ("width".into(), "20".into()),
        ("height".into(), "20".into()),
    ]);
    let open = Button::passive("msg-att-open", "Open")
        .with_utility_classes("msg-open-btn")
        .render(true);
    let file_card = foundation_ui_runtime::html! {
        <Stack id="msg-att-file-card" axis="horizontal" align="center" spacing="10" class="msg-att-file-card">
            <Stack class="msg-att-file-media" align="center">{file_icon}</Stack>
            <Stack class="msg-att-file-copy" spacing="2">
                <Text id="msg-att-file-title" class="msg-att-file-title">{"sales-dashboard.pdf"}</Text>
                <Text id="msg-att-file-meta" class="msg-att-file-meta">{"PDF · 2.4 MB"}</Text>
            </Stack>
            {open}
        </Stack>
    };
    let reply = Message::new("msg-att-reply", "Alice")
        .with_alignment(BubbleAlignment::Incoming)
        .with_avatar(avatar_initials(
            "msg-att-alice-avatar",
            "Alice",
            "AL",
            "msg-avatar-al",
        ))
        .without_header()
        .with_bubble_gap("8")
        .with_bubble(
            Bubble::new("msg-att-reply-bubble", "Done. Here is the updated report.")
                .class("bubble-surface bubble-muted")
                .render(),
        )
        .with_bubble(file_card)
        .render();

    vec![question, reply]
}

fn multiple_bubbles() -> Vec<Html> {
    let like = Button::passive("msg-multi-like", "Like this response")
        .with_face("👍 2")
        .with_utility_classes("bubble-button bubble-like")
        .render(true);
    let pill = Bubble::reaction_tooltip(
        "msg-multi-like-pill",
        "msg-multi-like-tip",
        "Like this response",
        BubbleReactionEdge::Bottom,
        like,
    );
    let second = Bubble::new(
        "msg-multi-bubble-2",
        "Keep lifecycle state on the attachment, preserve the sender's alignment, and expose every action as an existing semantic Button.",
    )
    .class("bubble-surface bubble-muted")
    .with_reaction(pill)
    .render();

    let message = Message::new("msg-multi", "Assistant")
        .with_alignment(BubbleAlignment::Incoming)
        .with_avatar(avatar_initials(
            "msg-multi-avatar",
            "Assistant",
            "AS",
            "msg-avatar-as",
        ))
        .with_header(header_pair(
            "msg-multi-header",
            "msg-multi-sender",
            "Assistant",
            "msg-multi-time",
            "Just now",
            "msg-meta-inset msg-meta-offset-start",
            None,
        ))
        .with_bubble_gap("16")
        .with_bubble(
            Bubble::new(
                "msg-multi-bubble-1",
                "I reviewed the upload and message rendering paths.",
            )
            .class("bubble-surface bubble-muted")
            .render(),
        )
        .with_bubble(second)
        .with_footer(footer_text(
            "msg-multi-footer",
            "Response complete",
            "msg-meta-muted msg-meta-inset msg-meta-offset-start",
        ))
        .render();

    vec![message]
}

fn group() -> Vec<Html> {
    let first = Message::new("msg-group-1", "Alice")
        .with_alignment(BubbleAlignment::Incoming)
        .with_avatar(avatar_initials("msg-group-1-avatar", "Alice", "AL", "msg-avatar-al"))
        .with_header(foundation_ui_runtime::html! {
            <Text id="msg-group-1-header" class="msg-meta-strong msg-meta-inset msg-meta-offset-start">{"Alice"}</Text>
        })
        .with_bubble(
            Bubble::new("msg-group-1-bubble", "I attached the draft.")
                .class("bubble-surface bubble-muted")
                .render(),
        )
        .render();

    let second = Message::new("msg-group-2", "")
        .with_alignment(BubbleAlignment::Incoming)
        .with_empty_avatar("msg-group-2-avatar-spacer", "msg-avatar-spacer")
        .without_header()
        .with_bubble(
            Bubble::new("msg-group-2-bubble", "The second page needs attention.")
                .class("bubble-surface bubble-muted")
                .render(),
        )
        .render();

    vec![Message::group("msg-group-demo", "8", [first, second])]
}

fn custom_style() -> Vec<Html> {
    let body = foundation_ui_runtime::html! {
        <Text id="msg-custom-body" class="msg-custom-body">{"The conversation has been archived."}</Text>
    };
    let custom = Message::new("msg-custom", "System")
        .with_alignment(BubbleAlignment::Incoming)
        .with_container_class("msg-custom-surface")
        .with_header(foundation_ui_runtime::html! {
            <Text id="msg-custom-header" class="msg-meta-strong">{"System"}</Text>
        })
        .with_bubble(body)
        .with_footer(footer_text(
            "msg-custom-footer",
            "Just now",
            "msg-meta-muted",
        ))
        .render();
    vec![custom]
}

fn ghost_surface() -> Vec<Html> {
    let ghost = Message::new("msg-ghost", "System")
        .with_alignment(BubbleAlignment::Incoming)
        .with_header(header_pair(
            "msg-ghost-header",
            "msg-ghost-sender",
            "System",
            "msg-ghost-time",
            "Just now",
            "",
            None,
        ))
        .with_bubble(
            Bubble::new("msg-ghost-bubble", "The conversation has been archived.")
                .class("bubble-ghost")
                .render(),
        )
        .with_footer(footer_text(
            "msg-ghost-footer",
            "No further action required",
            "msg-meta-muted",
        ))
        .render();
    vec![ghost]
}

fn imessage() -> Vec<Html> {
    let incoming_first = Message::new("msg-imsg-in-1", "Alice")
        .with_alignment(BubbleAlignment::Incoming)
        .with_style(MessageStyle::IMessage)
        .with_empty_avatar("msg-imsg-in-1-spacer", "msg-avatar-spacer")
        .with_header(header_pair(
            "msg-imsg-in-1-header",
            "msg-imsg-in-1-sender",
            "Alice",
            "msg-imsg-in-1-time",
            "10:30 AM",
            "msg-meta-inset msg-meta-offset-start",
            None,
        ))
        .with_bubble(
            Bubble::new(
                "msg-imsg-in-1-bubble",
                "Are we still on for the design review?",
            )
            .with_alignment(BubbleAlignment::Incoming)
            .with_style(MessageStyle::IMessage)
            .with_group_position(BubbleGroupPosition::First)
            .render(),
        )
        .render();

    let incoming_middle = Message::new("msg-imsg-in-2", "")
        .with_alignment(BubbleAlignment::Incoming)
        .with_style(MessageStyle::IMessage)
        .with_empty_avatar("msg-imsg-in-2-spacer", "msg-avatar-spacer")
        .without_header()
        .with_bubble(
            Bubble::new(
                "msg-imsg-in-2-bubble",
                "I updated the light and dark tokens.",
            )
            .with_alignment(BubbleAlignment::Incoming)
            .with_style(MessageStyle::IMessage)
            .with_group_position(BubbleGroupPosition::Middle)
            .render(),
        )
        .render();

    let incoming_last = Message::new("msg-imsg-in-3", "")
        .with_alignment(BubbleAlignment::Incoming)
        .with_style(MessageStyle::IMessage)
        .with_avatar(avatar_initials(
            "msg-imsg-in-3-avatar",
            "Alice",
            "AL",
            "msg-avatar-al",
        ))
        .without_header()
        .with_bubble(
            Bubble::new(
                "msg-imsg-in-3-bubble",
                "Let me know once you see the build.",
            )
            .with_alignment(BubbleAlignment::Incoming)
            .with_style(MessageStyle::IMessage)
            .with_group_position(BubbleGroupPosition::Last)
            .render(),
        )
        .render();

    let incoming_group = Message::group(
        "msg-imsg-in-group",
        "4",
        [incoming_first, incoming_middle, incoming_last],
    );

    let outgoing_first = Message::new("msg-imsg-out-1", "You")
        .with_alignment(BubbleAlignment::Outgoing)
        .with_style(MessageStyle::IMessage)
        .without_header()
        .with_bubble(
            Bubble::new("msg-imsg-out-1-bubble", "Yes, joining in two minutes.")
                .with_alignment(BubbleAlignment::Outgoing)
                .with_style(MessageStyle::IMessage)
                .with_group_position(BubbleGroupPosition::First)
                .render(),
        )
        .render();

    let outgoing_last = Message::new("msg-imsg-out-2", "")
        .with_alignment(BubbleAlignment::Outgoing)
        .with_style(MessageStyle::IMessage)
        .without_header()
        .with_bubble(
            Bubble::new("msg-imsg-out-2-bubble", "The new color sheet looks great.")
                .with_alignment(BubbleAlignment::Outgoing)
                .with_style(MessageStyle::IMessage)
                .with_group_position(BubbleGroupPosition::Last)
                .render(),
        )
        .with_footer(footer_text(
            "msg-imsg-out-footer",
            "Read 10:32 AM",
            "msg-meta-muted msg-meta-inset",
        ))
        .render();

    let outgoing_group = Message::group("msg-imsg-out-group", "4", [outgoing_first, outgoing_last]);

    vec![incoming_group, outgoing_group]
}

fn android_messages() -> Vec<Html> {
    let incoming_first = Message::new("msg-m3-in-1", "Jordan")
        .with_alignment(BubbleAlignment::Incoming)
        .with_style(MessageStyle::AndroidMessages)
        .with_empty_avatar("msg-m3-in-1-spacer", "msg-avatar-spacer")
        .with_header(header_pair(
            "msg-m3-in-1-header",
            "msg-m3-in-1-sender",
            "Jordan",
            "msg-m3-in-1-time",
            "11:04 AM",
            "msg-meta-inset msg-meta-offset-start",
            Some("·"),
        ))
        .with_bubble(
            Bubble::new(
                "msg-m3-in-1-bubble",
                "Android build passed all parity checks.",
            )
            .with_alignment(BubbleAlignment::Incoming)
            .with_style(MessageStyle::AndroidMessages)
            .with_group_position(BubbleGroupPosition::First)
            .render(),
        )
        .render();

    let incoming_middle = Message::new("msg-m3-in-2", "")
        .with_alignment(BubbleAlignment::Incoming)
        .with_style(MessageStyle::AndroidMessages)
        .with_empty_avatar("msg-m3-in-2-spacer", "msg-avatar-spacer")
        .without_header()
        .with_bubble(
            Bubble::new(
                "msg-m3-in-2-bubble",
                "Grouped bubbles keep 4px inner corners.",
            )
            .with_alignment(BubbleAlignment::Incoming)
            .with_style(MessageStyle::AndroidMessages)
            .with_group_position(BubbleGroupPosition::Middle)
            .render(),
        )
        .render();

    let incoming_last = Message::new("msg-m3-in-3", "")
        .with_alignment(BubbleAlignment::Incoming)
        .with_style(MessageStyle::AndroidMessages)
        .with_avatar(avatar_initials(
            "msg-m3-in-3-avatar",
            "Jordan",
            "JP",
            "msg-avatar-jp",
        ))
        .without_header()
        .with_bubble(
            Bubble::new("msg-m3-in-3-bubble", "Ready for final sign-off.")
                .with_alignment(BubbleAlignment::Incoming)
                .with_style(MessageStyle::AndroidMessages)
                .with_group_position(BubbleGroupPosition::Last)
                .render(),
        )
        .render();

    let incoming_group = Message::group(
        "msg-m3-in-group",
        "4",
        [incoming_first, incoming_middle, incoming_last],
    );

    let outgoing_single = Message::new("msg-m3-out-1", "You")
        .with_alignment(BubbleAlignment::Outgoing)
        .with_style(MessageStyle::AndroidMessages)
        .without_header()
        .with_bubble(
            Bubble::new(
                "msg-m3-out-1-bubble",
                "Confirmed on desktop, web, iOS, and Android.",
            )
            .with_alignment(BubbleAlignment::Outgoing)
            .with_style(MessageStyle::AndroidMessages)
            .with_group_position(BubbleGroupPosition::Single)
            .render(),
        )
        .with_footer(footer_text(
            "msg-m3-out-footer",
            "RCS · Delivered",
            "msg-meta-muted msg-meta-inset",
        ))
        .render();

    vec![incoming_group, outgoing_single]
}
