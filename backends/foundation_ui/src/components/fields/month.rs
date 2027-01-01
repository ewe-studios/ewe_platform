//! Render whole weeks and month or year pickers for a calendar.

use alloc::{borrow::Cow, format, string::ToString, vec, vec::Vec};
use core::{num::NonZeroUsize, ops::RangeInclusive};

use super::{
    named, text, Button, Calendar, CalendarDate, Html, HtmlText, CALENDAR_CLASS,
    CALENDAR_DAY_CLASS, CALENDAR_TODAY_CLASS,
};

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
        self.shift_days_by(i32::from(offset))
    }

    /// Move by any signed number of whole days within years 1 through 9999.
    #[must_use]
    pub fn shift_days_by(self, offset: i32) -> Option<Self> {
        let max_day = Self::new(9999, 12, 31)?.day_number();
        let target_day = i64::from(self.day_number()) + i64::from(offset);
        if target_day < 0 || target_day > i64::from(max_day) {
            return None;
        }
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

    /// Apply a caller-provided predicate to exclude dates.
    #[must_use]
    pub const fn with_disabled_fn(mut self, predicate: fn(CalendarDate) -> bool) -> Self {
        self.allowed.custom = Some(predicate);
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
        let active = self.is_endpoint(date);
        let in_range = self.is_in_range(date);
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
        if active {
            classes.push_str(" calendar-selected");
        } else if in_range {
            classes.push_str(" calendar-in-range");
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
        .with_selected(active);
        if self.attach_state {
            button = button.with_action_state();
        }
        let mut button = button.render(enabled);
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

/// A Gregorian calendar month with its length and Sunday-first leading offset.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CalendarMonth {
    year: u16,
    number: u8,
    days: u8,
    leading: usize,
}

impl CalendarMonth {
    /// Lowercase English month keys in calendar order.
    pub const KEYS: [&'static str; 12] = [
        "january",
        "february",
        "march",
        "april",
        "may",
        "june",
        "july",
        "august",
        "september",
        "october",
        "november",
        "december",
    ];

    /// Construct a validated month in years 1 through 9999.
    #[must_use]
    pub const fn new(year: u16, number: u8) -> Option<Self> {
        let Some(first) = CalendarDate::new(year, number, 1) else {
            return None;
        };
        let mut days = 31;
        while CalendarDate::new(year, number, days).is_none() {
            days -= 1;
        }
        Some(Self {
            year,
            number,
            days,
            leading: ((first.day_number() + 1) % 7) as usize,
        })
    }

    /// Return the month that contains the supplied validated date.
    #[must_use]
    pub const fn from_date(date: CalendarDate) -> Self {
        if let Some(month) = Self::new(date.year(), date.month()) {
            month
        } else {
            Self {
                year: date.year(),
                number: date.month(),
                days: 31,
                leading: 0,
            }
        }
    }

    /// Return the Gregorian year.
    #[must_use]
    pub const fn year(self) -> u16 {
        self.year
    }

    /// Return the month number from 1 through 12.
    #[must_use]
    pub const fn month(self) -> u8 {
        self.number
    }

    /// Return the number of days in this month.
    #[must_use]
    pub const fn days(self) -> u8 {
        self.days
    }

    /// Return the count of empty Sunday-first slots before the first day.
    #[must_use]
    pub const fn leading(self) -> usize {
        self.leading
    }

    /// Return the first day of this month.
    #[must_use]
    pub const fn first_date(self) -> CalendarDate {
        CalendarDate {
            year: self.year,
            month: self.number,
            day: 1,
        }
    }

    /// Move by whole months. Return `None` outside years 1 through 9999.
    #[must_use]
    pub fn offset(self, months: i32) -> Option<Self> {
        let index = (i32::from(self.year) - 1) * 12 + i32::from(self.number) - 1;
        let index = index.checked_add(months)?;
        if !(0..9999 * 12).contains(&index) {
            return None;
        }
        let year = u16::try_from(index / 12 + 1).ok()?;
        let month = u8::try_from(index % 12 + 1).ok()?;
        Self::new(year, month)
    }

    /// Return the lowercase English key for this month.
    #[must_use]
    pub const fn key(self) -> &'static str {
        Self::KEYS[(self.number - 1) as usize]
    }
}

/// The active panel inside a navigable calendar.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CalendarView {
    /// Show the day grid.
    #[default]
    Days,
    /// Show the twelve-month selector.
    Months,
    /// Show the paged year selector.
    Years,
}

/// Paging and month-year picker state for a calendar view.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CalendarNavigation {
    first: CalendarMonth,
    view: CalendarView,
    first_year: u16,
    visible_months: NonZeroUsize,
    picker_enabled: bool,
    year_bounds: Option<(u16, u16)>,
}

impl CalendarNavigation {
    /// Number of years shown on one year-picker page.
    pub const YEARS_PER_PAGE: u16 = 20;

    /// Start navigation on the month of `today` with one visible month.
    #[must_use]
    pub const fn new(today: CalendarDate) -> Self {
        Self {
            first: CalendarMonth::from_date(today),
            view: CalendarView::Days,
            first_year: Self::page_start(today.year()),
            visible_months: NonZeroUsize::MIN,
            picker_enabled: true,
            year_bounds: None,
        }
    }

    /// Limit the year picker to an inclusive year range.
    #[must_use]
    pub const fn with_year_bounds(mut self, min_year: u16, max_year: u16) -> Self {
        let min = if min_year < 1 {
            1
        } else if min_year > 9999 {
            9999
        } else {
            min_year
        };
        let clamped_max = if max_year < 1 {
            1
        } else if max_year > 9999 {
            9999
        } else {
            max_year
        };
        let max = if clamped_max < min { min } else { clamped_max };
        self.year_bounds = Some((min, max));
        self
    }

    /// Set how many consecutive months stay visible at once.
    #[must_use]
    pub const fn with_visible_months(mut self, months: NonZeroUsize) -> Self {
        self.visible_months = months;
        self
    }

    /// Enable or disable the month and year picker views.
    #[must_use]
    pub const fn with_picker_enabled(mut self, enabled: bool) -> Self {
        self.picker_enabled = enabled;
        self
    }

    const fn page_start(year: u16) -> u16 {
        let half = Self::YEARS_PER_PAGE / 2;
        let max_start = 10_000 - Self::YEARS_PER_PAGE;
        let start = year.saturating_sub(half);
        if start < 1 {
            1
        } else if start > max_start {
            max_start
        } else {
            start
        }
    }

    /// Return the first visible month.
    #[must_use]
    pub const fn first(self) -> CalendarMonth {
        self.first
    }

    /// Return the active view panel.
    #[must_use]
    pub const fn view(self) -> CalendarView {
        self.view
    }

    /// Return the first year on the current year-picker page.
    #[must_use]
    pub const fn first_year(self) -> u16 {
        self.first_year
    }

    /// Return the last year on the current year-picker page.
    #[must_use]
    pub const fn last_year(self) -> u16 {
        self.first_year + Self::YEARS_PER_PAGE - 1
    }

    /// Return the inclusive year range on the current year-picker page.
    #[must_use]
    pub const fn year_range(self) -> RangeInclusive<u16> {
        let (min_year, max_year) = match self.year_bounds {
            Some((min, max)) => (min, max),
            None => (1, 9999),
        };
        let start = if self.first_year < min_year {
            min_year
        } else {
            self.first_year
        };
        let raw_end = start.saturating_add(Self::YEARS_PER_PAGE - 1);
        let end = if raw_end > max_year {
            max_year
        } else {
            raw_end
        };
        start..=end
    }

    /// Return the visible months in display order.
    #[must_use]
    pub fn visible_months(self) -> Vec<CalendarMonth> {
        (0..self.visible_months.get())
            .filter_map(|offset| {
                i32::try_from(offset)
                    .ok()
                    .and_then(|n| self.first.offset(n))
            })
            .collect()
    }

    /// Return whether stepping backward or forward stays inside years 1 through 9999.
    #[must_use]
    pub fn can_step(self, forward: bool) -> bool {
        let (min_year, max_year) = self.year_bounds.unwrap_or((1, 9999));
        match self.view {
            CalendarView::Days => self
                .target_after_step(if forward { 1 } else { -1 })
                .is_some(),
            CalendarView::Months => false,
            CalendarView::Years if forward => self.last_year().min(max_year) < max_year,
            CalendarView::Years => self.first_year > min_year,
        }
    }

    fn target_after_step(self, distance: i32) -> Option<CalendarMonth> {
        let (min_year, max_year) = self.year_bounds.unwrap_or((1, 9999));
        let next = self.first.offset(distance)?;
        let span = i32::try_from(self.visible_months.get() - 1).ok()?;
        let end = next.offset(span)?;
        (next.year() >= min_year && end.year() <= max_year).then_some(next)
    }

    /// Step the active days or years view by one page.
    pub fn step(&mut self, forward: bool) -> bool {
        if !self.can_step(forward) {
            return false;
        }
        let (min_year, max_year) = self.year_bounds.unwrap_or((1, 9999));
        match self.view {
            CalendarView::Days => self.step_months(if forward { 1 } else { -1 }).is_some(),
            CalendarView::Months => false,
            CalendarView::Years if forward => {
                let cap = max_year
                    .saturating_sub(Self::YEARS_PER_PAGE - 1)
                    .max(min_year);
                self.first_year = (self.first_year + Self::YEARS_PER_PAGE).min(cap);
                true
            }
            CalendarView::Years => {
                self.first_year = self
                    .first_year
                    .saturating_sub(Self::YEARS_PER_PAGE)
                    .max(min_year);
                true
            }
        }
    }

    /// Shift the first visible month by `distance` months while keeping all visible months valid.
    pub fn step_months(&mut self, distance: i32) -> Option<CalendarMonth> {
        let next = self.target_after_step(distance)?;
        self.first = next;
        Some(next)
    }

    /// Toggle the month or year picker panel when pickers are enabled.
    pub const fn toggle_picker(&mut self, view: CalendarView) -> bool {
        if !self.picker_enabled || matches!(view, CalendarView::Days) {
            return false;
        }
        self.view = if matches!(
            (self.view, view),
            (CalendarView::Months, CalendarView::Months)
                | (CalendarView::Years, CalendarView::Years)
        ) {
            CalendarView::Days
        } else {
            view
        };
        if matches!(self.view, CalendarView::Years) {
            let page = Self::page_start(self.first.year());
            self.first_year = match self.year_bounds {
                Some((min, _)) if page < min => min,
                _ => page,
            };
        }
        true
    }

    /// Apply a `"month-<n>"` or `"year-<n>"` command and return the closed picker view.
    pub fn choose(&mut self, command: &str) -> Option<CalendarView> {
        let (target, value) = command.split_once('-')?;
        let old_view = self.view;
        self.first = match (old_view, target) {
            (CalendarView::Months, "month") => {
                let month = value
                    .parse()
                    .ok()
                    .filter(|month| (1..=12).contains(month))?;
                CalendarMonth::new(self.first.year(), month)?
            }
            (CalendarView::Years, "year") => {
                let year = value
                    .parse()
                    .ok()
                    .filter(|year| self.year_range().contains(year))?;
                CalendarMonth::new(year, self.first.month())?
            }
            _ => return None,
        };
        self.view = CalendarView::Days;
        Some(old_view)
    }

    /// Render the active month or year picker container using caller-built option buttons.
    #[must_use]
    pub fn render_picker(
        self,
        id: impl Into<HtmlText>,
        heading: HtmlText,
        mut build_option: impl FnMut(CalendarView, u16, bool) -> Html,
    ) -> Option<Html> {
        let (grid_class, options): (&'static str, Vec<Html>) = match self.view {
            CalendarView::Days => return None,
            CalendarView::Months => (
                "calendar-picker-months",
                (1_u16..=12)
                    .map(|value| {
                        build_option(
                            CalendarView::Months,
                            value,
                            value == u16::from(self.first.month()),
                        )
                    })
                    .collect(),
            ),
            CalendarView::Years => (
                "calendar-picker-years",
                self.year_range()
                    .map(|value| {
                        build_option(CalendarView::Years, value, value == self.first.year())
                    })
                    .collect(),
            ),
        };
        let mut grid =
            Html::view_element("Stack", vec![("class".into(), grid_class.into())], false);
        grid.children = options;
        let mut picker = named("Stack", id, Some(heading));
        picker
            .attributes
            .push(("class".into(), "kit-calendar-picker".into()));
        picker.children.push(grid);
        Some(picker)
    }
}

/// Visual classes applied by `Calendar::render_month_grid`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CalendarMonthStyle {
    /// Class prepended to the outer calendar container before `calendar-days`.
    pub layout_class: Cow<'static, str>,
    /// Class applied to each month region container.
    pub month_class: Cow<'static, str>,
    /// Class applied to each month title label.
    pub title_class: Cow<'static, str>,
    /// Class applied to the weekday and day cell grid.
    pub grid_class: Cow<'static, str>,
    /// Class applied to each weekday heading text.
    pub weekday_class: Cow<'static, str>,
    /// Class applied to each empty slot before day 1.
    pub empty_class: Cow<'static, str>,
    /// Class applied to each rendered day button.
    pub day_class: Cow<'static, str>,
    /// Extra class added to selected day buttons.
    pub selected_day_class: Cow<'static, str>,
}

impl CalendarMonthStyle {
    /// Style for a single-line compact preview calendar.
    #[must_use]
    pub const fn preview() -> Self {
        Self::with_layout(
            Cow::Borrowed("calendar-preview-layout"),
            Cow::Borrowed("calendar-preview-month"),
        )
    }

    /// Style for a multi-month detail calendar.
    #[must_use]
    pub const fn detail() -> Self {
        Self::with_layout(
            Cow::Borrowed("calendar-layout"),
            Cow::Borrowed("calendar-month"),
        )
    }

    /// Style for a single-month compact picker calendar.
    #[must_use]
    pub const fn compact() -> Self {
        Self::with_layout(
            Cow::Borrowed("calendar-compact"),
            Cow::Borrowed("calendar-example-month"),
        )
    }

    const fn with_layout(layout_class: Cow<'static, str>, month_class: Cow<'static, str>) -> Self {
        Self {
            layout_class,
            month_class,
            title_class: Cow::Borrowed("calendar-month-title"),
            grid_class: Cow::Borrowed("calendar-grid"),
            weekday_class: Cow::Borrowed("calendar-weekday"),
            empty_class: Cow::Borrowed("calendar-empty"),
            day_class: Cow::Borrowed("calendar-day-cell"),
            selected_day_class: Cow::Borrowed("calendar-day-selected"),
        }
    }
}

/// One month slice and its localized heading for `Calendar::render_month_grid`.
#[derive(Clone, Debug)]
pub struct CalendarMonthSection {
    /// Month metadata.
    pub month: CalendarMonth,
    /// Localized month and year heading text.
    pub title: HtmlText,
    /// First 1-indexed day to render.
    pub first_day: u8,
    /// Optional cap on the number of rendered days.
    pub max_days: Option<usize>,
    /// Optional accessible labels matching each rendered day in order.
    pub day_labels: Vec<HtmlText>,
}

impl CalendarMonthSection {
    /// Create a full-month section with the supplied heading.
    #[must_use]
    pub fn new(month: CalendarMonth, title: impl Into<HtmlText>) -> Self {
        Self {
            month,
            title: title.into(),
            first_day: 1,
            max_days: None,
            day_labels: Vec::new(),
        }
    }

    /// Limit rendered days to a contiguous slice starting at `first_day`.
    #[must_use]
    pub const fn with_day_range(mut self, first_day: u8, max_days: Option<usize>) -> Self {
        self.first_day = first_day;
        self.max_days = max_days;
        self
    }

    /// Supply pre-formatted accessible labels for each rendered day in order.
    #[must_use]
    pub fn with_day_labels(mut self, labels: Vec<HtmlText>) -> Self {
        self.day_labels = labels;
        self
    }
}

impl Calendar {
    /// Render one or more month sections with weekday headings and styled day buttons.
    #[must_use]
    pub fn render_month_grid(
        &self,
        weekdays: &[HtmlText; 7],
        sections: &[CalendarMonthSection],
        style: &CalendarMonthStyle,
    ) -> Html {
        self.render_month_grid_with(weekdays, sections, style, |title, day| {
            format!("{title}, day {day}").into()
        })
    }

    /// Arrange rendered month columns in a horizontal row, or stack them vertically on mobile.
    #[must_use]
    pub fn render_month_grids(&self, grids: Vec<Html>, spacing: impl Into<HtmlText>) -> Html {
        let axis = if self.mobile { "vertical" } else { "horizontal" };
        let mut stack = Html::view_element(
            "Stack",
            vec![
                ("class".into(), "kit-calendar-grids".into()),
                ("axis".into(), axis.into()),
                ("spacing".into(), spacing.into()),
                ("align".into(), "center".into()),
            ],
            false,
        );
        stack.children = grids;
        stack
    }

    /// Render one or more month sections using a custom day accessibility-label formatter.
    #[must_use]
    pub fn render_month_grid_with(
        &self,
        weekdays: &[HtmlText; 7],
        sections: &[CalendarMonthSection],
        style: &CalendarMonthStyle,
        format_day: impl Fn(&str, u8) -> HtmlText,
    ) -> Html {
        let mut calendar = named("Stack", self.name.clone(), Some(self.label.clone()));
        calendar.attributes.push((
            "class".into(),
            format!("{} {CALENDAR_CLASS}", style.layout_class).into(),
        ));
        if self.mobile {
            calendar
                .attributes
                .push(("axis".into(), "vertical".into()));
        }
        for section in sections {
            let start = usize::from(section.first_day.saturating_sub(1))
                .min(usize::from(section.month.days()));
            let remaining = usize::from(section.month.days()).saturating_sub(start);
            let days_in_view = section
                .max_days
                .map_or(remaining, |limit| remaining.min(limit));
            let leading = (section.month.leading() + start) % 7;

            let mut cells = Vec::with_capacity(7 + leading + days_in_view);
            for day in weekdays {
                let mut heading = text(day.clone());
                heading
                    .attributes
                    .push(("class".into(), style.weekday_class.clone().into()));
                cells.push(heading);
            }
            for _ in 0..leading {
                cells.push(Html::view_element(
                    "Stack",
                    vec![("class".into(), style.empty_class.clone().into())],
                    false,
                ));
            }
            for offset in 0..days_in_view {
                let Ok(day_num) = u8::try_from(start + offset + 1) else {
                    continue;
                };
                let Some(date) =
                    CalendarDate::new(section.month.year(), section.month.month(), day_num)
                else {
                    continue;
                };
                let selected = self.is_selected(date);
                let enabled = self.allowed.accepts(date);
                let a11y_label = section
                    .day_labels
                    .get(offset)
                    .cloned()
                    .unwrap_or_else(|| format_day(section.title.as_ref(), day_num));
                let classes = if selected {
                    format!(
                        "{} {CALENDAR_DAY_CLASS} {}",
                        style.day_class, style.selected_day_class
                    )
                } else {
                    format!("{} {CALENDAR_DAY_CLASS}", style.day_class)
                };
                let mut button = Button::new(
                    format!("{}-{date}", self.name),
                    a11y_label,
                    self.action.clone(),
                )
                .with_value(date.to_string())
                .with_utility_classes(classes)
                .with_selected(selected)
                .render(enabled);
                button.children[0].text = Some(day_num.to_string().into());
                cells.push(button);
            }

            let mut title = text(section.title.clone());
            title
                .attributes
                .push(("class".into(), style.title_class.clone().into()));

            let mut grid = Html::view_element(
                "Stack",
                vec![("class".into(), style.grid_class.clone().into())],
                false,
            );
            grid.children = cells;

            let mut region = named(
                "Stack",
                format!("{}-{}", self.name, section.month.key()),
                None,
            );
            region
                .attributes
                .push(("class".into(), style.month_class.clone().into()));
            region.children.push(title);
            region.children.push(grid);
            calendar.children.push(region);
        }
        calendar
    }
}
