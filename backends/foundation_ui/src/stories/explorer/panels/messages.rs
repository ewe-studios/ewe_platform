//! Demonstrate local document actions and named conversation updates.

use crate::{
    components::{
        TextInput,
        messages::{Attachment, Bubble, Clipboard, Diff, DiffLine, Message, MessageScroller},
    },
    shared::attachment::AttachmentAttempt,
};
use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;
use foundation_ui_runtime::{
    action::{
        ActionError, ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError,
    },
    view::{
        RenderPlatform,
        template_types::{Html, HtmlText},
        typed_action_reference,
    },
};
use foundation_ui_wire::MountSurface;

use crate::stories::explorer::document::{Document, input_error, with_state};

use super::{
    Category, Panel, Site,
    sample_actions::{self, Family, Update},
};

mod attachment_gallery;
mod bubble_gallery;
mod clipboard_gallery;
mod diff_gallery;
mod editor;
mod editor_diff;
mod message_gallery;
mod message_scroller_gallery;

const ATTACHMENT: &str = "attachment-file";
const CLIPBOARD: &str = "clipboard-input";
const REPLY: &str = "message-scroller-reply";
const DRAFT: &str = "message-sample-draft";
const INITIAL_DRAFT: &str = "I will review the brief.";

#[derive(Debug, Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "The controls store independent sample choices"
)]
pub(super) struct State {
    attachment: Option<Attachment>,
    attachment_notice: Option<&'static str>,
    held: Option<AttachmentAttempt>,
    reaction: bool,
    bubble_gallery: bubble_gallery::Gallery,
    clipboard_gallery: clipboard_gallery::Gallery,
    copied: Option<String>,
    copy_source: Option<String>,
    diff: Option<Diff>,
    unchanged: bool,
    diff_gallery: diff_gallery::Gallery,
    editor_diff: editor_diff::State,
    editor: editor::State,
    message_retried: bool,
    message_draft: Option<String>,
    conversation: Option<MessageScroller>,
    reply_complete: bool,
    scroller_gallery: message_scroller_gallery::Gallery,
}

struct Samples<const SERVER: bool>;

impl<const SERVER: bool> Family for Samples<SERVER> {
    const ACTION: &'static str = "change_explorer_message_sample";

    fn change(
        document: &mut Document,
        key: &str,
        command: &str,
    ) -> Result<Update, ErrorTrace<ActionError>> {
        let state = &mut document.panel_state.messages;
        match (key, command) {
            ("Attachment", "file-retry") => {
                let attachment = state.attachment.get_or_insert_with(attachment::<SERVER>);
                state.held = attachment.retry();
            }
            ("Attachment", "file-remove") => {
                state
                    .attachment
                    .get_or_insert_with(attachment::<SERVER>)
                    .remove();
            }
            ("Attachment", "complete-retry") => {
                if let Some(attempt) = state.held.take() {
                    state
                        .attachment
                        .get_or_insert_with(attachment::<SERVER>)
                        .complete(attempt, true);
                }
            }
            ("Attachment", "reset") => {
                state.attachment = None;
                state.held = None;
            }
            ("Attachment", command) if command.ends_with("-remove") => return Ok(Update::None),
            ("Attachment", command) => {
                let Some(message) = attachment_gallery::feedback(command) else {
                    return Err(input_error("Choose a visible attachment action"));
                };
                state.attachment_notice = Some(message);
            }
            ("Bubble", "react") => state.reaction = !state.reaction,
            ("Bubble", "reset") => state.reaction = false,
            ("Bubble", command) => return state.bubble_gallery.change(command),
            ("Clipboard", "reset") => {
                state.copied = None;
                state.copy_source = None;
            }
            ("Diff", "next" | "previous") => {
                let diff = state
                    .diff
                    .get_or_insert_with(|| difference(state.unchanged));
                if command == "next" {
                    diff.next_change();
                } else {
                    diff.previous_change();
                }
                state.diff_gallery.change(command)?;
            }
            ("Diff", "unchanged") => {
                state.unchanged = true;
                state.diff = None;
                state.diff_gallery.change("unchanged")?;
            }
            ("Diff", "reset") => {
                state.unchanged = false;
                state.diff = None;
                state.diff_gallery.change("reset")?;
            }
            ("Diff", command) => return state.diff_gallery.change(command),
            ("EditorDiff", _) => return editor_diff::change(&mut state.editor_diff, command),
            ("Editor", _) => return editor::change(&mut state.editor, command),
            ("Message", "retry-file") => state.message_retried = true,
            ("Message", "reset") => {
                state.message_retried = false;
                state.message_draft = None;
            }
            ("MessageScroller", "start") => {
                if state.conversation.is_none() {
                    let mut conversation = conversation();
                    conversation.append_chunk(REPLY, "The sample response");
                    state.conversation = Some(conversation);
                }
            }
            ("MessageScroller", "continue") => {
                if let Some(fields) = state.conversation.as_mut() {
                    if !state.reply_complete {
                        fields.append_chunk(REPLY, " is ready.");
                        state.reply_complete = true;
                    }
                }
                return Ok(Update::Refresh(&[REPLY, "message-scroller-continue"]));
            }
            ("MessageScroller", "reset") => {
                state.conversation = None;
                state.reply_complete = false;
                state.scroller_gallery = message_scroller_gallery::Gallery::default();
            }
            ("MessageScroller", command) => return state.scroller_gallery.change(command),
            _ => return Err(input_error("Choose a named message command")),
        }
        Ok(Update::Replace)
    }
}

pub(super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    sample_actions::register::<SERVER, Samples<SERVER>>(actions)?;
    message_scroller_gallery::register::<SERVER>(actions)?;
    if SERVER {
        actions.register(ServerField)
    } else {
        actions.register(LocalField)
    }
}

struct LocalField;
struct ServerField;

#[foundation_ui_runtime::view_defaults(name = "edit_explorer_message_sample")]
impl RenderPlatform for LocalField {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The action queues its named update immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        field::<false, _>(ctx, "", &event)
    }
}

impl RenderPlatform for ServerField {
    type State = String;
    type Input = String;
    const NAME: &'static str = "edit_explorer_message_sample";

    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The action queues its named update immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
        field::<true, _>(ctx, &event.state, &event)
    }
}

fn field<const SERVER: bool, T>(
    ctx: &Context,
    token: &str,
    event: &Interaction<T>,
) -> ActionResult {
    with_state::<SERVER, _>(ctx, token, |document, _| {
        if let Ok(site) = Site::for_panel(document, "Message") {
            if event.event_name == "change" && site.owns(document, DRAFT, event) {
                document.panel_state.messages.message_draft = Some(event.input_value.clone());
                return site.refresh::<SERVER>(ctx, document, "Message", &[DRAFT]);
            }
        }
        if let Some(result) = editor::field::<SERVER, _>(ctx, document, event) {
            return result;
        }
        if let Ok(site) = Site::for_panel(document, "Diff") {
            if matches!(site, Site::Detail) && diff_gallery::owns_field(document, site, event) {
                return diff_gallery::field::<SERVER, _>(ctx, document, event);
            }
        }
        if let Ok(site) = Site::for_panel(document, "MessageScroller") {
            if matches!(site, Site::Detail)
                && message_scroller_gallery::owns_field(document, site, event)
            {
                return message_scroller_gallery::field::<SERVER, _>(ctx, document, event);
            }
        }
        let site = Site::for_panel(document, "Clipboard")?;
        if matches!(site, Site::Detail)
            && (ctx.surface() == MountSurface::Web
                || (ctx.surface() == MountSurface::Native
                    && ctx.platform() == foundation_ui_wire::Platform::Desktop))
        {
            return clipboard_gallery::change::<SERVER, T>(ctx, document, event);
        }
        if event.event_name == "tap" && site.owns(document, "clipboard-copy", event) {
            let state = &mut document.panel_state.messages;
            let source = state.copy_source.as_deref().unwrap_or("Project brief.pdf");
            if event.input_value != source {
                return Err(input_error("Copy the current sample field"));
            }
            state.copied = Some(event.input_value.clone());
            return site.refresh::<SERVER>(ctx, document, "Clipboard", &["clipboard-confirmation"]);
        }
        if event.event_name != "change" || !site.owns(document, CLIPBOARD, event) {
            return Err(input_error("Edit the named message sample field"));
        }
        document.panel_state.messages.copy_source = Some(event.input_value.clone());
        site.refresh::<SERVER>(ctx, document, "Clipboard", &[CLIPBOARD, "clipboard-copy"])
    })?
}

fn field_action<const SERVER: bool>() -> String {
    if SERVER {
        typed_action_reference::<ServerField, String>()
    } else {
        typed_action_reference::<LocalField, String>()
    }
}

fn control<const SERVER: bool>(key: &str, command: &str, label: impl Into<HtmlText>) -> Html {
    sample_actions::button::<SERVER, Samples<SERVER>>(key, command, label).render(true)
}

fn set_command(root: &mut Html, key: &str, command: &str) {
    let id = sample_actions::name(key, command);
    if root
        .attributes
        .iter()
        .any(|(name, value)| name.name() == Some("id") && value.as_ref() == id)
    {
        root.attributes
            .retain(|(name, _)| name.name() != Some("value"));
        root.attributes
            .push(("value".into(), sample_actions::value(key, command).into()));
        return;
    }
    for child in &mut root.children {
        set_command(child, key, command);
    }
}

fn attachment<const SERVER: bool>() -> Attachment {
    let action = sample_actions::action::<SERVER, Samples<SERVER>>();
    Attachment::new(
        ATTACHMENT,
        "reference.pdf",
        "Retry",
        "Remove",
        action.clone(),
        action,
    )
}

fn attachment_sample<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let initial = attachment::<SERVER>();
    let active = state.attachment.as_ref().unwrap_or(&initial);
    let content = active.render().map(|mut content| {
        for command in ["file-retry", "file-remove"] {
            set_command(&mut content, "Attachment", command);
        }
        content
    });
    let complete = control::<SERVER>(
        "Attachment",
        "complete-retry",
        foundation_i18n::text!(ctx, "Deliver the held retry result"),
    );
    foundation_ui_runtime::html! { <Stack>{content}{complete}</Stack> }
}

fn bubble<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let reaction = sample_actions::button::<SERVER, Samples<SERVER>>(
        "Bubble",
        "react",
        foundation_i18n::text!(ctx, "Like"),
    )
    .with_selected(state.reaction)
    .render(true);
    Bubble::new(
        "bubble-message",
        foundation_i18n::text!(ctx, "The revised brief is ready."),
    )
    .with_reaction(reaction)
    .render()
}

fn clipboard<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let source = state.copy_source.as_deref().unwrap_or("Project brief.pdf");
    let input = sample_actions::with_class(
        TextInput::new(CLIPBOARD, foundation_i18n::text!(ctx, "Text to copy"))
            .with_change(field_action::<SERVER>())
            .render(source.to_owned()),
        "explorer-detail-field",
    );
    let copy = Clipboard::new(
        "clipboard-copy",
        foundation_i18n::text!(ctx, "Copy current text"),
        field_action::<SERVER>(),
    )
    .render(source.to_owned());
    let status = state.copied.as_deref().map_or_else(
        || foundation_i18n::text!(ctx, "Ready to copy"),
        |value| foundation_i18n::text!(ctx, "Copied: {value}", value = value),
    );
    foundation_ui_runtime::html! { <Stack>{input}{copy}<Text id="clipboard-confirmation">{status}</Text></Stack> }
}

fn difference(unchanged: bool) -> Diff {
    let mut lines = vec![DiffLine::context("Project brief")];
    if unchanged {
        lines.push(DiffLine::context("Review on Friday"));
    } else {
        lines.extend([
            DiffLine::removed("Review on Thursday"),
            DiffLine::added("Review on Friday"),
        ]);
    }
    Diff::new("diff", lines)
}

fn diff<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let initial = difference(state.unchanged);
    let active = state.diff.as_ref().unwrap_or(&initial);
    let mut changes = active.render_navigation(
        foundation_i18n::text!(ctx, "Previous change"),
        foundation_i18n::text!(ctx, "Next change"),
        sample_actions::action::<SERVER, Samples<SERVER>>(),
    );
    for command in ["previous", "next"] {
        set_command(&mut changes, "Diff", command);
    }
    let unchanged = control::<SERVER>(
        "Diff",
        "unchanged",
        foundation_i18n::text!(ctx, "Load an unchanged file"),
    );
    foundation_ui_runtime::html! { <Stack>{changes}{unchanged}</Stack> }
}

fn message<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let bubble = Bubble::new(
        "message-bubble",
        foundation_i18n::text!(ctx, "Please review the attached brief."),
    )
    .render();
    let retry = sample_actions::button::<SERVER, Samples<SERVER>>(
        "Message",
        "retry-file",
        foundation_i18n::text!(ctx, "Retry attachment"),
    )
    .render(!state.message_retried);
    let status = if state.message_retried {
        foundation_i18n::text!(ctx, "Attachment available")
    } else {
        foundation_i18n::text!(ctx, "Attachment failed")
    };
    let action = foundation_ui_runtime::html! {
        <Stack id="message-file"><Text>{"reference.pdf"}</Text><Text id="message-transfer">{status}</Text>{retry}</Stack>
    };
    let message = Message::new("message-sample", "Morgan Lee")
        .with_bubble(bubble)
        .with_action(action)
        .render();
    let draft = TextInput::new(DRAFT, foundation_i18n::text!(ctx, "Reply draft"))
        .with_change(field_action::<SERVER>())
        .render(
            state
                .message_draft
                .as_deref()
                .unwrap_or(INITIAL_DRAFT)
                .to_owned(),
        );
    foundation_ui_runtime::html! { <Stack>{message}{draft}</Stack> }
}

fn conversation() -> MessageScroller {
    let earlier = (1..=14).map(|n| {
        (
            format!("message-scroller-earlier-{n}"),
            format!("Earlier note {n}"),
        )
    });
    MessageScroller::new(
        "message-scroller-conversation",
        earlier.chain([(REPLY.to_owned(), String::new())]),
    )
}

fn message_scroller<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let initial = conversation();
    let rows = state.conversation.as_ref().unwrap_or(&initial).render();
    let start = control::<SERVER>(
        "MessageScroller",
        "start",
        foundation_i18n::text!(ctx, "Start sample response"),
    );
    let next = sample_actions::button::<SERVER, Samples<SERVER>>(
        "MessageScroller",
        "continue",
        foundation_i18n::text!(ctx, "Read next sample chunk"),
    )
    .render(state.conversation.is_some() && !state.reply_complete);
    foundation_ui_runtime::html! { <Stack>{start}{next}<Stack class="explorer-collection-rail" height="156">{rows}</Stack></Stack> }
}

fn render<const SERVER: bool>(
    document: &Document,
    ctx: &Ctx,
    surface: MountSurface,
    site: Site,
    key: &'static str,
) -> Html {
    let state = &document.panel_state.messages;
    let desktop_or_web = surface == MountSurface::Web
        || (surface == MountSurface::Native
            && ctx
                .get::<foundation_ui_wire::Platform>()
                .is_some_and(|value| *value == foundation_ui_wire::Platform::Desktop));
    let gallery = desktop_or_web && matches!(site, Site::Detail);
    let content = match key {
        "Bubble" if gallery => return state.bubble_gallery.render::<SERVER>(),
        "Attachment" if gallery => {
            return attachment_gallery::render::<SERVER>(state.attachment_notice);
        }
        "Attachment" => attachment_sample::<SERVER>(state, ctx),
        "Bubble" => bubble::<SERVER>(state, ctx),
        "Clipboard" if gallery => return state.clipboard_gallery.render::<SERVER>(),
        "Clipboard" => clipboard::<SERVER>(state, ctx),
        "Diff" if gallery => return state.diff_gallery.render::<SERVER>(ctx),
        "Diff" => diff::<SERVER>(state, ctx),
        "EditorDiff" => editor_diff::view::<SERVER>(&state.editor_diff, ctx, site),
        "Editor" => editor::view::<SERVER>(&state.editor, ctx, site),
        "Message" if gallery => return message_gallery::render(),
        "Message" => message::<SERVER>(state, ctx),
        "MessageScroller" if gallery => return state.scroller_gallery.render::<SERVER>(ctx),
        "MessageScroller" => message_scroller::<SERVER>(state, ctx),
        _ => unreachable!("Render a registered message sample"),
    };
    if matches!(key, "Editor" | "EditorDiff") && matches!(site, Site::Detail) {
        return content;
    }
    let reset = control::<SERVER>(key, "reset", foundation_i18n::text!(ctx, "Reset sample"));
    foundation_ui_runtime::html! { <Stack spacing="8">{content}{reset}</Stack> }
}

pub(super) const PANELS: &[Panel] = &[
    Panel::new(
        "Attachment",
        |ctx| foundation_i18n::text!(ctx, "Attachment"),
        |ctx| {
            foundation_i18n::text!(
                ctx,
                "Composable file and media attachments with lifecycle states and actions."
            )
        },
        "message-held-retry",
        Category::Messages,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Bubble",
        |ctx| foundation_i18n::text!(ctx, "Bubble"),
        |ctx| {
            foundation_i18n::text!(
                ctx,
                "A styleable chat surface for text, rich content, and reactions."
            )
        },
        "",
        Category::Messages,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Clipboard",
        |ctx| foundation_i18n::text!(ctx, "Clipboard"),
        |ctx| foundation_i18n::text!(ctx, "Copy text or generated values to the clipboard."),
        "",
        Category::Messages,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Diff",
        |ctx| foundation_i18n::text!(ctx, "Diff"),
        |ctx| {
            foundation_i18n::text!(
                ctx,
                "Readonly unified and Git patches, merge conflicts and source files, with review comments."
            )
        },
        "",
        Category::Messages,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "EditorDiff",
        |ctx| foundation_i18n::text!(ctx, "Editor Diff"),
        |ctx| {
            foundation_i18n::text!(
                ctx,
                "Compare two source versions with ordinary or center-facing gutters."
            )
        },
        "",
        Category::Messages,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Editor",
        |ctx| foundation_i18n::text!(ctx, "Editor"),
        |ctx| {
            foundation_i18n::text!(
                ctx,
                "Code editor with theme-aware syntax highlighting and folding."
            )
        },
        "",
        Category::Messages,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Message",
        |ctx| foundation_i18n::text!(ctx, "Message"),
        |ctx| {
            foundation_i18n::text!(
                ctx,
                "Compose sender identity, metadata, rich content, and message actions."
            )
        },
        "message-retry",
        Category::Messages,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "MessageScroller",
        |ctx| foundation_i18n::text!(ctx, "MessageScroller"),
        |ctx| {
            foundation_i18n::text!(
                ctx,
                "A virtualized message list with tail following, unread navigation, and anchor preservation."
            )
        },
        "",
        Category::Messages,
        [render::<false>, render::<true>],
    ),
];
