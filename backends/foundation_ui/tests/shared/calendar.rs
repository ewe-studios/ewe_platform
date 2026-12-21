//! Verify complete weeks and recurring date restrictions through shared Calendar controls.

use foundation_ui::components::fields::{Calendar, CalendarDate};
use foundation_ui_traits::Html;

fn date(value: &str) -> CalendarDate {
    value.parse().unwrap()
}

fn attribute<'a>(view: &'a Html, name: &str) -> Option<&'a str> {
    view.attributes
        .iter()
        .find(|(key, _)| key.name() == Some(name))
        .map(|(_, value)| value.as_ref())
}

fn calendar() -> Calendar {
    Calendar::new("days", "Choose a date", "host:select").with_today(date("2026-12-16"))
}

#[test]
fn disabled_weekdays_apply_across_months_and_preserve_selection() {
    let mut calendar = calendar().with_disabled_weekdays([0, 3, 6]);
    let selected = date("2026-12-15");
    assert!(calendar.select(selected));
    for blocked in ["2026-12-16", "2026-12-19", "2026-12-20", "2027-01-06"] {
        assert!(!calendar.select(date(blocked)));
        assert_eq!(calendar.selected(), Some(selected));
    }
    let grid = calendar.render_month(selected);
    let today = &grid.children[2].children[3];
    assert_eq!(attribute(today, "a11y_label"), Some("2026-12-16"));
    assert_eq!(attribute(today, "enabled"), Some("false"));
    assert_eq!(attribute(today, "ewe:on:tap"), None);
    let classes = attribute(today, "class").unwrap();
    assert!(classes.contains("calendar-disabled"));
    assert!(classes.contains("calendar-today"));
    assert!(!classes.contains("calendar-selected"));
    let accepted = &grid.children[2].children[2];
    assert_eq!(attribute(accepted, "checked"), Some("true"));
    assert!(attribute(accepted, "class")
        .unwrap()
        .contains("calendar-selected"));
}

#[test]
fn month_boundaries_include_partial_weeks_and_leap_days() {
    let mut calendar = calendar();
    for (month, rows, first, last) in [
        ("2026-12-16", 5, "2026-11-29", "2027-01-02"),
        ("2027-01-01", 6, "2026-12-27", "2027-02-06"),
        ("2027-02-08", 5, "2027-01-31", "2027-03-06"),
        ("2028-02-29", 5, "2028-01-30", "2028-03-04"),
    ] {
        let grid = calendar.render_month(date(month));
        assert_eq!(grid.children.len(), rows);
        assert!(grid.children.iter().all(|week| week.children.len() == 7));
        for (cell, adjacent) in [
            (&grid.children[0].children[0], first),
            (&grid.children[rows - 1].children[6], last),
        ] {
            assert_eq!(attribute(cell, "id").unwrap(), format!("days-{adjacent}"));
            assert_eq!(attribute(cell, "ewe:on:tap"), None);
        }
    }
    assert!(calendar.select(date("2028-02-29")));
    let grid = calendar.render_month(date("2028-02-01"));
    assert_eq!(
        attribute(&grid.children[4].children[2], "checked"),
        Some("true")
    );
}

#[test]
fn neighboring_grids_keep_each_action_target_unique() {
    let calendar = calendar().with_scoped_adjacent();
    let mut names = std::collections::BTreeSet::new();
    for month in ["2026-12-01", "2027-01-01", "2027-02-01"] {
        let grid = calendar.render_month(date(month));
        for day in grid.children.iter().flat_map(|row| &row.children) {
            assert!(names.insert(attribute(day, "id").unwrap().to_owned()));
        }
    }
    assert!(names.contains("days-2026-12-adjacent-2027-01-01"));
    assert!(names.contains("days-2027-01-01"));
}

#[test]
fn supported_year_boundaries_keep_seven_columns_without_impossible_dates() {
    for month in ["0001-01-01", "9999-12-31"] {
        let grid = calendar().render_month(date(month));
        assert!(grid.children.iter().all(|row| row.children.len() == 7));
        assert!(grid
            .children
            .iter()
            .flat_map(|row| &row.children)
            .any(|cell| attribute(cell, "id").is_none()));
    }
}

#[test]
fn calendar_navigation_clamps_short_months_and_keeps_valid_day_steps() {
    assert_eq!(date("2028-01-31").shift_months(1), Some(date("2028-02-29")));
    assert_eq!(
        date("2028-02-29").shift_months(-12),
        Some(date("2027-02-28"))
    );
    assert_eq!(date("2027-01-01").shift_days(-1), Some(date("2026-12-31")));
    assert_eq!(date("2028-02-28").shift_days(2), Some(date("2028-03-01")));
    assert_eq!(date("0001-01-01").shift_months(-1), None);
    assert_eq!(date("9999-12-31").shift_days(1), None);
}
