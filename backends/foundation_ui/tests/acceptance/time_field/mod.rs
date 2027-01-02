//! Verify `Time`, `HourCycle`, `TimeFieldSize`, and `TimeField` editing, stepping, and rendering.

use foundation_ui::components::fields::{
    HourCycle, Time, TimeField, TimeFieldLabels, TimeFieldSize, TimeSegment, TIME_ADVANCE_CLASS,
    TIME_FIELD_CLASS, TIME_PERIOD_SEGMENT_CLASS, TIME_SEGMENT_CLASS, TIME_TWELVE_HOUR_CLASS,
};
use foundation_ui_traits::Html;

fn attr<'a>(node: &'a Html, key: &str) -> Option<&'a str> {
    node.attributes
        .iter()
        .find(|(name, _)| name.name() == Some(key))
        .map(|(_, value)| value.as_ref())
}

fn has_class(node: &Html, expected: &str) -> bool {
    attr(node, "class").is_some_and(|classes| classes.split_whitespace().any(|c| c == expected))
}

fn find_by_id<'a>(node: &'a Html, id: &str) -> Option<&'a Html> {
    if attr(node, "id") == Some(id) {
        return Some(node);
    }
    for child in &node.children {
        if let Some(found) = find_by_id(child, id) {
            return Some(found);
        }
    }
    None
}

fn labels() -> TimeFieldLabels {
    TimeFieldLabels {
        hour: "Hours".into(),
        minute: "Minutes".into(),
        second: "Seconds".into(),
    }
}

#[test]
fn time_new_validates_bounds_and_accessors() {
    let midnight = Time::new(0, 0, 0).expect("midnight is valid");
    assert_eq!(midnight.hour(), 0);
    assert_eq!(midnight.minute(), 0);
    assert_eq!(midnight.second(), 0);

    let end_of_day = Time::new(23, 59, 59).expect("end of day is valid");
    assert_eq!(end_of_day.hour(), 23);
    assert_eq!(end_of_day.minute(), 59);
    assert_eq!(end_of_day.second(), 59);

    assert_eq!(Time::new(24, 0, 0), None);
    assert_eq!(Time::new(0, 60, 0), None);
    assert_eq!(Time::new(0, 0, 60), None);
}

#[test]
fn time_field_display_and_edit_across_cycles_and_seconds() {
    let initial = Time::new(9, 30, 5).expect("valid time");
    let mut field = TimeField::new("meeting", "Meeting time", initial, "edit_time");

    assert_eq!(field.display(), "09:30");
    assert!(field.edit("14:45"));
    assert_eq!(field.value(), Time::new(14, 45, 5).expect("updated time"));
    assert_eq!(field.display(), "14:45");

    assert!(!field.edit("25:00"));
    assert_eq!(field.value(), Time::new(14, 45, 5).expect("unchanged time"));
    let draft_html = field.render();
    assert_eq!(attr(&draft_html, "value"), Some("25:00"));

    field.set_seconds(true);
    assert_eq!(field.display(), "14:45:05");
    assert!(field.edit("08:15:42"));
    assert_eq!(field.value(), Time::new(8, 15, 42).expect("with seconds"));

    field.set_hour_cycle(HourCycle::Twelve);
    assert_eq!(field.display(), "08:15:42 AM");
    assert!(field.edit("12:00:00 AM"));
    assert_eq!(field.value(), Time::new(0, 0, 0).expect("midnight 12h"));
    assert!(field.edit("12:30:15 PM"));
    assert_eq!(field.value(), Time::new(12, 30, 15).expect("noon 12h"));
    assert!(!field.edit("00:30:15 AM"));
}

#[test]
fn time_field_step_and_action_handlers_wrap_and_respect_disabled() {
    let initial = Time::new(23, 59, 0).expect("valid time");
    let mut field = TimeField::new("alarm", "Alarm", initial, "edit_alarm");

    assert!(field.step(TimeSegment::Hour, 1));
    assert_eq!(field.value().hour(), 0);
    assert!(field.step(TimeSegment::Hour, -1));
    assert_eq!(field.value().hour(), 23);
    assert!(field.step(TimeSegment::Minute, 1));
    assert_eq!(field.value().minute(), 0);
    assert!(!field.step(TimeSegment::Second, 1));

    field.set_seconds(true);
    assert!(field.step_from_action("second:up"));
    assert_eq!(field.value().second(), 1);
    assert!(field.step_from_action("second:down"));
    assert_eq!(field.value().second(), 0);
    assert!(field.set_segment_from_action("second:45"));
    assert_eq!(field.value().second(), 45);
    assert!(!field.set_segment_from_action("second:60"));

    field.set_hour_cycle(HourCycle::Twelve);
    assert!(field.set_segment_from_action("hour:09"));
    assert_eq!(field.value().hour(), 21);
    assert!(field.set_segment_from_action("period:am"));
    assert_eq!(field.value().hour(), 9);
    assert!(field.step_from_action("period:up"));
    assert_eq!(field.value().hour(), 21);
    assert!(!field.set_segment_from_action("hour:13"));

    field.set_enabled(false);
    assert!(!field.is_enabled());
    assert!(!field.step(TimeSegment::Hour, 1));
    assert!(!field.step_from_action("minute:up"));
    assert!(!field.set_segment_from_action("minute:10"));
    assert!(!field.edit("01:00:00 AM"));
    assert_eq!(field.value(), Time::new(21, 0, 45).expect("locked time"));
}

#[test]
fn time_field_render_segmented_emits_sizes_states_segments_and_action_state() {
    let initial = Time::new(9, 30, 15).expect("valid time");
    for (size, expected_class) in [
        (TimeFieldSize::XSmall, "time-field-xs"),
        (TimeFieldSize::Small, "time-field-sm"),
        (TimeFieldSize::Medium, "time-field-md"),
        (TimeFieldSize::Large, "time-field-lg"),
    ] {
        let mut field = TimeField::new("tf", "Time", initial, "step_time")
            .with_size(size)
            .with_auto_advance(true)
            .with_invalid(true)
            .with_utility_classes("custom-tf")
            .with_action_state();
        field.set_seconds(true);
        field.set_hour_cycle(HourCycle::Twelve);

        assert!(field.is_invalid());
        let html = field.render_segmented(labels());
        assert_eq!(attr(&html, "id"), Some("tf"));
        assert_eq!(attr(&html, "axis"), Some("horizontal"));
        assert_eq!(attr(&html, "enabled"), Some("true"));
        assert!(has_class(&html, TIME_FIELD_CLASS));
        assert!(has_class(&html, expected_class));
        assert!(has_class(&html, TIME_ADVANCE_CLASS));
        assert!(has_class(&html, TIME_TWELVE_HOUR_CLASS));
        assert!(has_class(&html, "time-field-invalid"));
        assert!(has_class(&html, "custom-tf"));

        let hour = find_by_id(&html, "tf-hour").expect("hour segment");
        let minute = find_by_id(&html, "tf-minute").expect("minute segment");
        let second = find_by_id(&html, "tf-second").expect("second segment");
        let period = find_by_id(&html, "tf-period").expect("period segment");
        assert!(has_class(hour, TIME_SEGMENT_CLASS));
        assert!(has_class(minute, TIME_SEGMENT_CLASS));
        assert!(has_class(second, TIME_SEGMENT_CLASS));
        assert!(has_class(period, TIME_PERIOD_SEGMENT_CLASS));
        assert_eq!(hour.parts.len(), 1);
        assert_eq!(minute.parts.len(), 1);
        assert_eq!(second.parts.len(), 1);
        assert_eq!(period.parts.len(), 1);
    }

    let mut disabled = TimeField::new("tf-off", "Disabled", initial, "step_time");
    disabled.set_enabled(false);
    let disabled_html = disabled.render_segmented(labels());
    assert!(has_class(&disabled_html, "time-field-disabled"));
    assert_eq!(attr(&disabled_html, "enabled"), Some("false"));
    let off_hour = find_by_id(&disabled_html, "tf-off-hour").expect("disabled hour");
    assert_eq!(attr(off_hour, "enabled"), Some("false"));
    assert!(find_by_id(&disabled_html, "tf-off-second").is_none());
    assert!(find_by_id(&disabled_html, "tf-off-period").is_none());
}

#[test]
fn time_field_preserves_direction_neutral_element_inside_ltr_and_rtl_containers() {
    let initial = Time::new(9, 30, 0).expect("valid time");
    for dir in ["ltr", "rtl"] {
        let rendered =
            TimeField::new("dir-tf", "Clock", initial, "step_dir").render_segmented(labels());
        let mut container = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("container-{dir}").into()),
                ("dir".into(), dir.into()),
            ],
            false,
        );
        container.children.push(rendered);

        assert_eq!(attr(&container, "dir"), Some(dir));
        let field = find_by_id(&container, "dir-tf").expect("segmented time field");
        assert_eq!(attr(field, "dir"), None);
    }
}
