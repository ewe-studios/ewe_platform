//! Open and close a native modal with the public Dialog component.

use std::borrow::Cow;

use foundation_context::Ctx;
use foundation_ui::components::{Button, Dialog, TextInput};
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError},
    view::{template_types::Html, typed_action_reference, RenderPlatform},
};

use super::Site;

mod share;

use crate::document::{input_error, render_context, with_state};

const PREVIEW_CANCEL: &str = "dialog-preview-cancel";
const PREVIEW_SAMPLE: &str = "dialog-sample";
const OPEN: &str = "dialog-open";
const CLOSE: &str = "dialog-close";
const SLOT: &str = "dialog-slot";
const MODAL: &str = "dialog-modal";
const DRAFT: &str = "dialog-draft";
const DRAFT_STATUS: &str = "dialog-draft-status";
const FORM: &str = "dialog-form-input";

#[derive(Debug, Default)]
pub(super) struct State {
    open: bool,
    preview_cancelled: bool,
    draft: String,
    form_value: String,
    share: share::State,
}

pub(super) fn title(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Dialog")
}

fn activation<const SERVER: bool>() -> Cow<'static, str> {
    if SERVER {
        typed_action_reference::<ServerChange, String>().into()
    } else {
        typed_action_reference::<LocalChange, String>().into()
    }
}

fn close_button<const SERVER: bool>(ctx: &Ctx) -> Html {
    let label = foundation_i18n::text!(ctx, "Close dialog");
    let button = Button::new(CLOSE, label, activation::<SERVER>());
    if SERVER {
        button.with_action_state().render(true)
    } else {
        button.render(true)
    }
}

fn dialog_slot<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let dialog = state.open.then(|| {
        let label = foundation_i18n::text!(ctx, "Example dialog");
        let message = foundation_i18n::text!(ctx, "This dialog is open.");
        let reply_label = foundation_i18n::text!(ctx, "Reply");
        let reply = TextInput::new(FORM, reply_label.clone()).with_submit(activation::<SERVER>());
        let reply = if SERVER {
            reply.with_action_state()
        } else {
            reply
        };
        let reply = reply.render(state.form_value.clone());
        let close = close_button::<SERVER>(ctx);
        let content = foundation_ui_runtime::html! {
            <Stack id="dialog-content" align="start" spacing="12">
                <SheetTitle>{label.clone()}</SheetTitle>
                <Text>{message}</Text>
                <Stack align="start" spacing="8"><Text>{reply_label}</Text>{reply}</Stack>
                {close}
            </Stack>
        };
        Dialog::new(MODAL, label).render(content)
    });
    foundation_ui_runtime::html! { <Stack id={SLOT}>{dialog}</Stack> }
}

pub(super) fn render<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let open_label = foundation_i18n::text!(ctx, "Open dialog");
    let draft_label = foundation_i18n::text!(ctx, "Message draft");
    let draft = TextInput::new(DRAFT, draft_label.clone()).with_submit(activation::<SERVER>());
    let draft = if SERVER {
        draft.with_action_state()
    } else {
        draft
    };
    let draft = draft.render(state.draft.clone());
    let draft_status = foundation_i18n::text!(ctx, "Draft: {draft}", draft = state.draft.as_str());
    let open = if state.open {
        None
    } else {
        let button = Button::new(OPEN, open_label, activation::<SERVER>());
        Some(if SERVER {
            button.with_action_state().render(true)
        } else {
            button.render(true)
        })
    };
    let slot = dialog_slot::<SERVER>(state, ctx);
    let share = share::render::<SERVER>(&state.share, ctx);
    foundation_ui_runtime::html! {
        <Stack id="dialog-sample" align="start" spacing="12">
            <Stack align="start" spacing="8"><Text>{draft_label}</Text>{draft}</Stack>
            <Text id={DRAFT_STATUS}>{draft_status}</Text>
            {open}{slot}{share}
        </Stack>
    }
}

pub(super) fn preview<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let title = foundation_i18n::text!(ctx, "Share this file?");
    let instruction = if state.preview_cancelled {
        foundation_i18n::text!(ctx, "Sharing cancelled.")
    } else {
        foundation_i18n::text!(ctx, "Choose who can open the file.")
    };
    let cancel = foundation_i18n::text!(ctx, "Cancel");
    let share = foundation_i18n::text!(ctx, "Share file");
    let cancel = Button::new(PREVIEW_CANCEL, cancel, activation::<SERVER>());
    let share = Button::new(OPEN, share, activation::<SERVER>());
    let (cancel, share) = if SERVER {
        (
            cancel.with_action_state().render(!state.preview_cancelled),
            share.with_action_state().render(true),
        )
    } else {
        (cancel.render(!state.preview_cancelled), share.render(true))
    };
    let slot = dialog_slot::<SERVER>(state, ctx);
    foundation_ui_runtime::html! {
        <Stack id={PREVIEW_SAMPLE} class="explorer-dialog-preview" spacing="6">
            <Text class="explorer-dialog-title">{title}</Text>
            <Text class="explorer-dialog-description">{instruction}</Text>
            <Stack axis="horizontal" class="explorer-dialog-actions">{cancel}{share}</Stack>
            {slot}
        </Stack>
    }
}

fn change<const SERVER: bool, T>(
    ctx: &Context,
    token: &str,
    event: &Interaction<T>,
) -> ActionResult {
    with_state::<SERVER, _>(ctx, token, |document, _| {
        let site = Site::for_panel(document, "Dialog")?;
        if event.event_name == "submit" {
            let owns_draft = site.owns(document, DRAFT, event);
            let owns_form = site.owns(document, FORM, event);
            let state = &mut document.panel_state.dialog;
            let names = if owns_draft {
                state.draft.clone_from(&event.input_value);
                vec![DRAFT, DRAFT_STATUS]
            } else if state.open && owns_form {
                state.form_value.clone_from(&event.input_value);
                vec![FORM]
            } else {
                return Err(input_error("Submit a mounted dialog field"));
            };
            return site.refresh::<SERVER>(ctx, document, "Dialog", &names);
        }
        if matches!(site, Site::Preview) && site.owns(document, PREVIEW_CANCEL, event) {
            document.panel_state.dialog.preview_cancelled = true;
            let render = render_context(ctx, document);
            let mut sample = preview::<SERVER>(&document.panel_state.dialog, render.inner());
            super::namespace_preview(&mut sample);
            let signed = SERVER.then(|| document.action_value(""));
            document
                .mount
                .as_mut()
                .ok_or_else(|| input_error("The dialog view is no longer active"))?
                .replace_named(
                    &render,
                    ctx.receiver(),
                    &site.name(PREVIEW_SAMPLE),
                    &sample,
                    signed.as_ref(),
                )?;
            return Ok(());
        }
        let next_open = if !document.panel_state.dialog.open && site.owns(document, OPEN, event) {
            true
        } else if document.panel_state.dialog.open && site.owns(document, CLOSE, event) {
            false
        } else {
            return Err(input_error("Activate the current dialog control"));
        };
        document.panel_state.dialog.open = next_open;
        let render = render_context(ctx, document);
        let mut slot = dialog_slot::<SERVER>(&document.panel_state.dialog, render.inner());
        if matches!(site, Site::Preview) {
            super::namespace_preview(&mut slot);
        }
        let signed = SERVER.then(|| document.action_value(""));
        document
            .mount
            .as_mut()
            .ok_or_else(|| input_error("The dialog view is no longer active"))?
            .replace_named(
                &render,
                ctx.receiver(),
                &site.name(SLOT),
                &slot,
                signed.as_ref(),
            )?;
        Ok(())
    })?
}

struct LocalChange;
struct ServerChange;

#[foundation_ui_runtime::view_defaults(name = "change_explorer_dialog")]
impl RenderPlatform for LocalChange {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The action queues its update immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        change::<false, _>(ctx, "", &event)
    }
}

impl RenderPlatform for ServerChange {
    type State = String;
    type Input = String;
    const NAME: &'static str = "change_explorer_dialog";

    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The action queues its update immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
        change::<true, _>(ctx, &event.state, &event)
    }
}

pub(super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    share::register::<SERVER>(actions)?;
    if SERVER {
        actions.register(ServerChange)
    } else {
        actions.register(LocalChange)
    }
}
