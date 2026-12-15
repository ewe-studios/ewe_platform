//! Establish the public desktop contract for the Settings and Forms reference keys.

use std::{
    future::{ready, Future},
    num::NonZeroU32,
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc, Mutex,
    },
};

use foundation_core::valtron::valtron_test;
use foundation_ui::{
    components::{
        Button, ChoiceActions, ChoiceOption, ChoicePicker, InputGroup, RangeSlider, Rating, Slider,
        Speech, Step, Stepper, Switch, TextInput, Textarea, Toggle, Toolbar,
    },
    gpui::Kbd,
    shared::{
        slider::{SliderKey, SliderRange, SliderScale, SliderSelection},
        speech::{SpeechAttempt, SpeechError, SpeechRecognizer, SpeechState},
        ui_base::SwitchState,
    },
};
use foundation_ui_native::{
    desktop::{DesktopControlKey, DesktopPickerFocus, DesktopView},
    EventInput, NativeCore, NativePlatform,
};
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
    #[expect(
        clippy::too_many_lines,
        reason = "The fixture maps the independent controls to one typed action route"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        let &probe = ctx
            .get::<Probe>()
            .expect("Load the control contract")
            .as_ref();
        let state = ctx
            .get::<Mutex<String>>()
            .expect("Load the committed value");
        if !event.event_name.is_empty() {
            state.lock().unwrap().clone_from(&event.input_value);
            ctx.get::<AtomicUsize>()
                .unwrap()
                .fetch_add(1, Ordering::Relaxed);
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
            "Slider" | "SliderLocked" | "SliderLog" => {
                let (min, max, scale) = if probe.key == "SliderLog" {
                    (1, 1000, SliderScale::Logarithmic)
                } else {
                    (0, 100, SliderScale::Linear)
                };
                Slider::new(
                    "control",
                    "Volume",
                    SliderRange::new(min, max, NonZeroU32::new(5).unwrap()).unwrap(),
                    REFERENCE,
                )
                .with_scale(scale)
                .unwrap()
                .render(
                    selected.parse().unwrap_or_default(),
                    probe.key != "SliderLocked",
                )
            }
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
            "ToolbarKeys" => {
                let save = Button::new("save", "Save", REFERENCE).render(true);
                let locked = Button::new("undo", "Undo", REFERENCE).render(false);
                let redo = Button::new("redo", "Redo", REFERENCE).render(true);
                let query = TextInput::new("query", "Search").render("");
                let mut toolbar = Html::view_element(
                    "Toolbar",
                    vec![
                        ("id".into(), "control".into()),
                        ("a11y_label".into(), "Commands".into()),
                        ("axis".into(), "horizontal".into()),
                    ],
                    false,
                );
                toolbar.children = vec![save, locked, redo, query];
                toolbar
            }
            "RadioKeys" => {
                use foundation_ui::components::{Radio, RadioGroup};
                RadioGroup::new("control", "Delivery")
                    .with_option(
                        Radio::new("standard", "Standard", "standard", REFERENCE),
                        true,
                    )
                    .with_option(Radio::new("pickup", "Pickup", "pickup", REFERENCE), false)
                    .with_option(Radio::new("express", "Express", "express", REFERENCE), true)
                    .render(
                        if selected == "express" {
                            "express"
                        } else {
                            "standard"
                        },
                        false,
                    )
            }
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
    let (core, view, _) = mount_counted(probe).await;
    (core, view)
}

async fn mount_counted(probe: Probe) -> (Arc<NativeCore>, DesktopView, Arc<AtomicUsize>) {
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    ctx.store(probe);
    ctx.store(Mutex::new(probe.value.unwrap_or_default().to_owned()));
    ctx.store(Mutex::new(PickerDraft::default()));
    ctx.store(AtomicUsize::new(0));
    let action_count = ctx.get::<AtomicUsize>().unwrap();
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
    (core, view, action_count)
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
        role: "RANGE_SLIDER",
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
        role: "RANGE_SLIDER",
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

#[valtron_test]
async fn desktop_picker_down_opens_escape_closes_and_focus_returns_by_name() {
    let (core, closed) = mount(Probe {
        key: "Combobox",
        role: "COMBOBOX",
        value: None,
    })
    .await;
    let trigger = &closed.root().children()[0].children()[0];
    let mut focus = DesktopPickerFocus::default();
    assert_eq!(focus.update(&closed, Some(trigger.id())), None);
    let (action, event) = closed
        .picker_key_action(trigger.id(), DesktopControlKey::Down)
        .unwrap();
    assert_eq!(event.value, "open");
    let open = DesktopView::from_event(&core, action.into(), event)
        .await
        .unwrap();
    let query = &open.root().children()[0].children()[1];
    assert_eq!(focus.update(&open, Some(trigger.id())), Some(query.id()));
    assert!(open
        .picker_key_action(open.root().id(), DesktopControlKey::Escape)
        .is_none());
    let (action, event) = open
        .picker_key_action(query.id(), DesktopControlKey::Escape)
        .unwrap();
    assert_eq!(event.value, "close");
    let closed = DesktopView::from_event(&core, action.into(), event)
        .await
        .unwrap();
    let picker = &closed.root().children()[0];
    assert!(!picker.is_expanded());
    assert_eq!(picker.value(), None);
    assert_eq!(
        focus.update(&closed, Some(query.id())),
        Some(picker.children()[0].id())
    );
}

#[valtron_test]
async fn desktop_toolbar_keys_skip_disabled_commands_and_keep_search_editable() {
    let (_, view) = mount(Probe {
        key: "ToolbarKeys",
        role: "TOOLBAR",
        value: None,
    })
    .await;
    let toolbar = &view.root().children()[0];
    let [save, locked, redo, query] = toolbar.children() else {
        panic!("Expected four toolbar children")
    };
    assert_eq!(
        view.toolbar_key_target(save.id(), DesktopControlKey::Right),
        Some(redo.id())
    );
    assert_eq!(
        view.toolbar_key_target(redo.id(), DesktopControlKey::Left),
        Some(save.id())
    );
    assert_eq!(
        view.toolbar_key_target(query.id(), DesktopControlKey::Left),
        None
    );
    assert_eq!(
        view.toolbar_key_target(locked.id(), DesktopControlKey::Right),
        None
    );
}

#[valtron_test]
async fn desktop_radio_group_arrow_selects_the_next_enabled_named_option() {
    let (_, view) = mount(Probe {
        key: "RadioKeys",
        role: "STACK",
        value: None,
    })
    .await;
    let [first, locked, last] = view.root().children()[0].children() else {
        panic!("Expected three radio choices")
    };
    assert_eq!(view.radio_group_tab_stop(first.id()), Some(true));
    assert_eq!(view.radio_group_tab_stop(last.id()), Some(false));
    let target = view
        .radio_group_key_target(first.id(), DesktopControlKey::Right)
        .unwrap();
    assert_eq!(target.id(), last.id());
    assert_eq!(target.tap_action().unwrap().1.value, "express");
    assert_eq!(
        view.radio_group_key_target(last.id(), DesktopControlKey::Right)
            .unwrap()
            .id(),
        first.id()
    );
    assert!(locked.tap_action().is_none());
}

#[cfg(feature = "desktop-headless-tests")]
#[valtron_test]
async fn headless_picker_and_toolbar_route_real_keys_and_focus() {
    use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
    let (picker_core, picker_view, picker_actions) = mount_counted(Probe {
        key: "Combobox",
        role: "COMBOBOX",
        value: None,
    })
    .await;
    let (_, toolbar_view) = mount(Probe {
        key: "ToolbarKeys",
        role: "TOOLBAR",
        value: None,
    })
    .await;
    let (radio_core, radio_view, radio_actions) = mount_counted(Probe {
        key: "RadioKeys",
        role: "STACK",
        value: None,
    })
    .await;
    let viewport = size(px(460.0), px(280.0));

    let mut picker = HeadlessDesktop::open_with_core(picker_view, Some(picker_core), viewport);
    assert!(picker.focus_named("control-trigger"));
    picker.press_key("down");
    picker.redraw();
    assert_eq!(picker.focused_name().as_deref(), Some("control-query"));
    picker.press_key("escape");
    picker.redraw();
    assert_eq!(picker.focused_name().as_deref(), Some("control-trigger"));
    assert_eq!(picker_actions.load(Ordering::Relaxed), 2);

    let mut toolbar = HeadlessDesktop::open(toolbar_view, viewport);
    assert!(toolbar.focus_named("save"));
    toolbar.press_key("right");
    assert_eq!(toolbar.focused_name().as_deref(), Some("redo"));
    toolbar.press_key("left");
    assert_eq!(toolbar.focused_name().as_deref(), Some("save"));
    assert!(toolbar.focus_named("query"));
    toolbar.press_key("left");
    assert_eq!(toolbar.focused_name().as_deref(), Some("query"));

    let mut radio = HeadlessDesktop::open_with_core(radio_view, Some(radio_core), viewport);
    assert!(radio.focus_named("standard"));
    radio.press_key("right");
    radio.redraw();
    assert_eq!(radio.focused_name().as_deref(), Some("express"));
    assert_eq!(radio_actions.load(Ordering::Relaxed), 1);
}

#[cfg(feature = "desktop-headless-tests")]
#[valtron_test]
async fn headless_slider_drag_releases_once_and_reports_logarithmic_value() {
    use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
    let (core, view, actions) = mount_counted(Probe {
        key: "SliderLog",
        role: "SLIDER",
        value: Some("1"),
    })
    .await;
    let mut slider = HeadlessDesktop::open_with_core(view, Some(core), size(px(480.0), px(140.0)));
    let bounds = slider
        .named_bounds("control")
        .expect("Measure the slider track");
    let position = |fraction: f32| {
        gpui::point(
            bounds.left() + bounds.size.width * fraction,
            bounds.center().y,
        )
    };
    slider.pointer_press(position(0.2));
    slider.pointer_drag(position(0.5));
    assert_eq!(actions.load(Ordering::Relaxed), 0);
    slider.pointer_release(position(0.67));
    slider.redraw();
    assert_eq!(actions.load(Ordering::Relaxed), 1);
    assert_eq!(slider.named_value("control").as_deref(), Some("101"));
    slider.pointer_release(position(0.8));
    assert_eq!(actions.load(Ordering::Relaxed), 1);
}

#[cfg(feature = "desktop-headless-tests")]
#[valtron_test]
async fn headless_shared_range_exposes_two_named_accessible_thumb_values() {
    use foundation_ui_native::desktop::HeadlessDesktop;
    let (_, view) = mount(Probe {
        key: "RangeSlider",
        role: "RANGE_SLIDER",
        value: None,
    })
    .await;
    let tree: serde_json::Value =
        serde_json::from_str(&HeadlessDesktop::accessibility_tree(view).unwrap()).unwrap();
    let nodes = tree["nodes"]
        .as_object()
        .expect("Read the accessibility tree");
    for (label, value, min, max) in [
        ("Minimum volume", 20, 0, 65),
        ("Maximum volume", 65, 20, 100),
    ] {
        let node = nodes
            .values()
            .map(|node| &node["aria"])
            .find(|node| node["label"] == label)
            .unwrap_or_else(|| panic!("Missing {label}: {tree}"));
        assert_eq!(node["role"], "Slider");
        assert_eq!(node["numeric_value"], f64::from(value));
        assert_eq!(node["min_numeric_value"], f64::from(min));
        assert_eq!(node["max_numeric_value"], f64::from(max));
    }
}

#[cfg(feature = "desktop-headless-tests")]
#[valtron_test]
async fn headless_checkbox_keeps_mixed_role_value_and_named_press() {
    use foundation_ui::shared::ui_base::CheckState;
    use foundation_ui_native::desktop::HeadlessDesktop;
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    ctx.store(Mutex::new(CheckState::Indeterminate));
    ctx.store(Mutex::new(10_u64));
    let mut actions = ActionRegistry::new();
    actions.register(super::Controls).unwrap();
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
    let view = DesktopView::from_action(&core, super::CONTROLS.into())
        .await
        .unwrap();
    let tree: serde_json::Value = serde_json::from_str(
        &HeadlessDesktop::accessibility_tree_with_core(view, Some(core)).unwrap(),
    )
    .unwrap();
    let nodes = tree["nodes"].as_object().unwrap();
    let mixed = nodes
        .values()
        .map(|node| &node["aria"])
        .find(|node| node["label"] == "All files")
        .unwrap_or_else(|| panic!("Missing mixed Checkbox: {tree}"));
    assert_eq!(mixed["role"], "CheckBox");
    assert!(mixed["on_action"]
        .as_array()
        .unwrap()
        .iter()
        .any(|action| action == "Click"));
    if cfg!(target_os = "macos") {
        assert_eq!(mixed["numeric_value"], 2.0);
        assert!(mixed["toggled"].is_null());
    } else {
        assert_eq!(mixed["toggled"], "Mixed");
    }
}

#[cfg(feature = "desktop-headless-tests")]
#[valtron_test]
async fn headless_picker_restores_focus_when_an_external_frame_closes_it() {
    use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
    use foundation_ui_wire::OwnedFrame;

    let (core, closed) = mount(Probe {
        key: "Combobox",
        role: "COMBOBOX",
        value: None,
    })
    .await;
    let trigger = &closed.root().children()[0].children()[0];
    let (action, event) = trigger.tap_action().unwrap();
    let open = DesktopView::from_event(&core, action.into(), event)
        .await
        .unwrap();
    let trigger = &open.root().children()[0].children()[0];
    let (action, event) = trigger.tap_action().unwrap();
    let bytes = core.trigger(action.into(), event).await.unwrap().unwrap();
    let limits = foundation_ui_wire::WireLimits::default();
    let closed = OwnedFrame::new(bytes, &limits).unwrap();

    let mut desktop = HeadlessDesktop::open(open, size(px(460.0), px(280.0)));
    assert!(desktop.focus_named("control-query"));
    desktop.apply_frame(&closed, &limits).unwrap();
    assert_eq!(desktop.focused_name().as_deref(), Some("control-trigger"));
}
