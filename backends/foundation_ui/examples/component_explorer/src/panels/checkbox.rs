//! Exercise individual selection, mixed selection and reset with the public checkbox.

use std::borrow::Cow;

use foundation_context::Ctx;
use foundation_ui::{components::Checkbox, shared::ui_base::CheckState};
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError},
    view::{template_types::Html, typed_action_reference, RenderPlatform},
};

use super::Site;

use crate::document::{input_error, with_state};

const ALL: &str = "checkbox-all";
const NOTES: &str = "checkbox-notes";
const PHOTOS: &str = "checkbox-photos";
const LOCKED: &str = "checkbox-locked";
const RESET: &str = "checkbox-reset";
const SELECTED: &str = "checkbox-selected-count";
const ACCEPTED: &str = "checkbox-activation-count";

#[derive(Debug, Default)]
pub(super) struct Selection {
    notes: bool,
    photos: bool,
    activations: usize,
}

impl Selection {
    fn group(&self) -> CheckState {
        match (self.notes, self.photos) {
            (true, true) => CheckState::Checked,
            (false, false) => CheckState::Unchecked,
            _ => CheckState::Indeterminate,
        }
    }

    fn set_checked(&mut self, name: &str, checked: bool) -> Result<(), &'static str> {
        let before = (self.notes, self.photos);
        match name {
            ALL => (self.notes, self.photos) = (checked, checked),
            NOTES => self.notes = checked,
            PHOTOS => self.photos = checked,
            _ => return Err("Change a mounted checkbox"),
        }
        if before != (self.notes, self.photos) {
            self.activations = self.activations.saturating_add(1);
        }
        Ok(())
    }
}

pub(super) fn title(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Checkbox")
}

fn control<const SERVER: bool>(
    id: &'static str,
    label: Cow<'static, str>,
    state: CheckState,
    enabled: bool,
) -> Html {
    let action = if SERVER {
        typed_action_reference::<ServerChange, String>()
    } else {
        typed_action_reference::<LocalChange, String>()
    };
    let checkbox = Checkbox::new(id, label, action);
    if SERVER {
        checkbox.with_action_state().render(state, enabled)
    } else {
        checkbox.render(state, enabled)
    }
}

pub(super) fn render<const SERVER: bool>(selection: &Selection, ctx: &Ctx) -> Html {
    let all_label = foundation_i18n::text!(ctx, "All files");
    let notes_label = foundation_i18n::text!(ctx, "Notes");
    let photos_label = foundation_i18n::text!(ctx, "Photos");
    let locked_label = foundation_i18n::text!(ctx, "Locked file");
    let locked = control::<SERVER>(LOCKED, locked_label.clone(), CheckState::Checked, false);
    let all = control::<SERVER>(ALL, all_label.clone(), selection.group(), true);
    let notes = control::<SERVER>(
        NOTES,
        notes_label.clone(),
        if selection.notes {
            CheckState::Checked
        } else {
            CheckState::Unchecked
        },
        true,
    );
    let photos = control::<SERVER>(
        PHOTOS,
        photos_label.clone(),
        if selection.photos {
            CheckState::Checked
        } else {
            CheckState::Unchecked
        },
        true,
    );
    let selected = usize::from(selection.notes) + usize::from(selection.photos);
    let count = foundation_i18n::text!(ctx, "Selected {count} of 2", count = selected);
    let activations = foundation_i18n::text!(
        ctx,
        "Checkbox activations: {count}",
        count = selection.activations
    );
    let action = if SERVER {
        typed_action_reference::<ServerChange, String>()
    } else {
        typed_action_reference::<LocalChange, String>()
    };
    let title = foundation_i18n::text!(ctx, "Reset example");
    let mut reset = Html::view_element(
        "Button",
        vec![
            ("id".into(), RESET.into()),
            ("ewe:on:tap".into(), action.into()),
        ],
        SERVER,
    );
    reset.children.push(Html::text(title));
    foundation_ui_runtime::html! {
        <Stack id="checkbox-sample" align="start" spacing="12">
            <Stack axis="horizontal" align="center" spacing="10"><Text>{all_label}</Text>{all}</Stack>
            <Stack axis="horizontal" align="center" spacing="10"><Text>{notes_label}</Text>{notes}</Stack>
            <Stack axis="horizontal" align="center" spacing="10"><Text>{photos_label}</Text>{photos}</Stack>
            <Stack axis="horizontal" align="center" spacing="10"><Text>{locked_label}</Text>{locked}</Stack>
            <Text id={SELECTED}>{count}</Text>
            <Text id={ACCEPTED}>{activations}</Text>
            {reset}
        </Stack>
    }
}

fn change<const SERVER: bool, T>(
    ctx: &Context,
    token: &str,
    event: &Interaction<T>,
) -> ActionResult {
    with_state::<SERVER, _>(ctx, token, |document, _| {
        let site = Site::for_panel(document, "Checkbox")?;
        if matches!(event.event_name.as_str(), "click" | "tap") && site.owns(document, RESET, event)
        {
            document.panel_state.checkbox = Selection::default();
        } else if event.event_name == "change" {
            let name = [ALL, NOTES, PHOTOS]
                .into_iter()
                .find(|name| site.owns(document, name, event))
                .ok_or_else(|| input_error("Change a mounted checkbox"))?;
            let checked = match event.input_value.as_str() {
                "true" => true,
                "false" => false,
                _ => return Err(input_error("Use a Boolean checked value")),
            };
            document
                .panel_state
                .checkbox
                .set_checked(name, checked)
                .map_err(input_error)?;
        } else {
            return Err(input_error("Use a checkbox change or the reset button"));
        }
        site.refresh::<SERVER>(
            ctx,
            document,
            "Checkbox",
            &[ALL, NOTES, PHOTOS, SELECTED, ACCEPTED],
        )
    })?
}

struct LocalChange;
struct ServerChange;

#[foundation_ui_runtime::view_defaults(name = "change_explorer_checkbox")]
impl RenderPlatform for LocalChange {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The checkbox queues its changes immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        change::<false, _>(ctx, "", &event)
    }
}

impl RenderPlatform for ServerChange {
    type State = String;
    type Input = String;
    const NAME: &'static str = "change_explorer_checkbox";

    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The checkbox queues its changes immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
        change::<true, _>(ctx, &event.state, &event)
    }
}

pub(super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    if SERVER {
        actions.register(ServerChange)
    } else {
        actions.register(LocalChange)
    }
}
