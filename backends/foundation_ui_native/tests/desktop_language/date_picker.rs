//! Verify the controlled date picker through simulated native keyboard input.

use std::sync::Mutex;

use foundation_core::valtron::valtron_test;
use foundation_ui::components::fields::{CalendarDate, DatePicker, DatePickerLabels, DateRange};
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

const ACTION: &str = "host:desktop_date_picker_event";
const NAME: &str = "delivery";
const OPENER: &str = "delivery-open";
const CANCEL: &str = "delivery-cancel";
const CONFIRM: &str = "delivery-confirm";

fn dates() -> [CalendarDate; 3] {
    [
        CalendarDate::new(2028, 2, 28).unwrap(),
        CalendarDate::new(2028, 2, 29).unwrap(),
        CalendarDate::new(2028, 3, 1).unwrap(),
    ]
}

struct Fixture {
    picker: DatePicker,
    mount: Option<MountedView>,
    events: Vec<String>,
}

fn render(picker: &DatePicker) -> Html {
    let control = picker.render_picker(
        DatePickerLabels {
            open: "Choose dates".into(),
            confirm: "Apply dates".into(),
            cancel: "Cancel".into(),
        },
        dates().map(|date| (date, date.to_string())),
    );
    html! { <Stack id="picker-fixture">{control}</Stack> }
}

#[action(host)]
async fn desktop_date_picker_index(ctx: &Context, _event: Interaction<()>) -> ActionResult {
    let state = ctx.get::<Mutex<Fixture>>().expect("Date picker fixture");
    let mut state = state.lock().unwrap();
    let view = render(&state.picker);
    state.mount = full_view_with_mount(ctx, ctx.receiver(), &view, None::<&()>)?;
    Ok(())
}

#[action(host)]
async fn desktop_date_picker_event(ctx: &Context, event: Interaction<()>) -> ActionResult {
    let state = ctx.get::<Mutex<Fixture>>().expect("Date picker fixture");
    let mut state = state.lock().unwrap();
    let target = match (event.event_name.as_str(), event.input_value.as_str()) {
        ("tap", DatePicker::OPEN) => {
            assert!(state.picker.open());
            OPENER.to_owned()
        }
        ("tap", DatePicker::CANCEL) => {
            assert!(state.picker.cancel());
            CANCEL.to_owned()
        }
        ("tap", DatePicker::CONFIRM) => {
            assert!(state.picker.confirm());
            CONFIRM.to_owned()
        }
        ("tap", value) => {
            assert!(state
                .picker
                .select(value.parse().expect("Named calendar day")));
            format!("{NAME}-calendar-{value}")
        }
        ("submit", value) => {
            state.picker.edit_date(value);
            NAME.to_owned()
        }
        event => panic!("Unexpected date picker event {event:?}"),
    };
    state.events.push(event.input_value.clone());
    let view = render(&state.picker);
    let mount = state.mount.as_mut().expect("Mounted picker");
    assert!(mount.owns_event(&target, &event));
    mount.replace_named(ctx, ctx.receiver(), "picker-fixture", &view, None::<&()>)
}

// WHY: Keyboard entry must control the same date range that the calendar displays.
// WHAT: Open, cancel, select two dates, and confirm through a simulated native desktop.
#[valtron_test]
async fn date_picker_keyboard_controls_one_range_and_restores_the_opener() {
    let [start, disabled, end] = dates();
    let picker = DatePicker::range(NAME, "Delivery range", ACTION)
        .with_bounds(DateRange::new(start, end))
        .with_disabled([disabled]);
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    ctx.store(Mutex::new(Fixture {
        picker,
        mount: None,
        events: Vec::new(),
    }));
    let mut actions = ActionRegistry::new();
    actions.register(desktop_date_picker_index).unwrap();
    actions.register(desktop_date_picker_event).unwrap();
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
    let view = DesktopView::from_action(&core, "host:desktop_date_picker_index".into())
        .await
        .unwrap();
    let state = core.host_context().get::<Mutex<Fixture>>().unwrap();
    let mut desktop = HeadlessDesktop::open_with_core(view, Some(core), size(px(480.), px(400.)));

    assert!(
        desktop.focus_named(OPENER),
        "The date picker needs a keyboard opener"
    );
    assert_eq!(desktop.named_expanded(OPENER), Some(false));
    desktop.press_key("enter");
    assert_eq!(desktop.named_expanded(OPENER), Some(true));
    assert!(desktop.named_bounds(CANCEL).is_some());
    desktop.press_key("escape");
    assert_eq!(desktop.named_expanded(OPENER), Some(false));
    assert_eq!(desktop.focused_name().as_deref(), Some(OPENER));
    desktop.press_key("escape");
    assert_eq!(state.lock().unwrap().events, ["open", "cancel"]);

    desktop.press_key("enter");
    assert!(
        !desktop.focus_named(CONFIRM),
        "An incomplete range cannot be confirmed"
    );
    assert!(!desktop.focus_named("delivery-calendar-2028-02-29"));
    assert!(desktop.focus_named("delivery-calendar-2028-02-28"));
    desktop.press_key("enter");
    assert!(!desktop.focus_named(CONFIRM));
    assert!(desktop.focus_named("delivery-calendar-2028-03-01"));
    desktop.press_key("enter");
    assert!(desktop.focus_named(CONFIRM));
    desktop.press_key("enter");
    assert_eq!(desktop.focused_name().as_deref(), Some(OPENER));
    let state = state.lock().unwrap();
    assert_eq!(state.picker.committed(), Some(DateRange::new(start, end)));
    assert_eq!(
        state.events,
        [
            "open",
            "cancel",
            "open",
            "2028-02-28",
            "2028-03-01",
            "confirm"
        ]
    );
}
