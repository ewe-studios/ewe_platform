//! Share the setting view and action between acceptance hosts.

use std::sync::Mutex;

use foundation_context::Ctx;
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction, Origin},
    html,
    view::{index_content, place, template_types::Html, RenderPlatform, Target, ViewIds},
};
use foundation_ui_wire::PlacementKind;

#[cfg(feature = "test-infrastructure")]
mod chrome;
#[cfg(feature = "desktop")]
mod desktop;

const NAME: &str = "product-updates";
const LABEL: &str = "Product updates";

struct Setting {
    enabled: bool,
    checked: bool,
    changes: usize,
    requests: usize,
}

type SettingFixture = Mutex<Setting>;

impl Setting {
    fn switch<const SERVER: bool>(&self) -> Html {
        html! {
            <Toggle id={NAME} a11y_label={LABEL} enabled={self.enabled}
                    checked={self.checked} on:change={SettingsView::<SERVER>} />
        }
    }
}

struct SettingsView<const SERVER: bool>;

#[foundation_ui_runtime::view_defaults(name = "product_updates")]
impl<const SERVER: bool> RenderPlatform for SettingsView<SERVER> {
    fn origin() -> Option<Origin> {
        Some(if SERVER { Origin::Server } else { Origin::Host })
    }

    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        let state = ctx
            .get::<SettingFixture>()
            .expect("Install the setting fixture");
        if event.event_name.is_empty() {
            let switch = state.lock().unwrap().switch::<SERVER>();
            let view = if SERVER {
                html! {
                    <Stack axis="horizontal" align="center" spacing="12">
                        <Text>{LABEL}</Text>{switch}
                    </Stack>
                }
            } else {
                html! { <Stack>{switch}</Stack> }
            };
            return index_content(ctx, view).await;
        }

        assert_eq!(event.event_name, "change");
        let mut state = state.lock().unwrap();
        state.requests += 1;
        let checked: bool = event.input_value.parse().expect("Receive a Boolean value");
        if state.enabled && state.checked != checked {
            state.checked = checked;
            state.changes += 1;
        }
        place(
            ctx,
            ctx.receiver(),
            PlacementKind::Swap,
            Target::Named(format!("#{NAME}")),
            None,
            Some(state.switch::<SERVER>()),
            None::<&()>,
        )
    }
}

fn fixture<const SERVER: bool>(enabled: bool) -> (Ctx, ActionRegistry) {
    let ctx = foundation_core::env::host();
    ctx.store(SettingFixture::new(Setting {
        enabled,
        checked: false,
        changes: 0,
        requests: 0,
    }));
    ctx.store(ViewIds::default());
    let mut actions = ActionRegistry::new();
    actions
        .register(SettingsView::<SERVER>)
        .expect("Register the application action");
    (ctx, actions)
}
