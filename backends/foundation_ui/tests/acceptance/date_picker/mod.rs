//! Verify `DatePicker` variants, selection modes, time input, presets, disabled rules, clear, and navigation.

use foundation_ui::components::{
    fields::{
        CalendarDate, CalendarMonth, CalendarMonthSection, CalendarMonthStyle, CalendarView,
        DatePicker, DatePickerDropdownLabels, DatePickerLabels, DatePickerPreset, DatePickerSize,
        DateRange, HourCycle, Time, TimeField, TimeFieldLabels, TimeFieldSize,
    },
    pickers::{DropdownMode, PickerPresentation},
};
use foundation_ui_traits::Html;

fn attr<'a>(node: &'a Html, key: &str) -> Option<&'a str> {
    node.attributes
        .iter()
        .find(|(name, _)| name.name() == Some(key))
        .map(|(_, value)| value.as_ref())
}

fn find_by_id<'a>(node: &'a Html, id: &str) -> Option<&'a Html> {
    if attr(node, "id") == Some(id) {
        return Some(node);
    }
    node.children.iter().find_map(|child| find_by_id(child, id))
}

fn has_class(node: &Html, expected: &str) -> bool {
    node.attributes
        .iter()
        .filter(|(name, _)| name.name() == Some("class"))
        .any(|(_, classes)| classes.split_whitespace().any(|c| c == expected))
}

fn text_content(node: &Html) -> Option<&str> {
    node.children
        .iter()
        .find_map(|child| child.text.as_deref())
        .or(node.text.as_deref())
}

fn dropdown_labels(year_first: bool, rtl: bool) -> DatePickerDropdownLabels {
    DatePickerDropdownLabels {
        weekdays: ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"].map(Into::into),
        months: [
            "January",
            "February",
            "March",
            "April",
            "May",
            "June",
            "July",
            "August",
            "September",
            "October",
            "November",
            "December",
        ]
        .map(Into::into),
        previous: "Previous month".into(),
        next: "Next month".into(),
        choose_month: "Choose a month".into(),
        choose_year: "Choose a year".into(),
        time_label: "Time".into(),
        time_fields: TimeFieldLabels {
            hour: "Hours".into(),
            minute: "Minutes".into(),
            second: "Seconds".into(),
        },
        clear: "Clear".into(),
        year_first,
        rtl,
    }
}

#[test]
fn date_picker_single_selection_render_and_cancel() {
    let today = CalendarDate::new(2026, 12, 16).unwrap();
    let labels = dropdown_labels(false, false);
    let mut picker = DatePicker::date("dp-single", "Date", "host:dp")
        .with_today(today)
        .with_placeholder("Choose a date");

    // Verify closed defaults and absent popup.
    assert!(!picker.is_open());
    assert!(!picker.is_range());
    assert_eq!(picker.committed(), None);
    assert_eq!(picker.formatted_value(), None);
    assert_eq!(picker.formatted_iso_value(), None);
    assert!(!picker.cancel());

    let closed = picker.render_dropdown(&labels, today);
    let opener = find_by_id(&closed, "dp-single-open").unwrap();
    assert_eq!(attr(opener, "expanded"), Some("false"));
    assert_eq!(attr(opener, "enabled"), Some("true"));
    assert!(find_by_id(&closed, "dp-single-popup").is_none());
    let value_node = find_by_id(&closed, "dp-single-value").unwrap();
    assert_eq!(text_content(value_node), Some("Choose a date"));
    assert!(has_class(value_node, "kit-dp-placeholder"));

    // Open dropdown and verify trigger state and calendar days.
    assert!(picker.toggle(today));
    assert!(picker.is_open());
    let opened = picker.render_dropdown(&labels, today);
    let opener_open = find_by_id(&opened, "dp-single-open").unwrap();
    assert_eq!(attr(opener_open, "expanded"), Some("true"));
    assert!(has_class(opener_open, "kit-dp-trigger-open"));
    assert!(find_by_id(&opened, "dp-single-popup").is_some());
    assert!(find_by_id(&opened, "dp-single-cancel").is_some());
    assert!(find_by_id(&opened, "dp-single-calendar-2026-12-16").is_some());

    // Select a day in the dropdown; single-date mode commits and closes at once.
    let picked = CalendarDate::new(2026, 12, 17).unwrap();
    assert_eq!(picker.select_in_dropdown(picked), (true, true));
    assert!(!picker.is_open());
    assert_eq!(picker.committed(), Some(DateRange::new(picked, picked)));
    assert_eq!(picker.formatted_value().as_deref(), Some("2026/12/17"));
    assert_eq!(picker.formatted_iso_value().as_deref(), Some("2026-12-17"));

    let after_select = picker.render_dropdown(&labels, today);
    let opener_after = find_by_id(&after_select, "dp-single-open").unwrap();
    assert!(has_class(opener_after, "focus-on-update"));
    assert_eq!(
        text_content(find_by_id(&after_select, "dp-single-value").unwrap()),
        Some("2026/12/17")
    );

    // Cancel after reopening preserves the committed date.
    assert!(picker.toggle(today));
    assert!(picker.cancel());
    assert!(!picker.is_open());
    assert_eq!(picker.formatted_value().as_deref(), Some("2026/12/17"));

    // Programmatic set_date updates the committed value while keeping the popup closed.
    let reset_day = CalendarDate::new(2026, 12, 20).unwrap();
    picker.set_date(reset_day);
    assert!(!picker.is_open());
    assert_eq!(picker.formatted_value().as_deref(), Some("2026/12/20"));
}

#[test]
fn date_picker_range_mode_two_months_and_partial_selection() {
    let today = CalendarDate::new(2026, 12, 16).unwrap();
    let labels = dropdown_labels(false, false);
    let mut picker = DatePicker::range("dp-range", "Date range", "host:dp")
        .with_today(today)
        .with_number_of_months(2)
        .with_placeholder("Range mode picker");

    assert!(picker.is_range());
    assert!(picker.toggle(today));

    // Two-month calendar renders two grids and omits month/year selector buttons.
    let opened = picker.render_dropdown(&labels, today);
    let calendar = find_by_id(&opened, "dp-range-calendar").unwrap();
    assert!(has_class(calendar, "kit-dp-cal-2"));
    assert!(find_by_id(&opened, "dp-range-december").is_some());
    assert!(find_by_id(&opened, "dp-range-january").is_some());
    assert!(find_by_id(&opened, "dp-range-month").is_none());
    assert!(find_by_id(&opened, "dp-range-year").is_none());

    // First click selects start date and keeps popup open.
    let first = CalendarDate::new(2026, 12, 14).unwrap();
    assert_eq!(picker.select_in_dropdown(first), (true, false));
    assert!(picker.is_open());
    assert_eq!(picker.committed(), None);

    // Second click (earlier date) orders endpoints chronologically and commits.
    let second = CalendarDate::new(2026, 12, 10).unwrap();
    assert_eq!(picker.select_in_dropdown(second), (true, true));
    assert!(!picker.is_open());
    assert_eq!(picker.committed(), Some(DateRange::new(second, first)));
    assert_eq!(
        picker.formatted_value().as_deref(),
        Some("2026/12/10 - 2026/12/14")
    );
    assert_eq!(
        picker.formatted_iso_value().as_deref(),
        Some("2026-12-10 - 2026-12-14")
    );

    // Canceling after a partial range click restores the prior committed range.
    assert!(picker.toggle(today));
    let partial = CalendarDate::new(2026, 12, 1).unwrap();
    assert_eq!(picker.select_in_dropdown(partial), (true, false));
    assert!(picker.cancel());
    assert!(!picker.is_open());
    assert_eq!(picker.committed(), Some(DateRange::new(second, first)));

    // Programmatic set_range updates range directly.
    let start = CalendarDate::new(2026, 12, 16).unwrap();
    let end = CalendarDate::new(2026, 12, 20).unwrap();
    picker.set_range(start, end);
    assert_eq!(
        picker.formatted_value().as_deref(),
        Some("2026/12/16 - 2026/12/20")
    );
}

#[test]
fn date_picker_datetime_mode_24h_seconds_and_12h() {
    let today = CalendarDate::new(2026, 12, 16).unwrap();
    let labels = dropdown_labels(false, false);

    // 24-hour minute precision keeps popup open when changing days.
    let minute_time = TimeField::new(
        "dp-min-time",
        "Date and time",
        Time::new(11, 10, 0).unwrap(),
        "host:dp",
    )
    .with_auto_advance(true);
    let mut minute_picker = DatePicker::date("dp-min", "Date", "host:dp")
        .with_today(today)
        .with_time_field(minute_time);
    minute_picker.set_date(today);
    assert!(minute_picker.toggle(today));

    let opened = minute_picker.render_dropdown(&labels, today);
    assert!(find_by_id(&opened, "dp-min-time-row").is_some());
    assert!(find_by_id(&opened, "dp-min-time-hour").is_some());
    assert!(find_by_id(&opened, "dp-min-time-minute").is_some());
    assert!(find_by_id(&opened, "dp-min-time-second").is_none());

    let next_day = CalendarDate::new(2026, 12, 17).unwrap();
    assert_eq!(minute_picker.select_in_dropdown(next_day), (true, true));
    assert!(minute_picker.is_open());

    let time_mut = minute_picker.time_field_mut().unwrap();
    assert!(time_mut.step_from_action("minute:up"));
    assert!(time_mut.set_segment_from_action("hour:14"));
    assert_eq!(
        minute_picker.formatted_value().as_deref(),
        Some("2026/12/17 14:11")
    );
    assert_eq!(
        minute_picker.formatted_iso_value().as_deref(),
        Some("2026-12-17 14:11:00")
    );

    // Clicking the already selected day closes the datetime popover.
    assert_eq!(minute_picker.select_in_dropdown(next_day), (true, false));
    assert!(!minute_picker.is_open());

    // Seconds precision renders the second segment.
    let mut sec_time = TimeField::new(
        "dp-sec-time",
        "With seconds",
        Time::new(9, 0, 0).unwrap(),
        "host:dp",
    );
    sec_time.set_seconds(true);
    let mut sec_picker = DatePicker::date("dp-sec", "Date", "host:dp")
        .with_today(today)
        .with_time_field(sec_time);
    assert!(sec_picker.toggle(today));
    let sec_html = sec_picker.render_dropdown(&labels, today);
    assert!(find_by_id(&sec_html, "dp-sec-time-second").is_some());
    assert_eq!(sec_picker.select_in_dropdown(next_day), (true, true));
    assert!(sec_picker
        .time_field_mut()
        .unwrap()
        .step_from_action("second:up"));
    assert_eq!(
        sec_picker.formatted_value().as_deref(),
        Some("2026/12/17 09:00:01")
    );

    // Twelve-hour cycle renders period segment and keeps ISO value in 24-hour time.
    let mut twelve_time = TimeField::new(
        "dp-12-time",
        "12-hour",
        Time::new(9, 0, 0).unwrap(),
        "host:dp",
    );
    twelve_time.set_hour_cycle(HourCycle::Twelve);
    let mut twelve_picker = DatePicker::date("dp-12", "Date", "host:dp")
        .with_today(today)
        .with_time_field(twelve_time);
    assert!(twelve_picker.toggle(today));
    let twelve_html = twelve_picker.render_dropdown(&labels, today);
    assert_eq!(
        text_content(find_by_id(&twelve_html, "dp-12-time-period").unwrap()),
        Some("AM")
    );
    assert_eq!(twelve_picker.select_in_dropdown(next_day), (true, true));
    for _ in 0..3 {
        assert!(twelve_picker
            .time_field_mut()
            .unwrap()
            .step_from_action("hour:up"));
    }
    assert_eq!(
        twelve_picker.formatted_value().as_deref(),
        Some("2026/12/17 12:00 PM")
    );
    assert_eq!(
        twelve_picker.formatted_iso_value().as_deref(),
        Some("2026-12-17 12:00:00")
    );
    assert_eq!(
        twelve_picker.time_field().map(|f| f.value().hour()),
        Some(12)
    );

    // Range mode ignores any attached TimeField in the popup and ISO output.
    let range_with_time =
        DatePicker::range("dp-rt", "Range", "host:dp").with_time_field(TimeField::new(
            "dp-rt-time",
            "Time",
            Time::new(8, 30, 0).unwrap(),
            "host:dp",
        ));
    let mut range_with_time = range_with_time;
    range_with_time.set_range(today, next_day);
    assert!(range_with_time.toggle(today));
    let range_html = range_with_time.render_dropdown(&labels, today);
    assert!(find_by_id(&range_html, "dp-rt-time-row").is_none());
    assert_eq!(
        range_with_time.formatted_iso_value().as_deref(),
        Some("2026-12-16 - 2026-12-17")
    );
}

#[test]
fn date_picker_presets_single_and_range_bounds() {
    let today = CalendarDate::new(2026, 12, 16).unwrap();
    let labels = dropdown_labels(false, false);

    let mut single = DatePicker::date("dp-preset-single", "Date", "host:dp")
        .with_today(today)
        .with_presets([
            DatePickerPreset::last_days(1, "Yesterday"),
            DatePickerPreset::new("last-7", "Last Week", 7),
        ]);
    assert_eq!(single.presets().len(), 2);
    assert!(single.toggle(today));
    let opened = single.render_dropdown(&labels, today);
    assert!(find_by_id(&opened, "dp-preset-single-presets").is_some());
    assert!(find_by_id(&opened, "dp-preset-single-last-1").is_some());
    assert!(find_by_id(&opened, "dp-preset-single-last-7").is_some());

    assert!(single.apply_preset("last-1", today));
    assert!(!single.is_open());
    assert_eq!(single.formatted_value().as_deref(), Some("2026/12/15"));
    assert!(!single.apply_preset("unknown", today));

    // Legacy action row includes preset and clear buttons.
    let actions_html = single.with_clearable(true).render_actions("Clear");
    assert!(find_by_id(&actions_html, "dp-preset-single-last-1").is_some());
    assert!(find_by_id(&actions_html, "dp-preset-single-clear").is_some());

    // Bounded range picker rejects presets that cross outside bounds.
    let min_bound = CalendarDate::new(2026, 12, 10).unwrap();
    let mut bounded_range = DatePicker::range("dp-preset-range", "Range", "host:dp")
        .with_bounds(DateRange::new(min_bound, today))
        .with_presets([
            DatePickerPreset::last_days(3, "Last 3 Days"),
            DatePickerPreset::last_days(14, "Last 14 Days"),
        ]);
    assert!(!bounded_range.apply_preset("last-14", today));
    assert_eq!(bounded_range.committed(), None);

    assert!(bounded_range.apply_preset("last-3", today));
    assert_eq!(
        bounded_range.formatted_value().as_deref(),
        Some("2026/12/13 - 2026/12/16")
    );
}

#[test]
fn date_picker_disabled_dates_bounds_weekdays_custom_and_disabled_state() {
    let today = CalendarDate::new(2026, 12, 16).unwrap();
    let labels = dropdown_labels(false, false);

    // Weekdays [0, 6] block Sunday (13) and Saturday (19).
    let mut weekday_picker = DatePicker::date("dp-wk", "Date", "host:dp")
        .with_today(today)
        .with_disabled_weekdays([0, 6]);
    assert!(weekday_picker.toggle(today));
    let wk_html = weekday_picker.render_dropdown(&labels, today);
    let saturday_btn = find_by_id(&wk_html, "dp-wk-calendar-2026-12-19").unwrap();
    assert_eq!(attr(saturday_btn, "enabled"), Some("false"));
    assert!(has_class(saturday_btn, "calendar-disabled"));
    assert_eq!(
        weekday_picker.select_in_dropdown(CalendarDate::new(2026, 12, 19).unwrap()),
        (false, false)
    );
    assert_eq!(
        weekday_picker.select_in_dropdown(CalendarDate::new(2026, 12, 17).unwrap()),
        (true, true)
    );

    // Interval bounds block dates outside [today, today + 5].
    let end = CalendarDate::new(2026, 12, 21).unwrap();
    let mut interval_picker = DatePicker::date("dp-int", "Date", "host:dp")
        .with_today(today)
        .with_bounds(DateRange::new(today, end));
    assert!(interval_picker.toggle(today));
    assert_eq!(
        interval_picker.select_in_dropdown(CalendarDate::new(2026, 12, 15).unwrap()),
        (false, false)
    );
    assert_eq!(
        interval_picker.select_in_dropdown(CalendarDate::new(2026, 12, 20).unwrap()),
        (true, true)
    );

    // Explicit disabled dates block matching days.
    let mut excluded_picker = DatePicker::date("dp-exc", "Date", "host:dp")
        .with_today(today)
        .with_disabled([today, CalendarDate::new(2026, 12, 17).unwrap()]);
    assert!(excluded_picker.toggle(today));
    assert_eq!(excluded_picker.select_in_dropdown(today), (false, false));
    assert_eq!(
        excluded_picker.select_in_dropdown(CalendarDate::new(2026, 12, 14).unwrap()),
        (true, true)
    );

    // Custom disabled predicate blocks days 1..=5.
    let mut custom_picker = DatePicker::date("dp-cust", "Date", "host:dp")
        .with_today(today)
        .with_disabled_fn(|day| day.day() <= 5);
    assert!(custom_picker.toggle(today));
    assert_eq!(
        custom_picker.select_in_dropdown(CalendarDate::new(2026, 12, 5).unwrap()),
        (false, false)
    );
    assert_eq!(
        custom_picker.select_in_dropdown(CalendarDate::new(2026, 12, 6).unwrap()),
        (true, true)
    );

    // Disabled trigger state blocks opening and omits trigger icons.
    let mut disabled_picker = DatePicker::date("dp-off", "Date", "host:dp")
        .with_today(today)
        .with_disabled_state(true);
    assert!(!disabled_picker.toggle(today));
    assert!(!disabled_picker.open());
    let off_html = disabled_picker.render_dropdown(&labels, today);
    let off_btn = find_by_id(&off_html, "dp-off-open").unwrap();
    assert_eq!(attr(off_btn, "enabled"), Some("false"));
    assert!(has_class(off_btn, "kit-dp-trigger-disabled"));
    assert!(find_by_id(&off_html, "dp-off-icon").is_none());
    assert!(find_by_id(&off_html, "dp-off-popup").is_none());
}

#[test]
fn date_picker_clear_and_reset() {
    let today = CalendarDate::new(2026, 12, 16).unwrap();
    let labels = dropdown_labels(false, false);

    let mut clearable = DatePicker::date("dp-clr", "Date", "host:dp")
        .with_today(today)
        .with_placeholder("Choose a date")
        .with_clearable(true);
    assert!(clearable.is_clearable());
    assert!(!clearable.clear());

    // Without a selection, trigger displays the calendar icon instead of clear.
    let empty_html = clearable.render_dropdown(&labels, today);
    assert!(find_by_id(&empty_html, "dp-clr-icon").is_some());
    assert!(find_by_id(&empty_html, "dp-clr-clear").is_none());

    // With a selection, trigger displays the clear button.
    clearable.set_date(today);
    assert!(clearable.toggle(today));
    let filled_html = clearable.render_dropdown(&labels, today);
    assert!(find_by_id(&filled_html, "dp-clr-clear").is_some());
    assert!(find_by_id(&filled_html, "dp-clr-icon").is_none());

    // Clearing removes selection, closes popup, and restores placeholder.
    assert!(clearable.clear());
    assert!(!clearable.is_open());
    assert_eq!(clearable.committed(), None);
    assert_eq!(clearable.draft(), "");
    assert_eq!(clearable.formatted_value(), None);
    assert_eq!(clearable.formatted_iso_value(), None);

    let cleared_html = clearable.render_dropdown(&labels, today);
    assert_eq!(
        text_content(find_by_id(&cleared_html, "dp-clr-value").unwrap()),
        Some("Choose a date")
    );
    assert!(find_by_id(&cleared_html, "dp-clr-clear").is_none());

    // Non-clearable picker never exposes a clear button.
    let mut fixed = DatePicker::date("dp-fixed", "Date", "host:dp").with_clearable(false);
    assert!(!fixed.is_clearable());
    fixed.set_date(today);
    let fixed_html = fixed.render_dropdown(&labels, today);
    assert!(find_by_id(&fixed_html, "dp-fixed-clear").is_none());
    assert!(find_by_id(&fixed_html, "dp-fixed-icon").is_some());
}

#[test]
fn date_picker_month_and_year_navigation() {
    let today = CalendarDate::new(2026, 12, 16).unwrap();
    let labels = dropdown_labels(false, false);

    let mut picker = DatePicker::date("dp-nav", "Birthday", "host:dp")
        .with_today(today)
        .with_year_bounds(1927, 2026);

    // Navigation commands fail when closed.
    assert!(!picker.navigate(DatePicker::PREV, today));
    assert!(picker.toggle(today));

    // Step backward to November 2026 and forward back to December 2026.
    assert!(picker.navigate(DatePicker::PREV, today));
    assert_eq!(
        picker.navigation(today).first(),
        CalendarMonth::new(2026, 11).unwrap()
    );
    assert!(picker.navigate(DatePicker::NEXT, today));
    assert_eq!(
        picker.navigation(today).first(),
        CalendarMonth::new(2026, 12).unwrap()
    );

    // Switch to month picker view and select March.
    assert!(picker.navigate(DatePicker::MONTH_VIEW, today));
    assert_eq!(picker.navigation(today).view(), CalendarView::Months);
    let month_view_html = picker.render_dropdown(&labels, today);
    assert!(find_by_id(&month_view_html, "dp-nav-pick-month-3").is_some());
    assert!(picker.navigate("pick-month-3", today));
    assert_eq!(picker.navigation(today).view(), CalendarView::Days);
    assert_eq!(
        picker.navigation(today).first(),
        CalendarMonth::new(2026, 3).unwrap()
    );

    // Switch to year picker view, enforce bounds, page backward, and choose 2000.
    assert!(picker.navigate(DatePicker::YEAR_VIEW, today));
    assert_eq!(picker.navigation(today).view(), CalendarView::Years);
    let year_view_html = picker.render_dropdown(&labels, today);
    assert!(find_by_id(&year_view_html, "dp-nav-calendar-picker").is_some());
    assert!(!picker.navigate("pick-year-2027", today));
    assert!(picker.navigate(DatePicker::PREV, today));
    assert!(picker.navigate("pick-year-2000", today));
    assert_eq!(picker.navigation(today).view(), CalendarView::Days);
    assert_eq!(
        picker.navigation(today).first(),
        CalendarMonth::new(2000, 3).unwrap()
    );

    // Verify year-first and right-to-left (RTL) localization options.
    let localized = dropdown_labels(true, true);
    let loc_html = picker.render_dropdown(&localized, today);
    let prev_icon = find_by_id(&loc_html, "dp-nav-prev-icon").unwrap();
    let next_icon = find_by_id(&loc_html, "dp-nav-next-icon").unwrap();
    assert_eq!(
        attr(prev_icon, "source"),
        Some("/explorer-media/chevron-right.svg")
    );
    assert_eq!(
        attr(next_icon, "source"),
        Some("/explorer-media/chevron-left.svg")
    );
}

#[test]
fn date_picker_sizes_formats_appearance_presentation_and_explicit_confirm() {
    let today = CalendarDate::new(2026, 12, 16).unwrap();
    let labels = dropdown_labels(false, false);

    // Verify every DatePickerSize key, label, class, and TimeFieldSize mapping.
    assert_eq!(DatePickerSize::ALL.len(), 4);
    assert_eq!(
        DatePickerSize::from_key("xsmall"),
        Some(DatePickerSize::XSmall)
    );
    assert_eq!(
        DatePickerSize::from_key("small"),
        Some(DatePickerSize::Small)
    );
    assert_eq!(
        DatePickerSize::from_key("medium"),
        Some(DatePickerSize::Medium)
    );
    assert_eq!(
        DatePickerSize::from_key("large"),
        Some(DatePickerSize::Large)
    );
    assert_eq!(DatePickerSize::from_key("unknown"), None);
    assert_eq!(DatePickerSize::XSmall.label(), "XSmall");
    assert_eq!(
        DatePickerSize::Small.time_field_size(),
        TimeFieldSize::Small
    );
    assert_eq!(DatePickerSize::Large.class(), "kit-dp-large");

    // Small size applies small calendar and small time row classes.
    let mut small_dt = DatePicker::date("dp-sm", "Date", "host:dp")
        .with_size(DatePickerSize::Small)
        .with_time_field(TimeField::new(
            "dp-sm-time",
            "Time",
            Time::new(9, 0, 0).unwrap(),
            "host:dp",
        ));
    assert!(small_dt.toggle(today));
    let small_html = small_dt.render_dropdown(&labels, today);
    assert!(has_class(
        find_by_id(&small_html, "dp-sm-open").unwrap(),
        "kit-dp-small"
    ));
    assert!(has_class(
        find_by_id(&small_html, "dp-sm-calendar").unwrap(),
        "kit-dp-cal-sm"
    ));
    assert!(has_class(
        find_by_id(&small_html, "dp-sm-time-row").unwrap(),
        "kit-dp-time-row-sm"
    ));

    // Plain appearance, custom date format, native presentation, and action state.
    let mut plain = DatePicker::date("dp-plain", "Plain", "host:dp")
        .with_appearance(false)
        .with_date_format("%Y-%m-%d")
        .with_opener_classes("custom-opener")
        .with_size(DatePickerSize::Large)
        .with_action_state()
        .with_mode(DropdownMode::Native);
    assert_eq!(plain.presentation(), PickerPresentation::Native);
    plain.set_date(today);
    assert_eq!(plain.formatted_value().as_deref(), Some("2026-12-16"));
    let plain_html = plain.render_dropdown(&labels, today);
    assert!(has_class(&plain_html, "native-picker"));
    let plain_opener = find_by_id(&plain_html, "dp-plain-open").unwrap();
    assert!(has_class(plain_opener, "kit-dp-trigger-plain"));
    assert!(has_class(plain_opener, "kit-dp-large"));
    assert!(has_class(plain_opener, "custom-opener"));

    // Explicit-confirm picker API: edit_date, confirm, render_picker, and render_picker_months.
    let mut explicit = DatePicker::date("dp-explicit", "Date", "host:dp")
        .with_today(today)
        .with_modal_classes("custom-modal")
        .with_modal_width("360");
    assert!(explicit.open());
    assert!(!explicit.edit_date("not-a-date"));
    assert!(!explicit.confirm());
    assert!(explicit.edit_date("2026-12-18"));
    assert_eq!(explicit.draft(), "2026-12-18");

    let picker_labels = DatePickerLabels {
        open: "Open".into(),
        confirm: "Apply".into(),
        cancel: "Cancel".into(),
    };
    let explicit_html = explicit.render_picker(picker_labels.clone(), [(today, "16")]);
    let popup = find_by_id(&explicit_html, "dp-explicit-popup").unwrap();
    assert!(has_class(popup, "custom-modal"));
    assert_eq!(attr(popup, "width"), Some("360"));
    assert!(find_by_id(&explicit_html, "dp-explicit-confirm").is_some());
    assert!(explicit.confirm());
    assert!(!explicit.is_open());
    assert_eq!(explicit.formatted_value().as_deref(), Some("2026/12/18"));

    // Render month-grid explicit picker and standalone days helper.
    assert!(explicit.open());
    assert!(explicit.render_days([(today, "16")]).is_some());
    let months_html = explicit.render_picker_months(
        picker_labels,
        &labels.weekdays,
        &[CalendarMonthSection::new(
            CalendarMonth::new(2026, 12).unwrap(),
            "December 2026",
        )],
        &CalendarMonthStyle::compact(),
    );
    assert!(find_by_id(&months_html, "dp-explicit-calendar").is_some());
}
