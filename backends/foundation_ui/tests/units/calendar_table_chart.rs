//! Verify `Calendar`, `DatePicker`, `DataTableState`, `ChartCard`, and `ChartReplayState` APIs.

use core::num::{NonZeroU32, NonZeroUsize};

use foundation_ui::{
    components::{
        Button,
        charts::{ChartCard, ChartCardHeaderLayout, ChartReplayState},
        collections::{
            DataTableSelection, DataTableSortDirection, DataTableState, VirtualListViewport,
        },
        fields::{
            Calendar, CalendarDate, CalendarMonth, CalendarMonthSection, CalendarMonthStyle,
            CalendarNavigation, CalendarView, DatePicker, DatePickerDropdownLabels,
            DatePickerLabels, DatePickerPreset, DatePickerSize, DateRange, HourCycle, Time,
            TimeField, TimeFieldLabels,
        },
        visuals::{BarChart, BarValue},
    },
    shared::rows::VirtualListViewport as SharedViewport,
};
use foundation_ui_traits::{Html, HtmlText};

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

fn find_by_tag<'a>(node: &'a Html, tag: &str) -> Option<&'a Html> {
    if node.tag.as_ref().and_then(|name| name.name()) == Some(tag) {
        return Some(node);
    }
    node.children
        .iter()
        .find_map(|child| find_by_tag(child, tag))
}

fn text_content(node: &Html) -> Option<&str> {
    node.children.iter().find_map(|child| child.text.as_deref())
}

fn date(year: u16, month: u8, day: u8) -> CalendarDate {
    CalendarDate::new(year, month, day).expect("Valid test date")
}

fn weekdays() -> [HtmlText; 7] {
    ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"].map(Into::into)
}

#[test]
fn calendar_navigation_pages_months_and_pickers() {
    let today = date(2028, 3, 8);
    let mut nav = CalendarNavigation::new(today)
        .with_visible_months(NonZeroUsize::new(3).expect("Nonzero month count"))
        .with_picker_enabled(true);

    assert_eq!(nav.first(), CalendarMonth::new(2028, 3).unwrap());
    assert_eq!(nav.view(), CalendarView::Days);
    assert_eq!(
        nav.visible_months(),
        vec![
            CalendarMonth::new(2028, 3).unwrap(),
            CalendarMonth::new(2028, 4).unwrap(),
            CalendarMonth::new(2028, 5).unwrap(),
        ]
    );
    assert!(nav.can_step(true));
    assert!(nav.step(true));
    assert_eq!(nav.first().month(), 4);
    assert!(nav.step(false));
    assert_eq!(nav.first().month(), 3);

    assert!(nav.toggle_picker(CalendarView::Months));
    assert_eq!(nav.view(), CalendarView::Months);
    assert!(!nav.can_step(true));

    let picker = nav
        .render_picker(
            "cal-picker",
            "Choose a month".into(),
            |_, value, selected| {
                Button::new(format!("pick-{value}"), value.to_string(), "host:cal")
                    .with_selected(selected)
                    .render(true)
            },
        )
        .expect("Month picker renders");
    assert_eq!(attr(&picker, "id"), Some("cal-picker"));
    assert_eq!(
        attr(find_by_id(&picker, "pick-3").unwrap(), "checked"),
        Some("true")
    );

    assert_eq!(nav.choose("month-11"), Some(CalendarView::Months));
    assert_eq!(nav.view(), CalendarView::Days);
    assert_eq!(nav.first().month(), 11);

    assert!(nav.toggle_picker(CalendarView::Years));
    assert_eq!(nav.view(), CalendarView::Years);
    assert_eq!(nav.first_year(), 2018);
    assert_eq!(nav.last_year(), 2037);
    assert!(nav.step(true));
    assert_eq!(nav.first_year(), 2038);
    assert_eq!(nav.choose("year-2040"), Some(CalendarView::Years));
    assert_eq!(nav.first().year(), 2040);

    let locked = CalendarNavigation::new(today).with_picker_enabled(false);
    let mut locked_copy = locked;
    assert!(!locked_copy.toggle_picker(CalendarView::Months));
    assert!(!locked_copy.toggle_picker(CalendarView::Days));
}

#[test]
fn calendar_render_month_grid_supports_preview_slice_and_detail_selection() {
    let march = CalendarMonth::new(2028, 3).unwrap();
    let mut cal = Calendar::new("calendar-travel", "Travel days", "host:cal")
        .with_bounds(DateRange::new(date(2028, 3, 1), date(2028, 3, 31)))
        .with_disabled([date(2028, 3, 2)]);
    assert!(cal.select(date(2028, 3, 3)));

    let section = CalendarMonthSection::new(march, "March 2028").with_day_range(1, Some(4));
    let preview = cal.render_month_grid(&weekdays(), &[section], &CalendarMonthStyle::preview());
    assert_eq!(
        attr(&preview, "class"),
        Some("calendar-preview-layout calendar-days")
    );
    let month_box = find_by_id(&preview, "calendar-travel-march").expect("Month stack exists");
    assert_eq!(attr(month_box, "class"), Some("calendar-preview-month"));

    let blocked = find_by_id(&preview, "calendar-travel-2028-03-02").expect("Day 2 exists");
    assert_eq!(attr(blocked, "enabled"), Some("false"));
    assert_eq!(attr(blocked, "a11y_label"), Some("March 2028, day 2"));
    let selected = find_by_id(&preview, "calendar-travel-2028-03-03").expect("Day 3 exists");
    assert_eq!(attr(selected, "checked"), Some("true"));
    assert_eq!(
        attr(selected, "class"),
        Some("calendar-day-cell calendar-day calendar-day-selected")
    );
    assert_eq!(text_content(selected), Some("3"));
    assert!(find_by_id(&preview, "calendar-travel-2028-03-05").is_none());

    let custom_section = CalendarMonthSection::new(march, "Mars 2028").with_day_range(1, Some(2));
    let localized = cal.render_month_grid_with(
        &weekdays(),
        &[custom_section],
        &CalendarMonthStyle::compact(),
        |month, day| format!("{month}, jour {day}").into(),
    );
    assert_eq!(
        attr(
            find_by_id(&localized, "calendar-travel-2028-03-01").unwrap(),
            "a11y_label"
        ),
        Some("Mars 2028, jour 1")
    );
}

fn dropdown_labels() -> DatePickerDropdownLabels {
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
        year_first: false,
        rtl: false,
    }
}

#[test]
fn date_picker_presets_clear_and_anchored_popover_render() {
    assert_eq!(
        DatePickerSize::from_key("large"),
        Some(DatePickerSize::Large)
    );
    assert_eq!(DatePickerSize::from_key("huge"), None);

    let mut picker = DatePicker::range("range-field", "Choose a range", "host:date")
        .with_size(DatePickerSize::Large)
        .with_number_of_months(2)
        .with_placeholder("Range mode picker")
        .with_presets([
            DatePickerPreset::last_days(7, "Last 7 Days"),
            DatePickerPreset::last_days(90, "Last 90 Days"),
        ])
        .with_clearable(true);

    let anchor = date(2028, 3, 8);
    assert!(picker.apply_preset("last-90", anchor));
    assert_eq!(
        picker.committed(),
        Some(DateRange::new(date(2027, 12, 9), date(2028, 3, 8)))
    );
    assert_eq!(
        picker.formatted_value().as_deref(),
        Some("2027/12/09 - 2028/03/08")
    );
    assert!(!picker.apply_preset("last-missing", anchor));

    let closed = picker.render_dropdown(&dropdown_labels(), anchor);
    let opener = find_by_id(&closed, "range-field-open").expect("Opener exists");
    assert!(attr(opener, "class").is_some_and(|c| c.contains("kit-dp-trigger")));
    assert!(attr(opener, "class").is_some_and(|c| c.contains("kit-dp-large")));
    assert!(find_by_id(&closed, "range-field-clear").is_some());
    assert!(find_by_id(&closed, "range-field-popup").is_none());

    assert!(picker.clear());
    assert_eq!(picker.committed(), None);
    assert_eq!(picker.draft(), "");

    assert!(picker.toggle(anchor));
    let popup_view = picker.render_dropdown(&dropdown_labels(), anchor);
    assert!(find_by_tag(&popup_view, "Modal").is_none());
    let popup = find_by_id(&popup_view, "range-field-popup").expect("Anchored popover exists");
    assert!(attr(popup, "class").is_some_and(|c| c.contains("popup-dropdown")));
    assert!(attr(popup, "class").is_some_and(|c| c.contains("popup-anchor-range-field-open")));
    assert!(find_by_id(&popup_view, "range-field-last-7").is_some());
    assert!(find_by_id(&popup_view, "range-field-last-90").is_some());
    assert!(find_by_id(&popup_view, "range-field-calendar-2028-03-08").is_some());
    assert!(find_by_id(&popup_view, "range-field-calendar-2028-04-01").is_some());

    let mut time = TimeField::new(
        "dt-time",
        "Date and time",
        Time::new(9, 0, 0).unwrap(),
        "host:date",
    );
    time.set_hour_cycle(HourCycle::Twelve);
    let mut dt_picker = DatePicker::date("dt", "Date and time", "host:date")
        .with_appearance(false)
        .with_time_field(time);
    assert!(dt_picker.toggle(anchor));
    let (accepted, changed) = dt_picker.select_in_dropdown(anchor);
    assert!(accepted && changed);
    assert!(dt_picker.is_open());
    let dt_view = dt_picker.render_dropdown(&dropdown_labels(), anchor);
    let dt_opener = find_by_id(&dt_view, "dt-open").expect("Plain opener exists");
    assert!(attr(dt_opener, "class").is_some_and(|c| c.contains("kit-dp-trigger-plain")));
    assert!(find_by_id(&dt_view, "dt-time-row").is_some());
    assert_eq!(
        dt_picker.formatted_value().as_deref(),
        Some("2028/03/08 09:00 AM")
    );

    let mut legacy = DatePicker::range("legacy", "Legacy", "host:date");
    assert!(legacy.open());
    let legacy_rendered = legacy.render_picker(
        DatePickerLabels {
            open: "Open".into(),
            confirm: "Confirm".into(),
            cancel: "Cancel".into(),
        },
        [(anchor, "8")],
    );
    assert!(find_by_tag(&legacy_rendered, "Modal").is_none());
    assert!(find_by_id(&legacy_rendered, "legacy-popup").is_some());
}

#[test]
fn data_table_state_handles_sorting_selection_columns_and_viewport() {
    let mut state = DataTableState::new()
        .with_first_column(1)
        .with_visible_column_count(4)
        .with_pinned_column(10)
        .with_flags(["sort", "fixed"]);

    assert!(state.has_flag("sort"));
    assert!(!state.toggle_flag("sort"));
    assert!(state.toggle_flag("sort"));
    assert!(state.toggle_menu("options"));
    assert_eq!(state.open_menu(), Some("options"));
    assert!(!state.toggle_menu("options"));
    assert_eq!(state.open_menu(), None);

    assert_eq!(state.toggle_sort(0), DataTableSortDirection::Ascending);
    assert!(!state.is_descending());
    assert_eq!(state.toggle_sort(0), DataTableSortDirection::Descending);
    assert!(state.is_descending());

    assert!(state.select_row(4));
    assert_eq!(state.selection(), DataTableSelection::Row(4));
    assert!(state.select_column(2));
    assert_eq!(state.selection(), DataTableSelection::Column(2));
    assert!(state.select_cell(3, 5));
    assert_eq!(state.selection(), DataTableSelection::Cell(3, 5));
    state.clamp_selection(2, 6);
    assert_eq!(state.selection(), DataTableSelection::None);

    let stepped = state.step_row(0, false, 5, true, |index| index + 1);
    assert_eq!(stepped, Some(5));
    assert_eq!(state.scroll_start(), 4);
    assert_eq!(state.selection(), DataTableSelection::Row(5));

    let viewport = VirtualListViewport::new(1, 5).expect("Valid viewport range");
    assert!(state.update_viewport(10, viewport));
    assert_eq!(state.scroll_start(), 1);
    assert_eq!(SharedViewport::new(1, 5), Some(viewport));

    state.swap_columns(1, 2, 12);
    state.set_column_width(2, NonZeroU32::new(112).unwrap());
    state.set_column_visible(3, false);
    let cols = state.visible_columns(12, |pos| pos, |_| NonZeroU32::new(80).unwrap());
    let sources: Vec<(usize, u32)> = cols.iter().map(|c| (c.source, c.width.get())).collect();
    assert_eq!(sources, vec![(2, 112), (1, 80), (4, 80), (10, 80)]);

    assert!(state.page_columns(4, 1, 12));
    assert_eq!(state.first_column(), 5);
    assert!(state.page_columns(-4, 1, 12));
    assert_eq!(state.first_column(), 1);
}

#[test]
fn chart_card_and_replay_state_wrap_and_animate_drawings() {
    let mut bar = BarChart::new("chart-bar", "chart-bar-summary", "Monthly Revenue").render(&[
        BarValue::new("chart-bar-jan", "Jan", 10),
        BarValue::new("chart-bar-feb", "Feb", 20),
    ]);
    assert_eq!(ChartCard::summary_title(&bar), Some("Monthly Revenue"));
    let plot = ChartCard::extract_plot(&mut bar, "264").expect("DrawingSurface extracted");
    assert_eq!(attr(&plot, "height"), Some("264"));

    let mut card = ChartCard::new(
        "chart-bar-card",
        "chart-bar-heading",
        "Monthly Revenue",
        "chart-bar-period",
        "2025",
        "chart-bar-finding",
        "Trending up",
        "chart-bar-note",
        "Recognized this year",
    )
    .with_header_layout(ChartCardHeaderLayout::Plain)
    .with_body_classes("chart-body")
    .render(bar, plot);

    assert_eq!(attr(&card, "id"), Some("chart-bar-card"));
    assert_eq!(attr(&card, "class"), Some("chart-card"));
    assert_eq!(
        text_content(find_by_id(&card, "chart-bar-heading").unwrap()),
        Some("Monthly Revenue")
    );
    assert_eq!(
        attr(find_by_id(&card, "chart-bar").unwrap(), "class"),
        Some("chart-body")
    );

    let mut replay = ChartReplayState::new();
    assert_eq!(replay.generation(), 0);
    assert_eq!(replay.replay(), 1);
    replay.animate(&mut card);

    let drawing = find_by_id(&card, "chart-bar-plot").expect("Plot remains inside card");
    let drawing_classes = attr(drawing, "class").expect("Replay classes applied");
    assert!(drawing_classes.contains("draw-bottom"));
    assert!(drawing_classes.contains("draw-cycle-1"));
    assert!(drawing_classes.contains("revenue-bars"));

    let toolbar = ChartReplayState::render_toolbar(
        Button::new("chart-replay", "Replay", "host:chart"),
        "chart-replay-icon",
        "/explorer-media/rotate-cw.svg",
        "chart-replay-label",
        "Replay".into(),
    );
    assert_eq!(attr(&toolbar, "id"), Some("chart-toolbar"));
    assert!(find_by_id(&toolbar, "chart-replay-icon").is_some());
    assert_eq!(
        text_content(find_by_id(&toolbar, "chart-replay-label").unwrap()),
        Some("Replay")
    );

    replay.reset();
    assert_eq!(replay.generation(), 0);
}
