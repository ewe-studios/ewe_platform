//! Establish the public desktop contract for the Settings and Forms reference keys.

use std::{
    future::{ready, Future},
    num::NonZeroU32,
    sync::{Arc, Mutex},
};

use foundation_core::valtron::valtron_test;
use foundation_ui::{
    components::{
        Button, ChoiceActions, ChoiceOption, ChoicePicker, InputGroup, RangeSlider, Rating, Slider,
        Speech, Step, Stepper, Switch, TextInput, Textarea, Toggle, Toolbar,
    },
    gpui::Kbd,
    shared::{
        slider::{SliderKey, SliderRange, SliderSelection},
        speech::{SpeechAttempt, SpeechError, SpeechRecognizer, SpeechState},
        ui_base::SwitchState,
    },
};
use foundation_ui_native::{desktop::DesktopView, EventInput, NativeCore, NativePlatform};
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction},
    html,
    view::{index_content, template_types::Html, RenderPlatform, ViewIds},
};
use foundation_ui_wire::NodeKind;
use gpui::OperatingSystem;

const REFERENCE: &str = "host:desktop_reference_control";

#[derive(Clone, Copy)]
struct Probe {
    key: &'static str,
    role: &'static str,
    value: Option<&'static str>,
}

#[derive(Default)]
struct PickerDraft {
    open: bool,
    query: String,
    selected: Option<String>,
}

struct Reference;

#[foundation_ui_runtime::view_defaults(name = "desktop_reference_control")]
impl RenderPlatform for Reference {
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        let &probe = ctx
            .get::<Probe>()
            .expect("Load the control contract")
            .as_ref();
        let state = ctx
            .get::<Mutex<String>>()
            .expect("Load the committed value");
        if !event.event_name.is_empty() {
            *state.lock().unwrap() = event.input_value.clone();
        }
        let selected = state.lock().unwrap().clone();
        let control = match probe.key {
            "Kbd" => Kbd::parse("control", "secondary-+", OperatingSystem::Mac)
                .expect("Format a known chord")
                .render(),
            "InputGroup" => InputGroup::new(
                "control",
                TextInput::new("query", "Query").with_submit(REFERENCE),
            )
            .with_addon(Button::new("clear-query", "Clear", REFERENCE).with_value(""))
            .render(selected, false),
            "Settings" => {
                let update =
                    Switch::new("updates", "Product updates", REFERENCE).render(SwitchState {
                        checked: selected == "true",
                        enabled: true,
                    });
                let reset = Button::new("reset", "Reset settings", REFERENCE)
                    .with_value("false")
                    .render(true);
                html! { <Stack id="control" a11y_label="Settings">{update}{reset}</Stack> }
            }
            "Form" => {
                let email = TextInput::new("email", "Email")
                    .with_submit(REFERENCE)
                    .render(selected);
                let biography = TextInput::new("bio", "Biography").render("Researcher");
                html! { <Stack id="control" a11y_label="Form">{email}{biography}</Stack> }
            }
            "Select" | "SelectLocked" | "Combobox" | "Command" => {
                let state = ctx.get::<Mutex<PickerDraft>>().expect("Read picker state");
                let mut state = state.lock().unwrap();
                match (event.event_name.as_str(), event.input_value.as_str()) {
                    ("tap", "open") => state.open = true,
                    ("tap", "close") => state.open = false,
                    ("tap", "rust" | "swift") => {
                        state.selected = Some(event.input_value);
                        state.open = false;
                        state.query.clear();
                    }
                    ("change", _) => state.query = event.input_value,
                    _ => {}
                }
                let actions = ChoiceActions::new(REFERENCE, REFERENCE, REFERENCE);
                let options = vec![
                    ChoiceOption::new("rust", "Rust", true),
                    ChoiceOption::new("ruby", "Ruby", false),
                    ChoiceOption::new("swift", "Swift", true),
                ];
                let picker = match probe.key {
                    "Combobox" => ChoicePicker::combobox("control", "Language", actions, options),
                    "Command" => ChoicePicker::command("control", "Commands", actions, options),
                    _ => ChoicePicker::select("control", "Language", actions, options),
                };
                picker.render(
                    state.selected.as_deref(),
                    state.open,
                    &state.query,
                    probe.key != "SelectLocked",
                )
            }
            "RangeSlider" | "RangeSliderAtEnd" => {
                let at_end = probe.key == "RangeSliderAtEnd";
                let (max, step, lower, upper) = if at_end {
                    (10, 3, 10, 10)
                } else {
                    (100, 5, 20, 65)
                };
                let range = SliderRange::new(0, max, NonZeroU32::new(step).unwrap()).unwrap();
                RangeSlider::new(
                    "control",
                    "Volume range",
                    range,
                    ("Minimum volume".into(), "host:set_lower_volume".into()),
                    ("Maximum volume".into(), "host:set_upper_volume".into()),
                )
                .render(SliderSelection::new(range, lower, upper).unwrap(), true)
            }
            "Slider" | "SliderLocked" => Slider::new(
                "control",
                "Volume",
                SliderRange::new(0, 100, NonZeroU32::new(5).unwrap()).unwrap(),
                REFERENCE,
            )
            .render(selected.parse().unwrap_or_default(), probe.key == "Slider"),
            "Rating" | "RatingLocked" => Rating::new(
                "control",
                "Rating",
                REFERENCE,
                [
                    "One star",
                    "Two stars",
                    "Three stars",
                    "Four stars",
                    "Five stars",
                ]
                .map(Into::into),
            )
            .render(selected.parse().unwrap_or_default(), probe.key == "Rating"),
            "Stepper" | "StepperVertical" => Stepper::new(
                "control",
                "Order steps",
                REFERENCE,
                vec![
                    Step::new("contact", "Contact", true),
                    Step::new("shipping", "Shipping", true),
                    Step::new("payment", "Payment", false),
                ],
            )
            .render(&selected, probe.key == "StepperVertical"),
            "Toggle" => Toggle::new("control", "Bold", REFERENCE).render(selected == "true", true),
            "Textarea" => Textarea::new("control", "Notes").render(selected, true),
            "TextareaSubmit" => Textarea::new("control", "Message")
                .with_submit(REFERENCE)
                .render(selected, true),
            "Toolbar" => {
                let toolbar = Toolbar::new("control", "Editing commands")
                    .with_command(
                        Button::new("save", "Save", REFERENCE).with_value("save"),
                        true,
                    )
                    .with_command(
                        Button::new("undo", "Undo", REFERENCE).with_value("undo"),
                        false,
                    )
                    .render();
                return index_content(
                    ctx,
                    html! { <Stack>{toolbar}<Text id="last-command">{selected}</Text></Stack> },
                )
                .await;
            }
            _ => {
                let mut props = vec![
                    ("id".into(), "control".into()),
                    ("a11y_label".into(), probe.key.into()),
                ];
                if let Some(value) = probe.value {
                    props.push(("value".into(), value.into()));
                }
                Html::view_element(probe.key, props, false)
            }
        };
        index_content(ctx, html! { <Stack>{control}</Stack> }).await
    }
}

async fn mount(probe: Probe) -> (Arc<NativeCore>, DesktopView) {
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    ctx.store(probe);
    ctx.store(Mutex::new(probe.value.unwrap_or_default().to_owned()));
    ctx.store(Mutex::new(PickerDraft::default()));
    let mut registry = ActionRegistry::new();
    registry.register(Reference).unwrap();
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, registry).build();
    let view = DesktopView::from_action(&core, REFERENCE.into())
        .await
        .unwrap_or_else(|error| panic!("{} needs desktop role {}: {error}", probe.key, probe.role));
    let control = &view.root().children()[0];
    assert_eq!(control.name(), Some("control"));
    assert_eq!(
        control.kind().variant_name(),
        Some(probe.role),
        "{} needs desktop role {}",
        probe.key,
        probe.role
    );
    (core, view)
}

#[valtron_test]
async fn desktop_kbd_formats_the_host_key_hint() {
    let (_, view) = mount(Probe {
        key: "Kbd",
        role: "TEXT",
        value: None,
    })
    .await;
    assert_eq!(view.root().children()[0].text(), Some("⌘+"));
}

#[valtron_test]
async fn desktop_input_group_keeps_locked_draft_and_omits_actions() {
    let (_, view) = mount(Probe {
        key: "InputGroup",
        role: "STACK",
        value: Some("draft"),
    })
    .await;
    let [query, clear] = view.root().children()[0].children() else {
        panic!("Keep both locked controls")
    };
    assert_eq!(
        (query.kind(), query.label(), query.value()),
        (NodeKind::TEXT_INPUT, Some("Query"), Some("draft"))
    );
    assert!(!query.is_enabled());
    assert!(query.submit_action().is_none());
    assert_eq!(clear.name(), Some("clear-query"));
    assert!(clear.tap_action().is_none());
}

#[valtron_test]
async fn desktop_settings_resets_the_named_switch() {
    let (core, initial) = mount(Probe {
        key: "Settings",
        role: "STACK",
        value: Some("false"),
    })
    .await;
    let control = &initial.root().children()[0];
    assert_eq!(control.label(), Some("Settings"));
    let [switch, _reset] = control.children() else {
        panic!("Expected the setting and reset actions")
    };
    let (action, event) = switch.switch_action().unwrap();
    let changed = DesktopView::from_event(&core, action.into(), event)
        .await
        .unwrap();
    let [switch, reset] = changed.root().children()[0].children() else {
        panic!("Keep both settings controls")
    };
    assert!(switch.is_checked());
    let (action, event) = reset.tap_action().unwrap();
    let reset = DesktopView::from_event(&core, action.into(), event)
        .await
        .unwrap();
    assert!(!reset.root().children()[0].children()[0].is_checked());
}

#[valtron_test]
async fn desktop_form_submits_one_field_without_replacing_the_other_value() {
    let (core, initial) = mount(Probe {
        key: "Form",
        role: "STACK",
        value: Some("mail@example.test"),
    })
    .await;
    let [email, biography] = initial.root().children()[0].children() else {
        panic!("Expected two form fields")
    };
    assert_eq!(email.label(), Some("Email"));
    assert_eq!(biography.label(), Some("Biography"));
    let submit = email.submit_action().expect("The email field can submit");
    let event = EventInput {
        node_id: email.id(),
        event_name: "submit".into(),
        value: "new@example.test".into(),
        ..EventInput::receiving_view()
    };
    let changed = DesktopView::from_event(&core, submit.into(), event)
        .await
        .unwrap();
    let [email, biography] = changed.root().children()[0].children() else {
        panic!("Keep both form fields")
    };
    assert_eq!(email.value(), Some("new@example.test"));
    assert_eq!(biography.value(), Some("Researcher"));
}

#[valtron_test]
async fn desktop_rating_requests_a_new_value_and_keeps_locked_value() {
    let (core, view) = mount(Probe {
        key: "Rating",
        role: "STACK",
        value: Some("2"),
    })
    .await;
    let ratings = view.root().children()[0].children();
    assert_eq!(ratings.len(), 5);
    assert!(ratings[1].is_checked());
    let (action, event) = ratings[3].tap_action().expect("Select four stars");
    assert_eq!(event.value, "4");
    let view = DesktopView::from_event(&core, action.into(), event)
        .await
        .unwrap();
    let ratings = view.root().children()[0].children();
    assert!(!ratings[1].is_checked());
    assert!(ratings[3].is_checked());
    let locked = mount(Probe {
        key: "RatingLocked",
        role: "STACK",
        value: Some("4"),
    })
    .await
    .1;
    let ratings = locked.root().children()[0].children();
    assert!(ratings[3].is_checked());
    assert!(ratings.iter().all(|rating| rating.tap_action().is_none()));
}

#[valtron_test]
async fn desktop_stepper_keeps_the_named_step_across_orientation_changes() {
    let (core, view) = mount(Probe {
        key: "Stepper",
        role: "STACK",
        value: Some("contact"),
    })
    .await;
    let steps = view.root().children()[0].children();
    assert_eq!(steps[0].name(), Some("contact"));
    assert!(steps[0].is_checked());
    let (action, event) = steps[1].tap_action().expect("Choose Shipping");
    assert_eq!(event.value, "shipping");
    let view = DesktopView::from_event(&core, action.into(), event)
        .await
        .unwrap();
    let steps = view.root().children()[0].children();
    assert!(steps[1].is_checked());
    assert!(steps[2].tap_action().is_none());
    let vertical = mount(Probe {
        key: "StepperVertical",
        role: "STACK",
        value: Some("shipping"),
    })
    .await
    .1;
    assert_eq!(
        vertical.root().children()[0].axis(),
        foundation_ui_wire::Axis::Vertical
    );
    assert!(vertical.root().children()[0].children()[1].is_checked());
}

#[valtron_test]
async fn desktop_toggle_reports_pressed_values_once_per_activation() {
    let (core, mut view) = mount(Probe {
        key: "Toggle",
        role: "TOGGLE_BUTTON",
        value: Some("false"),
    })
    .await;
    for checked in [true, false] {
        let (action, event) = view.root().children()[0]
            .toggle_action()
            .expect("Toggle the command");
        assert_eq!(event.checked, checked);
        view = DesktopView::from_event(&core, action.into(), event)
            .await
            .unwrap();
        assert_eq!(view.root().children()[0].is_checked(), checked);
    }
}

#[valtron_test]
async fn desktop_textarea_keeps_newlines_and_separate_submit_binding() {
    let (_, view) = mount(Probe {
        key: "Textarea",
        role: "TEXTAREA",
        value: Some("One\nTwo"),
    })
    .await;
    let textarea = &view.root().children()[0];
    assert_eq!(textarea.value(), Some("One\nTwo"));
    assert_eq!(textarea.submit_action(), None);
    assert!(textarea.inserts_newline_on_enter());
    let (_, view) = mount(Probe {
        key: "TextareaSubmit",
        role: "TEXTAREA",
        value: Some("One\nTwo"),
    })
    .await;
    assert_eq!(view.root().children()[0].submit_action(), Some(REFERENCE));
    assert!(!view.root().children()[0].inserts_newline_on_enter());
}

#[valtron_test]
async fn desktop_toolbar_keeps_named_commands_and_disabled_items() {
    let (core, view) = mount(Probe {
        key: "Toolbar",
        role: "TOOLBAR",
        value: None,
    })
    .await;
    let toolbar = &view.root().children()[0];
    assert_eq!(toolbar.label(), Some("Editing commands"));
    let [save, undo] = toolbar.children() else {
        panic!("Expected two toolbar actions")
    };
    assert_eq!(save.name(), Some("save"));
    assert_eq!(undo.name(), Some("undo"));
    assert!(undo.tap_action().is_none());
    let (action, event) = save.tap_action().expect("Run Save");
    assert_eq!(event.value, "save");
    let replied = DesktopView::from_event(&core, action.into(), event)
        .await
        .unwrap();
    assert_eq!(replied.root().children()[1].text(), Some("save"));
}

#[valtron_test]
async fn desktop_slider_steps_a_named_value_and_suppresses_boundary_actions() {
    let (core, view) = mount(Probe {
        key: "Slider",
        role: "SLIDER",
        value: Some("95"),
    })
    .await;
    let slider = &view.root().children()[0];
    let range = slider.slider_range().expect("Read the mounted range");
    assert_eq!((range.min(), range.max(), range.step().get()), (0, 100, 5));
    assert_eq!(range.at_fraction(0.44), 45);
    assert_eq!(slider.slider_value(), Some(95));
    let (action, event) = slider
        .slider_action(range.advance(95, true))
        .expect("Offer the final step");
    assert_eq!(
        (event.event_name.as_str(), event.value.as_str()),
        ("change", "100")
    );
    let view = DesktopView::from_event(&core, action.into(), event)
        .await
        .unwrap();
    let slider = &view.root().children()[0];
    assert_eq!(slider.slider_value(), Some(100));
    assert!(slider.slider_action(105).is_none());
    let (_, locked) = mount(Probe {
        key: "SliderLocked",
        role: "SLIDER",
        value: Some("50"),
    })
    .await;
    assert_eq!(locked.root().children()[0].slider_value(), Some(50));
    assert!(locked.root().children()[0].slider_action(55).is_none());
}

#[valtron_test]
async fn desktop_select_commits_a_named_choice_and_keeps_locked_trigger_closed() {
    let (core, closed) = mount(Probe {
        key: "Select",
        role: "SELECT",
        value: None,
    })
    .await;
    assert!(!closed.root().children()[0].is_expanded());
    let open = activate_child(&core, &closed, "control-trigger").await;
    assert!(open.root().children()[0].is_expanded());
    let selected = activate_child(&core, &open, "control-swift").await;
    let control = &selected.root().children()[0];
    assert!(!control.is_expanded());
    assert_eq!(control.value(), Some("swift"));
    assert_eq!(control.children()[0].name(), Some("control-trigger"));
    assert_eq!(control.children()[0].label(), Some("Swift"));
    let (_, locked) = mount(Probe {
        key: "SelectLocked",
        role: "SELECT",
        value: None,
    })
    .await;
    let control = &locked.root().children()[0];
    assert!(!control.is_expanded());
    assert!(control.children()[0].tap_action().is_none());
}

#[valtron_test]
async fn desktop_combobox_filters_named_options_and_keeps_disabled_choices_inert() {
    let (core, closed) = mount(Probe {
        key: "Combobox",
        role: "COMBOBOX",
        value: None,
    })
    .await;
    let open = activate_child(&core, &closed, "control-trigger").await;
    let query = &open.root().children()[0].children()[1];
    let action = query.change_action().expect("Expose the search action");
    let event = EventInput {
        node_id: query.id(),
        event_name: "change".into(),
        value: "RU".into(),
        ..EventInput::receiving_view()
    };
    let filtered = DesktopView::from_event(&core, action.into(), event)
        .await
        .unwrap();
    let [trigger, query, rust, ruby] = filtered.root().children()[0].children() else {
        panic!("Expected two matching options")
    };
    assert_eq!(trigger.name(), Some("control-trigger"));
    assert_eq!(query.value(), Some("RU"));
    assert_eq!(rust.name(), Some("control-rust"));
    assert_eq!(ruby.name(), Some("control-ruby"));
    assert!(ruby.tap_action().is_none());
    let selected = activate_child(&core, &filtered, "control-rust").await;
    assert_eq!(selected.root().children()[0].value(), Some("rust"));
    assert!(!selected.root().children()[0].is_expanded());
}

#[valtron_test]
async fn desktop_command_can_close_or_dispatch_the_named_choice() {
    let (core, closed) = mount(Probe {
        key: "Command",
        role: "COMMAND",
        value: None,
    })
    .await;
    let open = activate_child(&core, &closed, "control-trigger").await;
    let cancelled = activate_child(&core, &open, "control-trigger").await;
    assert!(!cancelled.root().children()[0].is_expanded());
    assert_eq!(cancelled.root().children()[0].value(), None);
    let open = activate_child(&core, &cancelled, "control-trigger").await;
    let dispatched = activate_child(&core, &open, "control-rust").await;
    assert_eq!(dispatched.root().children()[0].value(), Some("rust"));
    assert!(!dispatched.root().children()[0].is_expanded());
}

async fn activate_child(core: &NativeCore, view: &DesktopView, name: &str) -> DesktopView {
    let child = view.root().children()[0]
        .children()
        .iter()
        .find(|node| node.name() == Some(name))
        .unwrap_or_else(|| panic!("Missing choice control {name}"));
    let (action, event) = child
        .tap_action()
        .unwrap_or_else(|| panic!("Missing action for {name}"));
    DesktopView::from_event(core, action.into(), event)
        .await
        .unwrap()
}

struct TestRecognizer {
    permission: bool,
    started: Mutex<Vec<SpeechAttempt>>,
    cancelled: Mutex<Vec<SpeechAttempt>>,
}

impl SpeechRecognizer for TestRecognizer {
    fn start(
        &self,
        attempt: SpeechAttempt,
    ) -> impl Future<Output = Result<(), SpeechError>> + Send {
        if !self.permission {
            return ready(Err(SpeechError::PermissionDenied));
        }
        self.started.lock().unwrap().push(attempt);
        ready(Ok(()))
    }

    fn cancel(
        &self,
        attempt: SpeechAttempt,
    ) -> impl Future<Output = Result<(), SpeechError>> + Send {
        self.cancelled.lock().unwrap().push(attempt);
        ready(Ok(()))
    }
}

struct SpeechView;
const SPEECH_VIEW: &str = "host:desktop_speech_control";

#[foundation_ui_runtime::view_defaults(name = "desktop_speech_control")]
impl RenderPlatform for SpeechView {
    async fn web(&self, ctx: &Context, _: Interaction<()>) -> ActionResult {
        let state = ctx.get::<SpeechState>().expect("Read the speech state");
        let speech =
            Speech::new("speech", "Speech input", SPEECH_VIEW, SPEECH_VIEW).render(&state, true);
        index_content(ctx, html! { <Stack>{speech}</Stack> }).await
    }
}

async fn speech_frame(state: &SpeechState) -> DesktopView {
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    ctx.store(state.clone());
    let mut registry = ActionRegistry::new();
    registry.register(SpeechView).unwrap();
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, registry).build();
    DesktopView::from_action(&core, SPEECH_VIEW.into())
        .await
        .unwrap()
}

#[valtron_test]
async fn desktop_speech_denies_permission_cancels_and_accepts_one_final_result() {
    let mut recognizer = TestRecognizer {
        permission: false,
        started: Mutex::new(Vec::new()),
        cancelled: Mutex::new(Vec::new()),
    };
    let mut state = SpeechState::default();
    assert_eq!(
        state.start(&recognizer).await,
        Err(SpeechError::PermissionDenied)
    );
    assert!(recognizer.started.lock().unwrap().is_empty());
    assert!(!state.listening());
    let view = speech_frame(&state).await;
    let [start, cancel] = view.root().children()[0].children() else {
        panic!("Expected named recognition actions")
    };
    assert_eq!(start.name(), Some("speech-start"));
    assert_eq!(start.tap_action().unwrap().1.value, "start");
    assert!(cancel.tap_action().is_none());

    recognizer.permission = true;
    let first = state.start(&recognizer).await.unwrap();
    assert_eq!(state.start(&recognizer).await, Err(SpeechError::Busy));
    let view = speech_frame(&state).await;
    let [start, cancel] = view.root().children()[0].children() else {
        panic!("Expected named recognition actions")
    };
    assert!(start.tap_action().is_none());
    assert_eq!(cancel.name(), Some("speech-cancel"));
    assert_eq!(cancel.tap_action().unwrap().1.value, "cancel");
    assert!(state.cancel(&recognizer).await.unwrap());
    assert!(!state.accept_final(first, "Late result".into()));
    assert_eq!(state.transcript(), None);
    assert_eq!(recognizer.cancelled.lock().unwrap().as_slice(), &[first]);

    let second = state.start(&recognizer).await.unwrap();
    assert_ne!(second, first);
    assert!(!state.accept_final(first, "Still late".into()));
    assert!(state.accept_final(second, "Accepted speech".into()));
    assert!(!state.accept_final(second, "Repeated result".into()));
    assert_eq!(
        recognizer.started.lock().unwrap().as_slice(),
        &[first, second]
    );
    let view = speech_frame(&state).await;
    let transcript = &view.root().children()[0].children()[2];
    assert_eq!(transcript.name(), Some("speech-transcript"));
    assert_eq!(transcript.text(), Some("Accepted speech"));
}

#[valtron_test]
async fn desktop_slider_range_keeps_distinct_named_action_targets_and_order() {
    let (_, view) = mount(Probe {
        key: "RangeSlider",
        role: "STACK",
        value: None,
    })
    .await;
    let [lower, upper] = view.root().children()[0].children() else {
        panic!("Expected two range endpoints")
    };
    assert_eq!(
        (lower.name(), upper.name()),
        (Some("control-lower"), Some("control-upper"))
    );
    assert_eq!(
        (lower.slider_value(), upper.slider_value()),
        (Some(20), Some(65))
    );
    assert_eq!(lower.slider_range().unwrap().max(), 65);
    assert_eq!(upper.slider_range().unwrap().min(), 20);
    let (lower_action, lower_event) = lower
        .slider_action(90)
        .expect("Move the lower endpoint up to the upper one");
    let (upper_action, upper_event) = upper
        .slider_action(5)
        .expect("Move the upper endpoint down to the lower one");
    assert_eq!(
        (lower_action, lower_event.value.as_str()),
        ("host:set_lower_volume", "65")
    );
    assert_eq!(
        (upper_action, upper_event.value.as_str()),
        ("host:set_upper_volume", "20")
    );
    let (_, coincident) = mount(Probe {
        key: "RangeSliderAtEnd",
        role: "STACK",
        value: None,
    })
    .await;
    let [lower, upper] = coincident.root().children()[0].children() else {
        panic!("Keep both coincident endpoints")
    };
    assert_eq!(
        (lower.slider_value(), upper.slider_value()),
        (Some(10), Some(10))
    );
    let next = lower
        .slider_range()
        .unwrap()
        .key_value(10, SliderKey::Decrease)
        .unwrap();
    assert_eq!(lower.slider_action(next).unwrap().1.value, "9");
    assert!(upper.slider_action(9).is_none());
}
