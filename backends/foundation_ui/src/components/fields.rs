//! Named controls for dates, time, colors, verification codes, and questions.

mod color_select;
mod month;
pub use color_select::{
    ColorCardLabels, ColorChannels, ColorPalette, ColorPickerChannelLabels, ColorPickerPanelConfig,
    ColorPickerSize, ColorPickerTab, ColorSelect, ColorSelectOptions, ColorSwatch, ColorSwatchRow,
};
pub use month::{
    CalendarMonth, CalendarMonthSection, CalendarMonthStyle, CalendarNavigation, CalendarView,
};

use alloc::{
    borrow::Cow,
    collections::{BTreeMap, BTreeSet},
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};
use core::{fmt, num::NonZeroUsize, str::FromStr};

use foundation_ui_traits::{Html, HtmlText};

use crate::shared::slider::SliderRange;

use super::{
    collections::{named, text},
    Button, Dialog, Slider, TextInput,
};

/// A validated date in the Gregorian calendar.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct CalendarDate {
    year: u16,
    month: u8,
    day: u8,
}

impl CalendarDate {
    /// Construct a date in years 1 through 9999.
    #[must_use]
    pub const fn new(year: u16, month: u8, day: u8) -> Option<Self> {
        let leap =
            year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
        let days = match month {
            2 if leap => 29,
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            _ => return None,
        };
        if year == 0 || year > 9999 || day == 0 || day > days {
            return None;
        }
        Some(Self { year, month, day })
    }

    /// Return the Gregorian year.
    #[must_use]
    pub const fn year(self) -> u16 {
        self.year
    }

    /// Return the month number from 1 through 12.
    #[must_use]
    pub const fn month(self) -> u8 {
        self.month
    }

    /// Return the day of the month.
    #[must_use]
    pub const fn day(self) -> u8 {
        self.day
    }

    /// Count the days since the first Gregorian calendar date.
    #[must_use]
    pub const fn day_number(self) -> u32 {
        let previous_years = self.year as u32 - 1;
        let before_year =
            previous_years * 365 + previous_years / 4 - previous_years / 100 + previous_years / 400;
        let before_month =
            [0u32, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334][self.month as usize - 1];
        let leap = self.year.is_multiple_of(4)
            && (!self.year.is_multiple_of(100) || self.year.is_multiple_of(400));
        before_year + before_month + (self.month > 2 && leap) as u32 + self.day as u32 - 1
    }
}

impl fmt::Display for CalendarDate {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// The supplied text does not identify a valid date in year-month-day order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InvalidDate;

impl FromStr for CalendarDate {
    type Err = InvalidDate;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let (year, rest) = value.split_once('-').ok_or(InvalidDate)?;
        let (month, day) = rest.split_once('-').ok_or(InvalidDate)?;
        if !exact_digits(year, 4) || !exact_digits(month, 2) || !exact_digits(day, 2) {
            return Err(InvalidDate);
        }
        Self::new(
            year.parse().map_err(|_| InvalidDate)?,
            month.parse().map_err(|_| InvalidDate)?,
            day.parse().map_err(|_| InvalidDate)?,
        )
        .ok_or(InvalidDate)
    }
}

fn exact_digits(value: &str, width: usize) -> bool {
    value.len() == width && value.bytes().all(|byte| byte.is_ascii_digit())
}

/// An inclusive date range with its endpoints in chronological order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DateRange {
    /// The first allowed date.
    pub start: CalendarDate,
    /// The last allowed date.
    pub end: CalendarDate,
}

impl DateRange {
    /// Order the endpoints in chronological order.
    #[must_use]
    pub fn new(first: CalendarDate, second: CalendarDate) -> Self {
        Self {
            start: first.min(second),
            end: first.max(second),
        }
    }

    /// Test whether the range contains this date.
    #[must_use]
    pub fn contains(self, date: CalendarDate) -> bool {
        (self.start..=self.end).contains(&date)
    }
}

impl fmt::Display for DateRange {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.start == self.end {
            self.start.fmt(out)
        } else {
            write!(out, "{} – {}", self.start, self.end)
        }
    }
}

#[derive(Clone, Debug, Default)]
struct AllowedDates {
    bounds: Option<DateRange>,
    disabled: BTreeSet<CalendarDate>,
    weekdays: BTreeSet<u8>,
}

impl AllowedDates {
    fn accepts(&self, date: CalendarDate) -> bool {
        self.bounds.is_none_or(|bounds| bounds.contains(date))
            && !self.disabled.contains(&date)
            && !self.weekdays.contains(&date.sunday_index())
    }
}

/// Marks the named owner of calendar day controls.
pub const CALENDAR_CLASS: &str = "calendar-days";

/// Marks an individual date that participates in calendar keyboard navigation.
pub const CALENDAR_DAY_CLASS: &str = "calendar-day";

/// Identifies the current date from the supplied clock.
pub const CALENDAR_TODAY_CLASS: &str = "calendar-today";

/// A named group of selectable dates with an application-owned visible range.
#[derive(Clone, Debug)]
pub struct Calendar {
    name: Cow<'static, str>,
    label: HtmlText,
    action: Cow<'static, str>,
    allowed: AllowedDates,
    selected: Option<CalendarDate>,
    range: Option<PendingDate>,
    today: Option<CalendarDate>,
    focus_date: Option<CalendarDate>,
    scoped_adjacent: bool,
}

impl Calendar {
    /// Define a named calendar and its date-selection action.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        action: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            action: action.into(),
            allowed: AllowedDates::default(),
            selected: None,
            range: None,
            today: None,
            focus_date: None,
            scoped_adjacent: false,
        }
    }

    /// Set the inclusive bounds for selection.
    #[must_use]
    pub fn with_bounds(mut self, bounds: DateRange) -> Self {
        self.allowed.bounds = Some(bounds);
        self
    }

    /// Set the dates that are unavailable within the visible range.
    #[must_use]
    pub fn with_disabled(mut self, dates: impl IntoIterator<Item = CalendarDate>) -> Self {
        self.allowed.disabled.extend(dates);
        self
    }

    /// Select two dates to make an inclusive range.
    #[must_use]
    pub const fn with_range_selection(mut self) -> Self {
        self.range = Some(PendingDate::Empty);
        self
    }

    /// Select an enabled date and advance an active range selection.
    pub fn select(&mut self, date: CalendarDate) -> bool {
        if !self.allowed.accepts(date) {
            return false;
        }
        match self.range {
            Some(PendingDate::First(first)) => {
                self.range = Some(PendingDate::Complete(DateRange::new(first, date)));
            }
            Some(_) => self.range = Some(PendingDate::First(date)),
            None if self.selected == Some(date) => return false,
            None => {}
        }
        self.selected = Some(date);
        true
    }

    /// Return the current range once both endpoints are selected.
    #[must_use]
    pub const fn selected_range(&self) -> Option<DateRange> {
        match self.range {
            Some(PendingDate::Complete(range)) => Some(range),
            _ => None,
        }
    }

    /// Return the current selected date.
    #[must_use]
    pub const fn selected(&self) -> Option<CalendarDate> {
        self.selected
    }

    fn is_selected(&self, date: CalendarDate) -> bool {
        self.allowed.accepts(date)
            && (self.selected == Some(date)
                || self
                    .selected_range()
                    .is_some_and(|range| range.contains(date)))
    }

    /// Render the supplied dates in reading order and use the supplied display labels.
    #[must_use]
    pub fn render(
        &self,
        days: impl IntoIterator<Item = (CalendarDate, impl Into<HtmlText>)>,
    ) -> Html {
        let mut calendar = named("Stack", self.name.clone(), Some(self.label.clone()));
        calendar
            .attributes
            .push(("class".into(), CALENDAR_CLASS.into()));
        calendar
            .children
            .extend(days.into_iter().map(|(date, label)| {
                Button::new(format!("{}-{date}", self.name), label, self.action.clone())
                    .with_value(date.to_string())
                    .with_utility_classes(CALENDAR_DAY_CLASS)
                    .with_selected(self.is_selected(date))
                    .render(self.allowed.accepts(date))
            }));
        calendar
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
enum PendingDate {
    #[default]
    Empty,
    First(CalendarDate),
    Complete(DateRange),
}

/// Visual size presets for a `DatePicker` opener control.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum DatePickerSize {
    /// Extra-small opener control.
    XSmall,
    /// Small opener control.
    Small,
    /// Default medium opener control.
    #[default]
    Medium,
    /// Large opener control.
    Large,
}

impl DatePickerSize {
    /// All picker sizes in ascending order.
    pub const ALL: [Self; 4] = [Self::XSmall, Self::Small, Self::Medium, Self::Large];

    /// Return the stable string key for this size.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::XSmall => "xsmall",
            Self::Small => "small",
            Self::Medium => "medium",
            Self::Large => "large",
        }
    }

    /// Return the English display label for this size.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::XSmall => "XSmall",
            Self::Small => "Small",
            Self::Medium => "Medium",
            Self::Large => "Large",
        }
    }

    /// Return the utility class for this picker size.
    #[must_use]
    pub const fn class(self) -> &'static str {
        match self {
            Self::XSmall => "explorer-date-picker-xsmall",
            Self::Small => "explorer-date-picker-small",
            Self::Medium => "explorer-date-picker-medium",
            Self::Large => "explorer-date-picker-large",
        }
    }

    /// Parse a picker size from its string key.
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        match key {
            "xsmall" => Some(Self::XSmall),
            "small" => Some(Self::Small),
            "medium" => Some(Self::Medium),
            "large" => Some(Self::Large),
            _ => None,
        }
    }
}

/// A named relative-day preset for quick `DatePicker` selection.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DatePickerPreset {
    /// Action value sent when the user activates this preset.
    pub value: Cow<'static, str>,
    /// Visible and accessible label for the preset button.
    pub label: HtmlText,
    /// Number of days before the reference date.
    pub days: u16,
}

impl DatePickerPreset {
    /// Create a preset with an explicit action value, label, and lookback day count.
    #[must_use]
    pub fn new(
        value: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        days: u16,
    ) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            days,
        }
    }

    /// Create a `"last-<days>"` preset for the supplied day offset.
    #[must_use]
    pub fn last_days(days: u16, label: impl Into<HtmlText>) -> Self {
        Self::new(format!("last-{days}"), label, days)
    }
}

/// Visible and accessible labels for the date picker commands.
#[derive(Clone, Debug)]
pub struct DatePickerLabels {
    /// Label for the action that opens the editor.
    pub open: HtmlText,
    /// Label for the action that commits and closes the editor.
    pub confirm: HtmlText,
    /// Label for the action that closes the editor and keeps the prior value.
    pub cancel: HtmlText,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DatePickerMode {
    Single,
    Range,
}

/// A named date or date-range field with explicit confirmation.
#[derive(Clone, Debug)]
pub struct DatePicker {
    name: Cow<'static, str>,
    label: HtmlText,
    action: Cow<'static, str>,
    allowed: AllowedDates,
    mode: DatePickerMode,
    open: bool,
    current: Option<DateRange>,
    pending: PendingDate,
    invalid_draft: bool,
    draft: String,
    opener_classes: Option<Cow<'static, str>>,
    modal_classes: Option<Cow<'static, str>>,
    modal_width: Option<Cow<'static, str>>,
    presets: Vec<DatePickerPreset>,
    clearable: bool,
}

impl DatePicker {
    /// Activation value that opens the editor.
    pub const OPEN: &'static str = "open";
    /// Activation value that commits the complete draft.
    pub const CONFIRM: &'static str = "confirm";
    /// Activation value that discards the current draft.
    pub const CANCEL: &'static str = "cancel";
    /// Activation value that clears the committed selection.
    pub const CLEAR: &'static str = "clear";

    /// Create a field for one date.
    #[must_use]
    pub fn date(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        action: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            action: action.into(),
            allowed: AllowedDates::default(),
            mode: DatePickerMode::Single,
            open: false,
            current: None,
            pending: PendingDate::Empty,
            invalid_draft: false,
            draft: String::new(),
            opener_classes: None,
            modal_classes: None,
            modal_width: None,
            presets: Vec::new(),
            clearable: false,
        }
    }

    /// Create a field that commits only after both endpoints exist.
    #[must_use]
    pub fn range(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        action: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self {
            mode: DatePickerMode::Range,
            ..Self::date(name, label, action)
        }
    }

    /// Limit selection to an inclusive range.
    #[must_use]
    pub fn with_bounds(mut self, bounds: DateRange) -> Self {
        self.allowed.bounds = Some(bounds);
        self
    }

    /// Exclude specific dates from selection.
    #[must_use]
    pub fn with_disabled(mut self, dates: impl IntoIterator<Item = CalendarDate>) -> Self {
        self.allowed.disabled.extend(dates);
        self
    }

    /// Set utility classes applied to the picker opener button.
    #[must_use]
    pub fn with_opener_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.opener_classes = Some(classes.into());
        self
    }

    /// Apply a preset size class to the picker opener button.
    #[must_use]
    pub fn with_size(self, size: DatePickerSize) -> Self {
        let class = size.class();
        let classes = match &self.opener_classes {
            Some(existing) if !existing.is_empty() => Cow::Owned(format!("{existing} {class}")),
            _ => Cow::Borrowed(class),
        };
        self.with_opener_classes(classes)
    }

    /// Set utility classes applied to the picker modal element.
    #[must_use]
    pub fn with_modal_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.modal_classes = Some(classes.into());
        self
    }

    /// Set an explicit width attribute on the picker modal element.
    #[must_use]
    pub fn with_modal_width(mut self, width: impl Into<Cow<'static, str>>) -> Self {
        self.modal_width = Some(width.into());
        self
    }

    /// Configure quick-selection presets for this picker.
    #[must_use]
    pub fn with_presets(mut self, presets: impl IntoIterator<Item = DatePickerPreset>) -> Self {
        self.presets = presets.into_iter().collect();
        self
    }

    /// Enable or disable the clear action for committed selections.
    #[must_use]
    pub const fn with_clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    /// Return the configured quick-selection presets.
    #[must_use]
    pub fn presets(&self) -> &[DatePickerPreset] {
        &self.presets
    }

    /// Return whether clearing committed selections is enabled.
    #[must_use]
    pub const fn is_clearable(&self) -> bool {
        self.clearable
    }

    /// Clear any committed selection and draft, returning `true` if state changed.
    pub fn clear(&mut self) -> bool {
        let changed = self.current.is_some()
            || self.open
            || self.pending != PendingDate::Empty
            || self.invalid_draft
            || !self.draft.is_empty();
        self.current = None;
        self.open = false;
        self.pending = PendingDate::Empty;
        self.invalid_draft = false;
        self.draft.clear();
        changed
    }

    /// Commit the named preset relative to `anchor` when its dates are allowed.
    pub fn apply_preset(&mut self, value: &str, anchor: CalendarDate) -> bool {
        let Some(preset) = self.presets.iter().find(|preset| preset.value == value) else {
            return false;
        };
        let Some(start) = anchor.shift_days_by(-i32::from(preset.days)) else {
            return false;
        };
        let is_range = self.mode == DatePickerMode::Range;
        if !self.allowed.accepts(start) || (is_range && !self.allowed.accepts(anchor)) {
            return false;
        }
        let selection = if is_range {
            DateRange::new(start, anchor)
        } else {
            DateRange::new(start, start)
        };
        self.current = Some(selection);
        self.open = false;
        self.pending = PendingDate::Empty;
        self.invalid_draft = false;
        self.draft = selection.to_string();
        true
    }

    /// Open the editor for this date field.
    pub fn open(&mut self) -> bool {
        if self.open {
            return false;
        }
        self.open = true;
        self.pending = PendingDate::Empty;
        self.invalid_draft = false;
        true
    }

    /// Keep the current typed text and accept it only when it is an allowed date.
    pub fn edit_date(&mut self, value: &str) -> bool {
        if !self.open {
            return false;
        }
        self.draft.clear();
        self.draft.push_str(value);
        if let Ok(date) = value.parse() {
            if self.select(date) {
                return true;
            }
        }
        self.invalid_draft = true;
        false
    }

    /// Update the draft with an allowed date from the calendar.
    pub fn select(&mut self, date: CalendarDate) -> bool {
        if !self.open || !self.allowed.accepts(date) {
            return false;
        }
        self.invalid_draft = false;
        self.pending = match (self.mode, self.pending) {
            (DatePickerMode::Single, _) => PendingDate::Complete(DateRange::new(date, date)),
            (DatePickerMode::Range, PendingDate::First(first)) => {
                PendingDate::Complete(DateRange::new(first, date))
            }
            (DatePickerMode::Range, _) => PendingDate::First(date),
        };
        self.draft = match self.pending {
            PendingDate::First(first) => first.to_string(),
            PendingDate::Complete(range) => range.to_string(),
            PendingDate::Empty => String::new(),
        };
        true
    }

    /// Commit a complete selection and close the editor.
    pub fn confirm(&mut self) -> bool {
        let PendingDate::Complete(selection) = self.pending else {
            return false;
        };
        if !self.open || self.invalid_draft {
            return false;
        }
        self.current = Some(selection);
        self.open = false;
        self.pending = PendingDate::Empty;
        true
    }

    /// Close the editor and restore the display of the last committed value.
    pub fn cancel(&mut self) -> bool {
        if !self.open {
            return false;
        }
        self.open = false;
        self.pending = PendingDate::Empty;
        self.invalid_draft = false;
        self.draft = self
            .current
            .map_or_else(String::new, |date| date.to_string());
        true
    }

    /// Return the last confirmed date or range.
    #[must_use]
    pub const fn committed(&self) -> Option<DateRange> {
        self.current
    }

    /// Return the currently displayed draft, including invalid text.
    #[must_use]
    pub fn draft(&self) -> &str {
        &self.draft
    }

    /// Render the named editable date value.
    #[must_use]
    pub fn render(&self) -> Html {
        TextInput::new(self.name.clone(), self.label.clone())
            .with_submit(self.action.clone())
            .render(self.draft.clone())
    }

    /// Render preset and clear buttons for this date picker.
    #[must_use]
    pub fn render_actions(&self, clear_label: impl Into<HtmlText>) -> Html {
        let mut actions = Html::view_element(
            "Stack",
            vec![("class".into(), "explorer-date-picker-actions".into())],
            false,
        );
        actions.children.extend(self.presets.iter().map(|preset| {
            Button::new(
                format!("{}-{}", self.name, preset.value),
                preset.label.clone(),
                self.action.clone(),
            )
            .with_value(preset.value.clone())
            .render(true)
        }));
        if self.clearable {
            actions.children.push(
                Button::new(
                    format!("{}-clear", self.name),
                    clear_label,
                    self.action.clone(),
                )
                .with_value(Self::CLEAR)
                .render(self.current.is_some()),
            );
        }
        actions
    }

    /// Render a named editor with the supplied calendar days and translated labels.
    ///
    /// The action receives a command value, a selected date, or the submitted field text.
    #[must_use]
    pub fn render_picker(
        &self,
        labels: DatePickerLabels,
        days: impl IntoIterator<Item = (CalendarDate, impl Into<HtmlText>)>,
    ) -> Html {
        self.render_picker_with(labels, || self.render_days(days))
    }

    /// Render a named editor with styled month grids and configured modal styling.
    #[must_use]
    pub fn render_picker_months(
        &self,
        labels: DatePickerLabels,
        weekdays: &[HtmlText; 7],
        sections: &[CalendarMonthSection],
        style: &CalendarMonthStyle,
    ) -> Html {
        self.render_picker_months_with(labels, weekdays, sections, style, |title, day| {
            format!("{title}, day {day}").into()
        })
    }

    /// Render a named editor with styled month grids and a custom day accessibility-label formatter.
    #[must_use]
    pub fn render_picker_months_with(
        &self,
        labels: DatePickerLabels,
        weekdays: &[HtmlText; 7],
        sections: &[CalendarMonthSection],
        style: &CalendarMonthStyle,
        format_day: impl Fn(&str, u8) -> HtmlText,
    ) -> Html {
        self.render_picker_with(labels, || {
            self.open.then(|| {
                self.calendar_for_picker()
                    .render_month_grid_with(weekdays, sections, style, &format_day)
            })
        })
    }

    fn render_picker_with(
        &self,
        labels: DatePickerLabels,
        calendar: impl FnOnce() -> Option<Html>,
    ) -> Html {
        let mut picker = named("Stack", format!("{}-picker", self.name), None);
        let mut opener = Button::new(
            format!("{}-open", self.name),
            labels.open,
            self.action.clone(),
        )
        .with_value(Self::OPEN);
        if let Some(classes) = &self.opener_classes {
            opener = opener.with_utility_classes(classes.clone());
        }
        let mut opener = opener.render(true);
        opener.attributes.push((
            "expanded".into(),
            if self.open { "true" } else { "false" }.into(),
        ));
        picker.children.push(opener);
        if !self.open {
            if !self.draft.is_empty() {
                picker.children.push(text(self.draft.clone().into()));
            }
            return picker;
        }

        let mut content = Html::view_element("Stack", Vec::new(), false);
        content.children.push(self.render());
        content.children.extend(calendar());
        let confirmation = matches!(self.pending, PendingDate::Complete(_)) && !self.invalid_draft;
        content.children.push(
            Button::new(
                format!("{}-confirm", self.name),
                labels.confirm,
                self.action.clone(),
            )
            .with_value(Self::CONFIRM)
            .render(confirmation),
        );
        let mut cancel = named(
            "CancelButton",
            format!("{}-cancel", self.name),
            Some(labels.cancel.clone()),
        );
        cancel
            .attributes
            .push(("value".into(), Self::CANCEL.into()));
        cancel
            .attributes
            .push(("ewe:on:tap".into(), self.action.clone().into()));
        let mut label = Html::new();
        label.text = Some(labels.cancel);
        cancel.children.push(label);
        content.children.push(cancel);

        let mut modal = Dialog::new(format!("{}-dialog", self.name), self.label.clone()).render(content);
        if let Some(classes) = &self.modal_classes {
            modal.attributes.push(("class".into(), classes.clone().into()));
        }
        if let Some(width) = &self.modal_width {
            modal.attributes.push(("width".into(), width.clone().into()));
        }
        picker.children.push(modal);
        picker
    }

    /// Render the available days while the date field is open.
    #[must_use]
    pub fn render_days(
        &self,
        days: impl IntoIterator<Item = (CalendarDate, impl Into<HtmlText>)>,
    ) -> Option<Html> {
        self.open.then(|| self.calendar_for_picker().render(days))
    }

    fn calendar_for_picker(&self) -> Calendar {
        Calendar {
            name: format!("{}-calendar", self.name).into(),
            label: self.label.clone(),
            action: self.action.clone(),
            allowed: self.allowed.clone(),
            range: (self.mode == DatePickerMode::Range).then_some(self.pending),
            today: None,
            focus_date: None,
            scoped_adjacent: false,
            selected: match self.pending {
                PendingDate::Empty => None,
                PendingDate::First(date) => Some(date),
                PendingDate::Complete(range) => Some(range.end),
            },
        }
    }
}

/// A valid time of day in 24-hour storage.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Time {
    hour: u8,
    minute: u8,
    second: u8,
}

impl Time {
    /// Construct a time with hours 0 through 23 and minutes and seconds 0 through 59.
    #[must_use]
    pub const fn new(hour: u8, minute: u8, second: u8) -> Option<Self> {
        if hour < 24 && minute < 60 && second < 60 {
            Some(Self {
                hour,
                minute,
                second,
            })
        } else {
            None
        }
    }
}

/// The displayed hour cycle. The time of day stays the same.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum HourCycle {
    /// Show hours 0 through 23.
    #[default]
    TwentyFour,
    /// Show hours 1 through 12 and a period label.
    Twelve,
}

/// One independently editable time field segment.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TimeSegment {
    /// Hours within the current day.
    Hour,
    /// Minutes within the current hour.
    Minute,
    /// Seconds within the current minute.
    Second,
}

/// Marks the named group of keyboard-editable time segments.
pub const TIME_FIELD_CLASS: &str = "time-segments";

/// Marks a named time segment that accepts arrow input.
pub const TIME_SEGMENT_CLASS: &str = "time-segment";

/// Lets desktop digit entry move to the next named time segment.
pub const TIME_ADVANCE_CLASS: &str = "time-advance";

/// Uses the 1–12 hour range for desktop digit entry.
pub const TIME_TWELVE_HOUR_CLASS: &str = "time-twelve-hour";

/// Requests focus on a named control when an update first supplies the marker.
pub const FOCUS_ON_UPDATE_CLASS: &str = "focus-on-update";

/// Accessible labels for individual time segments.
#[derive(Clone, Debug)]
pub struct TimeFieldLabels {
    /// Label for the hours segment.
    pub hour: HtmlText,
    /// Label for the minutes segment.
    pub minute: HtmlText,
    /// Label for the seconds segment.
    pub second: HtmlText,
}

/// A named editable time field with a separate display format.
#[derive(Clone, Debug)]
pub struct TimeField {
    name: Cow<'static, str>,
    label: HtmlText,
    action: Cow<'static, str>,
    value: Time,
    cycle: HourCycle,
    seconds: bool,
    enabled: bool,
    draft: Option<String>,
    auto_advance: bool,
}

impl TimeField {
    /// Set the initial committed time and its edit action.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        time: Time,
        action: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            action: action.into(),
            value: time,
            cycle: HourCycle::default(),
            seconds: false,
            enabled: true,
            draft: None,
            auto_advance: false,
        }
    }

    /// Move to the next segment after the desktop accepts a complete digit entry.
    #[must_use]
    pub const fn with_auto_advance(mut self, enabled: bool) -> Self {
        self.auto_advance = enabled;
        self
    }

    /// Return the committed time of day.
    #[must_use]
    pub const fn value(&self) -> Time {
        self.value
    }

    /// Change the display cycle without changing the time of day.
    pub fn set_hour_cycle(&mut self, cycle: HourCycle) {
        if self.cycle != cycle {
            self.cycle = cycle;
            self.draft = None;
        }
    }

    /// Show or hide the seconds part of the format.
    pub fn set_seconds(&mut self, seconds: bool) {
        if self.seconds != seconds {
            self.seconds = seconds;
            self.draft = None;
        }
    }

    /// Allow or reject keyboard and application edits.
    pub const fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    /// Step an enabled segment and wrap within its own range.
    pub fn step(&mut self, segment: TimeSegment, delta: i16) -> bool {
        if !self.enabled || (segment == TimeSegment::Second && !self.seconds) {
            return false;
        }
        let (selected, base) = match segment {
            TimeSegment::Hour => (&mut self.value.hour, 24),
            TimeSegment::Minute => (&mut self.value.minute, 60),
            TimeSegment::Second => (&mut self.value.second, 60),
        };
        let next = (i32::from(*selected) + i32::from(delta)).rem_euclid(base);
        let Ok(next) = u8::try_from(next) else {
            return false;
        };
        let changed = next != *selected;
        *selected = next;
        self.draft = None;
        changed
    }

    /// Validate edited text without changing the old value when the text is invalid.
    pub fn edit(&mut self, input: &str) -> bool {
        if !self.enabled {
            return false;
        }
        let Some(value) = self.parse(input) else {
            self.draft = Some(String::from(input));
            return false;
        };
        self.draft = None;
        let changed = self.value != value;
        self.value = value;
        changed
    }

    fn parse(&self, input: &str) -> Option<Time> {
        let (value, period) = if self.cycle == HourCycle::Twelve {
            let (value, period) = input.split_once(' ')?;
            (value, Some(period))
        } else {
            (input, None)
        };
        let mut segments = value.split(':');
        let hour = segments.next()?;
        let minute = segments.next()?;
        let second = segments.next();
        if segments.next().is_some()
            || !exact_digits(hour, 2)
            || !exact_digits(minute, 2)
            || second.is_some_and(|second| !self.seconds || !exact_digits(second, 2))
        {
            return None;
        }
        let mut hour: u8 = hour.parse().ok()?;
        if let Some(period) = period {
            if !(1..=12).contains(&hour) {
                return None;
            }
            hour = match period {
                "AM" => hour % 12,
                "PM" => hour % 12 + 12,
                _ => return None,
            };
        }
        let seconds = second.map_or(Some(self.value.second), |value| value.parse().ok())?;
        Time::new(hour, minute.parse().ok()?, seconds)
    }

    /// Format the committed value with the selected hour cycle and precision.
    #[must_use]
    pub fn display(&self) -> String {
        let (hour, period) = match (self.cycle, self.value.hour) {
            (HourCycle::TwentyFour, hour) => (hour, ""),
            (HourCycle::Twelve, hour) => {
                ((hour + 11) % 12 + 1, if hour < 12 { " AM" } else { " PM" })
            }
        };
        if self.seconds {
            format!(
                "{hour:02}:{:02}:{:02}{period}",
                self.value.minute, self.value.second
            )
        } else {
            format!("{hour:02}:{:02}{period}", self.value.minute)
        }
    }

    fn segment_action(action: &str) -> Option<(TimeSegment, &str)> {
        let (segment, value) = action.split_once(':')?;
        let segment = match segment {
            "hour" => TimeSegment::Hour,
            "minute" => TimeSegment::Minute,
            "second" => TimeSegment::Second,
            _ => return None,
        };
        Some((segment, value))
    }

    /// Apply the segment and direction from a desktop time-step event.
    pub fn step_from_action(&mut self, action: &str) -> bool {
        let Some((segment, direction)) = Self::segment_action(action) else {
            return false;
        };
        let delta = match direction {
            "up" => 1,
            "down" => -1,
            _ => return false,
        };
        self.step(segment, delta)
    }

    /// Apply the segment value from a desktop digit event.
    pub fn set_segment_from_action(&mut self, action: &str) -> bool {
        let Some((segment, digits)) = Self::segment_action(action) else {
            return false;
        };
        if !self.enabled || !exact_digits(digits, 2) {
            return false;
        }
        let Ok(digit_value) = digits.parse::<u8>() else {
            return false;
        };
        let (value, next) = match (segment, self.cycle) {
            (TimeSegment::Hour, HourCycle::Twelve) if (1..=12).contains(&digit_value) => {
                let period = if self.value.hour < 12 { 0 } else { 12 };
                (&mut self.value.hour, digit_value % 12 + period)
            }
            (TimeSegment::Hour, HourCycle::TwentyFour) if digit_value < 24 => {
                (&mut self.value.hour, digit_value)
            }
            (TimeSegment::Minute, _) if digit_value < 60 => (&mut self.value.minute, digit_value),
            (TimeSegment::Second, _) if self.seconds && digit_value < 60 => {
                (&mut self.value.second, digit_value)
            }
            _ => return false,
        };
        let changed = *value != next;
        *value = next;
        self.draft = None;
        changed
    }

    /// Render segments with one keyboard entry point in the desktop host.
    ///
    /// Arrow input sends the segment and step direction to the named action.
    #[must_use]
    pub fn render_segmented(&self, labels: TimeFieldLabels) -> Html {
        let mut field = named("Stack", self.name.clone(), Some(self.label.clone()));
        let mut classes = String::from(TIME_FIELD_CLASS);
        if self.auto_advance {
            classes.push(' ');
            classes.push_str(TIME_ADVANCE_CLASS);
        }
        if self.cycle == HourCycle::Twelve {
            classes.push(' ');
            classes.push_str(TIME_TWELVE_HOUR_CLASS);
        }
        field.attributes.extend([
            ("class".into(), classes.into()),
            ("axis".into(), "horizontal".into()),
        ]);
        let hour = match self.cycle {
            HourCycle::TwentyFour => self.value.hour,
            HourCycle::Twelve => (self.value.hour + 11) % 12 + 1,
        };
        field.children.extend([
            self.render_segment("hour", labels.hour, hour),
            text(":".into()),
            self.render_segment("minute", labels.minute, self.value.minute),
        ]);
        if self.seconds {
            field.children.extend([
                text(":".into()),
                self.render_segment("second", labels.second, self.value.second),
            ]);
        }
        if self.cycle == HourCycle::Twelve {
            let period = if self.value.hour < 12 { "AM" } else { "PM" };
            field.children.push(text(period.into()));
        }
        field
    }

    fn render_segment(&self, segment: &str, label: HtmlText, value: u8) -> Html {
        let mut button = Button::new(
            format!("{}-{segment}", self.name),
            label,
            self.action.clone(),
        )
        .with_utility_classes(TIME_SEGMENT_CLASS)
        .with_value(String::from(segment))
        .render(self.enabled);
        let mut value_text = Html::new();
        value_text.text = Some(format!("{value:02}").into());
        button.children = alloc::vec![value_text];
        button
    }

    /// Render the text and its submit action using the current availability.
    #[must_use]
    pub fn render(&self) -> Html {
        let value = self.draft.clone().unwrap_or_else(|| self.display());
        field(
            self.name.clone(),
            &self.label,
            value,
            self.action.clone(),
            self.enabled,
        )
    }
}

/// An opaque red, green, and blue color value.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RgbColor(u32);

impl RgbColor {
    /// Construct a color from its lower 24 red, green, and blue (RGB) bits (`0x00RRGGBB`).
    #[must_use]
    pub const fn new(rgb: u32) -> Self {
        Self(rgb & 0x00ff_ffff)
    }

    /// Return the packed 24-bit integer value (`0x00RRGGBB`).
    #[must_use]
    pub const fn as_u32(self) -> u32 {
        self.0
    }

    /// Parse exactly six hexadecimal digits, with an optional number sign.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        let digits = value.strip_prefix('#').unwrap_or(value);
        if digits.len() != 6 || !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return None;
        }
        u32::from_str_radix(digits, 16).ok().map(Self)
    }

    /// Format the color as uppercase `#RRGGBB` text.
    #[must_use]
    pub fn to_uppercase_hex(self) -> String {
        format!("#{:06X}", self.0)
    }

    /// Format the fill utility class for this color and opacity percentage (0 to 100).
    #[must_use]
    pub fn fill_class(self, alpha: u32) -> String {
        let alpha = alpha.min(100);
        format!("color-fill-{:06x}{:02x}", self.0, (alpha * 255 + 50) / 100)
    }
}

impl fmt::Display for RgbColor {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "#{:06x}", self.0)
    }
}

/// A channel of an opaque red, green, and blue color.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ColorChannel {
    /// The red color channel.
    Red,
    /// The green color channel.
    Green,
    /// The blue color channel.
    Blue,
}

impl ColorChannel {
    const fn shift(self) -> u32 {
        match self {
            Self::Red => 16,
            Self::Green => 8,
            Self::Blue => 0,
        }
    }

    const fn name(self) -> &'static str {
        match self {
            Self::Red => "red",
            Self::Green => "green",
            Self::Blue => "blue",
        }
    }
}

/// Translated accessible labels for the color channel controls.
#[derive(Clone, Debug)]
pub struct ColorChannelLabels {
    /// Label for the red channel.
    pub red: HtmlText,
    /// Label for the green channel.
    pub green: HtmlText,
    /// Label for the blue channel.
    pub blue: HtmlText,
}

/// Identifies the text that shows the current local palette preview.
pub const COLOR_PREVIEW_CLASS: &str = "color-preview";

/// Carries the color value of a named desktop swatch wrapper.
pub const COLOR_SWATCH_PREFIX: &str = "color-swatch-";

/// A named palette and hexadecimal color field with a separate preview value.
#[derive(Clone, Debug)]
pub struct ColorPicker {
    name: Cow<'static, str>,
    label: HtmlText,
    action: Cow<'static, str>,
    committed: RgbColor,
    alpha: u32,
    preview: Option<RgbColor>,
    draft: String,
}

impl ColorPicker {
    /// Set the color, name and action for this picker.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        value: RgbColor,
        action: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            action: action.into(),
            committed: value,
            alpha: 100,
            preview: None,
            draft: value.to_string(),
        }
    }

    /// Set the saved opacity percentage (clamped to 100).
    #[must_use]
    pub fn with_opacity(mut self, alpha: u32) -> Self {
        self.alpha = alpha.min(100);
        self
    }

    /// Return the saved opacity percentage.
    #[must_use]
    pub const fn opacity(&self) -> u32 {
        self.alpha
    }

    /// Preview a color without changing the committed value.
    pub const fn preview(&mut self, color: RgbColor) {
        self.preview = Some(color);
    }

    /// Stop previewing a different color.
    pub const fn clear_preview(&mut self) {
        self.preview = None;
    }

    /// Return the color used for the current preview.
    #[must_use]
    pub fn displayed(&self) -> RgbColor {
        self.preview.unwrap_or(self.committed)
    }

    /// Return the last accepted color.
    #[must_use]
    pub const fn committed(&self) -> RgbColor {
        self.committed
    }

    /// Return the hexadecimal draft, including invalid text.
    #[must_use]
    pub fn draft(&self) -> &str {
        &self.draft
    }

    /// Accept a valid hexadecimal input and preserve invalid text for correction.
    pub fn edit(&mut self, value: &str) -> bool {
        if let Some(color) = RgbColor::parse(value) {
            return self.choose(color);
        }
        self.draft.clear();
        self.draft.push_str(value);
        false
    }

    /// Commit a swatch or a parsed hexadecimal value.
    pub fn choose(&mut self, color: RgbColor) -> bool {
        let changed = self.committed != color;
        self.committed = color;
        self.preview = None;
        self.draft = color.to_string();
        changed
    }

    /// Commit one color channel and keep the other two channels.
    pub fn set_channel(&mut self, channel: ColorChannel, value: u8) -> bool {
        let shift = channel.shift();
        self.choose(RgbColor(
            (self.committed.0 & !(0xff << shift)) | (u32::from(value) << shift),
        ))
    }

    /// Render the picker with named sliders for the red, green, and blue channels.
    #[must_use]
    pub fn render_channels(
        &self,
        swatches: impl IntoIterator<Item = (impl AsRef<str>, impl Into<HtmlText>, RgbColor)>,
        labels: ColorChannelLabels,
        channels_enabled: bool,
    ) -> Html {
        let mut picker = self.render(swatches);
        let range = SliderRange::COLOR_CHANNEL;
        picker.children.extend(
            [
                (ColorChannel::Red, labels.red),
                (ColorChannel::Green, labels.green),
                (ColorChannel::Blue, labels.blue),
            ]
            .into_iter()
            .map(|(channel, label)| {
                Slider::new(
                    format!("{}-channel-{}", self.name, channel.name()),
                    label,
                    range,
                    self.action.clone(),
                )
                .render(
                    (self.committed.0 >> channel.shift()) & 0xff,
                    channels_enabled,
                )
            }),
        );
        picker
    }

    /// Render the named hexadecimal field and the caller's available swatches.
    #[must_use]
    pub fn render(
        &self,
        swatches: impl IntoIterator<Item = (impl AsRef<str>, impl Into<HtmlText>, RgbColor)>,
    ) -> Html {
        self.render_swatches(swatches, None)
    }

    /// Render a preview that follows native desktop swatch hover without sending an action.
    #[must_use]
    pub fn render_hover_palette(
        &self,
        swatches: impl IntoIterator<Item = (impl AsRef<str>, impl Into<HtmlText>, RgbColor)>,
        preview_label: impl Into<HtmlText>,
    ) -> Html {
        self.render_swatches(swatches, Some(preview_label.into()))
    }

    fn render_swatches(
        &self,
        swatches: impl IntoIterator<Item = (impl AsRef<str>, impl Into<HtmlText>, RgbColor)>,
        preview_label: Option<HtmlText>,
    ) -> Html {
        let mut picker = named("Stack", self.name.clone(), Some(self.label.clone()));
        let field = TextInput::new(format!("{}-value", self.name), self.label.clone())
            .with_submit(self.action.clone())
            .render(self.draft.clone());
        picker.children.push(field);
        let hover_enabled = preview_label.is_some();
        if let Some(label) = preview_label {
            let mut display = text(self.displayed().to_string().into());
            display.attributes.extend([
                ("id".into(), format!("{}-preview", self.name).into()),
                ("a11y_label".into(), label),
                ("class".into(), COLOR_PREVIEW_CLASS.into()),
            ]);
            picker.children.push(display);
        }
        picker
            .children
            .extend(swatches.into_iter().map(|(key, label, color)| {
                let name = format!("{}-{}", self.name, key.as_ref());
                let swatch = Button::new(name.clone(), label, self.action.clone())
                    .with_value(color.to_string())
                    .with_selected(self.committed == color)
                    .render(true);
                if !hover_enabled {
                    return swatch;
                }
                let mut source = named("Stack", format!("{name}-hover"), None);
                source.attributes.push((
                    "class".into(),
                    format!("{COLOR_SWATCH_PREFIX}{:06x}", color.0).into(),
                ));
                source.children.push(swatch);
                source
            }));
        picker
    }

    /// Render the swatch card with title, help text, square trigger, and color sample footer.
    #[must_use]
    pub fn render_card(
        &self,
        card_prefix: &str,
        trigger: Button,
        labels: &ColorCardLabels,
        size: ColorPickerSize,
    ) -> Html {
        color_select::render_color_card(
            Some(self.committed),
            self.alpha,
            card_prefix,
            trigger,
            labels,
            size,
        )
    }

    /// Render the desktop swatch grid for the supplied palette.
    #[must_use]
    pub fn render_swatch_grid(
        prefix: &str,
        palette: &ColorPalette<'_>,
        action: impl Into<Cow<'static, str>>,
        attach_state: bool,
    ) -> Html {
        palette.render(prefix, action, attach_state)
    }

    /// Render the picker panel with Palette and HSLA tabs and the hexadecimal editor.
    #[must_use]
    pub fn render_panel(
        &self,
        config: &ColorPickerPanelConfig<'_>,
        tab: ColorPickerTab,
        focus_hex: bool,
    ) -> Html {
        let mut channels = ColorChannels::from_rgb(self.displayed());
        channels.alpha = self.alpha;
        color_select::render_color_panel(
            Some(self.displayed()),
            channels,
            &self.draft,
            config,
            tab,
            focus_hex,
        )
    }

    /// Render the picker panel inside an open popover anchored to a named trigger.
    #[must_use]
    pub fn render_popover(
        &self,
        popup_id: impl Into<Cow<'static, str>>,
        popup_label: impl Into<HtmlText>,
        anchor: impl Into<Cow<'static, str>>,
        config: &ColorPickerPanelConfig<'_>,
        tab: ColorPickerTab,
        focus_hex: bool,
    ) -> Option<Html> {
        color_select::render_color_popover(
            popup_id,
            popup_label,
            anchor,
            self.render_panel(config, tab, focus_hex),
        )
    }
}

/// A private fixed-width verification code and its completion state.
pub struct OtpInput {
    name: Cow<'static, str>,
    label: HtmlText,
    action: Cow<'static, str>,
    length: NonZeroUsize,
    entered: String,
    enabled: bool,
}

impl OtpInput {
    /// Create an enabled field for a code of the specified length.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        length: NonZeroUsize,
        action: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            action: action.into(),
            length,
            entered: String::new(),
            enabled: true,
        }
    }

    /// Append a batch of digits. Emit a code only when this batch completes it.
    pub fn input(&mut self, value: &str) -> Option<String> {
        if !self.enabled || value.is_empty() {
            return None;
        }
        self.entered =
            crate::shared::ui_base::append_code_digits(&self.entered, value, self.length)?;
        if self.entered.len() == self.length.get() {
            Some(self.entered.clone())
        } else {
            None
        }
    }

    /// Remove the last entered digit when editing is enabled.
    pub fn backspace(&mut self) -> bool {
        self.enabled && self.entered.pop().is_some()
    }

    /// Allow or stop further entry.
    pub const fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    /// Return the number of entered digits without exposing those digits.
    #[must_use]
    pub const fn entered(&self) -> usize {
        self.entered.len()
    }

    /// Render one named verification field. The view carries only its masked value.
    #[must_use]
    pub fn render(&self) -> Html {
        let mut control = field(
            self.name.clone(),
            &self.label,
            "•".repeat(self.entered()),
            self.action.clone(),
            self.enabled,
        );
        control.attributes.push((
            "class".into(),
            format!("masked-input otp-length-{}", self.length).into(),
        ));
        control
    }
}

fn field(
    name: Cow<'static, str>,
    label: &HtmlText,
    value: String,
    action: Cow<'static, str>,
    enabled: bool,
) -> Html {
    let input = TextInput::new(name, label.clone());
    if enabled {
        input.with_submit(action).render(value)
    } else {
        let mut input = input.render(value);
        input.attributes.push(("enabled".into(), "false".into()));
        input
    }
}

/// One named required or optional item in a questionnaire.
#[derive(Clone, Debug)]
pub struct Question {
    key: String,
    label: HtmlText,
    required: bool,
    choices: Vec<(String, HtmlText)>,
}

impl Question {
    /// Define an item that must have a valid answer.
    #[must_use]
    pub fn required(key: impl Into<String>, label: impl Into<HtmlText>) -> Self {
        Self {
            required: true,
            ..Self::optional(key, label)
        }
    }

    /// Define an item that may be left empty.
    #[must_use]
    pub fn optional(key: impl Into<String>, label: impl Into<HtmlText>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            required: false,
            choices: Vec::new(),
        }
    }

    /// Add a validated choice and its display label.
    #[must_use]
    pub fn with_choice(mut self, key: impl Into<String>, label: impl Into<HtmlText>) -> Self {
        let key = key.into();
        if !self.choices.iter().any(|(existing, _)| existing == &key) {
            self.choices.push((key, label.into()));
        }
        self
    }
}

/// A named questionnaire with ordered validation and retained answers.
#[derive(Clone, Debug)]
pub struct Questionnaire {
    name: Cow<'static, str>,
    label: HtmlText,
    action: Cow<'static, str>,
    questions: Vec<Question>,
    answers: BTreeMap<String, String>,
    errors: BTreeMap<String, HtmlText>,
}

impl Questionnaire {
    /// Create an empty questionnaire. Question keys must be unique.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        questions: impl IntoIterator<Item = Question>,
        action: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            action: action.into(),
            questions: questions.into_iter().collect(),
            answers: BTreeMap::new(),
            errors: BTreeMap::new(),
        }
    }

    /// Accept one permitted answer and clear the previous error for that item.
    pub fn answer(&mut self, key: &str, value: &str) -> bool {
        let Some(question) = self.questions.iter().find(|question| question.key == key) else {
            return false;
        };
        if !question.choices.is_empty()
            && !question.choices.iter().any(|(choice, _)| choice == value)
        {
            return false;
        }
        if self.answers.get(key).is_some_and(|answer| answer == value) {
            return false;
        }
        self.answers.insert(String::from(key), String::from(value));
        self.errors.remove(key);
        true
    }

    /// Apply an external error to a known item without changing any answer.
    pub fn external_error(&mut self, key: &str, message: impl Into<HtmlText>) -> bool {
        if !self.questions.iter().any(|question| question.key == key) {
            return false;
        }
        self.errors.insert(String::from(key), message.into());
        true
    }

    /// Validate in display order. Return the first invalid key or all accepted answers.
    /// # Errors
    /// Return the key of the first item with a missing answer or an external error.
    pub fn validate(&self) -> Result<&BTreeMap<String, String>, String> {
        for question in &self.questions {
            let missing = question.required
                && self
                    .answers
                    .get(&question.key)
                    .is_none_or(|answer| answer.trim().is_empty());
            if missing || self.errors.contains_key(&question.key) {
                return Err(question.key.clone());
            }
        }
        Ok(&self.answers)
    }

    /// Activation value sent by the questionnaire submit control.
    pub const SUBMIT: &'static str = "submit";

    /// Render the submit action and request focus on a known invalid question.
    #[must_use]
    pub fn render_form(&self, submit_label: impl Into<HtmlText>, invalid: Option<&str>) -> Html {
        let mut form = self.render();
        for (question, item) in self.questions.iter().zip(&mut form.children) {
            if invalid == Some(question.key.as_str()) {
                if let Some(control) = item.children.first_mut() {
                    control
                        .attributes
                        .push(("class".into(), FOCUS_ON_UPDATE_CLASS.into()));
                }
                break;
            }
        }
        form.children.push(
            Button::new(
                format!("{}-submit", self.name),
                submit_label,
                self.action.clone(),
            )
            .with_value(Self::SUBMIT)
            .render(true),
        );
        form
    }

    /// Render each question and its own validation message.
    #[must_use]
    pub fn render(&self) -> Html {
        let mut form = named("Stack", self.name.clone(), Some(self.label.clone()));
        for question in &self.questions {
            let name = format!("{}-{}", self.name, question.key);
            let value = self.answers.get(&question.key);
            let mut item = named(
                "Stack",
                format!("{name}-item"),
                Some(question.label.clone()),
            );
            if question.choices.is_empty() {
                item.children.push(
                    TextInput::new(name.clone(), question.label.clone())
                        .with_submit(self.action.clone())
                        .render(value.cloned().unwrap_or_default()),
                );
            } else {
                item.children
                    .extend(question.choices.iter().map(|(choice, label)| {
                        Button::new(
                            format!("{name}-{choice}"),
                            label.clone(),
                            self.action.clone(),
                        )
                        .with_value(choice.clone())
                        .with_selected(value == Some(choice))
                        .render(true)
                    }));
            }
            if let Some(message) = self.errors.get(&question.key) {
                let mut message = text(message.clone());
                message
                    .attributes
                    .push(("id".into(), format!("{name}-error").into()));
                item.children.push(message);
            }
            form.children.push(item);
        }
        form
    }
}
