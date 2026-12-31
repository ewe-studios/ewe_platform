//! Verify `Calendar`, `CalendarDate`, `CalendarMonth`, and `CalendarNavigation` behavior.

use core::num::NonZeroUsize;
use foundation_ui::components::fields::{
    Calendar, CalendarDate, CalendarMonth, CalendarMonthSection, CalendarMonthStyle,
    CalendarNavigation, CalendarView, DateRange,
};
use foundation_ui_traits::{Html, Part};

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
    attr(node, "class").is_some_and(|classes| classes.split_whitespace().any(|c| c == expected))
}

fn text_content(node: &Html) -> Option<&str> {
    node.children
        .iter()
        .find_map(|child| child.text.as_deref())
        .or(node.text.as_deref())
}

fn date(value: &str) -> CalendarDate {
    value.parse().expect("Valid ISO calendar date")
}

#[test]
fn calendar_single_selection_bounds_today_and_focus_rendering() {
    let today = date("2026-12-16");
    let focus = date("2026-12-17");
    let bounds = DateRange::new(date("2026-12-05"), date("2026-12-25"));
    let mut calendar = Calendar::new("cal-single", "Single month", "host:select")
        .with_today(today)
        .with_focus_date(focus)
        .with_bounds(bounds)
        .with_action_state();

    assert_eq!(calendar.selected(), None);
    assert_eq!(calendar.selected_range(), None);

    // Out-of-bounds dates cannot be selected.
    assert!(!calendar.select(date("2026-12-04")));
    assert!(!calendar.select(date("2026-12-26")));
    assert_eq!(calendar.selected(), None);

    // Selecting a valid date succeeds, and repeating the same selection returns false.
    let picked = date("2026-12-15");
    assert!(calendar.select(picked));
    assert_eq!(calendar.selected(), Some(picked));
    assert!(!calendar.select(picked));

    let grid = calendar.render_month(date("2026-12-01"));
    assert_eq!(grid.children.len(), 5);
    assert!(grid.children.iter().all(|row| row.children.len() == 7));

    let picked_btn = find_by_id(&grid, "cal-single-2026-12-15").unwrap();
    assert_eq!(attr(picked_btn, "checked"), Some("true"));
    assert_eq!(attr(picked_btn, "enabled"), Some("true"));
    assert_eq!(attr(picked_btn, "ewe:on:tap"), Some("host:select"));
    assert_eq!(picked_btn.parts, [Part::state_marker(0)]);
    assert!(has_class(picked_btn, "calendar-selected"));
    assert!(has_class(picked_btn, "calendar-month-day"));
    assert_eq!(text_content(picked_btn), Some("15"));

    let today_btn = find_by_id(&grid, "cal-single-2026-12-16").unwrap();
    assert!(has_class(today_btn, "calendar-today"));
    assert!(!has_class(today_btn, "calendar-selected"));

    let focused_btn = find_by_id(&grid, "cal-single-2026-12-17").unwrap();
    assert!(has_class(focused_btn, "focus-on-update"));

    let blocked_btn = find_by_id(&grid, "cal-single-2026-12-04").unwrap();
    assert_eq!(attr(blocked_btn, "enabled"), Some("false"));
    assert_eq!(attr(blocked_btn, "ewe:on:tap"), None);
    assert!(blocked_btn.parts.is_empty());
    assert!(has_class(blocked_btn, "calendar-disabled"));

    // Verify flat render helper omits adjacent filler and renders supplied days in order.
    let flat = calendar.render([(date("2026-12-15"), "15"), (date("2026-12-04"), "4")]);
    assert!(has_class(&flat, "calendar-days"));
    assert_eq!(flat.children.len(), 2);
    assert_eq!(attr(&flat.children[0], "checked"), Some("true"));
    assert_eq!(attr(&flat.children[1], "enabled"), Some("false"));
}

#[test]
fn calendar_range_selection_ordering_in_range_and_disabled_exclusion() {
    let today = date("2026-12-16");
    let mut calendar = Calendar::new("cal-range", "Travel range", "host:range")
        .with_today(today)
        .with_range_selection()
        .with_disabled_weekdays([0, 6]);

    // First click sets pending start endpoint without completing range.
    let end = date("2026-12-18");
    assert!(calendar.select(end));
    assert_eq!(calendar.selected_range(), None);
    let first_grid = calendar.render_month(date("2026-12-01"));
    assert!(has_class(
        find_by_id(&first_grid, "cal-range-2026-12-18").unwrap(),
        "calendar-selected"
    ));

    // Selecting an earlier date orders endpoints chronologically into a range.
    let start = date("2026-12-10");
    assert!(calendar.select(start));
    assert_eq!(calendar.selected_range(), Some(DateRange::new(start, end)));

    let range_grid = calendar.render_month(date("2026-12-01"));
    assert!(has_class(
        find_by_id(&range_grid, "cal-range-2026-12-10").unwrap(),
        "calendar-selected"
    ));
    assert!(has_class(
        find_by_id(&range_grid, "cal-range-2026-12-18").unwrap(),
        "calendar-selected"
    ));
    assert!(has_class(
        find_by_id(&range_grid, "cal-range-2026-12-15").unwrap(),
        "calendar-in-range"
    ));
    // Disabled weekend days inside the span are not marked in-range or selected.
    let blocked_sat = find_by_id(&range_grid, "cal-range-2026-12-12").unwrap();
    assert!(has_class(blocked_sat, "calendar-disabled"));
    assert!(has_class(blocked_sat, "calendar-blocked-6"));
    assert!(!has_class(blocked_sat, "calendar-in-range"));
    assert!(!has_class(blocked_sat, "calendar-selected"));

    // Selecting a third enabled day starts a fresh pending range.
    let restart = date("2026-12-22");
    assert!(calendar.select(restart));
    assert_eq!(calendar.selected_range(), None);
    assert_eq!(calendar.selected(), Some(restart));
}

#[test]
fn calendar_disabled_predicates_and_weekdays() {
    let mut calendar = Calendar::new("cal-disabled", "Restricted", "host:select")
        .with_disabled([date("2026-12-10")])
        .with_disabled_weekdays([0, 3, 6])
        .with_disabled_fn(|day| day.day() < 5);

    assert!(!calendar.select(date("2026-12-04")));
    assert!(!calendar.select(date("2026-12-10")));
    assert!(!calendar.select(date("2026-12-16")));
    assert!(calendar.select(date("2026-12-15")));

    let grid = calendar.render_month(date("2026-12-01"));
    for blocked in ["2026-12-04", "2026-12-10", "2026-12-16", "2026-12-19"] {
        let cell = find_by_id(&grid, &format!("cal-disabled-{blocked}")).unwrap();
        assert_eq!(attr(cell, "enabled"), Some("false"), "{blocked}");
        assert!(has_class(cell, "calendar-disabled"), "{blocked}");
    }
    let available = find_by_id(&grid, "cal-disabled-2026-12-15").unwrap();
    assert_eq!(attr(available, "enabled"), Some("true"));
    assert!(has_class(available, "calendar-selected"));
}

#[test]
fn calendar_navigation_pickers_visible_months_and_year_bounds() {
    let today = date("2026-12-16");
    let mut nav = CalendarNavigation::new(today)
        .with_visible_months(NonZeroUsize::new(3).unwrap())
        .with_year_bounds(2020, 2027);

    assert_eq!(nav.view(), CalendarView::Days);
    assert_eq!(
        nav.visible_months(),
        vec![
            CalendarMonth::new(2026, 12).unwrap(),
            CalendarMonth::new(2027, 1).unwrap(),
            CalendarMonth::new(2027, 2).unwrap(),
        ]
    );
    assert!(nav.can_step(false));
    assert!(nav.can_step(true));

    // Stepping forward moves visible window by 1 month and stops before exceeding max year 2027.
    for _ in 0..10 {
        assert!(nav.step(true));
    }
    assert_eq!(nav.first(), CalendarMonth::new(2027, 10).unwrap());
    assert!(!nav.can_step(true));
    assert!(!nav.step(true));

    // Month picker renders 12 choices and updates first visible month on choose.
    assert!(nav.toggle_picker(CalendarView::Months));
    assert_eq!(nav.view(), CalendarView::Months);
    assert!(!nav.can_step(true));
    let months_picker = nav
        .render_picker(
            "cal-picker",
            "Choose a month".into(),
            |_, value, selected| {
                let mut node = Html::view_element(
                    "Button",
                    vec![
                        ("id".into(), format!("pick-month-{value}").into()),
                        ("checked".into(), selected.to_string().into()),
                    ],
                    false,
                );
                node.text = Some(value.to_string().into());
                node
            },
        )
        .unwrap();
    assert!(has_class(&months_picker, "kit-calendar-picker"));
    assert!(has_class(
        &months_picker.children[0],
        "calendar-picker-months"
    ));
    assert_eq!(months_picker.children[0].children.len(), 12);
    assert_eq!(
        attr(
            find_by_id(&months_picker, "pick-month-10").unwrap(),
            "checked"
        ),
        Some("true")
    );
    assert_eq!(nav.choose("month-3"), Some(CalendarView::Months));
    assert_eq!(nav.view(), CalendarView::Days);
    assert_eq!(nav.first(), CalendarMonth::new(2027, 3).unwrap());

    // Year picker respects configured bounds and updates year on choose.
    assert!(nav.toggle_picker(CalendarView::Years));
    assert_eq!(nav.view(), CalendarView::Years);
    assert_eq!(nav.year_range(), 2020..=2027);
    let years_picker = nav
        .render_picker(
            "cal-picker",
            "Choose a year".into(),
            |_, value, selected| {
                Html::view_element(
                    "Button",
                    vec![
                        ("id".into(), format!("pick-year-{value}").into()),
                        ("checked".into(), selected.to_string().into()),
                    ],
                    false,
                )
            },
        )
        .unwrap();
    assert!(has_class(
        &years_picker.children[0],
        "calendar-picker-years"
    ));
    assert_eq!(years_picker.children[0].children.len(), 8);
    assert_eq!(nav.choose("year-2029"), None);
    assert_eq!(nav.choose("year-2024"), Some(CalendarView::Years));
    assert_eq!(nav.first(), CalendarMonth::new(2024, 3).unwrap());

    // Disabled pickers reject toggle commands.
    let mut locked = nav.with_picker_enabled(false);
    assert!(!locked.toggle_picker(CalendarView::Months));
    assert_eq!(locked.view(), CalendarView::Days);
}

#[test]
fn calendar_month_grid_styles_sections_and_scoped_adjacent() {
    let mut calendar =
        Calendar::new("cal-multi", "Multi month", "host:select").with_scoped_adjacent();
    assert!(calendar.select(date("2026-12-15")));

    let weekdays = ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"].map(Into::into);
    let sections = [
        CalendarMonthSection::new(CalendarMonth::new(2026, 12).unwrap(), "December 2026")
            .with_day_range(10, Some(7)),
        CalendarMonthSection::new(CalendarMonth::new(2027, 1).unwrap(), "January 2027"),
    ];

    for (style, expected_layout) in [
        (CalendarMonthStyle::preview(), "calendar-preview-layout"),
        (CalendarMonthStyle::detail(), "calendar-layout"),
        (CalendarMonthStyle::compact(), "calendar-compact"),
    ] {
        let html = calendar.render_month_grid(&weekdays, &sections, &style);
        assert!(has_class(&html, expected_layout));
        assert!(has_class(&html, "calendar-days"));
        assert!(find_by_id(&html, "cal-multi-december").is_some());
        assert!(find_by_id(&html, "cal-multi-january").is_some());
        assert!(find_by_id(&html, "cal-multi-2026-12-15").is_some());
        assert!(find_by_id(&html, "cal-multi-2026-12-20").is_none());
    }

    // Scoped adjacent cells distinguish neighboring grids.
    let dec = calendar.render_month(date("2026-12-01"));
    assert!(find_by_id(&dec, "cal-multi-2026-12-adjacent-2026-11-29").is_some());
    assert!(find_by_id(&dec, "cal-multi-2026-12-adjacent-2027-01-01").is_some());
}
