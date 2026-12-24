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
    month: Option<CalendarDate>,
    mount: Option<MountedView>,
    selections: Vec<CalendarDate>,
}

fn render_calendar(state: &CalendarDocument) -> Html {
    let calendar = &state.control;
    if let Some(month) = state.month {
        let days = calendar.render_month(month);
        return html! {
            <Stack id="calendar-fixture">
                <Button id="start" class="button-passive">Start</Button>
                <Stack class="calendar-days calendar-paging">{days}</Stack>
            </Stack>
        };
    }
    let control = calendar.render(days().map(|date| (date, date.to_string())));
    html! { <Stack id="calendar-fixture">{control}</Stack> }
}

#[action(host)]
async fn desktop_calendar_index(ctx: &Context, _event: Interaction<()>) -> ActionResult {
    let state = ctx
        .get::<Mutex<CalendarDocument>>()
        .expect("Calendar fixture");
    let mut state = state.lock().unwrap();
    let root = render_calendar(&state);
    state.mount = full_view_with_mount(ctx, ctx.receiver(), &root, None::<&()>)?;
    Ok(())
}

#[action(host)]
async fn desktop_calendar_select(ctx: &Context, event: Interaction<()>) -> ActionResult {
    let state = ctx
        .get::<Mutex<CalendarDocument>>()
        .expect("Calendar fixture");
    let mut state = state.lock().unwrap();
    let date = if event.event_name == "calendar-focus" {
        let (from, to) = event.input_value.split_once('/').unwrap();
        let target = to.parse().unwrap();
        state.month = Some(target);
        state.control = state.control.clone().with_focus_date(target);
        from.parse::<CalendarDate>().unwrap()
    } else {
        let date = event.input_value.parse().expect("Accepted calendar date");
        assert!(state.control.select(date));
        state.selections.push(date);
        date
    };
    let root = render_calendar(&state);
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
        month: None,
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

#[valtron_test]
async fn calendar_month_moves_focus_before_selection_and_never_sends_a_blocked_date() {
    let today = CalendarDate::new(2026, 12, 16).unwrap();
    let tuesday = CalendarDate::new(2026, 12, 15).unwrap();
    for blocked in [false, true] {
        let ctx = foundation_core::env::host();
        ctx.store(ViewIds::default());
        let mut control = Calendar::new("calendar", "Calendar dates", CALENDAR).with_today(today);
        if blocked {
            control = control.with_disabled_weekdays([0, 3, 6]);
        }
        ctx.store(Mutex::new(CalendarDocument {
            control,
            month: Some(today),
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
        let mut desktop =
            HeadlessDesktop::open_with_core(view, Some(core), size(px(640.), px(600.)));
        assert!(desktop.focus_named("start"));
        desktop.press_key("tab");
        assert_eq!(
            desktop.checked_control_accessibility_disabled("calendar-2026-12-15"),
            Some(false)
        );
        assert_eq!(
            desktop.checked_control_accessibility_disabled("calendar-2026-12-16"),
            Some(blocked)
        );
        if blocked {
            assert_eq!(
                desktop.focused_name().as_deref(),
                Some("calendar-2026-12-01")
            );
            let target = desktop
                .named_bounds("calendar-2026-12-15")
                .unwrap()
                .center();
            desktop.pointer_press(target);
            desktop.pointer_release(target);
            for name in [
                "calendar-2026-12-16",
                "calendar-2026-12-19",
                "calendar-2026-12-20",
            ] {
                assert_eq!(
                    desktop.checked_control_accessibility_disabled(name),
                    Some(true)
                );
                assert!(!desktop.focus_named(name));
                let target = desktop.named_bounds(name).unwrap().center();
                desktop.pointer_press(target);
                desktop.pointer_release(target);
                assert!(!desktop.invoke_named(name));
                assert_eq!(state.lock().unwrap().selections, [tuesday]);
            }
        } else {
            assert_eq!(
                desktop.focused_name().as_deref(),
                Some("calendar-2026-12-16")
            );
            desktop.press_key("left");
            desktop.press_key("down");
            assert_eq!(
                desktop.focused_name().as_deref(),
                Some("calendar-2026-12-22")
            );
            desktop.press_key("up");
            assert_eq!(
                desktop.focused_name().as_deref(),
                Some("calendar-2026-12-15")
            );
            assert_eq!(state.lock().unwrap().selections, [] as [CalendarDate; 0]);
            desktop.press_key("space");
        }
        assert_eq!(state.lock().unwrap().selections, [tuesday]);
        assert!(desktop.focus_named("start"));
        desktop.press_key("tab");
        assert_eq!(
            desktop.focused_name().as_deref(),
            Some("calendar-2026-12-15")
        );
        if blocked {
            check_blocked_navigation(&mut desktop);
            assert_eq!(state.lock().unwrap().selections, [tuesday]);
        }
    }
}

fn check_blocked_navigation(desktop: &mut HeadlessDesktop) {
    for (key, expected) in [
        ("home", "2026-12-14"),
        ("end", "2026-12-18"),
        ("right", "2026-12-21"),
    ] {
        desktop.press_key(key);
        assert_eq!(
            desktop.focused_name(),
            Some(format!("calendar-{expected}")),
            "{key}"
        );
    }
    assert!(desktop.focus_named("calendar-2026-12-28"));
    for expected in ["2027-01-28", "2027-02-26"] {
        desktop.press_key("pagedown");
        desktop.redraw();
        assert_eq!(desktop.focused_name(), Some(format!("calendar-{expected}")));
    }
}

#[valtron_test]
async fn calendar_week_month_and_year_navigation_leave_the_selection_intact() {
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    let start = CalendarDate::new(2026, 12, 15).unwrap();
    let mut control = Calendar::new("calendar", "Calendar dates", CALENDAR);
    assert!(control.select(start));
    ctx.store(Mutex::new(CalendarDocument {
        control,
        month: Some(start),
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
    let mut desktop = HeadlessDesktop::open_with_core(view, Some(core), size(px(640.), px(600.)));
    assert!(desktop.focus_named("calendar-2026-12-15"));
    for (key, expected) in [
        ("home", "2026-12-13"),
        ("end", "2026-12-19"),
        ("pagedown", "2027-01-19"),
        ("pageup", "2026-12-19"),
        ("shift-pageup", "2025-12-19"),
        ("shift-pagedown", "2026-12-19"),
    ] {
        desktop.press_key(key);
        desktop.redraw();
        assert_eq!(
            desktop.focused_name(),
            Some(format!("calendar-{expected}")),
            "{key}"
        );
        let state = state.lock().unwrap();
        assert_eq!(state.control.selected(), Some(start));
        assert_eq!(state.selections, [] as [CalendarDate; 0]);
    }
    assert!(desktop.focus_named("calendar-2026-12-31"));
    desktop.press_key("right");
    desktop.redraw();
    assert_eq!(
        desktop.focused_name().as_deref(),
        Some("calendar-2027-01-01")
    );
    desktop.press_key("enter");
    assert_eq!(
        state.lock().unwrap().selections,
        [CalendarDate::new(2027, 1, 1).unwrap()]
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
