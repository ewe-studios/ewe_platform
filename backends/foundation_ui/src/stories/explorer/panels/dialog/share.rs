//! Keep the sample share form separate from the accepted local access.

use std::borrow::Cow;

use crate::components::{
    menus::{Menu, MenuCommand, MenuEntry},
    overlays::Notification,
    visuals::Avatar,
    Button, CancelButton, Dialog, SheetTitle, TextInput,
};
use foundation_context::Ctx;
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError},
    view::{template_types::Html, typed_action_reference, RenderPlatform},
};

use crate::stories::explorer::document::{input_error, with_state};

use super::super::{sample_actions::with_class, Site};

const OPEN: &str = "dialog-share-open";
const ACCESS: &str = "dialog-share-access";
const VIEW: &str = "dialog-share-view";
const EDIT: &str = "dialog-share-edit";
const NOTE: &str = "dialog-share-note";
const CLOSE: &str = "dialog-share-close";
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

fn cancel_button<const SERVER: bool>(
    name: &'static str,
    label: Cow<'static, str>,
    face: Cow<'static, str>,
    style: &'static str,
) -> Html {
    let custom_face = face != label;
    let mut button = CancelButton::new(name, label, action::<SERVER>()).with_utility_classes(style);
    if custom_face {
        button = button.with_face(face);
    }
    if SERVER {
        button.with_action_state().render(true)
    } else {
        button.render(true)
    }
}

fn access_menu_entry<const SERVER: bool>(id: &'static str, label: Cow<'static, str>) -> MenuEntry {
    let mut cmd = MenuCommand::new(id, label, action::<SERVER>(), id)
        .with_utility_classes("explorer-share-option");
    if SERVER {
        cmd = cmd.with_action_state();
    }
    MenuEntry::Command(cmd)
}

fn panel_header<const SERVER: bool>(ctx: &Ctx) -> Html {
    let close = cancel_button::<SERVER>(
        CLOSE,
        foundation_i18n::text!(ctx, "Close dialog"),
        "×".into(),
        "explorer-share-close center-face",
    );
    let heading = SheetTitle::new("dialog-share-title", "Share file")
        .with_utility_classes("explorer-share-title")
        .render();
    Dialog::header("explorer-share-header", [heading, close])
}

fn panel_footer<const SERVER: bool>(ctx: &Ctx) -> Html {
    let cancel = foundation_i18n::text!(ctx, "Cancel");
    let cancel = cancel_button::<SERVER>(
        CANCEL,
        cancel.clone(),
        cancel,
        "explorer-share-secondary center-face",
    );
    let share = with_class(
        button::<SERVER>(CONFIRM, foundation_i18n::text!(ctx, "Share")),
        "explorer-share-primary center-face",
    );
    Dialog::trailing_footer(
        "explorer-share-actions",
        "explorer-share-spacer",
        "8",
        [cancel, share],
    )
}

fn panel<const SERVER: bool>(form: &Form, ctx: &Ctx) -> Html {
    let title = foundation_i18n::text!(ctx, "Share a file");
    let access = with_class(
        button::<SERVER>(ACCESS, form.access.label(ctx)),
        "explorer-share-access",
    );
    let choices = form.menu.then(|| {
        Menu::popup(
            "dialog-share-choices",
            vec![
                access_menu_entry::<SERVER>(VIEW, Access::View.label(ctx)),
                access_menu_entry::<SERVER>(EDIT, Access::Edit.label(ctx)),
            ],
        )
        .with_popup_classes("explorer-share-choices")
        .render_popup()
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
    let mut note = with_class(note.render(form.note.clone()), "explorer-share-note");
    note.attributes.push((
        "placeholder".into(),
        foundation_i18n::text!(ctx, "Add a note").into(),
    ));
    let header = panel_header::<SERVER>(ctx);
    let file_row = foundation_ui_runtime::html! {
        <Stack class="explorer-share-file-row" axis="horizontal" spacing="12">
            <Text class="explorer-share-file-icon">{"▤"}</Text>
            <Stack align="start" spacing="3">
                <Text id="dialog-share-file" class="explorer-share-name">{"Project brief.pdf"}</Text>
                <Text id="dialog-share-file-size" class="explorer-share-muted">{"2.4 MB"}</Text>
            </Stack>
        </Stack>
    };
    let avatar = Avatar::new("dialog-share-avatar", "Maya Chen")
        .with_initials("MC")
        .with_utility_classes("explorer-share-avatar")
        .render(None);
    let access_group = foundation_ui_runtime::html! {
        <Stack class="explorer-share-note-group" spacing="6">
            <Text class="explorer-share-name">People with access</Text>
            <Stack class="explorer-share-recipient-row" axis="horizontal" spacing="12">
                <Stack axis="horizontal" spacing="10" align="center">
                    {avatar}
                    <Text id="dialog-share-recipient" class="explorer-share-name">{"Maya Chen"}</Text>
                </Stack>
                {access}
            </Stack>
            {choices}
        </Stack>
    };
    let note_group = foundation_ui_runtime::html! {
        <Stack class="explorer-share-note-group" spacing="6">
            <Text class="explorer-share-name">{note_label}</Text>
            {note}
        </Stack>
    };
    let notice = foundation_ui_runtime::html! {
        <Text id="dialog-share-notice" class="explorer-share-muted">
            {foundation_i18n::text!(ctx, "This demo keeps the file on this device.")}
        </Text>
    };
    let footer = panel_footer::<SERVER>(ctx);
    Dialog::new("dialog-share-modal", title)
        .with_style_class("explorer-share-modal")
        .render_sections(
            "dialog-share-body",
            "explorer-share-body",
            "14",
            Some(header),
            [file_row, access_group, note_group, notice],
            Some(footer),
        )
}

pub(super) fn preview<const SERVER: bool>(state: &State, ctx: &Ctx, cancel: Html) -> Html {
    let opener = with_class(
        button::<SERVER>(OPEN, foundation_i18n::text!(ctx, "Share file")),
        "explorer-share-preview-action center-face",
    );
    let panel = state.form.as_ref().map(|form| panel::<SERVER>(form, ctx));
    foundation_ui_runtime::html! {
        <Stack id={SAMPLE}>
            <Stack axis="horizontal" class="explorer-dialog-actions">{cancel}{opener}</Stack>
            {panel}
        </Stack>
    }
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
        if matches!(event.event_name.as_str(), "input" | "change" | "submit")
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
        let command = [OPEN, ACCESS, VIEW, EDIT, CLOSE, CANCEL, CONFIRM, RESET]
            .into_iter()
            .find(|name| site.owns(document, name, event))
            .filter(|_| matches!(event.event_name.as_str(), "tap" | "click"))
            .ok_or_else(|| input_error("Activate a named share command"))?;
        let state = &mut document.panel_state.dialog.share;
        match command {
            RESET if state.form.is_none() => *state = State::default(),
            OPEN if state.form.is_none() => state.form = Some(state.sample.clone()),
            CLOSE | CANCEL if state.form.is_some() => state.form = None,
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
        crate::stories::explorer::catalog::replace_sample_target::<SERVER>(
            ctx, document, "Dialog", site, SAMPLE,
        )
    })?
}

struct LocalShare;
struct ServerShare;

#[foundation_ui_runtime::view_defaults(name = "change_explorer_sample_share")]
impl RenderPlatform for LocalShare {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The action queues its named update immediately"
    )]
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

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The action queues its named update immediately"
    )]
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
