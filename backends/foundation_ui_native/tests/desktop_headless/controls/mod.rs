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

struct SubmitGreetingFixture {
    invalid: bool,
    greeting: Option<String>,
}

struct SubmitGreetingView;

#[foundation_ui_runtime::view_defaults(name = "desktop_submit_greeting")]
impl RenderPlatform for SubmitGreetingView {
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        use foundation_ui_runtime::view::{place, Target};
        use foundation_ui_wire::PlacementKind;

        let state = ctx
            .get::<Mutex<SubmitGreetingFixture>>()
            .expect("Load submit greeting fixture");
        let render_field = |invalid| {
            let border = if invalid {
                "border-greeting-error"
            } else {
                "border-greeting-neutral"
            };
            html! {
                <TextInput id="name-input" a11y_label="Name" class={border}
                           on:change={SubmitGreetingView} on:submit={SubmitGreetingView} />
            }
        };
        let render_layer = |greeting: &str| {
            html! {
                <Overlay id="greeting-layer">
                    <Modal id="greeting-modal" a11y_label="Greeting">
                        <Stack id="greeting-content" align="stretch" spacing="12">
                            <Text id="greeting-text">{greeting}</Text>
                        </Stack>
                    </Modal>
                </Overlay>
            }
        };
        match event.event_name.as_str() {
            "" => {
                let page = {
                    let state = state.lock().unwrap();
                    let field = render_field(state.invalid);
                    let modal = state.greeting.as_deref().map(render_layer);
                    html! {
                        <Stack id="greeting-page" width="100%" height="100%" align="center">
                            <Stack id="greeting-form" width="300" align="stretch" spacing="12">
                                <Text id="name-label">Name</Text>
                                {field}
                                <Stack id="form-gap" width="100%" height="12"></Stack>
                                <SubmitButton id="submit-button">Submit</SubmitButton>
                            </Stack>
                            {modal}
                        </Stack>
                    }
                };
                index_content(ctx, page).await
            }
            "change" => {
                state.lock().unwrap().invalid = false;
                place(
                    ctx,
                    ctx.receiver(),
                    PlacementKind::Swap,
                    Target::Named("#name-input".into()),
                    None,
                    Some(render_field(false)),
                    None::<&()>,
                )
            }
            "submit" => {
                if event.input_value.is_empty() {
                    state.lock().unwrap().invalid = true;
                    place(
                        ctx,
                        ctx.receiver(),
                        PlacementKind::Swap,
                        Target::Named("#name-input".into()),
                        None,
                        Some(render_field(true)),
                        None::<&()>,
                    )
                } else {
                    let greeting = format!("hello stranger, {}", event.input_value);
                    state.lock().unwrap().greeting = Some(greeting.clone());
                    place(
                        ctx,
                        ctx.receiver(),
                        PlacementKind::Append,
                        Target::Named("#greeting-page".into()),
                        None,
                        Some(render_layer(&greeting)),
                        None::<&()>,
                    )
                }
            }
            _ => Ok(()),
        }
    }
}

// WHY: Clicking SubmitButton must submit both an empty draft and a typed draft on desktop.
// WHAT: Click submit-button before and after typing a name and verify the state transitions.
#[valtron_test]
async fn desktop_submit_button_click_submits_empty_and_entered_text() {
    use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    ctx.store(Mutex::new(SubmitGreetingFixture {
        invalid: false,
        greeting: None,
    }));
    let mut actions = ActionRegistry::new();
    actions.register(SubmitGreetingView).unwrap();
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
    let view = DesktopView::from_action(&core, "host:desktop_submit_greeting".into())
        .await
        .expect("Mount the greeting form");
    let state = core
        .host_context()
        .get::<Mutex<SubmitGreetingFixture>>()
        .unwrap();
    let mut desktop = HeadlessDesktop::open_with_core(view, Some(core), size(px(570.0), px(600.0)));
    desktop.redraw();
    let submit_center = desktop
        .named_bounds("submit-button")
        .expect("Measure submit-button")
        .center();
    desktop.pointer_click(submit_center);
    desktop.redraw();
    assert!(
        state.lock().unwrap().invalid,
        "Clicking submit-button on empty input marks the field invalid"
    );

    let field_center = desktop
        .named_bounds("name-input")
        .expect("Measure name-input")
        .center();
    desktop.pointer_click(field_center);
    for ch in "Ada".chars() {
        let key = ch.to_string();
        desktop.press_key(&key);
    }
    desktop.redraw();
    assert!(
        !state.lock().unwrap().invalid,
        "Typing clears the invalid flag"
    );

    let submit_center = desktop
        .named_bounds("submit-button")
        .expect("Measure submit-button after typing")
        .center();
    desktop.pointer_click(submit_center);
    desktop.redraw();
    assert_eq!(
        state.lock().unwrap().greeting.as_deref(),
        Some("hello stranger, Ada"),
        "Clicking submit-button submits the entered draft"
    );
    assert_eq!(
        desktop.named_text("greeting-text").as_deref(),
        Some("hello stranger, Ada")
    );
}

mod panel_input;
mod reference;
