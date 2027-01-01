//! Anchored dropdown date and date-range picker aligned with `gpui-kit`.

use alloc::{
    borrow::Cow,
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};
use core::num::NonZeroUsize;

use foundation_ui_traits::{Html, HtmlText};

use super::{
    super::{
        collections::named,
        overlays::Popover,
        pickers::{DropdownMode, PickerPresentation},
        visuals::Icon,
        Button, CancelButton, TextInput,
    },
    AllowedDates, Calendar, CalendarDate, CalendarMonth, CalendarNavigation, CalendarView,
    DateRange, PendingDate, TimeField, TimeFieldLabels, TimeFieldSize,
};

/// Visual size presets for a `DatePicker` trigger and popup controls.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum DatePickerSize {
    /// Extra-small picker height (20 logical pixels).
    XSmall,
    /// Small picker height (24 logical pixels).
    Small,
    /// Default medium picker height (32 logical pixels).
    #[default]
    Medium,
    /// Large picker height (44 logical pixels).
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

    /// Return the utility class for this picker trigger size.
    #[must_use]
    pub const fn class(self) -> &'static str {
        match self {
            Self::XSmall => "kit-dp-xsmall",
            Self::Small => "kit-dp-small",
            Self::Medium => "kit-dp-medium",
            Self::Large => "kit-dp-large",
        }
    }

    /// Return the matching `TimeFieldSize` for the popup time row.
    #[must_use]
    pub const fn time_field_size(self) -> TimeFieldSize {
        match self {
            Self::XSmall => TimeFieldSize::XSmall,
            Self::Small => TimeFieldSize::Small,
            Self::Medium => TimeFieldSize::Medium,
            Self::Large => TimeFieldSize::Large,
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
    pub fn new(value: impl Into<Cow<'static, str>>, label: impl Into<HtmlText>, days: u16) -> Self {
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

/// Visible and accessible labels for explicit-confirm date picker commands.
#[derive(Clone, Debug)]
pub struct DatePickerLabels {
    /// Label for the action that opens the editor.
    pub open: HtmlText,
    /// Label for the action that commits and closes the editor.
    pub confirm: HtmlText,
    /// Label for the action that closes the editor and keeps the prior value.
    pub cancel: HtmlText,
}

/// Localized labels used inside the anchored calendar dropdown popup.
#[derive(Clone, Debug)]
pub struct DatePickerDropdownLabels {
    /// Weekday headings from Sunday through Saturday.
    pub weekdays: [HtmlText; 7],
    /// Localized month names from January through December.
    pub months: [HtmlText; 12],
    /// Accessible label for the previous-month/years button.
    pub previous: HtmlText,
    /// Accessible label for the next-month/years button.
    pub next: HtmlText,
    /// Heading for the month picker view.
    pub choose_month: HtmlText,
    /// Heading for the year picker view.
    pub choose_year: HtmlText,
    /// Label shown left of the popup `TimeField`.
    pub time_label: HtmlText,
    /// Labels for individual `TimeField` segments.
    pub time_fields: TimeFieldLabels,
    /// Accessible label for the trigger clear button.
    pub clear: HtmlText,
    /// Place year toggle before month toggle when true.
    pub year_first: bool,
    /// Mirror directional arrows when true.
    pub rtl: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DatePickerMode {
    Single,
    Range,
}

/// A named date or date-range field with an anchored calendar dropdown.
#[expect(
    clippy::struct_excessive_bools,
    reason = "Independent presentation and lifecycle flags match gpui-kit DatePicker"
)]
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
    date_format: Cow<'static, str>,
    placeholder: Option<HtmlText>,
    size: DatePickerSize,
    appearance: bool,
    disabled: bool,
    clearable: bool,
    number_of_months: usize,
    attach_state: bool,
    focus_trigger: bool,
    wrap_class: Option<Cow<'static, str>>,
    full_width_trigger: bool,
    direct_day_ids: bool,
    selector_label_ids: bool,
    opener_classes: Option<Cow<'static, str>>,
    modal_classes: Option<Cow<'static, str>>,
    modal_width: Option<Cow<'static, str>>,
    presets: Vec<DatePickerPreset>,
    time: Option<TimeField>,
    navigation: Option<CalendarNavigation>,
    today: Option<CalendarDate>,
    year_bounds: Option<(u16, u16)>,
    calendar_icon: Cow<'static, str>,
    clear_icon: Cow<'static, str>,
    prev_icon: Cow<'static, str>,
    next_icon: Cow<'static, str>,
    presentation: PickerPresentation,
    mobile: bool,
}

impl DatePicker {
    /// Activation value that opens or toggles the calendar dropdown.
    pub const OPEN: &'static str = "open";
    /// Activation value that commits an explicit-confirm draft.
    pub const CONFIRM: &'static str = "confirm";
    /// Activation value that closes the dropdown and keeps the prior value.
    pub const CANCEL: &'static str = "cancel";
    /// Activation value that clears the committed selection.
    pub const CLEAR: &'static str = "clear";
    /// Activation value that steps the calendar backward.
    pub const PREV: &'static str = "prev";
    /// Activation value that steps the calendar forward.
    pub const NEXT: &'static str = "next";
    /// Activation value that toggles the month picker view.
    pub const MONTH_VIEW: &'static str = "month";
    /// Activation value that toggles the year picker view.
    pub const YEAR_VIEW: &'static str = "year";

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
            date_format: Cow::Borrowed("%Y/%m/%d"),
            placeholder: None,
            size: DatePickerSize::Medium,
            appearance: true,
            disabled: false,
            clearable: false,
            number_of_months: 1,
            attach_state: false,
            focus_trigger: false,
            wrap_class: None,
            full_width_trigger: false,
            direct_day_ids: false,
            selector_label_ids: false,
            opener_classes: None,
            modal_classes: None,
            modal_width: None,
            presets: Vec::new(),
            time: None,
            navigation: None,
            today: None,
            year_bounds: None,
            calendar_icon: Cow::Borrowed("/explorer-media/calendar.svg"),
            clear_icon: Cow::Borrowed("/explorer-media/close.svg"),
            prev_icon: Cow::Borrowed("/explorer-media/chevron-left.svg"),
            next_icon: Cow::Borrowed("/explorer-media/chevron-right.svg"),
            presentation: PickerPresentation::BuiltIn,
            mobile: false,
        }
    }

    /// Stack presets and multi-month grids vertically in one column on narrow mobile viewports.
    #[must_use]
    pub const fn with_mobile_layout(mut self, mobile: bool) -> Self {
        self.mobile = mobile;
        self
    }

    /// Select built-in popup rendering or native operating system picker binding.
    #[must_use]
    pub const fn with_presentation(mut self, presentation: PickerPresentation) -> Self {
        self.presentation = presentation;
        self
    }

    /// Alias for [`Self::with_presentation`] using [`DropdownMode`].
    #[must_use]
    pub const fn with_mode(self, mode: DropdownMode) -> Self {
        self.with_presentation(mode)
    }

    /// Return the configured date picker presentation mode.
    #[must_use]
    pub const fn presentation(&self) -> PickerPresentation {
        self.presentation
    }

    /// Create a field that selects an inclusive start and end date.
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

    /// Exclude recurring weekdays (`0` for Sunday through `6` for Saturday).
    #[must_use]
    pub fn with_disabled_weekdays(mut self, days: impl IntoIterator<Item = u8>) -> Self {
        self.allowed.weekdays.extend(days);
        self
    }

    /// Apply a custom predicate that returns `true` for disabled dates.
    #[must_use]
    pub const fn with_disabled_fn(mut self, predicate: fn(CalendarDate) -> bool) -> Self {
        self.allowed.custom = Some(predicate);
        self
    }

    /// Set the strftime-style date format (default: `"%Y/%m/%d"`).
    #[must_use]
    pub fn with_date_format(mut self, format: impl Into<Cow<'static, str>>) -> Self {
        self.date_format = format.into();
        self
    }

    /// Set placeholder text shown when no date is selected.
    #[must_use]
    pub fn with_placeholder(mut self, placeholder: impl Into<HtmlText>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Set the number of calendar months displayed inside the dropdown.
    #[must_use]
    pub fn with_number_of_months(mut self, months: usize) -> Self {
        self.number_of_months = months.max(1);
        self
    }

    /// Show or hide the input border and background chrome (default: `true`).
    #[must_use]
    pub const fn with_appearance(mut self, appearance: bool) -> Self {
        self.appearance = appearance;
        self
    }

    /// Disable user interaction with the picker trigger.
    #[must_use]
    pub const fn with_disabled_state(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Set the current calendar reference day used for today highlighting and initial navigation.
    #[must_use]
    pub const fn with_today(mut self, today: CalendarDate) -> Self {
        self.today = Some(today);
        self
    }

    /// Restrict the calendar year picker to an inclusive `[min_year, max_year]` interval.
    #[must_use]
    pub const fn with_year_bounds(mut self, min_year: u16, max_year: u16) -> Self {
        self.year_bounds = Some((min_year, max_year));
        self
    }

    /// Attach a `TimeField` edited below the calendar inside the dropdown.
    #[must_use]
    pub fn with_time_field(mut self, time: TimeField) -> Self {
        self.time = Some(time);
        self
    }

    /// Attach signed view state to generated action buttons for server sessions.
    #[must_use]
    pub const fn with_action_state(mut self) -> Self {
        self.attach_state = true;
        self
    }

    /// Override the root wrapper utility class (default: `"kit-dp-wrap"`).
    #[must_use]
    pub fn with_wrap_class(mut self, class: impl Into<Cow<'static, str>>) -> Self {
        self.wrap_class = Some(class.into());
        self
    }

    /// Omit the fixed-width `"kit-dp-trigger"` class so caller classes control trigger width.
    #[must_use]
    pub const fn with_full_width_trigger(mut self, full_width: bool) -> Self {
        self.full_width_trigger = full_width;
        self
    }

    /// Prefix calendar day button IDs directly with the picker name instead of `"{name}-calendar"`.
    #[must_use]
    pub const fn with_direct_day_ids(mut self, direct: bool) -> Self {
        self.direct_day_ids = direct;
        self
    }

    /// Append `"-label"` to the month and year selector button IDs.
    #[must_use]
    pub const fn with_selector_label_ids(mut self, enabled: bool) -> Self {
        self.selector_label_ids = enabled;
        self
    }

    /// Set utility classes applied to the picker opener button.
    #[must_use]
    pub fn with_opener_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.opener_classes = Some(classes.into());
        self
    }

    /// Apply a preset size class to the picker trigger and popup controls.
    #[must_use]
    pub const fn with_size(mut self, size: DatePickerSize) -> Self {
        self.size = size;
        self
    }

    /// Set utility classes applied to the picker popup element.
    #[must_use]
    pub fn with_modal_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.modal_classes = Some(classes.into());
        self
    }

    /// Set an explicit width attribute on the picker popup element.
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

    /// Enable or disable the clear button when a selection exists.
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

    /// Return whether the dropdown popup is currently open.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    /// Return whether the picker is in range selection mode.
    #[must_use]
    pub const fn is_range(&self) -> bool {
        matches!(self.mode, DatePickerMode::Range)
    }

    /// Return a shared reference to the embedded `TimeField`, if configured.
    #[must_use]
    pub const fn time_field(&self) -> Option<&TimeField> {
        self.time.as_ref()
    }

    /// Return a mutable reference to the embedded `TimeField`, if configured.
    #[must_use]
    pub const fn time_field_mut(&mut self) -> Option<&mut TimeField> {
        self.time.as_mut()
    }

    /// Set the committed single date without opening the popup.
    pub fn set_date(&mut self, date: CalendarDate) {
        let range = DateRange::new(date, date);
        self.current = Some(range);
        self.pending = PendingDate::Empty;
        self.invalid_draft = false;
        self.draft = self.format_range(range);
        self.sync_navigation(date);
    }

    /// Set the committed date range without opening the popup.
    pub fn set_range(&mut self, start: CalendarDate, end: CalendarDate) {
        let range = DateRange::new(start, end);
        self.current = Some(range);
        self.pending = PendingDate::Empty;
        self.invalid_draft = false;
        self.draft = self.format_range(range);
        self.sync_navigation(range.start);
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
        self.focus_trigger = false;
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
        if let Some(bounds) = self.allowed.bounds {
            if !bounds.contains(start) || (is_range && !bounds.contains(anchor)) {
                return false;
            }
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
        self.focus_trigger = true;
        self.draft = self.format_range(selection);
        self.sync_navigation(selection.start);
        true
    }

    /// Toggle the dropdown open state using `today` as the initial navigation month.
    pub fn toggle(&mut self, today: CalendarDate) -> bool {
        if self.disabled {
            return false;
        }
        self.focus_trigger = false;
        if self.open {
            self.cancel()
        } else {
            self.today = Some(today);
            self.open = true;
            self.invalid_draft = false;
            self.pending = self
                .current
                .map_or(PendingDate::Empty, PendingDate::Complete);
            let anchor = self.current.map_or(today, |range| range.start);
            self.sync_navigation(anchor);
            true
        }
    }

    /// Open the editor for this date field.
    pub fn open(&mut self) -> bool {
        if self.open || self.disabled {
            return false;
        }
        self.open = true;
        self.pending = PendingDate::Empty;
        self.invalid_draft = false;
        self.focus_trigger = false;
        if let Some(today) = self.today {
            let anchor = self.current.map_or(today, |range| range.start);
            self.sync_navigation(anchor);
        }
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

    /// Select a day inside the `gpui-kit` dropdown, committing immediately when complete.
    ///
    /// Returns `(accepted, committed_changed)`.
    pub fn select_in_dropdown(&mut self, date: CalendarDate) -> (bool, bool) {
        if !self.open || self.disabled || !self.allowed.accepts(date) {
            return (false, false);
        }
        self.invalid_draft = false;
        self.focus_trigger = false;
        match self.mode {
            DatePickerMode::Single => {
                let next = DateRange::new(date, date);
                if self.time.is_some() {
                    if self.current == Some(next) {
                        self.open = false;
                        self.pending = PendingDate::Empty;
                        self.focus_trigger = true;
                        return (true, false);
                    }
                    self.current = Some(next);
                    self.pending = PendingDate::Complete(next);
                    self.draft = self.format_range(next);
                    self.sync_navigation(date);
                    (true, true)
                } else {
                    self.current = Some(next);
                    self.pending = PendingDate::Empty;
                    self.open = false;
                    self.focus_trigger = true;
                    self.draft = self.format_range(next);
                    self.sync_navigation(date);
                    (true, true)
                }
            }
            DatePickerMode::Range => match self.pending {
                PendingDate::First(first) => {
                    let next = DateRange::new(first, date);
                    self.current = Some(next);
                    self.pending = PendingDate::Empty;
                    self.open = false;
                    self.focus_trigger = true;
                    self.draft = self.format_range(next);
                    self.sync_navigation(next.start);
                    (true, true)
                }
                PendingDate::Empty | PendingDate::Complete(_) => {
                    self.pending = PendingDate::First(date);
                    self.draft = self.format_date(date);
                    (true, false)
                }
            },
        }
    }

    /// Step or switch the popup calendar's month or year navigation.
    pub fn navigate(&mut self, command: &str, today: CalendarDate) -> bool {
        if !self.open {
            return false;
        }
        self.today = Some(today);
        let nav = self.ensure_navigation(today);
        match command {
            Self::PREV => nav.step(false),
            Self::NEXT => nav.step(true),
            Self::MONTH_VIEW => nav.toggle_picker(CalendarView::Months),
            Self::YEAR_VIEW => nav.toggle_picker(CalendarView::Years),
            other => other
                .strip_prefix("pick-")
                .and_then(|pick| nav.choose(pick))
                .is_some(),
        }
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
        self.draft = self.format_range(selection);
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
        self.focus_trigger = true;
        self.draft = self
            .current
            .map_or_else(String::new, |date| self.format_range(date));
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

    /// Return the formatted display text of the committed selection, if any.
    #[must_use]
    pub fn formatted_value(&self) -> Option<String> {
        self.current.map(|range| self.format_range(range))
    }

    /// Return the formatted value formatted with an explicit `%Y-%m-%d` ISO pattern.
    #[must_use]
    pub fn formatted_iso_value(&self) -> Option<String> {
        let range = self.current?;
        let base = if self.mode == DatePickerMode::Range || range.start != range.end {
            format!("{} - {}", range.start, range.end)
        } else {
            range.start.to_string()
        };
        Some(match &self.time {
            Some(field) if self.mode == DatePickerMode::Single => {
                let value = field.value();
                format!(
                    "{base} {:02}:{:02}:{:02}",
                    value.hour(),
                    value.minute(),
                    value.second()
                )
            }
            _ => base,
        })
    }

    /// Return the active `CalendarNavigation` when open, initialized from `today`.
    #[must_use]
    pub fn navigation(&self, today: CalendarDate) -> CalendarNavigation {
        self.navigation
            .unwrap_or_else(|| self.default_navigation(self.current.map_or(today, |r| r.start)))
    }

    fn default_navigation(&self, anchor: CalendarDate) -> CalendarNavigation {
        let months = NonZeroUsize::new(self.number_of_months.max(1)).expect("nonzero months");
        let mut nav = CalendarNavigation::new(anchor)
            .with_visible_months(months)
            .with_picker_enabled(self.number_of_months == 1);
        if let Some((min, max)) = self.year_bounds {
            nav = nav.with_year_bounds(min, max);
        }
        nav
    }

    fn ensure_navigation(&mut self, anchor: CalendarDate) -> &mut CalendarNavigation {
        let default = self.default_navigation(anchor);
        self.navigation.get_or_insert(default)
    }

    fn sync_navigation(&mut self, anchor: CalendarDate) {
        self.navigation = Some(self.default_navigation(anchor));
    }

    fn format_date(&self, date: CalendarDate) -> String {
        let mut out = String::new();
        let mut chars = self.date_format.chars();
        while let Some(ch) = chars.next() {
            if ch == '%' {
                match chars.next() {
                    Some('Y') => {
                        use core::fmt::Write;
                        let _ = write!(out, "{:04}", date.year());
                    }
                    Some('m') => {
                        use core::fmt::Write;
                        let _ = write!(out, "{:02}", date.month());
                    }
                    Some('d') => {
                        use core::fmt::Write;
                        let _ = write!(out, "{:02}", date.day());
                    }
                    Some('%') | None => out.push('%'),
                    Some(other) => {
                        out.push('%');
                        out.push(other);
                    }
                }
            } else {
                out.push(ch);
            }
        }
        out
    }

    fn format_range(&self, range: DateRange) -> String {
        if self.mode == DatePickerMode::Range || range.start != range.end {
            return format!(
                "{} - {}",
                self.format_date(range.start),
                self.format_date(range.end)
            );
        }
        let date_str = self.format_date(range.start);
        match &self.time {
            Some(field) => format!("{date_str} {}", field.display()),
            None => date_str,
        }
    }

    /// Render the named editable date value.
    #[must_use]
    pub fn render(&self) -> Html {
        TextInput::new(self.name.clone(), self.label.clone())
            .with_submit(self.action.clone())
            .render(self.draft.clone())
    }

    /// Render preset and clear buttons outside the dropdown (legacy compatibility helper).
    #[must_use]
    pub fn render_actions(&self, clear_label: impl Into<HtmlText>) -> Html {
        let mut actions = Html::view_element(
            "Stack",
            vec![("class".into(), "date-picker-actions".into())],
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

    /// Render the `gpui-kit` 1-to-1 trigger and anchored `Popover` calendar dropdown.
    #[must_use]
    pub fn render_dropdown(&self, labels: &DatePickerDropdownLabels, today: CalendarDate) -> Html {
        let mut picker = named("Stack", format!("{}-picker", self.name), None);
        let base_wrap = self.wrap_class.as_deref().unwrap_or("kit-dp-wrap");
        let wrap_class: Cow<'_, str> = if matches!(self.presentation, PickerPresentation::Native) {
            Cow::Owned(format!("{base_wrap} native-picker"))
        } else {
            Cow::Borrowed(base_wrap)
        };
        picker
            .attributes
            .push(("class".into(), wrap_class.into_owned().into()));

        let display_value = self.formatted_value();
        let has_value = display_value.is_some();
        let display_text: HtmlText = display_value
            .map(Into::into)
            .or_else(|| self.placeholder.clone())
            .unwrap_or_else(|| self.label.clone());

        let opener = self.render_trigger_button(&display_text, has_value, &labels.clear);
        picker.children.push(opener);

        if self.open && !self.disabled {
            if let Some(popup) = self.render_dropdown_popover(labels, today) {
                picker.children.push(popup);
            }
        }
        picker
    }

    fn render_trigger_icon(&self, has_value: bool, clear_label: &HtmlText) -> Html {
        if self.clearable && has_value {
            let mut clear_icon = Icon::new(format!("{}-clear-icon", self.name), "")
                .with_utility_classes("icon-tint kit-dp-icon")
                .render(self.clear_icon.clone());
            clear_icon.attributes.extend([
                ("width".into(), "12".into()),
                ("height".into(), "12".into()),
            ]);
            let mut clear_btn = Button::new(
                format!("{}-clear", self.name),
                clear_label.clone(),
                self.action.clone(),
            )
            .with_value(Self::CLEAR)
            .with_utility_classes("kit-dp-clear center-face");
            if self.attach_state {
                clear_btn = clear_btn.with_action_state();
            }
            return clear_btn.render_with_content(clear_icon, true);
        }

        let mut calendar_icon = Icon::new(format!("{}-icon", self.name), "")
            .with_utility_classes("icon-tint kit-dp-icon")
            .render(self.calendar_icon.clone());
        calendar_icon.attributes.extend([
            ("width".into(), "12".into()),
            ("height".into(), "12".into()),
        ]);
        calendar_icon
    }

    fn render_trigger_button(
        &self,
        display_text: &HtmlText,
        has_value: bool,
        clear_label: &HtmlText,
    ) -> Html {
        let mut trigger_classes = if self.full_width_trigger && self.appearance {
            String::from(self.size.class())
        } else {
            let base = if self.appearance {
                "kit-dp-trigger"
            } else {
                "kit-dp-trigger-plain"
            };
            format!("{base} {}", self.size.class())
        };
        trigger_classes.push_str(" center-face");
        if self.open && self.appearance {
            trigger_classes.push_str(" kit-dp-trigger-open");
        }
        if self.disabled {
            trigger_classes.push_str(" kit-dp-trigger-disabled");
        }
        if self.focus_trigger {
            trigger_classes.push_str(" focus-on-update");
        }
        if let Some(extra) = &self.opener_classes {
            if !extra.is_empty() {
                trigger_classes.push(' ');
                trigger_classes.push_str(extra);
            }
        }

        let text_class = if has_value {
            if self.time.is_some() {
                "kit-dp-text kit-dp-tabular tabular-nums"
            } else {
                "kit-dp-text"
            }
        } else {
            "kit-dp-text kit-dp-placeholder"
        };
        let mut text_node = Html::view_element(
            "Text",
            vec![
                ("id".into(), format!("{}-value", self.name).into()),
                ("class".into(), text_class.into()),
            ],
            false,
        );
        text_node.children.push(Html {
            text: Some(display_text.clone()),
            ..Html::new()
        });

        let mut face = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("{}-face", self.name).into()),
                ("axis".into(), "horizontal".into()),
                ("align".into(), "center".into()),
                ("spacing".into(), "4".into()),
                ("class".into(), "kit-dp-face".into()),
            ],
            false,
        );
        face.children.push(text_node);

        if !self.disabled {
            face.children
                .push(self.render_trigger_icon(has_value, clear_label));
        }

        let mut opener = Button::new(
            format!("{}-open", self.name),
            self.label.clone(),
            self.action.clone(),
        )
        .with_value(Self::OPEN)
        .with_utility_classes(trigger_classes);
        if self.attach_state {
            opener = opener.with_action_state();
        }
        let mut rendered = opener.render_with_content(face, !self.disabled);
        if let Some(button) = rendered.children.first_mut() {
            button.attributes.push((
                "expanded".into(),
                if self.open { "true" } else { "false" }.into(),
            ));
        }
        rendered
    }

    fn render_preset_column(&self) -> Html {
        let mut preset_col = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("{}-presets", self.name).into()),
                ("spacing".into(), "8".into()),
                ("class".into(), "kit-dp-presets".into()),
            ],
            false,
        );
        for preset in &self.presets {
            let mut btn = Button::new(
                format!("{}-{}", self.name, preset.value),
                preset.label.clone(),
                self.action.clone(),
            )
            .with_value(preset.value.clone())
            .with_utility_classes("kit-dp-preset skip-tab center-face");
            if self.attach_state {
                btn = btn.with_action_state();
            }
            preset_col.children.push(btn.render(true));
        }
        preset_col
    }

    fn render_time_row(&self, labels: &DatePickerDropdownLabels) -> Option<Html> {
        let time_field = self
            .time
            .as_ref()
            .filter(|_| self.mode == DatePickerMode::Single)?;
        let mut time_field = time_field.clone().with_size(self.size.time_field_size());
        if self.attach_state {
            time_field = time_field.with_action_state();
        }
        let mut time_label_node = Html::view_element(
            "Text",
            vec![
                ("id".into(), format!("{}-time-label", self.name).into()),
                ("class".into(), "kit-dp-time-label".into()),
            ],
            false,
        );
        time_label_node.children.push(Html {
            text: Some(labels.time_label.clone()),
            ..Html::new()
        });

        let time_row_class = if self.size == DatePickerSize::Small {
            "kit-dp-time-row kit-dp-time-row-sm"
        } else {
            "kit-dp-time-row"
        };
        let mut time_row = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("{}-time-row", self.name).into()),
                ("axis".into(), "horizontal".into()),
                ("align".into(), "center".into()),
                ("spacing".into(), "12".into()),
                ("class".into(), time_row_class.into()),
            ],
            false,
        );
        time_row.children.push(time_label_node);
        time_row
            .children
            .push(time_field.render_segmented(labels.time_fields.clone()));
        Some(time_row)
    }

    fn render_dropdown_popover(
        &self,
        labels: &DatePickerDropdownLabels,
        today: CalendarDate,
    ) -> Option<Html> {
        let mut body = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("{}-popup-body", self.name).into()),
                ("spacing".into(), "0".into()),
                ("class".into(), "kit-dp-popup-body".into()),
            ],
            false,
        );

        let mut dismiss = CancelButton::new(
            format!("{}-cancel", self.name),
            "Cancel",
            self.action.clone(),
        )
        .with_value(Self::CANCEL)
        .with_utility_classes("skip-tab center-face popup-escape-dismiss");
        if self.attach_state {
            dismiss = dismiss.with_action_state();
        }
        let mut commands = Html::view_element(
            "Stack",
            vec![("class".into(), "kit-dp-commands".into())],
            false,
        );
        commands.children.push(dismiss.render(true));
        body.children.push(commands);

        let row_axis = if self.mobile {
            "vertical"
        } else {
            "horizontal"
        };
        let mut row = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("{}-popup-row", self.name).into()),
                ("axis".into(), row_axis.into()),
                ("align".into(), "start".into()),
                ("spacing".into(), "12".into()),
                ("class".into(), "kit-dp-popup-row".into()),
            ],
            false,
        );

        if !self.presets.is_empty() {
            row.children.push(self.render_preset_column());
        }

        let mut cal_col = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("{}-cal-col", self.name).into()),
                ("spacing".into(), "0".into()),
                ("class".into(), "kit-dp-cal-col".into()),
            ],
            false,
        );
        cal_col
            .children
            .push(self.render_dropdown_calendar(labels, today));

        if let Some(time_row) = self.render_time_row(labels) {
            cal_col.children.push(time_row);
        }

        row.children.push(cal_col);
        body.children.push(row);

        let mut popup = Popover::new(format!("{}-popup", self.name), self.label.clone())
            .with_anchor(format!("{}-open", self.name))
            .with_utility_classes("picker-popover popup-dropdown dismiss-on-trigger kit-dp-popup");
        popup.open();
        popup.render(body)
    }

    fn render_dropdown_calendar(
        &self,
        labels: &DatePickerDropdownLabels,
        today: CalendarDate,
    ) -> Html {
        let nav = self.navigation(today);
        let multi = self.number_of_months > 1;
        let nav_bar = self.render_calendar_nav(nav, labels, multi);

        let body = if let Some(picker) = self.render_calendar_picker(nav, labels) {
            picker
        } else {
            let cal = self.calendar_for_dropdown(today);
            let grids = nav
                .visible_months()
                .into_iter()
                .map(|month| self.render_month_column(month, &cal, &labels.weekdays))
                .collect::<Vec<_>>();
            let grids_class = if multi && !self.mobile {
                "kit-calendar-grids kit-dp-grids-2"
            } else {
                "kit-calendar-grids"
            };
            let grids_axis = if self.mobile {
                "vertical"
            } else {
                "horizontal"
            };
            let mut grids_stack = Html::view_element(
                "Stack",
                vec![
                    ("axis".into(), grids_axis.into()),
                    ("align".into(), "center".into()),
                    ("spacing".into(), "0".into()),
                    ("class".into(), grids_class.into()),
                ],
                false,
            );
            grids_stack.children = grids;
            grids_stack
        };

        let cal_class = match (multi && !self.mobile, self.size) {
            (true, _) => "calendar-days calendar-paging kit-dp-cal kit-dp-cal-2",
            (false, DatePickerSize::Small) => {
                "calendar-days calendar-paging kit-dp-cal kit-dp-cal-sm"
            }
            (false, DatePickerSize::Large) => {
                "calendar-days calendar-paging kit-dp-cal kit-dp-cal-lg"
            }
            (false, _) => "calendar-days calendar-paging kit-dp-cal",
        };
        let mut container = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("{}-calendar", self.name).into()),
                ("spacing".into(), "2".into()),
                ("align".into(), "center".into()),
                ("class".into(), cal_class.into()),
            ],
            false,
        );
        container.children.push(nav_bar);
        container.children.push(body);
        container
    }

    #[allow(clippy::too_many_lines)]
    fn render_calendar_nav(
        &self,
        nav: CalendarNavigation,
        labels: &DatePickerDropdownLabels,
        multi: bool,
    ) -> Html {
        let prev = self.nav_arrow(false, nav.can_step(false), labels);
        let next = self.nav_arrow(true, nav.can_step(true), labels);

        let center_axis = if multi && self.mobile { "vertical" } else { "horizontal" };
        let mut center = Html::view_element(
            "Stack",
            vec![
                ("axis".into(), center_axis.into()),
                ("spacing".into(), if multi { "0" } else { "4" }.into()),
                ("class".into(), "kit-calendar-selectors".into()),
            ],
            false,
        );

        if multi {
            for month in nav.visible_months() {
                let month_name = labels.months[usize::from(month.month() - 1)].clone();
                let year_name: HtmlText = month.year().to_string().into();
                let mut slot = Html::view_element(
                    "Stack",
                    vec![
                        ("spacing".into(), "0".into()),
                        ("align".into(), "center".into()),
                        ("class".into(), "kit-dp-title-slot".into()),
                    ],
                    false,
                );
                let mut m_node = Html::view_element(
                    "Text",
                    vec![("class".into(), "kit-dp-title-pair-text".into())],
                    false,
                );
                m_node.children.push(Html {
                    text: Some(month_name),
                    ..Html::new()
                });
                let mut y_node = Html::view_element(
                    "Text",
                    vec![("class".into(), "kit-dp-title-pair-text".into())],
                    false,
                );
                y_node.children.push(Html {
                    text: Some(year_name),
                    ..Html::new()
                });
                if labels.year_first {
                    slot.children.extend([y_node, m_node]);
                } else {
                    slot.children.extend([m_node, y_node]);
                }
                center.children.push(slot);
            }
        } else {
            let first = nav.first();
            let month_label = labels.months[usize::from(first.month() - 1)].clone();
            let year_label: HtmlText = first.year().to_string().into();
            let month_id = if self.selector_label_ids {
                format!("{}-month-label", self.name)
            } else {
                format!("{}-month", self.name)
            };
            let year_id = if self.selector_label_ids {
                format!("{}-year-label", self.name)
            } else {
                format!("{}-year", self.name)
            };
            let mut m_btn = Button::new(month_id, month_label, self.action.clone())
                .with_value(Self::MONTH_VIEW)
                .with_selected(nav.view() == CalendarView::Months)
                .with_utility_classes("kit-calendar-trigger center-face selected-face");
            let mut y_btn = Button::new(year_id, year_label, self.action.clone())
                .with_value(Self::YEAR_VIEW)
                .with_selected(nav.view() == CalendarView::Years)
                .with_utility_classes("kit-calendar-trigger center-face selected-face");
            if self.attach_state {
                m_btn = m_btn.with_action_state();
                y_btn = y_btn.with_action_state();
            }
            if labels.year_first {
                center
                    .children
                    .extend([y_btn.render(true), m_btn.render(true)]);
            } else {
                center
                    .children
                    .extend([m_btn.render(true), y_btn.render(true)]);
            }
        }

        let nav_class = if multi && !self.mobile {
            "kit-calendar-nav kit-dp-nav-2"
        } else {
            "kit-calendar-nav"
        };
        let mut bar = Html::view_element(
            "Stack",
            vec![
                ("axis".into(), "horizontal".into()),
                ("spacing".into(), "0".into()),
                ("class".into(), nav_class.into()),
            ],
            false,
        );
        bar.children.extend([prev, center, next]);
        bar
    }

    fn nav_arrow(&self, forward: bool, enabled: bool, labels: &DatePickerDropdownLabels) -> Html {
        let key = if forward { Self::NEXT } else { Self::PREV };
        let label = if forward {
            labels.next.clone()
        } else {
            labels.previous.clone()
        };
        let source = if forward == labels.rtl {
            &self.prev_icon
        } else {
            &self.next_icon
        };
        let mut icon = Icon::new(format!("{}-{key}-icon", self.name), "")
            .with_utility_classes("icon-tint decorative-icon kit-calendar-symbol")
            .render(source.clone());
        icon.attributes.extend([
            ("width".into(), "16".into()),
            ("height".into(), "16".into()),
        ]);
        let mut btn = Button::new(format!("{}-{key}", self.name), label, self.action.clone())
            .with_value(key)
            .with_utility_classes("kit-calendar-trigger kit-calendar-arrow center-face");
        if self.attach_state {
            btn = btn.with_action_state();
        }
        btn.render_with_content(icon, enabled)
    }

    fn render_calendar_picker(
        &self,
        nav: CalendarNavigation,
        labels: &DatePickerDropdownLabels,
    ) -> Option<Html> {
        let heading = match nav.view() {
            CalendarView::Days => return None,
            CalendarView::Months => labels.choose_month.clone(),
            CalendarView::Years => labels.choose_year.clone(),
        };
        nav.render_picker(
            format!("{}-calendar-picker", self.name),
            heading,
            |view, value, selected| {
                let (target, label): (&'static str, HtmlText) = match view {
                    CalendarView::Months => (
                        "month",
                        labels.months[usize::from(value.saturating_sub(1))].clone(),
                    ),
                    CalendarView::Years | CalendarView::Days => ("year", value.to_string().into()),
                };
                let mut btn = Button::new(
                    format!("{}-pick-{target}-{value}", self.name),
                    label,
                    self.action.clone(),
                )
                .with_value(format!("pick-{target}-{value}"))
                .with_selected(selected)
                .with_utility_classes("kit-calendar-trigger center-face selected-face");
                if self.attach_state {
                    btn = btn.with_action_state();
                }
                btn.render(true)
            },
        )
    }

    fn render_month_column(
        &self,
        month: CalendarMonth,
        calendar: &Calendar,
        weekdays: &[HtmlText; 7],
    ) -> Html {
        let mut header_row = Html::view_element(
            "Stack",
            vec![
                ("axis".into(), "horizontal".into()),
                ("spacing".into(), "0".into()),
            ],
            false,
        );
        for day in weekdays {
            let mut weekday = Html::view_element(
                "Text",
                vec![("class".into(), "kit-calendar-weekday".into())],
                false,
            );
            weekday.children.push(Html {
                text: Some(day.clone()),
                ..Html::new()
            });
            header_row.children.push(weekday);
        }
        let days = calendar.render_month(month.first_date());
        let mut month_col = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("{}-{}", self.name, month.key()).into()),
                ("spacing".into(), "0".into()),
                ("class".into(), "kit-calendar-month".into()),
            ],
            false,
        );
        month_col.children.extend([header_row, days]);
        month_col
    }

    fn calendar_for_dropdown(&self, today: CalendarDate) -> Calendar {
        let mut cal = self.calendar_for_picker().with_today(today);
        if self.number_of_months > 1 {
            cal = cal.with_scoped_adjacent();
        }
        if self.mode == DatePickerMode::Range && self.pending == PendingDate::Empty {
            if let Some(committed) = self.current {
                cal.range = Some(PendingDate::Complete(committed));
                cal.selected = Some(committed.end);
            }
        } else if self.mode == DatePickerMode::Single && self.pending == PendingDate::Empty {
            if let Some(committed) = self.current {
                cal.selected = Some(committed.start);
            }
        }
        cal
    }

    /// Render a named editor inside an anchored `Popover` with the supplied calendar days.
    #[must_use]
    pub fn render_picker(
        &self,
        labels: DatePickerLabels,
        days: impl IntoIterator<Item = (CalendarDate, impl Into<HtmlText>)>,
    ) -> Html {
        self.render_picker_with(labels, || self.render_days(days))
    }

    /// Render a named editor inside an anchored `Popover` with styled month grids.
    #[must_use]
    pub fn render_picker_months(
        &self,
        labels: DatePickerLabels,
        weekdays: &[HtmlText; 7],
        sections: &[super::CalendarMonthSection],
        style: &super::CalendarMonthStyle,
    ) -> Html {
        self.render_picker_months_with(labels, weekdays, sections, style, |title, day| {
            format!("{title}, day {day}").into()
        })
    }

    /// Render a named editor inside an anchored `Popover` with custom day accessibility labels.
    #[must_use]
    pub fn render_picker_months_with(
        &self,
        labels: DatePickerLabels,
        weekdays: &[HtmlText; 7],
        sections: &[super::CalendarMonthSection],
        style: &super::CalendarMonthStyle,
        format_day: impl Fn(&str, u8) -> HtmlText,
    ) -> Html {
        self.render_picker_with(labels, || {
            self.open.then(|| {
                self.calendar_for_picker().render_month_grid_with(
                    weekdays,
                    sections,
                    style,
                    &format_day,
                )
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
        } else {
            opener = opener.with_utility_classes(format!("kit-dp-trigger {}", self.size.class()));
        }
        let mut opener = opener.render(!self.disabled);
        opener.attributes.push((
            "expanded".into(),
            if self.open { "true" } else { "false" }.into(),
        ));
        picker.children.push(opener);
        if !self.open {
            return picker;
        }

        let mut content = Html::view_element("Stack", vec![("spacing".into(), "8".into())], false);
        content.children.push(self.render());
        content.children.extend(calendar());
        let confirmation = matches!(self.pending, PendingDate::Complete(_)) && !self.invalid_draft;
        let mut actions = Html::view_element(
            "Stack",
            vec![
                ("axis".into(), "horizontal".into()),
                ("spacing".into(), "8".into()),
            ],
            false,
        );
        actions.children.push(
            Button::new(
                format!("{}-confirm", self.name),
                labels.confirm,
                self.action.clone(),
            )
            .with_value(Self::CONFIRM)
            .render(confirmation),
        );
        let mut cancel = CancelButton::new(
            format!("{}-cancel", self.name),
            labels.cancel,
            self.action.clone(),
        )
        .with_value(Self::CANCEL)
        .with_utility_classes("popup-escape-dismiss");
        if self.attach_state {
            cancel = cancel.with_action_state();
        }
        actions.children.push(cancel.render(true));
        content.children.push(actions);

        let mut popup = Popover::new(format!("{}-popup", self.name), self.label.clone())
            .with_anchor(format!("{}-open", self.name))
            .with_utility_classes("picker-popover popup-dropdown dismiss-on-trigger kit-dp-popup");
        popup.open();
        if let Some(mut rendered) = popup.render(content) {
            if let Some(classes) = &self.modal_classes {
                rendered
                    .attributes
                    .push(("class".into(), classes.clone().into()));
            }
            if let Some(width) = &self.modal_width {
                rendered
                    .attributes
                    .push(("width".into(), width.clone().into()));
            }
            picker.children.push(rendered);
        }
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
        let name = if self.direct_day_ids {
            self.name.clone()
        } else {
            format!("{}-calendar", self.name).into()
        };
        Calendar {
            name,
            label: self.label.clone(),
            action: self.action.clone(),
            allowed: self.allowed.clone(),
            range: (self.mode == DatePickerMode::Range).then_some(self.pending),
            today: self.today,
            focus_date: None,
            scoped_adjacent: false,
            attach_state: self.attach_state,
            mobile: self.mobile,
            selected: match self.pending {
                PendingDate::Empty => None,
                PendingDate::First(date) => Some(date),
                PendingDate::Complete(range) => Some(range.end),
            },
        }
    }
}
