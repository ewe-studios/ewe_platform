//! Show named Button activation, disabled behavior, and a pending save.

use std::borrow::Cow;

use foundation_context::Ctx;
use foundation_ui::components::Button;
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError},
    view::{template_types::Html, typed_action_reference, RenderPlatform},
};

use super::Site;

use crate::document::{input_error, render_context, with_state};

const SAVE: &str = "button-save";
const CANCEL: &str = "button-cancel";
const LOCKED: &str = "button-locked";
const FINISH: &str = "button-finish";
const STATUS: &str = "button-status";
const ACCEPTED: &str = "button-activation-count";
const SELECTED: &str = "button-selected-status";

#[derive(Debug, Default)]
pub(super) struct State {
    loading: bool,
    cancel_selected: bool,
    activations: usize,
}

pub(super) fn title(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Button")
}

fn sample_button<const SERVER: bool>(
    id: &'static str,
    label: Cow<'static, str>,
    enabled: bool,
    selected: Option<bool>,
) -> Html {
    let action = if SERVER {
        typed_action_reference::<ServerActivate, String>()
    } else {
        typed_action_reference::<LocalActivate, String>()
    };
    let button = Button::new(id, label, action);
    let button = if let Some(selected) = selected {
        button.with_selected(selected)
    } else {
        button
    };
    if SERVER {
        button.with_action_state().render(enabled)
    } else {
        button.render(enabled)
    }
}

pub(super) fn render<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let save_label = if state.loading {
        foundation_i18n::text!(ctx, "Saving changes")
    } else {
        foundation_i18n::text!(ctx, "Save changes")
    };
    let cancel_label = foundation_i18n::text!(ctx, "Cancel");
    let locked_label = foundation_i18n::text!(ctx, "Locked button");
    let finish_label = foundation_i18n::text!(ctx, "Finish save");
    let status = if state.loading {
        foundation_i18n::text!(ctx, "Save in progress. Activate Finish save to complete.")
    } else {
        foundation_i18n::text!(ctx, "No save is in progress.")
    };
    let count = foundation_i18n::text!(
        ctx,
        "Accepted activations: {count}",
        count = state.activations
    );
    let cancel = sample_button::<SERVER>(CANCEL, cancel_label, true, Some(state.cancel_selected));
    let save = sample_button::<SERVER>(SAVE, save_label.clone(), !state.loading, None);
    let locked = sample_button::<SERVER>(LOCKED, locked_label, false, None);
    let finish = sample_button::<SERVER>(FINISH, finish_label, state.loading, None);
    let selected = if state.cancel_selected {
        foundation_i18n::text!(ctx, "Cancel is selected")
    } else {
        foundation_i18n::text!(ctx, "Cancel is not selected")
    };
    foundation_ui_runtime::html! {
        <Stack id="button-sample" align="start" spacing="12">
            <Stack axis="horizontal" align="center" spacing="10">{save}{cancel}</Stack>
            <Stack axis="horizontal" align="center" spacing="10">{locked}{finish}</Stack>
            <Text id={STATUS}>{status}</Text>
            <Text id={ACCEPTED}>{count}</Text>
            <Text id={SELECTED}>{selected}</Text>
        </Stack>
    }
}

pub(super) fn preview<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let mut view = render::<SERVER>(state, ctx);
    view.children.truncate(2);
    view.children[1].children.remove(0);
    view
}

fn activate<const SERVER: bool, T>(
    ctx: &Context,
    token: &str,
    event: &Interaction<T>,
) -> ActionResult {
    with_state::<SERVER, _>(ctx, token, |document, _| {
        let site = Site::for_panel(document, "Button")?;
        if !matches!(event.event_name.as_str(), "tap" | "click") {
            return Err(input_error("Activate a mounted Button"));
        }
        let owns_save = site.owns(document, SAVE, event);
        let owns_cancel = site.owns(document, CANCEL, event);
        let owns_finish = site.owns(document, FINISH, event);
        let state = &mut document.panel_state.button;
        if owns_save && !state.loading {
            state.loading = true;
            state.activations = state.activations.saturating_add(1);
        } else if owns_cancel {
            state.cancel_selected = !state.cancel_selected;
            state.activations = state.activations.saturating_add(1);
        } else if owns_finish && state.loading {
            state.loading = false;
            state.activations = state.activations.saturating_add(1);
        } else {
            return Err(input_error("Activate an enabled Button"));
        }
        if owns_save || owns_finish {
            let render_ctx = render_context(ctx, document);
            let mut sample = match site {
                Site::Detail => {
                    let panel = super::by_key("Button")
                        .ok_or_else(|| input_error("The Button sample is unavailable"))?;
                    crate::catalog::detail_sample::<SERVER>(panel, document, &render_ctx)
                }
                Site::Preview => {
                    preview::<SERVER>(&document.panel_state.button, render_ctx.inner())
                }
            };
            if matches!(site, Site::Preview) {
                super::namespace_preview(&mut sample);
            }
            let signed = SERVER.then(|| document.action_value(""));
            let mount = document
                .mount
                .as_mut()
                .ok_or_else(|| input_error("The button view is no longer active"))?;
            mount.replace_named(
                &render_ctx,
                ctx.receiver(),
                &site.name("button-sample"),
                &sample,
                signed.as_ref(),
            )?;
            if ctx.surface() == foundation_ui_wire::MountSurface::Web {
                mount.focus_web_named(
                    ctx,
                    ctx.receiver(),
                    &site.name(if owns_save { FINISH } else { SAVE }),
                )?;
            }
            return Ok(());
        }
        site.refresh::<SERVER>(
            ctx,
            document,
            "Button",
            &[SAVE, CANCEL, FINISH, STATUS, ACCEPTED, SELECTED],
        )
    })?
}

struct LocalActivate;
struct ServerActivate;

#[foundation_ui_runtime::view_defaults(name = "activate_explorer_button")]
impl RenderPlatform for LocalActivate {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The button queues its changes immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        activate::<false, _>(ctx, "", &event)
    }
}

impl RenderPlatform for ServerActivate {
    type State = String;
    type Input = String;
    const NAME: &'static str = "activate_explorer_button";

    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The button queues its changes immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
        activate::<true, _>(ctx, &event.state, &event)
    }
}

pub(super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    if SERVER {
        actions.register(ServerActivate)
    } else {
        actions.register(LocalActivate)
    }
}
