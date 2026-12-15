//! Verify calendar navigation and color channel changes through native keys.

use std::sync::Mutex;

use foundation_core::valtron::valtron_test;
use foundation_ui::components::fields::{
    Calendar, CalendarDate, ColorChannel, ColorChannelLabels, ColorPicker, DateRange, RgbColor,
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

const CALENDAR: &str = "host:desktop_calendar_select";
const COLOR: &str = "host:desktop_color_channel";

fn days() -> [CalendarDate; 9] {
    [
        CalendarDate::new(2028, 2, 27).unwrap(),
        CalendarDate::new(2028, 2, 28).unwrap(),
        CalendarDate::new(2028, 2, 29).unwrap(),
        CalendarDate::new(2028, 3, 1).unwrap(),
        CalendarDate::new(2028, 3, 2).unwrap(),
        CalendarDate::new(2028, 3, 3).unwrap(),
        CalendarDate::new(2028, 3, 4).unwrap(),
        CalendarDate::new(2028, 3, 5).unwrap(),
        CalendarDate::new(2028, 3, 6).unwrap(),
    ]
}

struct CalendarDocument {
    control: Calendar,
    mount: Option<MountedView>,
    selections: Vec<CalendarDate>,
}

fn render_calendar(calendar: &Calendar) -> Html {
    let control = calendar.render(days().map(|date| (date, date.to_string())));
    html! { <Stack id="calendar-fixture">{control}</Stack> }
}

#[action(host)]
async fn desktop_calendar_index(ctx: &Context, _event: Interaction<()>) -> ActionResult {
    let state = ctx
        .get::<Mutex<CalendarDocument>>()
        .expect("Calendar fixture");
    let mut state = state.lock().unwrap();
    let root = render_calendar(&state.control);
    state.mount = full_view_with_mount(ctx, ctx.receiver(), &root, None::<&()>)?;
    Ok(())
}

#[action(host)]
async fn desktop_calendar_select(ctx: &Context, event: Interaction<()>) -> ActionResult {
    let state = ctx
        .get::<Mutex<CalendarDocument>>()
        .expect("Calendar fixture");
    let mut state = state.lock().unwrap();
    let date = event.input_value.parse().expect("Accepted calendar date");
    assert!(state.control.select(date));
    state.selections.push(date);
    let root = render_calendar(&state.control);
    let mount = state.mount.as_mut().expect("Mounted calendar");
    assert!(mount.owns_event(&format!("calendar-{date}"), &event));
    mount.replace_named(ctx, ctx.receiver(), "calendar-fixture", &root, None::<&()>)
}

// WHY: A disabled date cannot intercept keyboard navigation or update an accepted range.
// WHAT: Pass the disabled date with Right, choose the last day, and retain both endpoints.
#[valtron_test]
async fn calendar_colors_calendar_keys_skip_a_disabled_day_and_accept_a_range() {
    let [start, disabled, _, end, _, _, _, _, last] = days();
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    ctx.store(Mutex::new(CalendarDocument {
        control: Calendar::new("calendar", "Calendar dates", CALENDAR)
            .with_bounds(DateRange::new(start, last))
            .with_disabled([disabled])
            .with_range_selection(),
        mount: None,
        selections: Vec::new(),
    }));
    let mut actions = ActionRegistry::new();
    actions.register(desktop_calendar_index).unwrap();
    actions.register(desktop_calendar_select).unwrap();
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
    let view = DesktopView::from_action(&core, "host:desktop_calendar_index".into())
        .await
        .unwrap();
    let state = core
        .host_context()
        .get::<Mutex<CalendarDocument>>()
        .unwrap();
    let mut desktop = HeadlessDesktop::open_with_core(view, Some(core), size(px(420.), px(320.)));
    assert!(!desktop.focus_named("calendar-2028-02-28"));
    assert!(desktop.focus_named("calendar-2028-02-27"));
    desktop.press_key("down");
    assert_eq!(
        desktop.focused_name().as_deref(),
        Some("calendar-2028-03-05")
    );
    desktop.press_key("up");
    assert_eq!(
        desktop.focused_name().as_deref(),
        Some("calendar-2028-02-27")
    );
    desktop.press_key("enter");
    assert!(state.lock().unwrap().control.selected_range().is_none());
    desktop.press_key("right");
    assert_eq!(
        desktop.focused_name().as_deref(),
        Some("calendar-2028-02-29")
    );
    assert_eq!(state.lock().unwrap().selections, [start]);
    desktop.press_key("right");
    assert_eq!(
        desktop.focused_name().as_deref(),
        Some("calendar-2028-03-01")
    );
    desktop.press_key("enter");
    let state = state.lock().unwrap();
    assert_eq!(state.selections, [start, end]);
    assert_eq!(
        state.control.selected_range(),
        Some(DateRange::new(start, end))
    );
}

struct ColorDocument {
    control: ColorPicker,
    mount: Option<MountedView>,
    changes: Vec<RgbColor>,
}

fn render_color(picker: &ColorPicker) -> Html {
    let control = picker.render_channels(
        [("red", "Red swatch", RgbColor::parse("#ff0000").unwrap())],
        ColorChannelLabels {
            red: "Red channel".into(),
            green: "Green channel".into(),
            blue: "Blue channel".into(),
        },
        true,
    );
    html! { <Stack id="color-fixture">{control}</Stack> }
}

#[action(host)]
async fn desktop_color_index(ctx: &Context, _event: Interaction<()>) -> ActionResult {
    let state = ctx.get::<Mutex<ColorDocument>>().expect("Color fixture");
    let mut state = state.lock().unwrap();
    let root = render_color(&state.control);
    state.mount = full_view_with_mount(ctx, ctx.receiver(), &root, None::<&()>)?;
    Ok(())
}

#[action(host)]
async fn desktop_color_channel(ctx: &Context, event: Interaction<()>) -> ActionResult {
    let state = ctx.get::<Mutex<ColorDocument>>().expect("Color fixture");
    let mut state = state.lock().unwrap();
    assert_eq!(event.event_name, "change");
    let value: u8 = event.input_value.parse().expect("Bounded channel");
    let mount = state.mount.as_ref().expect("Mounted color picker");
    let channel = [
        ("palette-channel-red", ColorChannel::Red),
        ("palette-channel-green", ColorChannel::Green),
        ("palette-channel-blue", ColorChannel::Blue),
    ]
    .into_iter()
    .find_map(|(name, channel)| mount.owns_event(name, &event).then_some(channel))
    .expect("Named color channel");
    assert!(state.control.set_channel(channel, value));
    let accepted = state.control.committed();
    state.changes.push(accepted);
    let root = render_color(&state.control);
    let mount = state.mount.as_mut().expect("Mounted color picker");
    mount.replace_named(ctx, ctx.receiver(), "color-fixture", &root, None::<&()>)
}

// WHY: An RGB channel edit keeps the other channels and updates the hexadecimal draft.
// WHAT: Step the named red channel twice and inspect the accepted colors.
#[valtron_test]
async fn calendar_colors_color_channel_keys_keep_other_channels() {
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    ctx.store(Mutex::new(ColorDocument {
        control: ColorPicker::new(
            "palette",
            "Palette",
            RgbColor::parse("#102030").unwrap(),
            COLOR,
        ),
        mount: None,
        changes: Vec::new(),
    }));
    let mut actions = ActionRegistry::new();
    actions.register(desktop_color_index).unwrap();
    actions.register(desktop_color_channel).unwrap();
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
    let view = DesktopView::from_action(&core, "host:desktop_color_index".into())
        .await
        .unwrap();
    let state = core.host_context().get::<Mutex<ColorDocument>>().unwrap();
    let mut desktop = HeadlessDesktop::open_with_core(view, Some(core), size(px(420.), px(320.)));
    assert!(desktop.focus_named("palette-channel-red"));
    desktop.press_key("right");
    assert_eq!(
        desktop.focused_name().as_deref(),
        Some("palette-channel-red")
    );
    desktop.press_key("right");
    assert_eq!(
        desktop.named_value("palette-value").as_deref(),
        Some("#122030")
    );
    assert!(desktop.focus_named("palette-channel-green"));
    desktop.press_key("right");
    assert!(desktop.focus_named("palette-channel-blue"));
    desktop.press_key("left");
    assert_eq!(
        desktop.named_value("palette-value").as_deref(),
        Some("#12212f")
    );
    let state = state.lock().unwrap();
    assert_eq!(
        state.changes,
        [
            RgbColor::parse("#112030").unwrap(),
            RgbColor::parse("#122030").unwrap(),
            RgbColor::parse("#122130").unwrap(),
            RgbColor::parse("#12212f").unwrap(),
        ]
    );
}
