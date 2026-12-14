//! Keep the sample share form separate from the accepted local access.

use std::borrow::Cow;

use foundation_context::Ctx;
use foundation_ui::components::{overlays::Notification, Button, Dialog, TextInput};
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError},
    view::{template_types::Html, typed_action_reference, RenderPlatform},
};

use crate::document::{input_error, with_state};

use super::super::Site;

const OPEN: &str = "dialog-share-open";
const ACCESS: &str = "dialog-share-access";
const VIEW: &str = "dialog-share-view";
const EDIT: &str = "dialog-share-edit";
const NOTE: &str = "dialog-share-note";
const CANCEL: &str = "dialog-share-cancel";
const CONFIRM: &str = "dialog-share-confirm";
const SAMPLE: &str = "dialog-share-sample";
const RESET: &str = "dialog-share-reset";

#[derive(Clone, Copy, Debug, Default)]
enum Access {
    #[default]
    View,
    Edit,
}

impl Access {
    fn label(self, ctx: &Ctx) -> Cow<'static, str> {
        match self {
            Self::View => foundation_i18n::text!(ctx, "Can view"),
            Self::Edit => foundation_i18n::text!(ctx, "Can edit"),
        }
    }
}

#[derive(Clone, Debug, Default)]
struct Form {
    access: Access,
    menu: bool,
    note: String,
}

#[derive(Debug, Default)]
pub(super) struct State {
    form: Option<Form>,
    sample: Form,
    confirmed: bool,
}

fn action<const SERVER: bool>() -> String {
    if SERVER {
        typed_action_reference::<ServerShare, String>()
    } else {
        typed_action_reference::<LocalShare, String>()
    }
}

fn button<const SERVER: bool>(name: &'static str, label: Cow<'static, str>) -> Html {
    let button = Button::new(name, label, action::<SERVER>());
    if SERVER {
        button.with_action_state().render(true)
    } else {
        button.render(true)
    }
}

fn panel<const SERVER: bool>(form: &Form, ctx: &Ctx) -> Html {
    let title = foundation_i18n::text!(ctx, "Share a file");
    let access = button::<SERVER>(ACCESS, form.access.label(ctx));
    let choices = form.menu.then(|| {
        let view = button::<SERVER>(VIEW, Access::View.label(ctx));
        let edit = button::<SERVER>(EDIT, Access::Edit.label(ctx));
        foundation_ui_runtime::html! { <Stack id="dialog-share-choices">{view}{edit}</Stack> }
    });
    let note_label = foundation_i18n::text!(ctx, "Optional note");
    let note = TextInput::new(NOTE, note_label.clone())
        .with_change(action::<SERVER>())
        .with_submit(action::<SERVER>());
    let note = if SERVER {
        note.with_action_state()
    } else {
        note
    };
    let note = note.render(form.note.clone());
    let mut cancel = Html::view_element(
        "CancelButton",
        vec![
            ("id".into(), CANCEL.into()),
            ("ewe:on:tap".into(), action::<SERVER>().into()),
        ],
        SERVER,
    );
    let mut cancel_label = Html::new();
    cancel_label.text = Some(foundation_i18n::text!(ctx, "Cancel").into());
    cancel.children.push(cancel_label);
    let share = button::<SERVER>(CONFIRM, foundation_i18n::text!(ctx, "Share"));
    let content = foundation_ui_runtime::html! {
        <Stack id="dialog-share-body" class="explorer-dialog-content" align="start" spacing="12">
            <SheetTitle>{title.clone()}</SheetTitle>
            <Text id="dialog-share-file">{"Project brief.pdf"}</Text>
            <Text id="dialog-share-recipient">{"Morgan Lee"}</Text>
            <Stack align="start" spacing="8">{access}{choices}</Stack>
            <Text>{note_label}</Text>{note}
            <Text>This example changes sample access only.</Text>
            <Stack axis="horizontal" spacing="8">{cancel}{share}</Stack>
        </Stack>
    };
    Dialog::new("dialog-share-modal", title).render(content)
}

pub(super) fn render<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let opener = button::<SERVER>(OPEN, foundation_i18n::text!(ctx, "Share a file"));
    let panel = state.form.as_ref().map(|form| panel::<SERVER>(form, ctx));
    let reset = button::<SERVER>(RESET, foundation_i18n::text!(ctx, "Reset share sample"));
    let feedback = state.confirmed.then(|| {
        let access = state.sample.access.label(ctx);
        let label = foundation_i18n::text!(ctx, "Sample access: {access}", access = access.as_ref());
        let mut notices = Notification::new("dialog-share-result");
        notices.push("dialog-share-confirmed", label);
        let notice = notices.render();
        foundation_ui_runtime::html! {
            <Stack>{notice}<Text id="dialog-share-saved-note">{state.sample.note.clone()}</Text></Stack>
        }
    });
    foundation_ui_runtime::html! { <Stack id={SAMPLE} spacing="8">{opener}{reset}{feedback}{panel}</Stack> }
}

fn change<const SERVER: bool, T>(
    ctx: &Context,
    token: &str,
    event: &Interaction<T>,
) -> ActionResult {
    with_state::<SERVER, _>(ctx, token, |document, _| {
        let site = Site::for_panel(document, "Dialog")?;
        if matches!(event.event_name.as_str(), "change" | "submit")
            && site.owns(document, NOTE, event)
        {
            let Some(form) = document.panel_state.dialog.share.form.as_mut() else {
                return Err(input_error("Open the share form"));
            };
            form.note.clone_from(&event.input_value);
            return if event.event_name == "submit" {
                site.refresh::<SERVER>(ctx, document, "Dialog", &[NOTE])
            } else {
                Ok(())
            };
        }
        let command = [OPEN, ACCESS, VIEW, EDIT, CANCEL, CONFIRM, RESET]
            .into_iter()
            .find(|name| site.owns(document, name, event))
            .filter(|_| event.event_name == "tap")
            .ok_or_else(|| input_error("Activate a named share command"))?;
        let state = &mut document.panel_state.dialog.share;
        match command {
            RESET if state.form.is_none() => *state = State::default(),
            OPEN if state.form.is_none() => state.form = Some(state.sample.clone()),
            CANCEL if state.form.is_some() => state.form = None,
            CONFIRM if state.form.is_some() => {
                state.sample = state.form.take().expect("Check the open sample form");
                state.sample.menu = false;
                state.confirmed = true;
            }
            ACCESS | VIEW | EDIT => {
                let Some(form) = state.form.as_mut() else {
                    return Err(input_error("Open the share form"));
                };
                match command {
                    ACCESS => form.menu = !form.menu,
                    VIEW if form.menu => {
                        form.access = Access::View;
                        form.menu = false;
                    }
                    EDIT if form.menu => {
                        form.access = Access::Edit;
                        form.menu = false;
                    }
                    _ => return Err(input_error("Open the sample access menu")),
                }
            }
            _ => return Err(input_error("Use the active share form")),
        }
        crate::catalog::replace_sample_target::<SERVER>(ctx, document, "Dialog", site, SAMPLE)
    })?
}

struct LocalShare;
struct ServerShare;

#[foundation_ui_runtime::view_defaults(name = "change_explorer_sample_share")]
impl RenderPlatform for LocalShare {
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        change::<false, _>(ctx, "", &event)
    }
}

impl RenderPlatform for ServerShare {
    type State = String;
    type Input = String;
    const NAME: &'static str = "change_explorer_sample_share";

    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    async fn web(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
        change::<true, _>(ctx, &event.state, &event)
    }
}

pub(super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    if SERVER {
        actions.register(ServerShare)
    } else {
        actions.register(LocalShare)
    }
}
