//! Exercise retry and removal while the host retains the message draft.

#![expect(
    clippy::unused_async_trait_impl,
    reason = "The attachment actions queue their updates immediately"
)]

use std::borrow::Cow;

use crate::{
    components::{Button, NavigationTitle, SheetTitle, TextInput},
    shared::attachment::{AttachmentAttempt, AttachmentRetry, AttachmentStatus},
};
use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;
use foundation_ui_runtime::{
    action::{
        ActionError, ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError,
    },
    view::{full_view_with_mount, template_types::Html, typed_action_reference, RenderPlatform},
};

use crate::stories::explorer::{
    catalog::Catalog,
    document::{self, input_error, CaseState, Document},
};

const DRAFT: &str = "message-draft";
const ATTACHMENT: &str = "message-attachment-slot";
const STATUS: &str = "message-attachment-status";
const RETRIES: &str = "message-retries";
const SUCCESSES: &str = "message-successes";

/// A launchable message case.
#[derive(Clone, Copy, Debug)]
pub struct MessageCase {
    /// The stable case name used in routes and actions.
    pub name: &'static str,
    title: fn(&Ctx) -> Cow<'static, str>,
    held: bool,
}

impl MessageCase {
    pub(super) fn title(self, ctx: &Ctx) -> Cow<'static, str> {
        (self.title)(ctx)
    }
}

/// All launchable message story cases.
pub const CASES: &[MessageCase] = &[
    MessageCase {
        name: "message-retry",
        title: |ctx| foundation_i18n::text!(ctx, "Retry an attachment"),
        held: false,
    },
    MessageCase {
        name: "message-remove",
        title: |ctx| foundation_i18n::text!(ctx, "Remove a failed attachment"),
        held: false,
    },
    MessageCase {
        name: "message-held-retry",
        title: |ctx| foundation_i18n::text!(ctx, "Remove an attachment during retry"),
        held: true,
    },
];

#[derive(Clone, Copy, Debug)]
pub(super) struct Message {
    case: MessageCase,
    attachment: AttachmentRetry,
    held: Option<AttachmentAttempt>,
    retries: usize,
    successes: usize,
}

impl Message {
    fn new(case: MessageCase) -> Self {
        Self {
            case,
            attachment: AttachmentRetry::default(),
            held: None,
            retries: 0,
            successes: 0,
        }
    }

    fn retry(&mut self) {
        if let Some(attempt) = self.attachment.retry() {
            self.retries = self.retries.saturating_add(1);
            if self.case.held {
                self.held = Some(attempt);
            } else {
                self.complete(attempt);
            }
        }
    }

    fn complete(&mut self, attempt: AttachmentAttempt) {
        if self.attachment.complete(attempt, true) {
            self.successes = self.successes.saturating_add(1);
        }
    }
}

fn status(message: Message, ctx: &Ctx) -> Html {
    let summary = match message.attachment.status() {
        AttachmentStatus::Failed => foundation_i18n::text!(ctx, "Attachment failed"),
        AttachmentStatus::Retrying(_) => foundation_i18n::text!(ctx, "Retry in progress"),
        AttachmentStatus::Attached => foundation_i18n::text!(ctx, "One file attached"),
        AttachmentStatus::Removed => foundation_i18n::text!(ctx, "No attachment"),
    };
    let retries = foundation_i18n::text!(ctx, "Retries accepted: {count}", count = message.retries);
    let successes = foundation_i18n::text!(
        ctx,
        "Attachments completed: {count}",
        count = message.successes
    );
    foundation_ui_runtime::html! {
        <Stack spacing="6">
            <Text id={STATUS}>{summary}</Text>
            <Text id={RETRIES}>{retries}</Text>
            <Text id={SUCCESSES}>{successes}</Text>
        </Stack>
    }
}

fn attachment<const SERVER: bool>(state: &Document, message: Message, ctx: &Ctx) -> Html {
    let current = message.attachment.status();
    let change_action = typed_action_reference::<Change<SERVER>, String>();
    let visible = (current != AttachmentStatus::Removed).then(|| {
        let retry = (current == AttachmentStatus::Failed).then(|| {
            Button::new(
                "message-retry-attachment",
                foundation_i18n::text!(ctx, "Retry attachment"),
                change_action.clone(),
            )
            .with_value(state.action_value("retry-attachment"))
            .render(true)
        });
        let remove = Button::new(
            "message-remove-attachment",
            foundation_i18n::text!(ctx, "Remove attachment"),
            change_action.clone(),
        )
        .with_value(state.action_value("remove-attachment"))
        .render(true);
        foundation_ui_runtime::html! {
            <Stack id="message-attachment" spacing="8">
                <Text id="message-file-name">{"reference.pdf"}</Text>
                {retry}
                {remove}
            </Stack>
        }
    });
    let completion = message.held.map(|attempt| {
        let value = state.action_value(format!("finish-{}", attempt.value()));
        Button::new(
            "message-complete-held",
            foundation_i18n::text!(ctx, "Deliver the held retry result"),
            change_action.clone(),
        )
        .with_value(value)
        .render(true)
    });
    foundation_ui_runtime::html! { <Stack id={ATTACHMENT}>{visible}{completion}</Stack> }
}

fn screen<const SERVER: bool>(state: &Document, message: Message, draft: &str, ctx: &Ctx) -> Html {
    let title = message.case.title(ctx);
    let label = foundation_i18n::text!(ctx, "Message draft");
    let input = TextInput::new(DRAFT, label).with_submit(if SERVER {
        typed_action_reference::<ServerRefresh, String>()
    } else {
        typed_action_reference::<LocalRefresh, String>()
    });
    let input = if SERVER {
        input.with_action_state()
    } else {
        input
    };
    let mut draft = input.render(draft.to_owned());
    draft
        .attributes
        .push(("class".into(), "explorer-detail-field".into()));
    let attachment = attachment::<SERVER>(state, message, ctx);
    let status = status(message, ctx);
    let navigation_title =
        NavigationTitle::new("message-navigation", foundation_i18n::text!(ctx, "Message"))
            .with_utility_classes("explorer-story-screen-title")
            .render();
    let show_catalog = Button::new(
        "show-catalog",
        foundation_i18n::text!(ctx, "Back to stories"),
        typed_action_reference::<Catalog<SERVER>, String>(),
    )
    .with_utility_classes("explorer-detail-back")
    .with_value(state.action_value(""))
    .render(true);
    let sheet_title = SheetTitle::new("message-heading", title)
        .with_utility_classes("explorer-detail-title")
        .render();
    let refresh_message = Button::passive(
        "refresh-message",
        foundation_i18n::text!(ctx, "Refresh message"),
    )
    .as_submit()
    .with_utility_classes("explorer-detail-primary")
    .render(true);
    foundation_ui_runtime::html! {
        <Stack id="message-case" class="explorer-story-screen" lang={state.locale().tag()} dir={state.locale().direction()}>
            {navigation_title}
            {crate::stories::explorer::catalog::live::story_control(state, message.case.name)}
            <Scroll>
                <Stack id="message-form" class="explorer-detail-flow" align="start" spacing="14">
                    {show_catalog}
                    {sheet_title}
                    <Text>Message draft</Text>
                    {draft}
                    {refresh_message}
                    {status}
                    {attachment}
                </Stack>
            </Scroll>
        </Stack>
    }
}

fn inactive() -> ErrorTrace<ActionError> {
    input_error("Open a message before using its attachment")
}

pub(super) fn open<const SERVER: bool>(
    ctx: &Context,
    state: &mut Document,
    case: MessageCase,
) -> ActionResult {
    let guard = state.enter_route(document::NavRoute::Story(document::StoryRoute::Message(
        case.name,
    )));
    let next = Message::new(case);
    let previous = std::mem::replace(&mut state.case, CaseState::Message(next));
    if let Err(error) = replace_view::<SERVER>(ctx, state, next, "") {
        state.case = previous;
        state.rollback_route(guard);
        return Err(error);
    }
    Ok(())
}

fn replace_view<const SERVER: bool>(
    ctx: &Context,
    state: &mut Document,
    message: Message,
    draft: &str,
) -> ActionResult {
    let render = document::render_context(ctx, state);
    let view = screen::<SERVER>(state, message, draft, render.inner());
    let signed = SERVER.then(|| state.action_value(message.case.name));
    let mount = full_view_with_mount(&render, ctx.receiver(), &view, signed.as_ref())?;
    state.mount = mount;
    Ok(())
}

pub(super) struct Open<const SERVER: bool>;

#[foundation_ui_runtime::view_defaults(name = "open_message")]
impl<const SERVER: bool> RenderPlatform for Open<SERVER> {
    fn origin() -> Option<Origin> {
        Some(document::origin::<SERVER>())
    }

    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        document::with_state::<SERVER, _>(ctx, &event.input_value, |state, argument| {
            let case = CASES
                .iter()
                .copied()
                .find(|case| case.name == argument)
                .ok_or_else(|| input_error("Choose a registered message case"))?;
            if document::uses_mounted_updates::<SERVER>(ctx) {
                state.check_event(case.name, &event)?;
            }
            open::<SERVER>(ctx, state, case)
        })?
    }
}

struct Change<const SERVER: bool>;

#[foundation_ui_runtime::view_defaults(name = "change_attachment")]
impl<const SERVER: bool> RenderPlatform for Change<SERVER> {
    fn origin() -> Option<Origin> {
        Some(document::origin::<SERVER>())
    }

    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        document::with_state::<SERVER, _>(ctx, &event.input_value, |state, directive| {
            let CaseState::Message(mut next) = state.case else {
                return Err(inactive());
            };
            match directive {
                "retry-attachment" => {
                    state.check_event("message-retry-attachment", &event)?;
                    next.retry();
                }
                "remove-attachment" => {
                    state.check_event("message-remove-attachment", &event)?;
                    next.attachment.remove();
                }
                command => {
                    state.check_event("message-complete-held", &event)?;
                    let requested = command
                        .strip_prefix("finish-")
                        .and_then(|part| part.parse().ok());
                    let attempt = next
                        .held
                        .take()
                        .filter(|attempt| Some(attempt.value()) == requested)
                        .ok_or_else(|| input_error("Deliver the result for the held retry"))?;
                    next.complete(attempt);
                }
            }
            let render = document::render_context(ctx, state);
            let status = status(next, render.inner());
            let attachment = attachment::<SERVER>(state, next, render.inner());
            let mount = state.mount.as_mut().ok_or_else(inactive)?;
            mount.refresh(
                &render,
                ctx.receiver(),
                &status,
                &[STATUS, RETRIES, SUCCESSES],
            )?;
            mount.replace_named(
                &render,
                ctx.receiver(),
                ATTACHMENT,
                &attachment,
                None::<&()>,
            )?;
            state.case = CaseState::Message(next);
            Ok(())
        })?
    }
}

fn refresh<const SERVER: bool, T>(
    ctx: &Context,
    event: &Interaction<T>,
    token: &str,
) -> ActionResult {
    if event.event_name != "submit" {
        return Err(input_error("Use the message draft submit action"));
    }
    document::with_state::<SERVER, _>(ctx, token, |state, case| {
        state.check_event(DRAFT, event)?;
        let CaseState::Message(message) = state.case else {
            return Err(inactive());
        };
        if SERVER && message.case.name != case {
            return Err(inactive());
        }
        replace_view::<SERVER>(ctx, state, message, &event.input_value)
    })?
}

struct LocalRefresh;
struct ServerRefresh;

#[foundation_ui_runtime::view_defaults(name = "refresh_message")]
impl RenderPlatform for LocalRefresh {
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        refresh::<false, _>(ctx, &event, "")
    }
}

impl RenderPlatform for ServerRefresh {
    type State = String;
    type Input = String;
    const NAME: &'static str = "refresh_message";

    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    async fn web(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
        refresh::<true, _>(ctx, &event, &event.state)
    }
}

pub(super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    actions.register(Open::<SERVER>)?;
    actions.register(Change::<SERVER>)?;
    if SERVER {
        actions.register(ServerRefresh)
    } else {
        actions.register(LocalRefresh)
    }
}

/// Render the initial server frame for a message case.
///
/// # Errors
/// Return an error when the server document cannot be created or rendered.
#[cfg(not(target_family = "wasm"))]
pub fn initial_frame(ctx: &Context, case: MessageCase) -> ActionResult {
    document::with_new_document(ctx, |state| open::<true>(ctx, state, case))?
}

pub(super) fn preview(case: MessageCase, ctx: &Ctx) -> Html {
    let label = foundation_i18n::text!(ctx, "Message draft");
    let mut draft = TextInput::new(format!("story-draft-{}", case.name), label).render_enabled(
        foundation_i18n::text!(ctx, "Please review the brief."),
        false,
    );
    draft
        .attributes
        .push(("class".into(), "explorer-preview-field".into()));
    let status = if case.held {
        foundation_i18n::text!(ctx, "Retry in progress")
    } else {
        foundation_i18n::text!(ctx, "Attachment failed")
    };
    foundation_ui_runtime::html! {
        <Stack align="start" spacing="6">
            {draft}
            <Stack axis="horizontal" spacing="8">
                <Text>{"reference.pdf"}</Text>
                <Text class="explorer-story-preview-hint">{status}</Text>
            </Stack>
        </Stack>
    }
}
