//! Check the application contract for a named setting.

use std::sync::Mutex;

use foundation_context::Ctx;
use foundation_core::valtron::valtron_test;
use foundation_ui_native::{desktop::DesktopView, NativeCore, NativePlatform};
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction},
    html,
    view::{index_content, place, template_types::Html, RenderPlatform, Target, ViewIds},
};
use foundation_ui_wire::{OwnedFrame, PlacementKind, PropId, SelectorKind, WireLimits};

const NAME: &str = "product-updates";
const LABEL: &str = "Product updates";
const ACTION: &str = "host:product_updates";

struct Setting {
    enabled: bool,
    checked: bool,
    changes: usize,
}

type SettingFixture = Mutex<Setting>;

impl Setting {
    fn switch(&self) -> Html {
        html! {
            <Toggle id={NAME} a11y_label={LABEL} enabled={self.enabled}
                    checked={self.checked} on:change={SettingsView} />
        }
    }
}

struct SettingsView;

#[foundation_ui_runtime::view_defaults(name = "product_updates")]
impl RenderPlatform for SettingsView {
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        let state = ctx
            .get::<SettingFixture>()
            .expect("Install the setting fixture");
        if event.event_name.is_empty() {
            let switch = state.lock().unwrap().switch();
            return index_content(ctx, html! { <Stack>{switch}</Stack> }).await;
        }

        assert_eq!(event.event_name, "change");
        let mut state = state.lock().unwrap();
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
            Some(state.switch()),
            None::<&()>,
        )
    }
}

async fn open_setting(enabled: bool) -> (Ctx, std::sync::Arc<NativeCore>, DesktopView) {
    let ctx = Ctx::host();
    ctx.store(SettingFixture::new(Setting {
        enabled,
        checked: false,
        changes: 0,
    }));
    ctx.store(ViewIds::default());
    let mut actions = ActionRegistry::new();
    actions
        .register(SettingsView)
        .expect("Register the application action");
    let core = NativeCore::builder(NativePlatform::Desktop, ctx.clone(), actions).build();
    let view = DesktopView::from_action(&core, ACTION.to_owned())
        .await
        .expect("Open Product updates");
    let switch = &view.root().children()[0];
    assert_eq!(switch.name(), Some(NAME));
    assert_eq!(switch.label(), Some(LABEL));
    assert_eq!(switch.is_enabled(), enabled);
    assert!(!switch.is_checked());
    (ctx, core, view)
}

fn observe_named_update(frame: Vec<u8>, checked: bool) {
    let frame = OwnedFrame::new(frame, &WireLimits::default()).expect("Verify the named update");
    let messages = frame
        .view()
        .kind_as_frame_message()
        .unwrap()
        .messages()
        .unwrap();
    assert_eq!(messages.len(), 1);
    let placement = messages.get(0).operation().unwrap().ui_as_place().unwrap();
    assert_eq!(placement.kind(), PlacementKind::Swap);
    let target = placement.target().unwrap();
    assert_eq!(target.kind(), SelectorKind::Id);
    assert_eq!(target.text(), Some(NAME));
    let properties = placement
        .operations()
        .unwrap()
        .iter()
        .flat_map(|operation| {
            if let Some(batch) = operation.columnar() {
                return foundation_ui_wire::writer::columnar_rows(batch).unwrap();
            }
            vec![operation.unpack().ui]
        });
    assert!(properties.into_iter().any(|operation| {
        matches!(operation, foundation_ui_wire::UiOperationT::SetProp(prop)
            if prop.prop == PropId::CHECKED && matches!(&prop.value,
                foundation_ui_wire::PropValueT::Bool(value) if value.v == checked))
    }));
}

#[valtron_test]
async fn product_updates_commits_one_change_per_new_value() {
    let (ctx, core, view) = open_setting(true).await;
    let switch = &view.root().children()[0];
    let (action, on) = switch
        .switch_action()
        .expect("Offer the switch change action");
    assert_eq!(action, ACTION);
    assert!(on.checked);
    assert_eq!(on.value, "true");
    for event in [on.clone(), on] {
        let reply = core
            .trigger(action.to_owned(), event)
            .await
            .expect("Accept the setting action")
            .expect("Return its named update");
        observe_named_update(reply, true);
    }
    let view = DesktopView::from_action(&core, ACTION.to_owned())
        .await
        .expect("Reopen Product updates");
    let switch = &view.root().children()[0];
    assert!(switch.is_checked());
    let (action, off) = switch
        .switch_action()
        .expect("Offer the switch change action");
    assert!(!off.checked);
    assert_eq!(off.value, "false");
    let reply = core
        .trigger(action.to_owned(), off)
        .await
        .expect("Accept the setting action")
        .expect("Return its named update");
    observe_named_update(reply, false);
    let state = ctx.get::<SettingFixture>().unwrap();
    let state = state.lock().unwrap();
    assert!(!state.checked);
    assert_eq!(state.changes, 2);
}

#[valtron_test]
async fn locked_product_updates_offers_no_change_action() {
    let (ctx, _, view) = open_setting(false).await;
    let switch = &view.root().children()[0];
    assert_eq!(switch.switch_action(), None);
    let state = ctx.get::<SettingFixture>().unwrap();
    let state = state.lock().unwrap();
    assert!(!state.checked);
    assert_eq!(state.changes, 0);
}
