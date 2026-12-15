//! Exercise an editable and a locked preference with the public Switch.

use std::borrow::Cow;

use foundation_context::Ctx;
use foundation_ui::{components::Switch, shared::ui_base::SwitchState};
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError},
    view::{template_types::Html, typed_action_reference, RenderPlatform},
};

use foundation_ui_wire::MountSurface;

use super::Site;

use crate::document::{input_error, with_state};

const ENABLED: &str = "switch-enabled";
const LOCKED: &str = "switch-locked";
const LONG: &str = "switch-long-label";
const STATUS: &str = "switch-status";
const ACCEPTED: &str = "switch-activation-count";

#[derive(Debug, Default)]
pub(super) struct State {
    enabled: bool,
    activations: usize,
}

pub(super) fn title(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Switch")
}

fn switch<const SERVER: bool>(
    id: &'static str,
    label: Cow<'static, str>,
    state: SwitchState,
) -> Html {
    let action = if SERVER {
        typed_action_reference::<ServerChange, String>()
    } else {
        typed_action_reference::<LocalChange, String>()
    };
    let control = Switch::new(id, label, action);
    if SERVER {
        control.with_action_state().render(state)
    } else {
        control.render(state)
    }
}

pub(super) fn render<const SERVER: bool>(state: &State, ctx: &Ctx, surface: MountSurface) -> Html {
    let enabled_label = foundation_i18n::text!(ctx, "Product updates");
    let locked_label = foundation_i18n::text!(ctx, "Locked preference");
    let long_label = foundation_i18n::text!(
        ctx,
        "Send a weekly summary when a product update is ready for review"
    );
    let enabled = switch::<SERVER>(
        ENABLED,
        enabled_label.clone(),
        SwitchState {
            checked: state.enabled,
            enabled: true,
        },
    );
    let locked = switch::<SERVER>(
        LOCKED,
        locked_label.clone(),
        SwitchState {
            checked: true,
            enabled: false,
        },
    );
    let long = switch::<SERVER>(
        LONG,
        long_label.clone(),
        SwitchState {
            checked: false,
            enabled: false,
        },
    );
    let visible_label = |label| {
        (surface == MountSurface::Web)
            .then(|| foundation_ui_runtime::html! { <Text>{label}</Text> })
    };
    let enabled_label = visible_label(enabled_label);
    let locked_label = visible_label(locked_label);
    let long_label = visible_label(long_label);
    let value = if state.enabled {
        foundation_i18n::text!(ctx, "Product updates are on")
    } else {
        foundation_i18n::text!(ctx, "Product updates are off")
    };
    let count = foundation_i18n::text!(ctx, "Accepted changes: {count}", count = state.activations);
    foundation_ui_runtime::html! {
        <Stack id="switch-sample" align="start" width="340" spacing="12">
            <Stack axis="horizontal" align="center" spacing="10">{enabled_label}{enabled}</Stack>
            <Stack axis="horizontal" align="center" spacing="10">{locked_label}{locked}</Stack>
            <Stack axis="horizontal" align="center" spacing="10">{long_label}{long}</Stack>
            <Text id={STATUS}>{value}</Text>
            <Text id={ACCEPTED}>{count}</Text>
        </Stack>
    }
}

fn change<const SERVER: bool, T>(
    ctx: &Context,
    token: &str,
    event: &Interaction<T>,
) -> ActionResult {
    with_state::<SERVER, _>(ctx, token, |document, _| {
        let site = Site::for_panel(document, "Switch")?;
        if event.event_name != "change" || !site.owns(document, ENABLED, event) {
            return Err(input_error("Change the enabled preference switch"));
        }
        let requested = match event.input_value.as_str() {
            "true" => true,
            "false" => false,
            _ => return Err(input_error("Use a Boolean checked value")),
        };
        let state = &mut document.panel_state.switch;
        if state.enabled != requested {
            state.enabled = requested;
            state.activations = state.activations.saturating_add(1);
        }
        site.refresh::<SERVER>(ctx, document, "Switch", &[ENABLED, STATUS, ACCEPTED])
    })?
}

struct LocalChange;
struct ServerChange;

#[foundation_ui_runtime::view_defaults(name = "change_explorer_switch")]
impl RenderPlatform for LocalChange {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The switch queues its changes immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        change::<false, _>(ctx, "", &event)
    }
}

impl RenderPlatform for ServerChange {
    type State = String;
    type Input = String;
    const NAME: &'static str = "change_explorer_switch";

    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The switch queues its changes immediately"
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
