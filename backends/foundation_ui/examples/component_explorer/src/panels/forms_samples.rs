//! Demonstrate independent drafts and validated form controls.

mod numbers;

use std::{
    borrow::Cow,
    future::{ready, Future},
    num::NonZeroUsize,
};

use foundation_context::Ctx;
use foundation_ui::{
    components::{
        fields::{
            Calendar, CalendarDate, ColorPicker, DatePicker, DatePickerLabels, DateRange,
            HourCycle, OtpInput, Question, Questionnaire, RgbColor, Time, TimeField,
            TimeFieldLabels,
        },
        Button, InputGroup, NumberInput, Rating, Speech, Step, Stepper, TextInput, Textarea,
    },
    shared::speech::{SpeechAttempt, SpeechError, SpeechRecognizer, SpeechState},
};
use foundation_ui_runtime::{
    action::{
        ActionError, ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError,
    },
    view::{template_types::Html, typed_action_reference, RenderPlatform},
};
use foundation_ui_wire::{MountSurface, NodeKind};

use super::{
    sample_actions::{self, Family, Update},
    Category, Panel, Site,
};
use crate::document::{input_error, with_state, Document};

#[derive(Debug)]
pub(super) struct State {
    calendar: [Option<CalendarDate>; 4],
    calendar_navigation: [CalendarNavigation; 4],
    calendar_focus: Option<(CalendarExample, CalendarView)>,
    color: Option<ColorPicker>,
    date: PickerGallery,
    email: String,
    bio: String,
    birthday: String,
    label_below: bool,
    group_draft: String,
    group_search_count: u32,
    number: numbers::Numbers,
    otp_entered: usize,
    questionnaire: Option<Questionnaire>,
    questionnaire_note: String,
    questionnaire_error: bool,
    rating: usize,
    speech: SpeechState,
    speech_attempt: Option<SpeechAttempt>,
    speech_revision: u64,
    stepper: StepperSample,
    notes: String,
    chat: String,
    chat_count: u32,
    time: Option<TimeField>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            calendar: [None; 4],
            calendar_navigation: [CalendarNavigation::DEFAULT; 4],
            calendar_focus: None,
            color: None,
            date: PickerGallery::default(),
            email: String::new(),
            bio: "Platform engineer".into(),
            birthday: "1995-05-10".into(),
            label_below: false,
            group_draft: "Initial text".into(),
            group_search_count: 0,
            number: numbers::Numbers::default(),
            otp_entered: 0,
            questionnaire: None,
            questionnaire_note: String::new(),
            questionnaire_error: false,
            rating: 2,
            speech: SpeechState::default(),
            speech_attempt: None,
            speech_revision: 0,
            stepper: StepperSample::default(),
            notes: String::new(),
            chat: String::new(),
            chat_count: 0,
            time: None,
        }
    }
}

fn named<const SERVER: bool>(name: &'static str, label: &'static str) -> TextInput {
    TextInput::new(name, label).with_change(action::<SERVER>())
}

fn date(year: u16, month: u8, day: u8) -> CalendarDate {
    CalendarDate::new(year, month, day).expect("Use a valid sample date")
}

#[derive(Clone, Copy, Debug)]
struct Month {
    year: u16,
    number: u8,
    days: u8,
    leading: usize,
}

impl Month {
    const KEYS: [&str; 12] = [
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

    const fn new(year: u16, number: u8) -> Self {
        let Some(first) = CalendarDate::new(year, number, 1) else {
            panic!("Use a valid calendar month");
        };
        let mut days = 31;
        while CalendarDate::new(year, number, days).is_none() {
            days -= 1;
        }
        Self {
            year,
            number,
            days,
            leading: ((first.day_number() + 1) % 7) as usize,
        }
    }

    fn offset(self, months: i32) -> Option<Self> {
        let index = (i32::from(self.year) - 1) * 12 + i32::from(self.number) - 1;
        let index = index.checked_add(months)?;
        if !(0..9999 * 12).contains(&index) {
            return None;
        }
        let year = u16::try_from(index / 12 + 1).ok()?;
        let month = u8::try_from(index % 12 + 1).ok()?;
        Some(Self::new(year, month))
    }

    fn key(self) -> &'static str {
        Self::KEYS[usize::from(self.number - 1)]
    }

    fn label(self, ctx: &Ctx) -> Cow<'static, str> {
        match self.number {
            1 => foundation_i18n::text!(ctx, "January"),
            2 => foundation_i18n::text!(ctx, "February"),
            3 => foundation_i18n::text!(ctx, "March"),
            4 => foundation_i18n::text!(ctx, "April"),
            5 => foundation_i18n::text!(ctx, "May"),
            6 => foundation_i18n::text!(ctx, "June"),
            7 => foundation_i18n::text!(ctx, "July"),
            8 => foundation_i18n::text!(ctx, "August"),
            9 => foundation_i18n::text!(ctx, "September"),
            10 => foundation_i18n::text!(ctx, "October"),
            11 => foundation_i18n::text!(ctx, "November"),
            _ => foundation_i18n::text!(ctx, "December"),
        }
    }
}

const MONTHS: [Month; 3] = [
    Month::new(2028, 2),
    Month::new(2028, 3),
    Month::new(2028, 4),
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CalendarExample {
    TwoMonths,
    Single,
    Multiple,
    Disabled,
}

impl CalendarExample {
    const ALL: [Self; 4] = [
        Self::Single,
        Self::Multiple,
        Self::Disabled,
        Self::TwoMonths,
    ];

    fn for_site(site: Site) -> &'static [Self] {
        match site {
            Site::Preview => &[Self::TwoMonths],
            Site::Detail => &Self::ALL,
        }
    }

    const fn section(self) -> &'static str {
        match self {
            Self::TwoMonths => "calendar-travel",
            _ => self.name(),
        }
    }

    const fn reset(self) -> &'static str {
        match self {
            Self::TwoMonths => "reset",
            Self::Single => "reset-single",
            Self::Multiple => "reset-multiple",
            Self::Disabled => "reset-disabled",
        }
    }

    fn title(self, ctx: &Ctx) -> Cow<'static, str> {
        match self {
            Self::TwoMonths => foundation_i18n::text!(ctx, "Two months"),
            Self::Single => foundation_i18n::text!(ctx, "Single month"),
            Self::Multiple => foundation_i18n::text!(ctx, "Multiple months"),
            Self::Disabled => foundation_i18n::text!(ctx, "Disabled dates"),
        }
    }

    fn description(self, ctx: &Ctx) -> Cow<'static, str> {
        match self {
            Self::TwoMonths => foundation_i18n::text!(ctx, "Choose an available travel day."),
            Self::Single => foundation_i18n::text!(ctx, "Single-date selection."),
            Self::Multiple => foundation_i18n::text!(ctx, "Three months shown together."),
            Self::Disabled => foundation_i18n::text!(ctx, "Recurring unavailable weekdays."),
        }
    }

    const fn name(self) -> &'static str {
        match self {
            Self::TwoMonths => "calendar-days",
            Self::Single => "calendar-single",
            Self::Multiple => "calendar-multiple",
            Self::Disabled => "calendar-disabled",
        }
    }

    fn months(self, first: Month) -> Vec<Month> {
        match self {
            Self::TwoMonths => MONTHS[..2].to_vec(),
            Self::Single | Self::Disabled => vec![first],
            Self::Multiple => (0..3).filter_map(|offset| first.offset(offset)).collect(),
        }
    }

    fn step(self, first: Month, distance: i32) -> Option<Month> {
        if matches!(self, Self::TwoMonths) {
            return None;
        }
        let next = first.offset(distance)?;
        let end = next.offset(if matches!(self, Self::Multiple) { 2 } else { 0 })?;
        (next.year >= CalendarNavigation::FIRST_YEAR && end.year <= CalendarNavigation::LAST_YEAR)
            .then_some(next)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CalendarView {
    Days,
    Months,
    Years,
}

#[derive(Clone, Copy, Debug)]
struct CalendarNavigation {
    first: Month,
    view: CalendarView,
    first_year: u16,
}

impl CalendarNavigation {
    const FIRST_YEAR: u16 = 1978;
    const LAST_YEAR: u16 = 2077;
    const YEARS_PER_PAGE: u16 = 20;
    const DEFAULT: Self = Self {
        first: MONTHS[0],
        view: CalendarView::Days,
        first_year: 2018,
    };

    fn page_start(year: u16) -> u16 {
        Self::FIRST_YEAR + ((year - Self::FIRST_YEAR) / Self::YEARS_PER_PAGE) * Self::YEARS_PER_PAGE
    }

    fn last_year(self) -> u16 {
        self.first_year + Self::YEARS_PER_PAGE - 1
    }

    fn can_step(self, example: CalendarExample, forward: bool) -> bool {
        match self.view {
            CalendarView::Days => example
                .step(self.first, if forward { 1 } else { -1 })
                .is_some(),
            CalendarView::Months => false,
            CalendarView::Years if forward => self.last_year() < Self::LAST_YEAR,
            CalendarView::Years => self.first_year > Self::FIRST_YEAR,
        }
    }

    fn step(&mut self, example: CalendarExample, forward: bool) -> Option<()> {
        if !self.can_step(example, forward) {
            return None;
        }
        if self.view == CalendarView::Days {
            self.first = example.step(self.first, if forward { 1 } else { -1 })?;
        } else if forward {
            self.first_year += Self::YEARS_PER_PAGE;
        } else {
            self.first_year -= Self::YEARS_PER_PAGE;
        }
        Some(())
    }

    fn show_picker(&mut self, example: CalendarExample, view: CalendarView) -> Option<()> {
        if !matches!(example, CalendarExample::Single | CalendarExample::Disabled) {
            return None;
        }
        self.view = if self.view == view {
            CalendarView::Days
        } else {
            view
        };
        if self.view == CalendarView::Years {
            self.first_year = Self::page_start(self.first.year);
        }
        Some(())
    }

    fn choose(&mut self, command: &str) -> Option<CalendarView> {
        let (target, value) = command.split_once('-')?;
        let old_view = self.view;
        self.first = match (old_view, target) {
            (CalendarView::Months, "month") => {
                let month = value
                    .parse()
                    .ok()
                    .filter(|month| (1..=12).contains(month))?;
                Month::new(self.first.year, month)
            }
            (CalendarView::Years, "year") => {
                let year = value
                    .parse()
                    .ok()
                    .filter(|year| (self.first_year..=self.last_year()).contains(year))?;
                Month::new(year, self.first.number)
            }
            _ => return None,
        };
        self.view = CalendarView::Days;
        Some(old_view)
    }
}

fn month_dates(month: Month) -> impl Iterator<Item = (CalendarDate, String)> {
    (1..=month.days).map(move |day| (date(month.year, month.number, day), day.to_string()))
}

fn blocked_day() -> CalendarDate {
    date(2028, 3, 2)
}

fn calendar(
    example: CalendarExample,
    action: String,
    selected: Option<CalendarDate>,
    visible: Month,
) -> Calendar {
    let mut calendar = Calendar::new(example.name(), "Travel days", action);
    calendar = match example {
        CalendarExample::TwoMonths => calendar
            .with_bounds(DateRange::new(date(2028, 2, 1), date(2028, 3, 31)))
            .with_disabled([blocked_day()]),
        CalendarExample::Disabled => calendar.with_disabled(
            month_dates(visible)
                .map(|(day, _)| day)
                .filter(|day| matches!((day.day_number() + 1) % 7, 0 | 3 | 6)),
        ),
        CalendarExample::Single | CalendarExample::Multiple => calendar,
    };
    if let Some(selected) = selected {
        calendar.select(selected);
    }
    calendar
}

// All presets use 8 March 2028. The sample stays the same on every host.
const SINGLE_PRESETS: &[(u8, &str)] = &[(1, "Yesterday"), (7, "Last Week"), (30, "Last Month")];
const RANGE_PRESETS: &[(u8, &str)] = &[
    (7, "Last 7 Days"),
    (14, "Last 14 Days"),
    (30, "Last 30 Days"),
    (90, "Last 90 Days"),
];
const PICKER_SIZES: [&str; 4] = ["xsmall", "small", "medium", "large"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PickerExample {
    Single,
    Minute,
    Seconds,
    Twelve,
    Interval,
    Excluded,
    Custom,
    Filled,
    Empty,
    Birthday,
    Plain,
}

impl PickerExample {
    const ALL: [Self; 11] = [
        Self::Single,
        Self::Minute,
        Self::Seconds,
        Self::Twelve,
        Self::Interval,
        Self::Excluded,
        Self::Custom,
        Self::Filled,
        Self::Empty,
        Self::Birthday,
        Self::Plain,
    ];

    fn name(self) -> &'static str {
        match self {
            Self::Single => "date-picker-default",
            Self::Minute => "date-picker-minute",
            Self::Seconds => "date-picker-seconds",
            Self::Twelve => "date-picker-twelve",
            Self::Interval => "date-picker-interval",
            Self::Excluded => "date-picker-excluded",
            Self::Custom => "date-picker-custom",
            Self::Filled => "date-picker-filled",
            Self::Empty => "date-picker-range",
            Self::Birthday => "date-picker-birthday",
            Self::Plain => "date-picker-plain",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Single => "Choose a date",
            Self::Minute => "Date and time",
            Self::Seconds => "With seconds",
            Self::Twelve => "12-hour clock",
            Self::Interval => "March 8 through 13 only",
            Self::Excluded => "Exclude March 8 through 15",
            Self::Custom => "Exclude the first five days",
            Self::Filled => "Choose a date range",
            Self::Empty => "Range mode picker",
            Self::Birthday => "Select birthday",
            Self::Plain => "Without appearance",
        }
    }

    fn presets(self) -> &'static [(u8, &'static str)] {
        match self {
            Self::Single => SINGLE_PRESETS,
            Self::Filled | Self::Empty => RANGE_PRESETS,
            _ => &[],
        }
    }

    fn months(self) -> &'static [Month] {
        match self {
            Self::Filled | Self::Empty => &MONTHS[..2],
            _ => &MONTHS[1..2],
        }
    }

    fn clearable(self) -> bool {
        matches!(
            self,
            Self::Single
                | Self::Seconds
                | Self::Twelve
                | Self::Filled
                | Self::Empty
                | Self::Birthday
        )
    }

    fn editor(self, action: String) -> PickerEditor {
        let name = self.name();
        let march = |day| date(2028, 3, day);
        let mut picker = if matches!(self, Self::Filled | Self::Empty) {
            DatePicker::range(name, self.label(), action.clone())
        } else {
            DatePicker::date(name, self.label(), action.clone())
        };
        picker = match self {
            Self::Single => {
                picker.with_disabled((1..=31).map(march).filter(|day| day.day_number() % 7 >= 5))
            }
            Self::Interval => picker.with_bounds(DateRange::new(march(8), march(13))),
            Self::Excluded => picker.with_disabled((8..=15).map(march)),
            Self::Custom => picker.with_disabled((1..=5).map(march)),
            Self::Empty => picker.with_disabled([blocked_day()]),
            Self::Birthday => {
                picker.with_bounds(DateRange::new(date(1927, 1, 1), date(2028, 12, 31)))
            }
            _ => picker,
        };
        let time = matches!(self, Self::Minute | Self::Seconds | Self::Twelve).then(|| {
            let mut field = TimeField::new(
                format!("{name}-time"),
                self.label(),
                Time::new(9, 0, 0).unwrap(),
                action,
            );
            field.set_seconds(self == Self::Seconds);
            if self == Self::Twelve {
                field.set_hour_cycle(HourCycle::Twelve);
            }
            field
        });
        PickerEditor { picker, time }
    }

    fn initial(self, action: String) -> PickerEditor {
        let mut editor = self.editor(action);
        let day = match self {
            Self::Excluded => 7,
            Self::Single | Self::Minute | Self::Interval | Self::Custom | Self::Filled => 8,
            _ => return editor,
        };
        assert!(editor.commit(
            date(2028, 3, day),
            (self == Self::Filled).then(|| date(2028, 3, 12))
        ));
        editor
    }
}

#[derive(Debug, Clone)]
struct PickerEditor {
    picker: DatePicker,
    time: Option<TimeField>,
}

impl PickerEditor {
    fn commit(&mut self, start: CalendarDate, end: Option<CalendarDate>) -> bool {
        self.picker.open()
            && self.picker.select(start)
            && end.is_none_or(|day| self.picker.select(day))
            && self.picker.confirm()
    }

    fn value(&self, full_time: bool) -> Option<String> {
        let range = self.picker.committed()?;
        let Some(mut time) = self.time.clone() else {
            return Some(range.to_string());
        };
        if full_time {
            time.set_seconds(true);
            time.set_hour_cycle(HourCycle::TwentyFour);
        }
        Some(format!("{range} {}", time.display()))
    }
}

#[derive(Debug, Default)]
struct PickerGallery {
    editors: std::collections::BTreeMap<&'static str, PickerEditor>,
    size: Option<&'static str>,
    changes: u64,
    result: String,
    time_result: String,
}

impl PickerGallery {
    fn change(&mut self, field: &str, value: &str, event: &str, action: String) -> ActionResult {
        if field == "date-picker-size" {
            let size = PICKER_SIZES
                .into_iter()
                .find(|size| *size == value)
                .ok_or_else(|| input_error("Choose a picker size"))?;
            self.size = Some(size);
            return Ok(());
        }
        let example = PickerExample::ALL
            .into_iter()
            .find(|example| example.name() == field)
            .ok_or_else(|| input_error("Choose a date picker"))?;
        let editor = self
            .editors
            .entry(example.name())
            .or_insert_with(|| example.initial(action.clone()));
        let changed = match (event, value) {
            ("submit", _) => {
                // The control keeps invalid text visible until the user corrects it.
                if let Ok(day) = value.parse::<CalendarDate>() {
                    if (example == PickerExample::Single && day.day_number() % 7 >= 5)
                        || (example == PickerExample::Custom && day.day() <= 5)
                    {
                        editor.picker = editor.picker.clone().with_disabled([day]);
                    }
                }
                editor.picker.edit_date(value);
                return Ok(());
            }
            ("tap", DatePicker::OPEN) if editor.picker.open() => false,
            ("tap", DatePicker::CANCEL) if editor.picker.cancel() => false,
            ("tap", DatePicker::CONFIRM) if editor.picker.confirm() => true,
            ("tap", "clear") if example.clearable() => {
                *editor = example.editor(action);
                true
            }
            ("tap", preset) if preset.starts_with("last-") => {
                let start = match preset {
                    "last-1" => date(2028, 3, 7),
                    "last-7" => date(2028, 3, 1),
                    "last-14" => date(2028, 2, 23),
                    "last-30" => date(2028, 2, 7),
                    "last-90" => date(2027, 12, 9),
                    _ => return Err(input_error("Choose a preset")),
                };
                let mut next = example.editor(action);
                let end = matches!(example, PickerExample::Filled | PickerExample::Empty)
                    .then(|| date(2028, 3, 8));
                if !next.commit(start, end) {
                    return Err(input_error("Use a valid preset"));
                }
                *editor = next;
                true
            }
            _ if value.contains(':') => {
                let time = editor
                    .time
                    .as_mut()
                    .ok_or_else(|| input_error("Choose a time field"))?;
                time.step_from_action(value) || time.set_segment_from_action(value)
            }
            ("tap", _) => {
                let day = value
                    .parse()
                    .map_err(|_| input_error("Choose a calendar day"))?;
                if !editor.picker.select(day) {
                    return Err(input_error("Choose an available day"));
                }
                false
            }
            _ => return Err(input_error("Choose a date action")),
        };
        if changed {
            self.changes += 1;
            let result = editor.value(true).unwrap_or_default();
            if editor.time.is_some() {
                self.time_result = result;
            } else if !example.presets().is_empty() {
                self.result = result;
            }
        }
        Ok(())
    }
}

#[derive(Clone, Copy)]
enum MonthLayout {
    Preview { first_day: u8 },
    Detail,
    Compact,
    Horizontal,
}

fn month_layout(
    calendar: &mut Html,
    ctx: &Ctx,
    prefix: &str,
    months: &[Month],
    layout: MonthLayout,
    example: Option<&str>,
) {
    let mut days = std::mem::take(&mut calendar.children).into_iter();
    let (layout_class, month_class) = month_classes(layout);
    crate::catalog::sample_class(calendar, layout_class);
    let (grid_class, weekday_class) = if example.is_some() {
        (
            "explorer-calendar-grid explorer-calendar-plain-grid",
            "explorer-calendar-weekday explorer-calendar-plain-center",
        )
    } else {
        ("explorer-calendar-grid", "explorer-calendar-weekday")
    };
    let headings = [
        foundation_i18n::text!(ctx, "Sun"),
        foundation_i18n::text!(ctx, "Mon"),
        foundation_i18n::text!(ctx, "Tue"),
        foundation_i18n::text!(ctx, "Wed"),
        foundation_i18n::text!(ctx, "Thu"),
        foundation_i18n::text!(ctx, "Fri"),
        foundation_i18n::text!(ctx, "Sat"),
    ];
    for month in months {
        let month_label = month.label(ctx);
        let year = month.year.to_string();
        let name = foundation_i18n::text!(
            ctx,
            "{month} {year}",
            month = month_label.as_ref(),
            year = year.as_str()
        );
        let (leading, days_in_view) = match layout {
            MonthLayout::Preview { first_day } => {
                let start = usize::from(first_day - 1);
                (
                    (month.leading + start) % 7,
                    (usize::from(month.days) - start).min(4),
                )
            }
            _ => (month.leading, usize::from(month.days)),
        };
        let headings = headings
            .iter()
            .cloned()
            .map(|day| {
                foundation_ui_runtime::html! { <Text class={weekday_class}>{day}</Text> }
            })
            .collect::<Vec<_>>();
        let mut cells = (0..leading)
            .map(|_| foundation_ui_runtime::html! { <Stack class="explorer-calendar-empty"/> })
            .collect::<Vec<_>>();
        let styled_days = days.by_ref().take(days_in_view).map(|mut button| {
            if let Some(value) = button
                .attributes
                .iter_mut()
                .find_map(|(name, value)| (name.name() == Some("a11y_label")).then_some(value))
            {
                let number = value.to_string();
                *value = if let Some(example) = example {
                    let day = foundation_i18n::text!(
                        ctx,
                        "{month}, day {number}",
                        month = name.as_ref(),
                        number = number.as_str()
                    );
                    format!("{example}: {day}").into()
                } else {
                    format!("{name}, day {number}").into()
                };
            }
            let selected = button
                .attributes
                .iter()
                .any(|(name, value)| name.name() == Some("checked") && value.as_ref() == "true");
            crate::catalog::sample_class(&mut button, "explorer-calendar-day");
            if example.is_some() {
                button = sample_actions::with_class(button, "explorer-calendar-plain-day");
                if button.attributes.iter().any(|(name, value)| {
                    name.name() == Some("enabled") && value.as_ref() == "false"
                }) {
                    button = sample_actions::with_class(button, "explorer-calendar-unavailable");
                }
            }
            if selected {
                button = sample_actions::with_class(button, "explorer-calendar-day-selected");
            }
            button
        });
        cells.extend(styled_days);
        let title_class = if example.is_some() {
            "explorer-calendar-month-title explorer-calendar-plain-center"
        } else {
            "explorer-calendar-month-title"
        };
        let region = format!("{prefix}-{}", month.key());
        calendar.children.push(foundation_ui_runtime::html! {
            <Stack id={region} class={month_class}>
                <Text class={title_class}>{name}</Text>
                <Stack class={grid_class}>{headings}{cells}</Stack>
            </Stack>
        });
    }
}

fn style_picker_calendar(node: &mut Html, ctx: &Ctx, prefix: &str, months: &[Month]) {
    if let Some("Modal") = node.tag.as_ref().and_then(|tag| tag.name()) {
        crate::catalog::sample_class(node, "explorer-calendar-modal");
        node.attributes.push(("width".into(), "94%".into()));
    }
    let calendar = node
        .attributes
        .iter()
        .any(|(name, value)| name.name() == Some("id") && value.as_ref() == prefix);
    if calendar {
        month_layout(
            node,
            ctx,
            prefix,
            months,
            if months.len() == 1 {
                MonthLayout::Compact
            } else {
                MonthLayout::Detail
            },
            None,
        );
    } else {
        for child in &mut node.children {
            style_picker_calendar(child, ctx, prefix, months);
        }
    }
}

fn colors() -> [(&'static str, &'static str, RgbColor); 2] {
    [
        ("blue", "Blue", RgbColor::parse("#2457c5").unwrap()),
        ("red", "Red", RgbColor::parse("#a32439").unwrap()),
    ]
}

fn color_picker(action: String) -> ColorPicker {
    ColorPicker::new("color-picker-accent", "Accent color", colors()[0].2, action)
}

fn otp(action: impl Into<Cow<'static, str>>) -> OtpInput {
    OtpInput::new(
        "otp-input-code",
        "Sign-in code",
        NonZeroUsize::new(6).unwrap(),
        action,
    )
}

fn questionnaire(action: String) -> Questionnaire {
    let mut form = Questionnaire::new(
        "questionnaire-profile",
        "Profile",
        [
            Question::required("contact", "Contact")
                .with_choice("email", "Email")
                .with_choice("phone", "Phone"),
            Question::required("reason", "Reason"),
        ],
        action,
    );
    form.answer("contact", "email");
    form.answer("reason", "Project review");
    form
}

fn time_field(name: &'static str, label: &'static str, action: String, enabled: bool) -> TimeField {
    let mut time = TimeField::new(name, label, Time::new(9, 59, 0).unwrap(), action);
    time.set_seconds(true);
    time.set_enabled(enabled);
    time
}

fn time_labels() -> TimeFieldLabels {
    TimeFieldLabels {
        hour: "Hours".into(),
        minute: "Minutes".into(),
        second: "Seconds".into(),
    }
}

struct Commands;

impl Family for Commands {
    const ACTION: &'static str = "explorer_forms_command";

    fn change(
        document: &mut Document,
        key: &str,
        command: &str,
    ) -> Result<Update, foundation_errstacks::ErrorTrace<ActionError>> {
        let state = &mut document.panel_state.forms_samples;
        match (key, command) {
            ("Form", "labels") => state.label_below = !state.label_below,
            ("Stepper", "axis") => state.stepper.vertical = !state.stepper.vertical,
            ("Stepper", "disabled") => state.stepper.disabled = !state.stepper.disabled,
            ("Questionnaire", "error") => {
                state.questionnaire_error = true;
                if let Some(form) = &mut state.questionnaire {
                    form.external_error("reason", "Enter more detail");
                }
            }
            ("InputGroup", "clear") => state.group_draft.clear(),
            ("InputGroup", "search") => {
                state.group_search_count = state.group_search_count.saturating_add(1);
            }
            ("InputGroup", "reset") => {
                state.group_draft = State::default().group_draft;
                state.group_search_count = 0;
            }
            ("Calendar", command) => change_calendar_navigation(state, command)
                .ok_or_else(|| input_error("Choose an available calendar command"))?,
            ("ColorPicker", "reset") => state.color = None,
            ("DatePicker", "reset") => state.date = PickerGallery::default(),
            ("Form", "reset") => {
                state.email.clear();
                state.bio = State::default().bio;
                state.birthday = State::default().birthday;
                state.label_below = false;
            }
            ("NumberInput", "reset") => state.number = State::default().number,
            ("OtpInput", "reset") => state.otp_entered = 0,
            ("Questionnaire", "reset") => {
                state.questionnaire = None;
                state.questionnaire_note.clear();
                state.questionnaire_error = false;
            }
            ("Rating", "reset") => state.rating = State::default().rating,
            ("Stepper", "reset") => state.stepper = StepperSample::default(),
            ("Stepper", command) => {
                state.stepper.size = STEP_SIZES
                    .iter()
                    .find(|(name, _, _)| *name == command)
                    .ok_or_else(|| input_error("Choose a step size"))?;
            }
            ("Speech", "reset") => {
                state.speech = SpeechState::default();
                state.speech_attempt = None;
                state.speech_revision = state.speech_revision.saturating_add(1);
            }
            ("Textarea", "reset") => {
                state.notes.clear();
                state.chat.clear();
                state.chat_count = 0;
            }
            ("TimeField", "reset") => state.time = None,
            _ => return Err(input_error("Use a named forms command")),
        }
        Ok(Update::Replace)
    }
}

fn change_calendar_navigation(state: &mut State, command: &str) -> Option<()> {
    state.calendar_focus = None;
    if let Some(example) = CalendarExample::ALL
        .into_iter()
        .find(|example| example.reset() == command)
    {
        let index = example as usize;
        state.calendar[index] = None;
        state.calendar_navigation[index] = CalendarNavigation::DEFAULT;
        return Some(());
    }
    let (section, command) = command.split_once('-')?;
    let example = CalendarExample::ALL
        .into_iter()
        .find(|example| example.section().strip_prefix("calendar-") == Some(section))?;
    let navigation = &mut state.calendar_navigation[example as usize];
    match command {
        "previous" => navigation.step(example, false),
        "next" => navigation.step(example, true),
        "month" => navigation.show_picker(example, CalendarView::Months),
        "year" => navigation.show_picker(example, CalendarView::Years),
        command => {
            let view = navigation.choose(command.strip_prefix("pick-")?)?;
            state.calendar_focus = Some((example, view));
            Some(())
        }
    }
}

fn calendar_arrow<const SERVER: bool>(
    ctx: &Ctx,
    example: CalendarExample,
    navigation: CalendarNavigation,
    forward: bool,
) -> Html {
    let section = example
        .section()
        .strip_prefix("calendar-")
        .expect("Name the example");
    let action = if forward { "next" } else { "previous" };
    let label = match (navigation.view, forward) {
        (CalendarView::Years, false) => foundation_i18n::text!(ctx, "Previous years"),
        (CalendarView::Years, true) => foundation_i18n::text!(ctx, "Next years"),
        (_, false) => foundation_i18n::text!(ctx, "Previous month"),
        (_, true) => foundation_i18n::text!(ctx, "Next month"),
    };
    let rtl = ctx
        .get::<foundation_i18n::RenderLanguage>()
        .is_some_and(|locale| locale.language() == "ar");
    let mut button = sample_actions::button::<SERVER, Commands>(
        "Calendar",
        &format!("{section}-{action}"),
        label,
    )
    .with_utility_classes("explorer-calendar-arrow")
    .render(navigation.can_step(example, forward));
    if let Some(face) = button.children.first_mut() {
        face.text = Some(if forward == rtl { "‹" } else { "›" }.into());
    }
    button
}

fn calendar_navigation_bar<const SERVER: bool>(
    ctx: &Ctx,
    example: CalendarExample,
    navigation: CalendarNavigation,
    requested_focus: Option<(CalendarExample, CalendarView)>,
) -> Option<Html> {
    if matches!(example, CalendarExample::TwoMonths) {
        return None;
    }
    let previous = calendar_arrow::<SERVER>(ctx, example, navigation, false);
    let next = calendar_arrow::<SERVER>(ctx, example, navigation, true);
    let selectors = (!matches!(example, CalendarExample::Multiple))
        .then(|| {
            let section = example
                .section()
                .strip_prefix("calendar-")
                .expect("Name the example");
            let selector = |name, label: Cow<'static, str>, view| {
                let focus = if requested_focus == Some((example, view)) {
                    "explorer-calendar-selector focus-on-update"
                } else {
                    "explorer-calendar-selector"
                };
                sample_actions::button::<SERVER, Commands>(
                    "Calendar",
                    &format!("{section}-{name}"),
                    label,
                )
                .with_selected(navigation.view == view)
                .with_utility_classes(focus)
                .render(true)
            };
            let month = selector("month", navigation.first.label(ctx), CalendarView::Months);
            let year = selector(
                "year",
                navigation.first.year.to_string().into(),
                CalendarView::Years,
            );
            let year_first = ctx
                .get::<foundation_i18n::RenderLanguage>()
                .is_some_and(|locale| locale.language() == "ja");
            if year_first {
                [year, month]
            } else {
                [month, year]
            }
        })
        .into_iter()
        .flatten()
        .collect::<Vec<_>>();
    let class = if matches!(example, CalendarExample::Multiple) {
        "explorer-calendar-navigation explorer-calendar-navigation-wide"
    } else {
        "explorer-calendar-navigation explorer-calendar-navigation-compact"
    };
    Some(foundation_ui_runtime::html! {
        <Stack class={class} axis="horizontal" spacing="8">
            {previous}{selectors}{next}
        </Stack>
    })
}

fn calendar_picker<const SERVER: bool>(
    ctx: &Ctx,
    example: CalendarExample,
    navigation: CalendarNavigation,
) -> Option<Html> {
    let (class, heading, options) = match navigation.view {
        CalendarView::Days => return None,
        CalendarView::Months => (
            "explorer-calendar-picker-months",
            foundation_i18n::text!(ctx, "Choose a month"),
            (1..=12)
                .map(|value| {
                    (
                        value,
                        Month::new(
                            navigation.first.year,
                            u8::try_from(value).expect("Use a month"),
                        )
                        .label(ctx),
                    )
                })
                .collect::<Vec<_>>(),
        ),
        CalendarView::Years => (
            "explorer-calendar-picker-years",
            foundation_i18n::text!(ctx, "Choose a year"),
            (navigation.first_year..=navigation.last_year())
                .map(|value| (value, value.to_string().into()))
                .collect::<Vec<_>>(),
        ),
    };
    let section = example
        .section()
        .strip_prefix("calendar-")
        .expect("Name the example");
    let (target, selected) = if navigation.view == CalendarView::Months {
        ("month", u16::from(navigation.first.number))
    } else {
        ("year", navigation.first.year)
    };
    let options = options
        .into_iter()
        .map(|(value, label)| {
            sample_actions::button::<SERVER, Commands>(
                "Calendar",
                &format!("{section}-pick-{target}-{value}"),
                label,
            )
            .with_selected(value == selected)
            .with_utility_classes("explorer-calendar-selector")
            .render(true)
        })
        .collect::<Vec<_>>();
    let name = format!("{}-picker", example.section());
    Some(foundation_ui_runtime::html! {
        <Stack id={name} class="explorer-calendar-picker" a11y_label={heading.clone()}>
            <Text>{heading}</Text>
            <Stack class={class}>{options}</Stack>
        </Stack>
    })
}

fn calendar_control<const SERVER: bool>(
    state: &State,
    ctx: &Ctx,
    site: Site,
    action: String,
) -> Html {
    if matches!(site, Site::Preview) {
        let example = CalendarExample::TwoMonths;
        let selected = state.calendar[example as usize];
        let (visible, first_day) = selected.map_or((MONTHS[1], 1), |day| {
            let visible = Month::new(day.year(), day.month());
            let weekday = u8::try_from((day.day_number() + 1) % 7).expect("Use a weekday");
            (visible, day.day() - weekday.min(3).min(day.day() - 1))
        });
        let dates = month_dates(visible)
            .skip(usize::from(first_day - 1))
            .take(4);
        let mut preview = calendar(example, action, selected, visible).render(dates);
        month_layout(
            &mut preview,
            ctx,
            example.name(),
            &[visible],
            MonthLayout::Preview { first_day },
            None,
        );
        return preview;
    }
    let sections = CalendarExample::ALL.into_iter().map(|example| {
        let title = example.title(ctx);
        let description = example.description(ctx);
        let navigation = state.calendar_navigation[example as usize];
        let first = navigation.first;
        let month_controls = calendar_navigation_bar::<SERVER>(ctx, example, navigation, state.calendar_focus);
        let view = calendar_picker::<SERVER>(ctx, example, navigation).unwrap_or_else(|| {
            let months = example.months(first);
            let mut view = calendar(example, action.clone(), state.calendar[example as usize], first)
                .render(months.iter().copied().flat_map(month_dates));
            let layout = match example {
                CalendarExample::Multiple => MonthLayout::Horizontal,
                CalendarExample::TwoMonths => MonthLayout::Detail,
                _ => MonthLayout::Compact,
            };
            month_layout(&mut view, ctx, example.name(), &months, layout, Some(&title));
            if matches!(example, CalendarExample::Multiple) {
                foundation_ui_runtime::html! {
                    <Stack class="explorer-calendar-track">
                        <Scroll id="calendar-multiple-viewport" class="scrollbar-horizontal preserve-viewport explorer-calendar-viewport">
                            {view}
                        </Scroll>
                    </Stack>
                }
            } else {
                view
            }
        });
        let section = example.section();
        let section_id = format!("{section}-section");
        let heading = format!("{section}-heading");
        let frame = format!("{section}-frame");
        let reset = sample_actions::button::<SERVER, Commands>(
            "Calendar", example.reset(), foundation_i18n::text!(ctx, "Reset example"),
        ).render(true);
        foundation_ui_runtime::html! {
            <Stack id={section_id} class="explorer-calendar-section">
                <Text id={heading} class="explorer-calendar-heading">{title}</Text>
                <Text class="explorer-calendar-explanation">{description}</Text>
                <Stack id={frame} class="explorer-calendar-frame">{month_controls}{view}</Stack>
                {reset}
            </Stack>
        }
    }).collect::<Vec<_>>();
    foundation_ui_runtime::html! { <Stack class="explorer-calendar-sections">{sections}</Stack> }
}

fn picker_field<T>(
    site: Site,
    document: &Document,
    event: &Interaction<T>,
) -> Option<&'static str> {
    let owns = |name: &str| site.owns(document, name, event);
    let value = event.input_value.as_str();
    if PICKER_SIZES.contains(&value) && owns(&format!("date-picker-size-{value}")) {
        return Some("date-picker-size");
    }
    PickerExample::ALL
        .into_iter()
        .map(PickerExample::name)
        .find(|name| {
            if event.event_name == "submit" {
                return owns(name);
            }
            if value.parse::<CalendarDate>().is_ok() {
                return owns(&format!("{name}-calendar-{value}"));
            }
            if let Some((part, _)) = value.split_once(':') {
                return owns(&format!("{name}-time-{part}"));
            }
            owns(&format!("{name}-{value}"))
        })
}

fn picker_view(
    gallery: &PickerGallery,
    ctx: &Ctx,
    example: PickerExample,
    action: &str,
    preview: bool,
) -> Html {
    let name = example.name();
    let editor = gallery
        .editors
        .get(name)
        .cloned()
        .unwrap_or_else(|| example.initial(action.to_owned()));
    let months = example.months();
    let mut control = editor.picker.render_picker(
        DatePickerLabels {
            open: if preview {
                "Choose dates"
            } else {
                example.label()
            }
            .into(),
            confirm: "Confirm".into(),
            cancel: "Cancel".into(),
        },
        months.iter().copied().flat_map(month_dates),
    );
    style_picker_calendar(&mut control, ctx, &format!("{name}-calendar"), months);
    if preview {
        return control;
    }
    let size = gallery.size.unwrap_or("medium");
    let opener = control
        .children
        .first_mut()
        .expect("The picker includes an opener");
    crate::catalog::sample_class(opener, &format!("explorer-date-picker-{size}"));
    if example == PickerExample::Plain {
        crate::catalog::sample_class(opener, "explorer-date-picker-plain");
    }
    let empty = if example == PickerExample::Filled {
        "Range mode picker"
    } else {
        example.label()
    };
    let value = editor.value(false).unwrap_or_else(|| empty.to_owned());
    let value_id = format!("{name}-value");
    let time = editor
        .time
        .as_ref()
        .filter(|_| editor.picker.committed().is_some())
        .map(|field| field.render_segmented(time_labels()));
    let presets = example
        .presets()
        .iter()
        .map(|(days, label)| {
            Button::new(format!("{name}-last-{days}"), *label, action.to_owned())
                .with_value(format!("last-{days}"))
                .render(true)
        })
        .collect::<Vec<_>>();
    let clear = example.clearable().then(|| {
        Button::new(format!("{name}-clear"), "Clear", action.to_owned())
            .with_value("clear")
            .render(editor.picker.committed().is_some())
    });
    foundation_ui_runtime::html! {
        <Stack class="explorer-calendar-section">
            {control}<Text id={value_id}>{value}</Text>{time}
            <Stack class="explorer-date-picker-actions">{presets}{clear}</Stack>
        </Stack>
    }
}

fn date_control(gallery: &PickerGallery, ctx: &Ctx, site: Site, action: &str) -> Html {
    let result = gallery.result.clone();
    if matches!(site, Site::Preview) {
        let control = picker_view(gallery, ctx, PickerExample::Empty, action, true);
        return foundation_ui_runtime::html! {<Stack>{control}<Text id="date-picker-result">{result}</Text></Stack>};
    }
    let sizes = PICKER_SIZES
        .into_iter()
        .zip(["XSmall", "Small", "Medium", "Large"])
        .map(|(size, label)| {
            Button::new(format!("date-picker-size-{size}"), label, action.to_owned())
                .with_value(size)
                .with_selected(gallery.size.unwrap_or("medium") == size)
                .render(true)
        })
        .collect::<Vec<_>>();
    let changes = format!("Changes: {}", gallery.changes);
    let time_result = gallery.time_result.clone();
    let groups=[
        ("Default",&PickerExample::ALL[..1]),
        ("Date and time",&PickerExample::ALL[1..4]),
        ("Disabled dates",&PickerExample::ALL[4..7]),
        ("Date range",&PickerExample::ALL[7..8]),
        ("Empty range",&PickerExample::ALL[8..9]),
        ("Year range",&PickerExample::ALL[9..10]),
        ("Custom style",&PickerExample::ALL[10..]),
    ].into_iter().map(|(title,examples)|{
        let controls=examples.iter().map(|example|picker_view(gallery,ctx,*example,action,false)).collect::<Vec<_>>();
        foundation_ui_runtime::html!{<Stack class="explorer-calendar-section"><Text class="explorer-calendar-heading">{title}</Text>{controls}</Stack>}
    }).collect::<Vec<_>>();
    foundation_ui_runtime::html! {
        <Stack class="explorer-calendar-sections">
            <Stack class="explorer-date-picker-actions">{sizes}</Stack>
            <Text id="date-picker-changes">{changes}</Text>
            <Text id="date-picker-result">{result}</Text>
            <Text id="date-picker-time-result">{time_result}</Text>
            {groups}
        </Stack>
    }
}

fn form_fields<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let email = named::<SERVER>("form-email", "Email").render(state.email.clone());
    let bio = named::<SERVER>("form-bio", "Biography").render(state.bio.clone());
    let birthday = named::<SERVER>("form-birthday", "Birthday").render(state.birthday.clone());
    let email_label = foundation_i18n::text!(ctx, "Email");
    let bio_label = foundation_i18n::text!(ctx, "Biography");
    let birthday_label = foundation_i18n::text!(ctx, "Birthday");
    let label = foundation_ui_runtime::html! { <Text>{email_label}</Text> };
    let (above, below) = if state.label_below {
        (None, Some(label))
    } else {
        (Some(label), None)
    };
    let change = sample_actions::button::<SERVER, Commands>("Form", "labels", "Move Email label")
        .render(true);
    foundation_ui_runtime::html! {
        <Stack>
            <Stack class="explorer-form-field">{above}{email}{below}</Stack>
            <Stack class="explorer-form-field"><Text>{bio_label}</Text>{bio}</Stack>
            <Stack class="explorer-form-field"><Text>{birthday_label}</Text>{birthday}</Stack>
            {change}
        </Stack>
    }
}

fn entry_control<const SERVER: bool>(
    state: &State,
    ctx: &Ctx,
    site: Site,
    key: &str,
    action: String,
) -> Html {
    match key {
        "Form" => form_fields::<SERVER>(state, ctx),
        "InputGroup" => {
            let draft = InputGroup::new(
                "input-group-editable",
                named::<SERVER>("input-group-query", "Query"),
            )
            .with_select_all("input-group-select-all", "Select all")
            .with_addon(sample_actions::button::<SERVER, Commands>(
                key, "clear", "Clear",
            ))
            .with_addon(sample_actions::button::<SERVER, Commands>(
                key, "search", "Search",
            ))
            .render(state.group_draft.clone(), true);
            let locked = InputGroup::new(
                "input-group-locked",
                TextInput::new("input-group-locked-query", "Locked query"),
            )
            .with_addon(Button::new("input-group-locked-search", "Search", action))
            .render("Locked draft", false);
            if matches!(site, Site::Preview) {
                draft
            } else {
                let count = format!("Searches: {}", state.group_search_count);
                foundation_ui_runtime::html! { <Stack>{draft}{locked}<Text id="input-group-search-count">{count}</Text></Stack> }
            }
        }
        "NumberInput" => state.number.render(ctx, site, &action),
        "OtpInput" => {
            let active = otp(action.clone()).render();
            let mut locked = OtpInput::new(
                "otp-input-locked",
                "Locked code",
                NonZeroUsize::new(6).unwrap(),
                action,
            );
            locked.set_enabled(false);
            let disabled = locked.render();
            let entered = state.otp_entered.to_string();
            let code_label = foundation_i18n::text!(ctx, "Sign-in code");
            let locked_label = foundation_i18n::text!(ctx, "Locked code");
            let count_label = foundation_i18n::text!(ctx, "Digits entered");
            foundation_ui_runtime::html! {
                <Stack>
                    <Stack class="explorer-form-field"><Text>{code_label}</Text>{active}</Stack>
                    <Stack class="explorer-form-field"><Text>{locked_label}</Text>{disabled}</Stack>
                    <Stack class="explorer-form-field"><Text>{count_label}</Text><Text id="otp-input-entered">{entered}</Text></Stack>
                </Stack>
            }
        }
        "Questionnaire" => {
            let mut form = state
                .questionnaire
                .clone()
                .unwrap_or_else(|| questionnaire(action));
            if state.questionnaire_error {
                form.external_error("reason", "Enter more detail");
            }
            let error =
                sample_actions::button::<SERVER, Commands>(key, "error", "Apply server error")
                    .render(true);
            let invalid = form.validate().err();
            let control = form.render_form("Submit answers", invalid.as_deref());
            let note = state.questionnaire_note.clone();
            foundation_ui_runtime::html! { <Stack>{control}{error}<Text id="questionnaire-result">{note}</Text></Stack> }
        }
        _ => unreachable!("Render a registered form input"),
    }
}

type StepSize = (&'static str, &'static str, &'static str);

const STEP_SIZES: [StepSize; 4] = [
    ("size-xsmall", "XSmall", "radio-size-xsmall"),
    ("size-small", "Small", "radio-size-small"),
    ("size-medium", "Medium", "radio-size-medium"),
    ("size-large", "Large", "radio-size-large"),
];

struct StepGroup {
    name: &'static str,
    title: &'static str,
    items: &'static [(&'static str, &'static str)],
    description: Option<&'static str>,
}

const STEP_GROUPS: [StepGroup; 4] = [
    StepGroup {
        name: "stepper-steps",
        title: "Horizontal Stepper",
        items: &[
            ("stepper-first", "Step 1"),
            ("stepper-second", "Step 2"),
            ("stepper-third", "Step 3"),
        ],
        description: None,
    },
    StepGroup {
        name: "stepper-icons",
        title: "Icon Stepper",
        items: &[
            ("stepper-order", "📅 Order Details"),
            ("stepper-shipping", "📥 Shipping"),
            ("stepper-preview", "▣ Preview"),
            ("stepper-finish", "ⓘ Finish"),
        ],
        description: None,
    },
    StepGroup {
        name: "stepper-vertical",
        title: "Vertical Stepper",
        items: &[
            ("stepper-building", "🏢 Step 1"),
            ("stepper-asterisk", "✳ Step 2"),
            ("stepper-folder", "📁 Step 3"),
            ("stepper-check", "✅ Step 4"),
        ],
        description: Some("Description"),
    },
    StepGroup {
        name: "stepper-center",
        title: "Text Center",
        items: &[
            ("stepper-center-1", "Step 1"),
            ("stepper-center-2", "Step 2"),
            ("stepper-center-3", "Step 3"),
        ],
        description: Some("Desc"),
    },
];

#[derive(Debug)]
struct StepperSample {
    current: [&'static str; 4],
    size: &'static StepSize,
    vertical: bool,
    disabled: bool,
}

impl Default for StepperSample {
    fn default() -> Self {
        Self {
            current: [
                "stepper-second",
                "stepper-order",
                "stepper-folder",
                "stepper-center-1",
            ],
            size: &STEP_SIZES[2],
            vertical: false,
            disabled: false,
        }
    }
}

fn stepper_sample<const SERVER: bool>(state: &StepperSample, site: Site, action: &str) -> Html {
    let render_group = |index: usize, vertical: bool| {
        let group = &STEP_GROUPS[index];
        let steps = group
            .items
            .iter()
            .map(|&(name, label)| Step::new(name, label, !state.disabled))
            .collect();
        let mut view = Stepper::new(group.name, group.title, action.to_owned(), steps)
            .render(state.current[index], vertical);
        for (offset, step) in view.children.iter_mut().enumerate() {
            step.attributes.push(("class".into(), state.size.2.into()));
            if let Some(prefix) = group.description {
                let id = format!("{}-description", group.items[offset].0);
                let description = format!("{prefix} for step {}.", offset + 1);
                step.children.push(foundation_ui_runtime::html! {
                    <Text id={id}>{description}</Text>
                });
            }
        }
        if !vertical {
            view = sample_actions::with_class(view, "explorer-wrapping-row");
        }
        view
    };
    let primary = render_group(0, state.vertical);
    if matches!(site, Site::Preview) {
        return primary;
    }
    let command = |name, label, selected| {
        sample_actions::button::<SERVER, Commands>("Stepper", name, label)
            .with_selected(selected)
            .render(true)
    };
    let sizes = STEP_SIZES
        .iter()
        .map(|size| command(size.0, size.1, size == state.size))
        .collect::<Vec<_>>();
    let disabled = command("disabled", "Disabled", state.disabled);
    let axis = command("axis", "Change orientation", state.vertical);
    let heading = if state.vertical {
        "Vertical Stepper"
    } else {
        "Horizontal Stepper"
    };
    let icons = render_group(1, false);
    let vertical = render_group(2, true);
    let center = sample_actions::with_class(render_group(3, false), "explorer-input-center");
    foundation_ui_runtime::html! {
        <Stack align="start" spacing="8">
            <Stack axis="horizontal" class="explorer-wrapping-row" spacing="4">{sizes}{disabled}</Stack>
            {axis}
            <Text>{heading}</Text>
            {primary}
            <Text>{"Icon Stepper"}</Text>
            {icons}
            <Text>{"Vertical Stepper"}</Text>
            {vertical}
            <Text>{"Text Center"}</Text>
            {center}
        </Stack>
    }
}

fn render<const SERVER: bool>(
    document: &Document,
    ctx: &Ctx,
    _surface: MountSurface,
    site: Site,
    key: &'static str,
) -> Html {
    let state = &document.panel_state.forms_samples;
    let action = action::<SERVER>();
    let button = |command, label| {
        sample_actions::button::<SERVER, Commands>(key, command, label).render(true)
    };
    let content = match key {
        "Calendar" => calendar_control::<SERVER>(state, ctx, site, action),
        "ColorPicker" => state
            .color
            .clone()
            .unwrap_or_else(|| color_picker(action))
            .render_hover_palette(colors(), "Preview color"),
        "DatePicker" => date_control(&state.date, ctx, site, &action),
        "Form" | "InputGroup" | "NumberInput" | "OtpInput" | "Questionnaire" => {
            entry_control::<SERVER>(state, ctx, site, key, action)
        }
        "Rating" => {
            let labels = [
                "One star",
                "Two stars",
                "Three stars",
                "Four stars",
                "Five stars",
            ];
            let rate = Rating::new(
                "rating-stars",
                "Rating",
                action.clone(),
                labels.map(Into::into),
            )
            .render(state.rating, true);
            let disabled = Rating::new(
                "rating-locked",
                "Locked rating",
                action,
                labels.map(Into::into),
            )
            .render(3, false);
            let rate = sample_actions::with_class(rate, "explorer-wrapping-row");
            let disabled = sample_actions::with_class(disabled, "explorer-wrapping-row");
            foundation_ui_runtime::html! { <Stack>{rate}{disabled}</Stack> }
        }
        "Speech" => Speech::new("speech-sample", "Speech input", action.clone(), action)
            .render(&state.speech, true),
        "Stepper" => stepper_sample::<SERVER>(&state.stepper, site, &action),
        "Textarea" => {
            let mut ordinary =
                Textarea::new("textarea-notes", "Notes").render(state.notes.clone(), true);
            ordinary
                .attributes
                .push(("ewe:on:change".into(), action.clone().into()));
            let mut chat = Textarea::new("textarea-chat", "Chat message")
                .with_submit(action.clone())
                .render(state.chat.clone(), true);
            chat.attributes
                .push(("ewe:on:change".into(), action.into()));
            let count = state.chat_count.to_string();
            foundation_ui_runtime::html! { <Stack>{ordinary}{chat}<Text id="textarea-chat-count">{count}</Text></Stack> }
        }
        "TimeField" => {
            let time = state
                .time
                .clone()
                .unwrap_or_else(|| {
                    time_field(
                        "time-field-appointment",
                        "Appointment time",
                        action.clone(),
                        true,
                    )
                })
                .render_segmented(time_labels());
            let locked = time_field("time-field-locked", "Locked time", action, false)
                .render_segmented(time_labels());
            foundation_ui_runtime::html! { <Stack>{time}{locked}</Stack> }
        }
        _ => unreachable!("Render a registered forms panel"),
    };
    if matches!(site, Site::Preview) || key == "Calendar" {
        return content;
    }
    let reset = button("reset", "Reset example");
    foundation_ui_runtime::html! { <Stack>{content}{reset}</Stack> }
}

fn fields(key: &str) -> &'static [&'static str] {
    match key {
        "ColorPicker" => &[
            "color-picker-accent-value",
            "color-picker-accent-blue",
            "color-picker-accent-red",
        ],
        "Form" => &["form-email", "form-bio", "form-birthday"],
        "InputGroup" => &["input-group-query"],
        "NumberInput" => numbers::FIELDS,
        "OtpInput" => &["otp-input-code"],
        "Questionnaire" => &[
            "questionnaire-profile-submit",
            "questionnaire-profile-contact-email",
            "questionnaire-profile-contact-phone",
            "questionnaire-profile-reason",
        ],
        "Rating" => &[
            "rating-stars-1",
            "rating-stars-2",
            "rating-stars-3",
            "rating-stars-4",
            "rating-stars-5",
        ],
        "Speech" => &["speech-sample-start", "speech-sample-cancel"],
        "Textarea" => &["textarea-notes", "textarea-chat"],
        "TimeField" => &[
            "time-field-appointment-hour",
            "time-field-appointment-minute",
            "time-field-appointment-second",
        ],
        _ => &[],
    }
}

fn action<const SERVER: bool>() -> String {
    if SERVER {
        typed_action_reference::<ServerChange, String>()
    } else {
        typed_action_reference::<LocalChange, String>()
    }
}

fn locate<T>(
    document: &Document,
    event: &Interaction<T>,
) -> Result<(Site, &'static str, &'static str), foundation_errstacks::ErrorTrace<ActionError>> {
    PANELS
        .iter()
        .find_map(|panel| {
            let site = Site::for_panel(document, panel.key).ok()?;
            let field = fields(panel.key)
                .iter()
                .copied()
                .find(|name| site.owns(document, name, event));
            let owns_day = |prefix| {
                event.event_name == "tap"
                    && event.input_value.parse::<CalendarDate>().is_ok()
                    && site.owns(document, &format!("{prefix}-{}", event.input_value), event)
            };
            let calendar_field = match panel.key {
                "Calendar" => CalendarExample::for_site(site)
                    .iter()
                    .map(|example| example.name())
                    .find(|prefix| owns_day(*prefix)),
                "DatePicker" => picker_field(site, document, event),
                "Stepper" => STEP_GROUPS
                    .iter()
                    .flat_map(|group| group.items)
                    .map(|&(name, _)| name)
                    .find(|name| site.owns(document, name, event)),
                _ => None,
            };
            Some((site, panel.key, field.or(calendar_field)?))
        })
        .ok_or_else(|| input_error("Use a named forms control"))
}

#[derive(Clone, Copy)]
struct DemoRecognizer;

impl SpeechRecognizer for DemoRecognizer {
    fn start(&self, _: SpeechAttempt) -> impl Future<Output = Result<(), SpeechError>> + Send {
        ready(Ok(()))
    }
    fn cancel(&self, _: SpeechAttempt) -> impl Future<Output = Result<(), SpeechError>> + Send {
        ready(Ok(()))
    }
}

async fn change_speech<const SERVER: bool, T>(
    ctx: &Context,
    token: &str,
    event: &Interaction<T>,
) -> ActionResult {
    let (mut speech, attempt, revision) = with_state::<SERVER, _>(ctx, token, |document, _| {
        let state = &document.panel_state.forms_samples;
        (
            state.speech.clone(),
            state.speech_attempt,
            state.speech_revision,
        )
    })?;
    let attempt = match event.input_value.as_str() {
        "start" => Some(
            speech
                .start(&DemoRecognizer)
                .await
                .map_err(|_| input_error("Start the demo recognizer once"))?,
        ),
        "cancel" => {
            speech
                .cancel(&DemoRecognizer)
                .await
                .map_err(|_| input_error("Cancel the demo recognizer"))?;
            if let Some(attempt) = attempt {
                speech.accept_final(attempt, "Late sample response".into());
            }
            None
        }
        _ => return Err(input_error("Use a named speech action")),
    };
    with_state::<SERVER, _>(ctx, token, |document, _| {
        let (site, key, _) = locate(document, event)?;
        let state = &mut document.panel_state.forms_samples;
        if state.speech_revision != revision {
            return Err(input_error("Use the current recognition attempt"));
        }
        state.speech = speech;
        state.speech_attempt = attempt;
        state.speech_revision = state.speech_revision.saturating_add(1);
        site.replace::<SERVER>(ctx, document, key)
    })?
}

fn change_date<const SERVER: bool>(
    state: &mut State,
    key: &str,
    field: &str,
    value: &str,
    event: &str,
) -> ActionResult {
    match key {
        "Calendar" => {
            let chosen: CalendarDate = value
                .parse()
                .map_err(|_| input_error("Choose a calendar day"))?;
            let example = CalendarExample::ALL
                .into_iter()
                .find(|example| example.name() == field)
                .ok_or_else(|| input_error("Choose a named calendar day"))?;
            if !calendar(
                example,
                action::<SERVER>(),
                None,
                state.calendar_navigation[example as usize].first,
            )
            .select(chosen)
            {
                return Err(input_error("Choose an available calendar day"));
            }
            state.calendar[example as usize] = Some(chosen);
            state.calendar_focus = None;
        }
        "ColorPicker" => {
            let picker = state
                .color
                .get_or_insert_with(|| color_picker(action::<SERVER>()));
            picker.edit(value);
        }
        "DatePicker" => state.date.change(field, value, event, action::<SERVER>())?,
        _ => unreachable!("Dispatch a registered calendar or color control"),
    }
    Ok(())
}

async fn change<const SERVER: bool, T>(
    ctx: &Context,
    token: &str,
    event: &Interaction<T>,
) -> ActionResult {
    let key = with_state::<SERVER, _>(ctx, token, |document, _| {
        let (_, key, _) = locate(document, event)?;
        Ok::<_, foundation_errstacks::ErrorTrace<ActionError>>(key)
    })??;
    if key == "Speech" {
        return change_speech::<SERVER, _>(ctx, token, event).await;
    }

    change_form::<SERVER, _>(ctx, token, event)
}

struct LocalChange;
struct ServerChange;

impl RenderPlatform for LocalChange {
    type State = ();
    type Input = String;
    const NAME: &'static str = "explorer_forms_change";
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        change::<false, _>(ctx, "", &event).await
    }
}

impl RenderPlatform for ServerChange {
    type State = String;
    type Input = String;
    const NAME: &'static str = "explorer_forms_change";
    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }
    async fn web(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
        change::<true, _>(ctx, &event.state, &event).await
    }
}

pub(super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    sample_actions::register::<SERVER, Commands>(actions)?;
    if SERVER {
        actions.register(ServerChange)
    } else {
        actions.register(LocalChange)
    }
}

fn title_calendar(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Calendar")
}

fn description_calendar(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Choose an available travel day.")
}

fn title_color(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "ColorPicker")
}

fn description_color(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Preview and apply an accent color.")
}

fn title_date(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "DatePicker")
}

fn description_date(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Choose two dates to make a range.")
}

fn title_form(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Form")
}

fn description_form(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Edit one field and keep the other drafts.")
}

fn title_input_group(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "InputGroup")
}

fn description_input_group(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Select or clear text with a named addon.")
}

fn title_number(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "NumberInput")
}

fn description_number(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Step within a bounded quantity.")
}

fn title_otp(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "OtpInput")
}

fn description_otp(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Enter a code across grouped positions.")
}

fn title_questionnaire(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Questionnaire")
}

fn description_questionnaire(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(
        ctx,
        "Correct a reported answer without changing the others."
    )
}

fn title_rating(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Rating")
}

fn description_rating(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Choose a rating and compare a locked example.")
}

fn title_speech(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Speech")
}

fn description_speech(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Start and cancel an injected recognizer.")
}

fn title_stepper(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Stepper")
}

fn description_stepper(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Choose a step and change its orientation.")
}

fn title_textarea(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Textarea")
}

fn description_textarea(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Compare newline entry with chat submission.")
}

fn title_time(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "TimeField")
}

fn description_time(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Edit the hours and minutes of an appointment.")
}

pub(super) const PANELS: &[Panel] = &[
    Panel::new(
        "Calendar",
        title_calendar,
        description_calendar,
        "quantity-range",
        Category::Forms,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "ColorPicker",
        title_color,
        description_color,
        "quantity-range",
        Category::Forms,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "DatePicker",
        title_date,
        description_date,
        "quantity-range",
        Category::Forms,
        [render::<false>, render::<true>],
    )
    .requires(NodeKind::RADIO),
    Panel::new(
        "Form",
        title_form,
        description_form,
        "quantity-range",
        Category::Forms,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "InputGroup",
        title_input_group,
        description_input_group,
        "quantity-range",
        Category::Forms,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "NumberInput",
        title_number,
        description_number,
        "quantity-range",
        Category::Forms,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "OtpInput",
        title_otp,
        description_otp,
        "quantity-range",
        Category::Forms,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Questionnaire",
        title_questionnaire,
        description_questionnaire,
        "quantity-range",
        Category::Forms,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Rating",
        title_rating,
        description_rating,
        "quantity-range",
        Category::Forms,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Speech",
        title_speech,
        description_speech,
        "quantity-range",
        Category::Forms,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Stepper",
        title_stepper,
        description_stepper,
        "quantity-range",
        Category::Forms,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Textarea",
        title_textarea,
        description_textarea,
        "quantity-range",
        Category::Forms,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "TimeField",
        title_time,
        description_time,
        "quantity-range",
        Category::Forms,
        [render::<false>, render::<true>],
    ),
];

fn month_classes(layout: MonthLayout) -> (&'static str, &'static str) {
    match layout {
        MonthLayout::Preview { .. } => (
            "explorer-calendar-preview-layout",
            "explorer-calendar-preview-month",
        ),
        MonthLayout::Detail => ("explorer-calendar-layout", "explorer-calendar-month"),
        MonthLayout::Compact => (
            "explorer-calendar-compact",
            "explorer-calendar-example-month",
        ),
        MonthLayout::Horizontal => (
            "explorer-calendar-horizontal",
            "explorer-calendar-example-month",
        ),
    }
}

fn change_form<const SERVER: bool, T>(
    ctx: &Context,
    token: &str,
    event: &Interaction<T>,
) -> ActionResult {
    with_state::<SERVER, _>(ctx, token, |document, _| {
        let (site, key, field) = locate(document, event)?;
        let value = event.input_value.as_str();
        let state = &mut document.panel_state.forms_samples;
        match key {
            "Calendar" | "ColorPicker" | "DatePicker" => {
                change_date::<SERVER>(state, key, field, value, &event.event_name)?;
            }
            "Form" => match field {
                "form-email" => state.email.clone_from(&event.input_value),
                "form-bio" => state.bio.clone_from(&event.input_value),
                _ => state.birthday.clone_from(&event.input_value),
            },
            "InputGroup" => state.group_draft.clone_from(&event.input_value),
            "NumberInput" => {
                return numbers::change::<SERVER>(
                    ctx,
                    document,
                    site,
                    field,
                    &event.event_name,
                    value,
                )
            }
            "OtpInput" => {
                let mut control = otp(action::<SERVER>());
                control.input(value);
                state.otp_entered = control.entered();
            }
            "Questionnaire" => {
                let form = state
                    .questionnaire
                    .get_or_insert_with(|| questionnaire(action::<SERVER>()));
                match field {
                    "questionnaire-profile-submit" => {
                        state.questionnaire_note = form.validate().map_or_else(
                            |_| "Correct the flagged answer".into(),
                            |values| values.values().cloned().collect::<Vec<_>>().join(", "),
                        );
                    }
                    "questionnaire-profile-reason" => {
                        if form.answer("reason", value) {
                            state.questionnaire_error = false;
                        }
                    }
                    _ => {
                        form.answer("contact", value);
                    }
                }
            }
            "Rating" => {
                state.rating = value
                    .parse::<usize>()
                    .ok()
                    .filter(|value| (1..=5).contains(value))
                    .ok_or_else(|| input_error("Choose a rating from one to five"))?;
            }
            "Stepper" => {
                if state.stepper.disabled || field != value || event.event_name != "tap" {
                    return Err(input_error("Choose an enabled step"));
                }
                let group = STEP_GROUPS
                    .iter()
                    .position(|group| group.items.iter().any(|&(name, _)| name == field))
                    .ok_or_else(|| input_error("Choose a named step"))?;
                state.stepper.current[group] = field;
            }
            "Textarea" if field == "textarea-notes" => value.clone_into(&mut state.notes),
            "Textarea" => {
                value.clone_into(&mut state.chat);
                if event.event_name == "submit" {
                    state.chat_count = state.chat_count.saturating_add(1);
                }
            }
            "TimeField" => {
                let time = state.time.get_or_insert_with(|| {
                    time_field(
                        "time-field-appointment",
                        "Appointment time",
                        action::<SERVER>(),
                        true,
                    )
                });
                if !time.set_segment_from_action(value) {
                    time.step_from_action(value);
                }
            }
            _ => return Err(input_error("Use a named forms control")),
        }
        match key {
            "Form" | "InputGroup" => site.refresh::<SERVER>(ctx, document, key, &[field]),
            "Textarea" if event.event_name != "submit" => Ok(()),
            "TimeField" => site.refresh::<SERVER>(ctx, document, key, fields(key)),
            "OtpInput" => site.refresh::<SERVER>(ctx, document, key, &["otp-input-entered"]),
            _ => site.replace::<SERVER>(ctx, document, key),
        }
    })?
}
