//! Render whole weeks for a calendar month. The caller supplies the date and day headings.

use alloc::{format, string::ToString, vec};

use super::{text, Calendar, CalendarDate, Html, CALENDAR_DAY_CLASS, CALENDAR_TODAY_CLASS};

impl CalendarDate {
    /// Return zero for Sunday through six for Saturday.
    #[must_use]
    pub const fn sunday_index(self) -> u8 {
        ((self.day_number() + 1) % 7) as u8
    }

    /// Move by whole months. Clamp the day to the end of a shorter month.
    #[must_use]
    pub fn shift_months(self, offset: i8) -> Option<Self> {
        let mut target = self;
        for _ in 0..offset.unsigned_abs() {
            target = target.adjacent_month(offset > 0)?;
        }
        target.day = self.day.min(target.last_day().day);
        Some(target)
    }

    /// Move by whole days. Return no date outside years 1 through 9999.
    #[must_use]
    pub fn shift_days(self, offset: i8) -> Option<Self> {
        let mut target = self;
        for _ in 0..offset.unsigned_abs() {
            target = if offset > 0 {
                Self::new(target.year, target.month, target.day + 1)
                    .or_else(|| target.adjacent_month(true))?
            } else if target.day == 1 {
                target.adjacent_month(false)?.last_day()
            } else {
                Self {
                    day: target.day - 1,
                    ..target
                }
            };
        }
        Some(target)
    }

    fn last_day(self) -> Self {
        (28..=31)
            .rev()
            .find_map(|day| Self::new(self.year, self.month, day))
            .expect("A validated month has at least 28 days")
    }

    fn adjacent_month(self, next: bool) -> Option<Self> {
        match (self.month, next) {
            (12, true) => Self::new(self.year + 1, 1, 1),
            (1, false) => Self::new(self.year - 1, 12, 1),
            (month, true) => Self::new(self.year, month + 1, 1),
            (month, false) => Self::new(self.year, month - 1, 1),
        }
    }
}

impl Calendar {
    /// Mark the date that the application gets from its clock.
    #[must_use]
    pub const fn with_today(mut self, today: CalendarDate) -> Self {
        self.today = Some(today);
        self
    }

    /// Request focus on an enabled date after the host replaces the displayed month.
    #[must_use]
    pub const fn with_focus_date(mut self, date: CalendarDate) -> Self {
        self.focus_date = Some(date);
        self
    }

    /// Exclude recurring weekdays. Use zero for Sunday through six for Saturday.
    #[must_use]
    pub fn with_disabled_weekdays(mut self, days: impl IntoIterator<Item = u8>) -> Self {
        self.allowed.weekdays.extend(days);
        self
    }

    /// Include the displayed month in adjacent date names when several months share a group.
    #[must_use]
    pub const fn with_scoped_adjacent(mut self) -> Self {
        self.scoped_adjacent = true;
        self
    }

    /// Render Sunday-first weeks for the supplied month. Put all grids inside one calendar group.
    #[must_use]
    pub fn render_month(&self, month: CalendarDate) -> Html {
        let first = CalendarDate { day: 1, ..month };
        let leading = first.sunday_index();
        let end = leading + first.last_day().day;
        let previous = first.adjacent_month(false).map(CalendarDate::last_day);
        let next = first.adjacent_month(true);
        let mut grid = stack("vertical", "calendar-day-grid");
        for week in 0..end.div_ceil(7) {
            let mut row = stack("horizontal", "calendar-day-row");
            for index in week * 7..week * 7 + 7 {
                let cell = if index < leading {
                    self.adjacent(
                        first,
                        previous.map(|date| CalendarDate {
                            day: date.day + 1 + index - leading,
                            ..date
                        }),
                    )
                } else if index >= end {
                    self.adjacent(
                        first,
                        next.map(|date| CalendarDate {
                            day: index - end + 1,
                            ..date
                        }),
                    )
                } else {
                    self.month_day(CalendarDate {
                        day: index - leading + 1,
                        ..first
                    })
                };
                row.children.push(cell);
            }
            grid.children.push(row);
        }
        grid
    }

    fn adjacent(&self, month: CalendarDate, date: Option<CalendarDate>) -> Html {
        let mut cell = text(
            date.map_or_else(alloc::string::String::new, |day| day.day.to_string())
                .into(),
        );
        cell.attributes
            .push(("class".into(), "calendar-adjacent".into()));
        if let Some(day) = date {
            let id = if self.scoped_adjacent {
                format!(
                    "{}-{:04}-{:02}-adjacent-{day}",
                    self.name, month.year, month.month
                )
            } else {
                format!("{}-{day}", self.name)
            };
            cell.attributes.push(("id".into(), id.into()));
        }
        cell
    }

    fn month_day(&self, date: CalendarDate) -> Html {
        let selected = self.is_selected(date);
        let enabled = self.allowed.accepts(date);
        let mut classes = format!(
            "{CALENDAR_DAY_CLASS} calendar-month-day keep-button-palette selected-face center-face"
        );
        for weekday in &self.allowed.weekdays {
            use core::fmt::Write;
            write!(classes, " calendar-blocked-{weekday}")
                .expect("Write a weekday into the class list");
        }
        if self.today == Some(date) {
            classes.push(' ');
            classes.push_str(CALENDAR_TODAY_CLASS);
        }
        if enabled && self.focus_date == Some(date) {
            classes.push(' ');
            classes.push_str(super::FOCUS_ON_UPDATE_CLASS);
        }
        if selected {
            classes.push_str(" calendar-selected");
        }
        if !enabled {
            classes.push_str(" calendar-disabled");
        }
        let mut button = super::Button::new(
            format!("{}-{date}", self.name),
            date.to_string(),
            self.action.clone(),
        )
        .with_value(date.to_string())
        .with_utility_classes(classes)
        .with_selected(selected)
        .render(enabled);
        button.children[0].text = Some(date.day.to_string().into());
        button
    }
}

fn stack(axis: &'static str, class: &'static str) -> Html {
    Html::view_element(
        "Stack",
        vec![
            ("class".into(), class.into()),
            ("axis".into(), axis.into()),
            ("spacing".into(), "0".into()),
        ],
        false,
    )
}
