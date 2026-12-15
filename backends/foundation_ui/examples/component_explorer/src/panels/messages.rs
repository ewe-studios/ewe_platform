//! Demonstrate local document actions and named conversation updates.

use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;
use foundation_ui::{
    components::{
        messages::{
            Attachment, Bubble, Clipboard, Diff, DiffLine, Editor, EditorDiff, Message,
            MessageScroller,
        },
        TextInput,
    },
    shared::attachment::AttachmentAttempt,
};
use foundation_ui_runtime::{
    action::{
        ActionError, ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError,
    },
    view::{
        template_types::{Html, HtmlText},
        typed_action_reference, RenderPlatform,
    },
};
use foundation_ui_wire::{MountSurface, Platform};

use crate::document::{input_error, with_state, Document};

use super::{
    sample_actions::{self, Family, Update},
    Category, Panel, Site,
};

const ATTACHMENT: &str = "attachment-file";
const EDITOR: &str = "editor-content";
const CLIPBOARD: &str = "clipboard-input";
const REPLY: &str = "message-scroller-reply";
const DRAFT: &str = "message-sample-draft";
const INITIAL_DRAFT: &str = "I will review the brief.";
const INITIAL_DOCUMENT: &str = "Project brief\nAdd one review note.";

#[derive(Debug, Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "The controls store independent sample choices"
)]
pub(super) struct State {
    attachment: Option<Attachment>,
    held: Option<AttachmentAttempt>,
    reaction: bool,
    copied: Option<String>,
    copy_source: Option<String>,
    diff: Option<Diff>,
    unchanged: bool,
    gutters: bool,
    editor_content: Option<String>,
    larger_text: bool,
    message_retried: bool,
    message_draft: Option<String>,
    conversation: Option<MessageScroller>,
    reply_complete: bool,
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
            ("Bubble", "react") => state.reaction = !state.reaction,
            ("Bubble", "reset") => state.reaction = false,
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
            }
            ("Diff", "unchanged") => {
                state.unchanged = true;
                state.diff = None;
            }
            ("Diff", "reset") => {
                state.unchanged = false;
                state.diff = None;
            }
            ("EditorDiff", "gutters") => state.gutters = !state.gutters,
            ("EditorDiff", "reset") => state.gutters = false,
            ("Editor", "larger") => {
                state.larger_text = !state.larger_text;
                return Ok(Update::Refresh(&[EDITOR]));
            }
            ("Editor", "reset") => {
                state.editor_content = None;
                state.larger_text = false;
            }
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
            }
            _ => return Err(input_error("Choose a named message command")),
        }
        Ok(Update::Replace)
    }
}

pub(super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    sample_actions::register::<SERVER, Samples<SERVER>>(actions)?;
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
        if let Ok(site) = Site::for_panel(document, "Editor") {
            if event.event_name == "submit" && site.owns(document, EDITOR, event) {
                document.panel_state.messages.editor_content = Some(event.input_value.clone());
                return site.refresh::<SERVER>(ctx, document, "Editor", &[EDITOR]);
            }
        }
        let site = Site::for_panel(document, "Clipboard")?;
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

fn editor_diff<const SERVER: bool>(state: &State, ctx: &Ctx, desktop_detail: bool) -> Html {
    let original = (1..=20).map(|n| format!("Original sample line {n}"));
    let modified = (1..=20).map(|n| format!("Modified sample line {n}"));
    let revisions = EditorDiff::new("editor-diff-revision", original, modified);
    let rows = if desktop_detail {
        revisions.render_labeled_scroll(
            state.gutters,
            foundation_i18n::text!(ctx, "Original"),
            foundation_i18n::text!(ctx, "Modified"),
        )
    } else {
        revisions.render_scroll(state.gutters)
    };
    let gutters = control::<SERVER>(
        "EditorDiff",
        "gutters",
        foundation_i18n::text!(ctx, "Toggle line numbers"),
    );
    let status = if state.gutters {
        foundation_i18n::text!(ctx, "Line numbers shown")
    } else {
        foundation_i18n::text!(ctx, "Line numbers hidden")
    };
    foundation_ui_runtime::html! {
        <Stack>{gutters}<Text id="editor-diff-gutters-status">{status}</Text><Stack class="explorer-collection-rail" height="156">{rows}</Stack></Stack>
    }
}

fn editor<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let label = foundation_i18n::text!(ctx, "Project brief");
    let content = state.editor_content.as_deref().unwrap_or(INITIAL_DOCUMENT);
    let mut editor = sample_actions::with_class(
        Editor::new(EDITOR, label, content, field_action::<SERVER>()).render(),
        "explorer-detail-field explorer-detail-textarea",
    );
    if state.larger_text {
        if let Some((_, class)) = editor
            .attributes
            .iter_mut()
            .find(|(name, _)| name.name() == Some("class"))
        {
            *class = format!("{} explorer-editor-large", class.as_ref()).into();
        }
    }
    let size = control::<SERVER>(
        "Editor",
        "larger",
        foundation_i18n::text!(ctx, "Change text size"),
    );
    foundation_ui_runtime::html! { <Stack>{editor}{size}</Stack> }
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
    let content = match key {
        "Attachment" => attachment_sample::<SERVER>(state, ctx),
        "Bubble" => bubble::<SERVER>(state, ctx),
        "Clipboard" => clipboard::<SERVER>(state, ctx),
        "Diff" => diff::<SERVER>(state, ctx),
        "EditorDiff" => editor_diff::<SERVER>(
            state,
            ctx,
            surface == MountSurface::Native
                && ctx
                    .get::<Platform>()
                    .is_some_and(|platform| *platform == Platform::Desktop)
                && matches!(site, Site::Detail),
        ),
        "Editor" => editor::<SERVER>(state, ctx),
        "Message" => message::<SERVER>(state, ctx),
        "MessageScroller" => message_scroller::<SERVER>(state, ctx),
        _ => unreachable!("Render a registered message sample"),
    };
    let reset = control::<SERVER>(key, "reset", foundation_i18n::text!(ctx, "Reset sample"));
    foundation_ui_runtime::html! { <Stack spacing="8">{content}{reset}</Stack> }
}

pub(super) const PANELS: &[Panel] = &[
    Panel::new(
        "Attachment",
        |ctx| foundation_i18n::text!(ctx, "Attachment"),
        |ctx| foundation_i18n::text!(ctx, "Retry and remove a failed sample file."),
        "message-held-retry",
        Category::Messages,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Bubble",
        |ctx| foundation_i18n::text!(ctx, "Bubble"),
        |ctx| foundation_i18n::text!(ctx, "Change one named reaction."),
        "message-retry",
        Category::Messages,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Clipboard",
        |ctx| foundation_i18n::text!(ctx, "Clipboard"),
        |ctx| foundation_i18n::text!(ctx, "Copy the current value in a named field."),
        "message-retry",
        Category::Messages,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Diff",
        |ctx| foundation_i18n::text!(ctx, "Diff"),
        |ctx| {
            foundation_i18n::text!(
                ctx,
                "Inspect the next change and compare an unchanged file."
            )
        },
        "message-remove",
        Category::Messages,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "EditorDiff",
        |ctx| foundation_i18n::text!(ctx, "EditorDiff"),
        |ctx| foundation_i18n::text!(ctx, "Scroll paired revisions and toggle line numbers."),
        "message-remove",
        Category::Messages,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Editor",
        |ctx| foundation_i18n::text!(ctx, "Editor"),
        |ctx| foundation_i18n::text!(ctx, "Edit and undo in the sample brief."),
        "message-retry",
        Category::Messages,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Message",
        |ctx| foundation_i18n::text!(ctx, "Message"),
        |ctx| foundation_i18n::text!(ctx, "Retry the named file and keep the reply draft."),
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
                "Grow one reply without moving the current reading row."
            )
        },
        "message-held-retry",
        Category::Messages,
        [render::<false>, render::<true>],
    ),
];
