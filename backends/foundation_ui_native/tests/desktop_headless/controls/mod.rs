//! Exercise public control output through a headless desktop frame and action.

use std::{num::NonZeroU64, sync::Mutex};

use foundation_core::valtron::valtron_test;
use foundation_ui::{
    components::{Button, Checkbox, NumberInput, NumberInputRange, Radio, Switch, TextInput},
    shared::{
        ui_base::{CheckState, SwitchState},
        whole_number::WholeNumberFormat,
    },
};
use foundation_ui_native::{desktop::DesktopView, NativeCore, NativePlatform};
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction},
    html,
    view::{index_content, RenderPlatform, ViewIds},
};
use foundation_ui_wire::NodeKind;

const CONTROLS: &str = "host:desktop_public_controls";
const RADIO: &str = "host:desktop_public_radio";

struct Controls;

#[foundation_ui_runtime::view_defaults(name = "desktop_public_controls")]
impl RenderPlatform for Controls {
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        let state = ctx.get::<Mutex<CheckState>>().expect("Load checkbox state");
        if event.event_name == "change" {
            let checked = event
                .input_value
                .parse::<bool>()
                .expect("Read the requested value");
            *state.lock().unwrap() = if checked {
                CheckState::Checked
            } else {
                CheckState::Unchecked
            };
        }
        let current = *state.lock().unwrap();
        let save = Button::new("save", "Save changes", CONTROLS).render(true);
        let cancel = Button::new("cancel", "Cancel", CONTROLS).render(false);
        let checkbox = Checkbox::new("all-files", "All files", CONTROLS).render(current, true);
        let locked_checkbox =
            Checkbox::new("locked-files", "Locked files", CONTROLS).render(CheckState::Checked, false);
        let switch = Switch::new("updates", "Product updates", CONTROLS).render(SwitchState {
            checked: false,
            enabled: true,
        });
        let input = TextInput::new("quantity", "Quantity")
            .with_submit(CONTROLS)
            .render("12");
        let number = NumberInput::new(
            TextInput::new("units", "Units").with_submit(CONTROLS),
            NumberInputRange::new(
                1..=12,
                NonZeroU64::new(2).unwrap(),
                WholeNumberFormat::new(&[','], '0'),
            ),
            CONTROLS,
        );
        let units = ctx.get::<Mutex<u64>>().expect("Load unit count");
        if matches!(event.event_name.as_str(), "tap" | "submit") {
            if let Ok(accepted) = number.parse(&event.input_value) {
                *units.lock().unwrap() = accepted;
            }
        }
        let draft = units.lock().unwrap().to_string();
        let number = number.render(draft);
        index_content(
            ctx,
            html! { <Stack>{save}{cancel}{checkbox}{locked_checkbox}{switch}{input}{number}</Stack> },
        )
        .await
    }
}

// WHY: Each public builder must preserve its named action and current value on desktop.
// WHAT: Mount four control kinds and apply Checkbox actions through the native core.
#[valtron_test]
async fn existing_desktop_controls_keep_roles_values_and_actions() {
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    ctx.store(Mutex::new(CheckState::Indeterminate));
    ctx.store(Mutex::new(10_u64));
    let mut actions = ActionRegistry::new();
    actions.register(Controls).unwrap();
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
    let view = DesktopView::from_action(&core, CONTROLS.into())
        .await
        .unwrap();
    let [save, cancel, checkbox, locked_checkbox, switch, input, _number] = view.root().children()
    else {
        panic!("Expected four control kinds, a locked checkbox, and separate Save and Cancel buttons");
    };
    assert_eq!(
        (save.kind(), save.label()),
        (NodeKind::BUTTON, Some("Save changes"))
    );
    assert_eq!(save.tap_action().map(|(name, _)| name), Some(CONTROLS));
    assert_eq!(cancel.label(), Some("Cancel"));
    assert!(cancel.tap_action().is_none());
    assert_eq!(
        (switch.kind(), switch.label()),
        (NodeKind::TOGGLE, Some("Product updates"))
    );
    assert_eq!(switch.switch_action().unwrap().1.value, "true");
    assert_eq!(
        (input.kind(), input.label(), input.value()),
        (NodeKind::TEXT_INPUT, Some("Quantity"), Some("12"))
    );
    assert_eq!(input.submit_action(), Some(CONTROLS));
    assert_eq!(
        (checkbox.kind(), checkbox.label()),
        (NodeKind::CHECKBOX, Some("All files"))
    );
    assert_eq!(checkbox.checkbox_state(), Some(CheckState::Indeterminate));
    assert_eq!(
        (
            locked_checkbox.kind(),
            locked_checkbox.name(),
            locked_checkbox.checkbox_state(),
            locked_checkbox.checkbox_action()
        ),
        (
            NodeKind::CHECKBOX,
            Some("locked-files"),
            Some(CheckState::Checked),
            None
        )
    );
    let mut view = view;
    for (requested, accepted) in [(true, CheckState::Checked), (false, CheckState::Unchecked)] {
        let (action, input) = view.root().children()[2].checkbox_action().unwrap();
        assert_eq!(
            (input.checked, input.value.as_str()),
            (requested, requested.to_string().as_str())
        );
        view = DesktopView::from_event(&core, action.into(), input)
            .await
            .unwrap();
        assert_eq!(view.root().children()[2].checkbox_state(), Some(accepted));
    }
    let number = &view.root().children()[6];
    let [decrease, field, increase] = number.children() else {
        panic!("Expected both steps and the number field")
    };
    assert_eq!(field.value(), Some("10"));
    assert_eq!(decrease.tap_action().unwrap().1.value, "8");
    let (action, event) = increase.tap_action().expect("Offer the final step");
    assert_eq!(event.value, "12");
    let view = DesktopView::from_event(&core, action.into(), event)
        .await
        .unwrap();
    let [_decrease, field, increase] = view.root().children()[6].children() else {
        panic!("Preserve both steps and the number field")
    };
    assert_eq!(field.value(), Some("12"));
    assert!(increase.tap_action().is_none());
}

struct Delivery;

#[foundation_ui_runtime::view_defaults(name = "desktop_public_radio")]
impl RenderPlatform for Delivery {
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        let option = ctx.get::<Mutex<String>>().expect("Load selected delivery");
        if event.event_name == "tap"
            && ["standard", "express"].contains(&event.input_value.as_str())
        {
            *option.lock().unwrap() = event.input_value;
        }
        let selected = option.lock().unwrap().clone();
        let radio = |key: &'static str, label: &'static str, enabled| {
            Radio::new(key, label, key, RADIO).render(key == selected, enabled)
        };
        let standard = radio("standard", "Standard", true);
        let express = radio("express", "Express", true);
        let pickup = radio("pickup", "Pickup", false);
        index_content(ctx, html! { <Stack>{standard}{express}{pickup}</Stack> }).await
    }
}

// WHY: Enabled options must use radio semantics and send only a new selection.
// WHAT: Choose Express while the disabled Pickup option stays unselected.
#[valtron_test]
async fn desktop_radio_commits_one_named_choice() {
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    ctx.store(Mutex::new(String::from("standard")));
    let mut actions = ActionRegistry::new();
    actions.register(Delivery).unwrap();
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
    let view = DesktopView::from_action(&core, RADIO.into())
        .await
        .expect("Mount the radio group");
    let [standard, express, pickup] = view.root().children() else {
        panic!("Expected three radio buttons")
    };
    assert_eq!(express.kind().variant_name(), Some("RADIO"));
    assert_eq!(express.label(), Some("Express"));
    assert!(standard.is_checked());
    assert!(standard.tap_action().is_none());
    assert!(pickup.tap_action().is_none());
    let (action, event) = express.tap_action().expect("Select Express once");
    assert_eq!(event.value, "express");
    let changed = DesktopView::from_event(&core, action.into(), event)
        .await
        .unwrap();
    let [standard, express, pickup] = changed.root().children() else {
        panic!("Expected three radio buttons")
    };
    assert!(!standard.is_checked());
    assert!(express.is_checked());
    assert!(express.tap_action().is_none());
    assert!(!pickup.is_checked());
}

mod panel_input;
mod reference;
