//! Open and close a native modal with the public Dialog component.

use std::borrow::Cow;

use foundation_context::Ctx;
use foundation_ui::components::{
    collections::{DataTable, Scrollbar},
    messages::SELECTABLE_DOCUMENT_CLASS,
    Button, Dialog, TextInput,
};
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError},
    view::{template_types::Html, typed_action_reference, RenderPlatform},
};

use super::{sample_actions::with_class, Site};

mod share;

use crate::document::{input_error, render_context, with_state};

const PREVIEW_CANCEL: &str = "dialog-preview-cancel";
const PREVIEW_SAMPLE: &str = "dialog-sample";
const BIRTH: &str = "dialog-birth";
const CONFIRM: &str = "dialog-confirm";
const OTHER: &str = "dialog-other-open";
const BACK: &str = "dialog-other-close";
const RESET: &str = "dialog-reset";
const BRIEF: &str = "dialog-brief";
const NOTES: &str = "dialog-notes";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Example {
    Form,
    Untitled,
    Restart,
    Scroll,
    Table,
    Padding,
    Style,
    Width,
    Text,
}

fn examples(ctx: &Ctx) -> [(&'static str, Example, Cow<'static, str>); 9] {
    [
        (
            "dialog-open",
            Example::Form,
            foundation_i18n::text!(ctx, "Open Dialog"),
        ),
        (
            "dialog-untitled",
            Example::Untitled,
            foundation_i18n::text!(ctx, "Dialog without Title"),
        ),
        (
            "dialog-custom",
            Example::Restart,
            foundation_i18n::text!(ctx, "Custom Buttons"),
        ),
        (
            "dialog-scroll",
            Example::Scroll,
            foundation_i18n::text!(ctx, "Scrollable Dialog"),
        ),
        (
            "dialog-table",
            Example::Table,
            foundation_i18n::text!(ctx, "Table Dialog"),
        ),
        (
            "dialog-padding",
            Example::Padding,
            foundation_i18n::text!(ctx, "Custom Paddings"),
        ),
        (
            "dialog-style",
            Example::Style,
            foundation_i18n::text!(ctx, "Custom Dialog Style"),
        ),
        (
            "dialog-width",
            Example::Width,
            foundation_i18n::text!(ctx, "Custom Width (400px)"),
        ),
        (
            "dialog-text",
            Example::Text,
            foundation_i18n::text!(ctx, "TextView Dialog"),
        ),
    ]
}

#[derive(Debug, Default, Clone)]
struct Form {
    reply: String,
    birth: String,
}

const CLOSE: &str = "dialog-close";
const SLOT: &str = "dialog-slot";
const MODAL: &str = "dialog-modal";
const DRAFT: &str = "dialog-draft";
const DRAFT_STATUS: &str = "dialog-draft-status";
const FORM: &str = "dialog-form-input";

#[derive(Debug, Default)]
pub(super) struct State {
    open: Option<Example>,
    other: bool,
    selected: Option<&'static str>,
    decisions: usize,
    last: Option<(Example, bool)>,
    preview_cancelled: bool,
    draft: String,
    saved: Form,
    form: Form,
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

fn button<const SERVER: bool>(name: &'static str, label: Cow<'static, str>) -> Html {
    let button = Button::new(name, label, activation::<SERVER>());
    let button = if SERVER {
        button.with_action_state()
    } else {
        button
    };
    let style = if name == CONFIRM {
        "explorer-share-primary"
    } else {
        "explorer-share-secondary"
    };
    with_class(button.render(true), style)
}

fn cancel<const SERVER: bool>(name: &'static str, label: Cow<'static, str>) -> Html {
    let mut button = Html::view_element(
        "CancelButton",
        vec![
            ("id".into(), name.into()),
            ("a11y_label".into(), label.clone().into()),
            ("class".into(), "explorer-share-secondary".into()),
            ("ewe:on:tap".into(), activation::<SERVER>().into()),
        ],
        SERVER,
    );
    let mut text = Html::new();
    text.text = Some(label.into());
    button.children.push(text);
    button
}

fn field<const SERVER: bool>(name: &'static str, label: Cow<'static, str>, value: &str) -> Html {
    let input = TextInput::new(name, label.clone())
        .with_change(activation::<SERVER>())
        .with_submit(activation::<SERVER>());
    let input = if SERVER {
        input.with_action_state()
    } else {
        input
    };
    let input = input.render(value.to_owned());
    foundation_ui_runtime::html! { <Stack class="explorer-share-body" spacing="6"><Text>{label}</Text>{input}</Stack> }
}

fn body<const SERVER: bool>(example: Example, state: &State, ctx: &Ctx) -> Html {
    match example {
        Example::Form => {
            let reply = field::<SERVER>(
                FORM,
                foundation_i18n::text!(ctx, "Reply"),
                &state.form.reply,
            );
            let birth = field::<SERVER>(
                BIRTH,
                foundation_i18n::text!(ctx, "Date of Birth"),
                &state.form.birth,
            );
            let other = button::<SERVER>(OTHER, foundation_i18n::text!(ctx, "Open Other Dialog"));
            foundation_ui_runtime::html! { <Stack class="explorer-share-body" spacing="8">{reply}{birth}{other}</Stack> }
        }
        Example::Scroll => {
            let rows = (1..=14).map(|n| {
                let label = foundation_i18n::text!(ctx, "File row {n}", n = n);
                foundation_ui_runtime::html! {
                    <Stack id={format!("dialog-row-{n}")} height="24">
                        <Text>{label}</Text>
                    </Stack>
                }
            });
            let scroll = Scrollbar::new("dialog-rows", 14, 6).render_rows(rows);
            foundation_ui_runtime::html! { <Stack width="300" height="144">{scroll}</Stack> }
        }
        Example::Table => {
            let mut table = DataTable::new(
                "dialog-files",
                [
                    (BRIEF, foundation_i18n::text!(ctx, "Brief")),
                    (NOTES, foundation_i18n::text!(ctx, "Notes")),
                ],
                activation::<SERVER>(),
            );
            if let Some(selected) = state.selected {
                assert!(table.select(selected), "Select a mounted file");
            }
            let mut rows = table.render();
            if SERVER {
                super::bind_signed_state(&mut rows);
            }
            rows
        }
        Example::Text => {
            let message = foundation_i18n::text!(ctx, "Select this message.");
            foundation_ui_runtime::html! { <Stack class={SELECTABLE_DOCUMENT_CLASS}><Text id="dialog-message">{message}</Text></Stack> }
        }
        _ => {
            let message = match example {
                Example::Restart => foundation_i18n::text!(ctx, "Restart now to apply the update?"),
                Example::Width => foundation_i18n::text!(ctx, "Your settings are ready."),
                Example::Padding => {
                    foundation_i18n::text!(ctx, "This dialog has more space around its content.")
                }
                Example::Style => foundation_i18n::text!(ctx, "This dialog has rounded corners."),
                _ => foundation_i18n::text!(ctx, "This dialog is open."),
            };
            foundation_ui_runtime::html! { <Text>{message}</Text> }
        }
    }
}

fn modal<const SERVER: bool>(example: Example, state: &State, ctx: &Ctx) -> Html {
    let label = match example {
        Example::Form => foundation_i18n::text!(ctx, "Example dialog"),
        Example::Untitled => foundation_i18n::text!(ctx, "Dialog without Title"),
        Example::Restart => foundation_i18n::text!(ctx, "Restart application"),
        Example::Scroll => foundation_i18n::text!(ctx, "Dialog with scrollbar"),
        Example::Table => foundation_i18n::text!(ctx, "Dialog with Table"),
        Example::Padding | Example::Style => foundation_i18n::text!(ctx, "Custom Dialog Title"),
        Example::Width => foundation_i18n::text!(ctx, "Settings"),
        Example::Text => foundation_i18n::text!(ctx, "TextView Dialog"),
    };
    let title = (example != Example::Untitled).then(|| {
        foundation_ui_runtime::html! {
            <SheetTitle id="dialog-title">{label.clone()}</SheetTitle>
        }
    });
    let body = body::<SERVER>(example, state, ctx);
    // Only a CancelButton accepts Escape. The restart prompt requires an explicit choice.
    let close = if example == Example::Restart {
        button::<SERVER>(CLOSE, foundation_i18n::text!(ctx, "Later"))
    } else {
        cancel::<SERVER>(CLOSE, foundation_i18n::text!(ctx, "Cancel"))
    };
    let confirm = match example {
        Example::Restart => Some(foundation_i18n::text!(ctx, "Restart Now")),
        Example::Width => Some(foundation_i18n::text!(ctx, "Done")),
        Example::Form | Example::Scroll | Example::Text => {
            Some(foundation_i18n::text!(ctx, "Confirm"))
        }
        _ => None,
    }
    .map(|label| button::<SERVER>(CONFIRM, label));
    let other = state.other.then(|| {
        let title = foundation_i18n::text!(ctx, "Other Dialog");
        let back = cancel::<SERVER>(BACK, foundation_i18n::text!(ctx, "Cancel"));
        Dialog::new("dialog-other", title.clone()).render(foundation_ui_runtime::html! {
            <Stack spacing="12"><SheetTitle>{title}</SheetTitle>{back}</Stack>
        })
    });
    let content = foundation_ui_runtime::html! {
        <Stack id="dialog-content" class="explorer-share-body" align="start" spacing="12">
            {title}{body}
            <Stack axis="horizontal" spacing="8">{close}{confirm}</Stack>
            {other}
        </Stack>
    };
    let style = match example {
        Example::Padding => "explorer-dialog-padded",
        Example::Width => "explorer-dialog-compact",
        _ => "explorer-share-modal",
    };
    with_class(Dialog::new(MODAL, label).render(content), style)
}

fn dialog_slot<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let dialog = state
        .open
        .map(|example| modal::<SERVER>(example, state, ctx));
    let result = match state.last {
        None => foundation_i18n::text!(ctx, "No decision"),
        Some((Example::Restart, true)) => foundation_i18n::text!(ctx, "Restart requested"),
        Some((Example::Restart, false)) => foundation_i18n::text!(ctx, "Restart postponed"),
        Some((Example::Width, true)) => foundation_i18n::text!(ctx, "Done"),
        Some((_, true)) => foundation_i18n::text!(ctx, "Confirmed"),
        Some((_, false)) => foundation_i18n::text!(ctx, "Cancelled"),
    };
    let count = foundation_i18n::text!(ctx, "Decisions: {count}", count = state.decisions);
    foundation_ui_runtime::html! {
        <Stack id={SLOT}><Text id="dialog-result">{result}</Text><Text id="dialog-count">{count}</Text>{dialog}</Stack>
    }
}

pub(super) fn render<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let draft_label = foundation_i18n::text!(ctx, "Message draft");
    let draft = TextInput::new(DRAFT, draft_label.clone()).with_submit(activation::<SERVER>());
    let draft = if SERVER {
        draft.with_action_state()
    } else {
        draft
    };
    let draft = with_class(draft.render(state.draft.clone()), "explorer-detail-field");
    let draft_status = foundation_i18n::text!(ctx, "Draft: {draft}", draft = state.draft.as_str());
    let mut openers = Html::view_element(
        "Stack",
        vec![
            ("spacing".into(), "8".into()),
            ("align".into(), "start".into()),
        ],
        false,
    );
    openers
        .children
        .extend(examples(ctx).map(|(name, _, label)| button::<SERVER>(name, label)));
    let reset = button::<SERVER>(RESET, foundation_i18n::text!(ctx, "Reset decisions"));
    let slot = dialog_slot::<SERVER>(state, ctx);
    let share = share::render::<SERVER>(&state.share, ctx);
    foundation_ui_runtime::html! {
        <Stack id="dialog-sample" class="explorer-detail-flow" align="start" spacing="12">
            <Stack align="start" spacing="8"><Text>{draft_label}</Text>{draft}</Stack>
            <Text id={DRAFT_STATUS}>{draft_status}</Text>
            {slot}{openers} {reset}{share}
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
    let cancel = Button::new(PREVIEW_CANCEL, cancel, activation::<SERVER>());
    let cancel = if SERVER {
        cancel.with_action_state()
    } else {
        cancel
    };
    let preview =
        share::preview::<SERVER>(&state.share, ctx, cancel.render(!state.preview_cancelled));
    foundation_ui_runtime::html! {
        <Stack id={PREVIEW_SAMPLE} class="explorer-dialog-preview" spacing="6">
            <Text class="explorer-dialog-title">{title}</Text>
            <Text class="explorer-dialog-description">{instruction}</Text>
            {preview}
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
        if matches!(event.event_name.as_str(), "change" | "submit") {
            let field = [DRAFT, FORM, BIRTH]
                .into_iter()
                .find(|name| site.owns(document, name, event))
                .ok_or_else(|| input_error("Use a mounted dialog field"))?;
            let state = &mut document.panel_state.dialog;
            match (state.open, field) {
                (None, DRAFT) if event.event_name == "submit" => {
                    state.draft.clone_from(&event.input_value);
                    return site.refresh::<SERVER>(ctx, document, "Dialog", &[DRAFT, DRAFT_STATUS]);
                }
                (Some(Example::Form), FORM) if !state.other => {
                    state.form.reply.clone_from(&event.input_value);
                }
                (Some(Example::Form), BIRTH) if !state.other => {
                    state.form.birth.clone_from(&event.input_value);
                }
                _ => return Err(input_error("Edit the active dialog field")),
            }
            return if event.event_name == "submit" {
                site.refresh::<SERVER>(ctx, document, "Dialog", &[field])
            } else {
                Ok(())
            };
        }
        if event.event_name != "tap" {
            return Err(input_error("Activate a dialog command"));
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
        let owns = |name: &str| site.owns(document, name, event);
        if document.panel_state.dialog.open.is_none() {
            if owns(RESET) {
                let state = &mut document.panel_state.dialog;
                state.last = None;
                state.decisions = 0;
            } else {
                let (_, example, _) = examples(ctx.inner())
                    .into_iter()
                    .find(|(name, _, _)| owns(name))
                    .ok_or_else(|| input_error("Choose a dialog example"))?;
                let state = &mut document.panel_state.dialog;
                state.open = Some(example);
                state.form.clone_from(&state.saved);
                state.selected = None;
            }
        } else {
            let command = [OTHER, BACK, CLOSE, CONFIRM, BRIEF, NOTES]
                .into_iter()
                .find(|name| owns(name))
                .ok_or_else(|| input_error("Use the active dialog"))?;
            let state = &mut document.panel_state.dialog;
            match (state.open, state.other, command) {
                (Some(Example::Form), false, OTHER) => state.other = true,
                (Some(Example::Form), true, BACK) => state.other = false,
                (Some(Example::Table), false, BRIEF | NOTES) => {
                    state.selected = Some(command);
                    return site.refresh::<SERVER>(ctx, document, "Dialog", &[BRIEF, NOTES]);
                }
                (Some(example), false, CLOSE | CONFIRM) => {
                    let confirmed = command == CONFIRM;
                    if confirmed && example == Example::Form {
                        state.saved.clone_from(&state.form);
                    }
                    state.last = Some((example, confirmed));
                    state.decisions += 1;
                    state.open = None;
                }
                _ => return Err(input_error("Use the top dialog")),
            }
        }
        crate::catalog::replace_sample_target::<SERVER>(ctx, document, "Dialog", site, SLOT)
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
