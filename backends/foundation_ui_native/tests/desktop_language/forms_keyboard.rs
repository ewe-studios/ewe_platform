//! Verify keyboard editing and validation for composed desktop fields.

use std::sync::Mutex;

use foundation_core::valtron::valtron_test;
use foundation_ui::components::{
    fields::{Question, Questionnaire, Time, TimeField, TimeFieldLabels},
    Button,
};
use foundation_ui_native::{
    desktop::{px, size, DesktopView, HeadlessDesktop},
    NativeCore, NativePlatform,
};
use foundation_ui_runtime::{
    action,
    action::{ActionRegistry, ActionResult, Context, Interaction},
    html,
    view::{full_view_with_mount, template_types::Html, MountedView, ViewIds},
};

const TIME_ACTION: &str = "host:desktop_segmented_time";
const FORM_ACTION: &str = "host:desktop_validate_questionnaire";

struct TimeDocument {
    time: TimeField,
    mount: Option<MountedView>,
    changes: Vec<String>,
}

fn time_view(time: &TimeField) -> Html {
    let prior = Button::new("before", "Before", TIME_ACTION).render(true);
    let next = Button::new("after", "After", TIME_ACTION).render(true);
    let field = time.render_segmented(TimeFieldLabels {
        hour: "Hours".into(),
        minute: "Minutes".into(),
        second: "Seconds".into(),
    });
    html! { <Stack id="time-fixture">{prior}{field}{next}</Stack> }
}

#[action(host)]
async fn desktop_segmented_time_index(ctx: &Context, _event: Interaction<()>) -> ActionResult {
    let state = ctx.get::<Mutex<TimeDocument>>().expect("Time fixture");
    let mut state = state.lock().unwrap();
    state.mount = full_view_with_mount(ctx, ctx.receiver(), &time_view(&state.time), None::<&()>)?;
    Ok(())
}

#[action(host)]
async fn desktop_segmented_time(ctx: &Context, event: Interaction<()>) -> ActionResult {
    let state = ctx.get::<Mutex<TimeDocument>>().expect("Time fixture");
    let mut state = state.lock().unwrap();
    let changed = match event.event_name.as_str() {
        "time-step" => state.time.step_from_action(&event.input_value),
        "time-digit" => state.time.set_segment_from_action(&event.input_value),
        name => panic!("Unexpected time event {name}"),
    };
    assert!(changed);
    state.changes.push(event.input_value.clone());
    let view = time_view(&state.time);
    let mount = state.mount.as_mut().expect("Mounted time field");
    let segment = event.input_value.split_once(':').unwrap().0;
    assert!(mount.owns_event(&format!("appointment-{segment}"), &event));
    mount.replace_named(ctx, ctx.receiver(), "time-fixture", &view, None::<&()>)
}

// WHY: One keyboard stop keeps the time field easy to reach.
// WHAT: Navigate and wrap a minute without changing the hour or submitting another action.
#[valtron_test]
async fn forms_keyboard_time_uses_one_tab_stop_and_applies_segment_arrows_once() {
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    ctx.store(Mutex::new(TimeDocument {
        time: TimeField::new(
            "appointment",
            "Appointment",
            Time::new(10, 59, 0).unwrap(),
            TIME_ACTION,
        ),
        mount: None,
        changes: Vec::new(),
    }));
    let mut actions = ActionRegistry::new();
    actions.register(desktop_segmented_time_index).unwrap();
    actions.register(desktop_segmented_time).unwrap();
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
    let view = DesktopView::from_action(&core, "host:desktop_segmented_time_index".into())
        .await
        .unwrap();
    let state = core.host_context().get::<Mutex<TimeDocument>>().unwrap();
    let mut desktop = HeadlessDesktop::open_with_core(view, Some(core), size(px(380.), px(220.)));

    assert!(desktop.focus_named("before"));
    desktop.press_key("tab");
    assert_eq!(desktop.focused_name().as_deref(), Some("appointment-hour"));
    desktop.press_key("right");
    assert_eq!(
        desktop.focused_name().as_deref(),
        Some("appointment-minute")
    );
    desktop.press_key("up");
    assert_eq!(
        desktop.focused_name().as_deref(),
        Some("appointment-minute")
    );
    assert_eq!(
        desktop.named_text("appointment-minute").as_deref(),
        Some("00")
    );
    desktop.press_key("tab");
    assert_eq!(desktop.focused_name().as_deref(), Some("after"));

    let state = state.lock().unwrap();
    assert_eq!(state.time.display(), "10:00");
    assert_eq!(state.changes, ["minute:up"]);
}

struct FormDocument {
    form: Questionnaire,
    invalid: Option<String>,
    mount: Option<MountedView>,
    accepted: Vec<Vec<String>>,
}

fn form_view(state: &FormDocument) -> Html {
    let form = state.form.render_form("Submit", state.invalid.as_deref());
    html! { <Stack id="form-fixture">{form}</Stack> }
}

#[action(host)]
async fn desktop_questionnaire_index(ctx: &Context, _event: Interaction<()>) -> ActionResult {
    let state = ctx
        .get::<Mutex<FormDocument>>()
        .expect("Questionnaire fixture");
    let mut state = state.lock().unwrap();
    state.mount = full_view_with_mount(ctx, ctx.receiver(), &form_view(&state), None::<&()>)?;
    Ok(())
}

#[action(host)]
async fn desktop_validate_questionnaire(ctx: &Context, event: Interaction<()>) -> ActionResult {
    let state = ctx
        .get::<Mutex<FormDocument>>()
        .expect("Questionnaire fixture");
    let mut state = state.lock().unwrap();
    let target = match (event.event_name.as_str(), event.input_value.as_str()) {
        ("tap", Questionnaire::SUBMIT) => {
            match state.form.validate() {
                Ok(answers) => {
                    let answers = answers.values().cloned().collect();
                    state.accepted.push(answers);
                    state.invalid = None;
                }
                Err(key) => {
                    assert!(state.form.external_error(&key, "Answer this question"));
                    state.invalid = Some(key);
                }
            }
            "review-submit"
        }
        ("submit", draft) => {
            assert!(state.form.answer("recipient", draft));
            state.invalid = None;
            "review-recipient"
        }
        event => panic!("Unexpected form event {event:?}"),
    };
    let view = form_view(&state);
    let mount = state.mount.as_mut().expect("Mounted questionnaire");
    assert!(mount.owns_event(target, &event));
    mount.replace_named(ctx, ctx.receiver(), "form-fixture", &view, None::<&()>)
}

// WHY: Failed submission must take the user to the first invalid question.
// WHAT: Correct the focused answer and submit all answers through the keyboard.
#[valtron_test]
async fn forms_keyboard_questionnaire_focuses_the_first_invalid_answer() {
    let mut form = Questionnaire::new(
        "review",
        "Review",
        [
            Question::required("project", "Project"),
            Question::required("recipient", "Recipient"),
        ],
        FORM_ACTION,
    );
    assert!(form.answer("project", "Platform"));
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    ctx.store(Mutex::new(FormDocument {
        form,
        invalid: None,
        mount: None,
        accepted: Vec::new(),
    }));
    let mut actions = ActionRegistry::new();
    actions.register(desktop_questionnaire_index).unwrap();
    actions.register(desktop_validate_questionnaire).unwrap();
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
    let view = DesktopView::from_action(&core, "host:desktop_questionnaire_index".into())
        .await
        .unwrap();
    let state = core.host_context().get::<Mutex<FormDocument>>().unwrap();
    let mut desktop = HeadlessDesktop::open_with_core(view, Some(core), size(px(380.), px(300.)));

    assert!(desktop.focus_named("review-submit"));
    desktop.press_key("enter");
    assert_eq!(desktop.focused_name().as_deref(), Some("review-recipient"));
    assert_eq!(
        desktop.named_text("review-recipient-error").as_deref(),
        Some("Answer this question")
    );
    assert_eq!(state.lock().unwrap().accepted, Vec::<Vec<String>>::new());
    for key in ["a", "d", "a", "enter"] {
        desktop.press_key(key);
    }
    assert_eq!(
        desktop.named_value("review-project").as_deref(),
        Some("Platform")
    );
    assert!(desktop.focus_named("review-submit"));
    desktop.press_key("enter");
    let state = state.lock().unwrap();
    assert_eq!(state.accepted, [["Platform", "ada"]]);
}

// WHY: Digit entry should advance only when the caller enables it.
// WHAT: Send an invalid pair, commit two named segments, and check the focus and exact events.
#[valtron_test]
async fn forms_keyboard_time_digits_commit_once_and_optionally_advance() {
    for auto_advance in [false, true] {
        let ctx = foundation_core::env::host();
        ctx.store(ViewIds::default());
        ctx.store(Mutex::new(TimeDocument {
            time: TimeField::new(
                "appointment",
                "Appointment",
                Time::new(10, 59, 0).unwrap(),
                TIME_ACTION,
            )
            .with_auto_advance(auto_advance),
            mount: None,
            changes: Vec::new(),
        }));
        let mut actions = ActionRegistry::new();
        actions.register(desktop_segmented_time_index).unwrap();
        actions.register(desktop_segmented_time).unwrap();
        let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
        let view = DesktopView::from_action(&core, "host:desktop_segmented_time_index".into())
            .await
            .unwrap();
        let state = core.host_context().get::<Mutex<TimeDocument>>().unwrap();
        let mut desktop =
            HeadlessDesktop::open_with_core(view, Some(core), size(px(380.), px(220.)));

        assert!(desktop.focus_named("appointment-hour"));
        desktop.press_key("2");
        desktop.press_key("9");
        assert_eq!(state.lock().unwrap().changes, Vec::<String>::new());
        assert_eq!(desktop.focused_name().as_deref(), Some("appointment-hour"));
        desktop.press_key("1");
        assert_eq!(state.lock().unwrap().changes, Vec::<String>::new());
        desktop.press_key("4");
        assert_eq!(state.lock().unwrap().changes, ["hour:14"]);
        let expected = if auto_advance {
            "appointment-minute"
        } else {
            "appointment-hour"
        };
        assert_eq!(desktop.focused_name().as_deref(), Some(expected));

        if !auto_advance {
            desktop.press_key("right");
        }
        desktop.press_key("0");
        desktop.press_key("5");
        let state = state.lock().unwrap();
        assert_eq!(state.changes, ["hour:14", "minute:05"]);
        assert_eq!(state.time.display(), "14:05");
    }
}
