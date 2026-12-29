//! Render the seven Kit `DatePicker` sections and size toolbar with Local and Server parity.

use chrono::{Datelike, Timelike};
use foundation_context::Ctx;
use foundation_ui_runtime::{
    action::{ActionResult, Interaction},
    view::template_types::Html,
};

use super::{
    action, input_error, month_label, sample_actions::with_class, CalendarDate, DatePicker,
    DatePickerDropdownLabels, DatePickerPreset, DatePickerSize, DateRange, HourCycle, Radio, Site,
    Time, TimeField, TimeFieldLabels,
};
use crate::components::{overlays::Popover, Button};
use crate::stories::explorer::document::Document;

const SINGLE_PRESETS: &[(u16, &str)] = &[(1, "Yesterday"), (7, "Last Week"), (30, "Last Month")];
const RANGE_PRESETS: &[(u16, &str)] = &[
    (7, "Last 7 Days"),
    (14, "Last 14 Days"),
    (30, "Last 30 Days"),
    (90, "Last 90 Days"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PickerId {
    Default,
    Minute,
    Seconds,
    Twelve,
    Interval,
    Excluded,
    Custom,
    Filled,
    Range,
    Birthday,
    Plain,
}

impl PickerId {
    const ALL: [Self; 11] = [
        Self::Default,
        Self::Minute,
        Self::Seconds,
        Self::Twelve,
        Self::Interval,
        Self::Excluded,
        Self::Custom,
        Self::Filled,
        Self::Range,
        Self::Birthday,
        Self::Plain,
    ];

    const fn name(self) -> &'static str {
        match self {
            Self::Default => "date-picker-default",
            Self::Minute => "date-picker-minute",
            Self::Seconds => "date-picker-seconds",
            Self::Twelve => "date-picker-twelve",
            Self::Interval => "date-picker-interval",
            Self::Excluded => "date-picker-excluded",
            Self::Custom => "date-picker-custom",
            Self::Filled => "date-picker-filled",
            Self::Range => "date-picker-range",
            Self::Birthday => "date-picker-birthday",
            Self::Plain => "date-picker-plain",
        }
    }

    fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|id| id.name() == name)
    }

    const fn index(self) -> usize {
        self as usize
    }

    const fn tracks_date_value(self) -> bool {
        matches!(self, Self::Default | Self::Filled | Self::Range)
    }

    const fn tracks_time_value(self) -> bool {
        matches!(self, Self::Minute | Self::Seconds | Self::Twelve)
    }
}

fn resolve_today_and_time(ctx: &Ctx) -> (CalendarDate, Time) {
    if let Some(day) = ctx.get::<crate::stories::explorer::CalendarToday>() {
        return (
            day.0,
            Time::new(11, 10, 0).expect("Valid deterministic sample time"),
        );
    }
    let seconds = foundation_compact::time::unix_seconds(ctx.clock().wall_now());
    let Some(local) = chrono::DateTime::from_timestamp(seconds, 0) else {
        return (
            CalendarDate::new(2026, 12, 16).expect("Valid fallback date"),
            Time::new(11, 10, 0).expect("Valid fallback time"),
        );
    };
    #[cfg(not(target_family = "wasm"))]
    let local = local.with_timezone(&chrono::Local);
    let year = u16::try_from(local.year()).unwrap_or(2026);
    let month = u8::try_from(local.month()).unwrap_or(1);
    let day = u8::try_from(local.day()).unwrap_or(1);
    let hour = u8::try_from(local.hour()).unwrap_or(9);
    let minute = u8::try_from(local.minute()).unwrap_or(0);
    let second = u8::try_from(local.second()).unwrap_or(0);
    (
        CalendarDate::new(year, month, day)
            .unwrap_or_else(|| CalendarDate::new(2026, 12, 16).expect("Valid fallback date")),
        Time::new(hour, minute, second)
            .unwrap_or_else(|| Time::new(9, 0, 0).expect("Valid fallback time")),
    )
}

fn configure_time_picker<const SERVER: bool>(
    id: PickerId,
    picker: DatePicker,
    today: CalendarDate,
    initial_time: Time,
    act: String,
) -> DatePicker {
    let name = id.name();
    match id {
        PickerId::Minute => {
            let mut time =
                TimeField::new(format!("{name}-time"), "Date and time", initial_time, act)
                    .with_auto_advance(true);
            if SERVER {
                time = time.with_action_state();
            }
            let mut out = picker.with_time_field(time);
            out.set_date(today);
            out
        }
        PickerId::Seconds => {
            let mut time = TimeField::new(
                format!("{name}-time"),
                "With seconds",
                Time::new(9, 0, 0).expect("Valid time"),
                act,
            )
            .with_auto_advance(true);
            time.set_seconds(true);
            if SERVER {
                time = time.with_action_state();
            }
            picker
                .with_placeholder("With seconds")
                .with_clearable(true)
                .with_time_field(time)
        }
        PickerId::Twelve => {
            let mut time = TimeField::new(
                format!("{name}-time"),
                "12-hour clock",
                Time::new(9, 0, 0).expect("Valid time"),
                act,
            )
            .with_auto_advance(true);
            time.set_hour_cycle(HourCycle::Twelve);
            if SERVER {
                time = time.with_action_state();
            }
            picker
                .with_placeholder("12-hour clock")
                .with_clearable(true)
                .with_time_field(time)
        }
        _ => picker,
    }
}

fn build_picker<const SERVER: bool>(
    id: PickerId,
    today: CalendarDate,
    initial_time: Time,
    size: DatePickerSize,
) -> DatePicker {
    let act = action::<SERVER>();
    let name = id.name();
    let mut picker = match id {
        PickerId::Filled | PickerId::Range => DatePicker::range(name, "Date range", act.clone()),
        _ => DatePicker::date(name, "Date", act.clone()),
    };
    picker = picker.with_today(today).with_size(size);
    if SERVER {
        picker = picker.with_action_state();
    }

    match id {
        PickerId::Default => {
            picker = picker
                .with_placeholder("Choose a date")
                .with_disabled_weekdays([0, 6])
                .with_clearable(true)
                .with_presets(
                    SINGLE_PRESETS
                        .iter()
                        .map(|&(days, label)| DatePickerPreset::last_days(days, label)),
                );
            picker.set_date(today);
        }
        PickerId::Minute | PickerId::Seconds | PickerId::Twelve => {
            return configure_time_picker::<SERVER>(id, picker, today, initial_time, act);
        }
        PickerId::Interval => {
            let end = today.shift_days(5).unwrap_or(today);
            picker = picker.with_bounds(DateRange::new(today, end));
            picker.set_date(today);
        }
        PickerId::Excluded => {
            let disabled = (0..=7).filter_map(|offset| today.shift_days(offset));
            picker = picker.with_date_format("%Y-%m-%d").with_disabled(disabled);
            picker.set_date(today.shift_days(-1).unwrap_or(today));
        }
        PickerId::Custom => {
            picker = picker.with_disabled_fn(|day| day.day() <= 5);
            picker.set_date(today);
        }
        PickerId::Filled => {
            picker = picker
                .with_number_of_months(2)
                .with_clearable(true)
                .with_presets(
                    RANGE_PRESETS
                        .iter()
                        .map(|&(days, label)| DatePickerPreset::last_days(days, label)),
                );
            picker.set_range(today, today.shift_days(4).unwrap_or(today));
        }
        PickerId::Range => {
            picker = picker
                .with_placeholder("Range mode picker")
                .with_clearable(true)
                .with_presets(
                    RANGE_PRESETS
                        .iter()
                        .map(|&(days, label)| DatePickerPreset::last_days(days, label)),
                );
        }
        PickerId::Birthday => {
            let min = CalendarDate::new(1927, 1, 1).expect("Valid min birthday");
            let max = CalendarDate::new(today.year(), 12, 31).expect("Valid max birthday");
            picker = picker
                .with_placeholder("Select birthday")
                .with_clearable(true)
                .with_number_of_months(1)
                .with_bounds(DateRange::new(min, max))
                .with_year_bounds(1927, today.year());
        }
        PickerId::Plain => {
            picker = picker
                .with_appearance(false)
                .with_placeholder("Without appearance");
        }
    }
    picker
}

#[derive(Debug)]
pub(in super::super) struct Gallery {
    today: CalendarDate,
    initial_time: Time,
    size: DatePickerSize,
    size_menu_open: bool,
    pickers: [DatePicker; 11],
    date_picker_value: Option<String>,
    date_time_value: Option<String>,
}

impl Gallery {
    pub(in super::super) fn new<const SERVER: bool>(ctx: &Ctx) -> Self {
        let (today, initial_time) = resolve_today_and_time(ctx);
        let size = DatePickerSize::Medium;
        let pickers = PickerId::ALL.map(|id| build_picker::<SERVER>(id, today, initial_time, size));
        Self {
            today,
            initial_time,
            size,
            size_menu_open: false,
            pickers,
            date_picker_value: None,
            date_time_value: None,
        }
    }

    fn set_size(&mut self, size: DatePickerSize) {
        self.size = size;
        for picker in &mut self.pickers {
            *picker = picker.clone().with_size(size);
        }
    }

    fn labels(ctx: &Ctx) -> DatePickerDropdownLabels {
        let months = [
            super::CalendarMonth::new(2026, 1).unwrap(),
            super::CalendarMonth::new(2026, 2).unwrap(),
            super::CalendarMonth::new(2026, 3).unwrap(),
            super::CalendarMonth::new(2026, 4).unwrap(),
            super::CalendarMonth::new(2026, 5).unwrap(),
            super::CalendarMonth::new(2026, 6).unwrap(),
            super::CalendarMonth::new(2026, 7).unwrap(),
            super::CalendarMonth::new(2026, 8).unwrap(),
            super::CalendarMonth::new(2026, 9).unwrap(),
            super::CalendarMonth::new(2026, 10).unwrap(),
            super::CalendarMonth::new(2026, 11).unwrap(),
            super::CalendarMonth::new(2026, 12).unwrap(),
        ]
        .map(|month| month_label(month, ctx).into());

        let weekdays = [
            foundation_i18n::text!(ctx, "Su").into(),
            foundation_i18n::text!(ctx, "Mo").into(),
            foundation_i18n::text!(ctx, "Tu").into(),
            foundation_i18n::text!(ctx, "We").into(),
            foundation_i18n::text!(ctx, "Th").into(),
            foundation_i18n::text!(ctx, "Fr").into(),
            foundation_i18n::text!(ctx, "Sa").into(),
        ];

        let language = ctx
            .get::<foundation_i18n::RenderLanguage>()
            .map(|locale| locale.language().to_owned());
        let year_first = matches!(
            language.as_deref(),
            Some("ja" | "ko" | "zh-CN" | "zh-HK" | "zh-TW")
        );
        let rtl = language.as_deref() == Some("ar");

        DatePickerDropdownLabels {
            weekdays,
            months,
            previous: foundation_i18n::text!(ctx, "Previous month").into(),
            next: foundation_i18n::text!(ctx, "Next month").into(),
            choose_month: foundation_i18n::text!(ctx, "Choose a month").into(),
            choose_year: foundation_i18n::text!(ctx, "Choose a year").into(),
            time_label: foundation_i18n::text!(ctx, "Time").into(),
            time_fields: TimeFieldLabels {
                hour: foundation_i18n::text!(ctx, "Hours").into(),
                minute: foundation_i18n::text!(ctx, "Minutes").into(),
                second: foundation_i18n::text!(ctx, "Seconds").into(),
            },
            clear: foundation_i18n::text!(ctx, "Clear").into(),
            year_first,
            rtl,
        }
    }

    pub(in super::super) fn render<const SERVER: bool>(&self, ctx: &Ctx, site: Site) -> Html {
        let labels = Self::labels(ctx);
        if matches!(site, Site::Preview) {
            return self.pickers[PickerId::Range.index()].render_dropdown(&labels, self.today);
        }

        let toolbar = self.render_toolbar::<SERVER>();
        let sections = self.render_sections(&labels);

        foundation_ui_runtime::html! {
            <Stack id="date-picker-gallery" spacing="12" class="kit-dp-page">
                {toolbar}
                {sections}
            </Stack>
        }
    }

    fn render_toolbar<const SERVER: bool>(&self) -> Html {
        let mut size_trigger = Button::new(
            "date-picker-size",
            format!("Size: {}", self.size.label()),
            action::<SERVER>(),
        )
        .with_value("date-picker-size")
        .with_utility_classes("dp-size-trigger");
        if SERVER {
            size_trigger = size_trigger.with_action_state();
        }
        let trigger_node = size_trigger.render(true);

        let size_menu = self
            .size_menu_open
            .then(|| {
                let options = DatePickerSize::ALL
                    .into_iter()
                    .map(|size| {
                        let key = size.key();
                        let mut radio = Radio::new(
                            format!("date-picker-size-{key}"),
                            size.label(),
                            key,
                            action::<SERVER>(),
                        )
                        .with_property_updates();
                        if SERVER {
                            radio = radio.with_action_state();
                        }
                        with_class(radio.render(size == self.size, true), "kit-alert-choice")
                    })
                    .collect::<Vec<_>>();
                let mut content = foundation_ui_runtime::html! {
                    <Stack id="date-picker-size-choices" spacing="2">
                        {options}
                    </Stack>
                };
                let mut popup = Popover::new("date-picker-size-menu", "Select size")
                    .with_anchor("date-picker-size")
                    .with_utility_classes(
                        "menu-entries kit-alert-menu popup-top-right popup-dropdown popup-gap-4 dismiss-on-trigger",
                    );
                popup.open();
                content = popup.render(content)?;
                Some(content)
            })
            .flatten();

        foundation_ui_runtime::html! {
            <Stack class="example-toolbar" axis="horizontal">
                <Stack>{trigger_node}{size_menu}</Stack>
            </Stack>
        }
    }

    fn render_sections(&self, labels: &DatePickerDropdownLabels) -> Html {
        let picker = |id: PickerId| self.pickers[id.index()].render_dropdown(labels, self.today);

        let default_sec = section(
            "date-picker-sec-default",
            "Default",
            "Single-date selection with presets and clear action.",
            foundation_ui_runtime::html! {
                <Stack spacing="12" align="center">
                    {picker(PickerId::Default)}
                    <Text id="date-picker-value" class="kit-dp-report">
                        {format!("Value: {:?}", self.date_picker_value)}
                    </Text>
                </Stack>
            },
        );

        let datetime_sec = section(
            "date-picker-sec-datetime",
            "Date and time",
            "Edit the time of day below the calendar; changes apply as you make them.",
            foundation_ui_runtime::html! {
                <Stack spacing="12" align="center">
                    {picker(PickerId::Minute)}
                    {picker(PickerId::Seconds)}
                    {picker(PickerId::Twelve)}
                    <Text id="date-picker-time-value" class="kit-dp-report">
                        {format!("Value: {:?}", self.date_time_value)}
                    </Text>
                </Stack>
            },
        );

        let disabled_sec = section(
            "date-picker-sec-disabled",
            "Disabled dates",
            "Matchers can block intervals, ranges, or custom dates.",
            foundation_ui_runtime::html! {
                <Stack spacing="12" align="center">
                    {picker(PickerId::Interval)}
                    {picker(PickerId::Excluded)}
                    {picker(PickerId::Custom)}
                </Stack>
            },
        );

        let range_sec = section(
            "date-picker-sec-range",
            "Date range",
            "Two months with range presets.",
            picker(PickerId::Filled),
        );

        let empty_range_sec = section(
            "date-picker-sec-empty-range",
            "Empty range",
            "Empty range with presets.",
            picker(PickerId::Range),
        );

        let year_range_sec = section(
            "date-picker-sec-year-range",
            "Year range",
            "Custom year range.",
            picker(PickerId::Birthday),
        );

        let custom_sec = section(
            "date-picker-sec-custom",
            "Custom style",
            "Appearance-free input.",
            foundation_ui_runtime::html! {
                <Stack id="date-picker-plain-wrap" class="kit-dp-custom-wrap" spacing="0">
                    {picker(PickerId::Plain)}
                </Stack>
            },
        );

        foundation_ui_runtime::html! {
            <Stack spacing="36" class="kit-dp-sections">
                {default_sec}
                {datetime_sec}
                {disabled_sec}
                {range_sec}
                {empty_range_sec}
                {year_range_sec}
                {custom_sec}
            </Stack>
        }
    }

    pub(in super::super) fn locate<T>(
        site: Site,
        document: &Document,
        event: &Interaction<T>,
    ) -> Option<&'static str> {
        let owns = |name: &str| site.owns(document, name, event);
        let value = event.input_value.as_str();
        if owns("date-picker-size")
            || (DatePickerSize::from_key(value).is_some()
                && owns(&format!("date-picker-size-{value}")))
        {
            return Some("date-picker-size");
        }
        PickerId::ALL.into_iter().map(PickerId::name).find(|name| {
            if value.parse::<CalendarDate>().is_ok() {
                return owns(&format!("{name}-calendar-{value}"));
            }
            if let Some((part, _)) = value.split_once(':') {
                return owns(&format!("{name}-time-{part}"));
            }
            owns(&format!("{name}-{value}"))
        })
    }

    pub(in super::super) fn interact<const SERVER: bool>(
        &mut self,
        field: &str,
        value: &str,
        event: &str,
    ) -> ActionResult {
        if field == "date-picker-size" {
            if value == "date-picker-size" {
                self.size_menu_open = !self.size_menu_open;
                return Ok(());
            }
            let size = DatePickerSize::from_key(value)
                .ok_or_else(|| input_error("Choose a picker size"))?;
            self.set_size(size);
            self.size_menu_open = false;
            return Ok(());
        }

        let id = PickerId::from_name(field).ok_or_else(|| input_error("Choose a date picker"))?;
        let today = self.today;
        let picker = &mut self.pickers[id.index()];
        self.size_menu_open = false;

        let changed = match (event, value) {
            ("tap" | "click", DatePicker::OPEN) => {
                let will_open = !picker.is_open();
                if will_open {
                    for other_id in PickerId::ALL {
                        if other_id != id {
                            let _ = self.pickers[other_id.index()].cancel();
                        }
                    }
                }
                let _ = self.pickers[id.index()].toggle(today);
                false
            }
            ("tap" | "click", DatePicker::CANCEL) => {
                let _ = picker.cancel();
                false
            }
            ("tap" | "click", DatePicker::CLEAR) => {
                if !picker.is_clearable() {
                    return Err(input_error("This date picker cannot be cleared"));
                }
                let changed = picker.clear();
                let mut rebuilt = build_picker::<SERVER>(id, today, self.initial_time, self.size);
                let _ = rebuilt.clear();
                *picker = rebuilt;
                changed
            }
            (
                "tap" | "click",
                DatePicker::PREV
                | DatePicker::NEXT
                | DatePicker::MONTH_VIEW
                | DatePicker::YEAR_VIEW,
            ) => {
                if !picker.navigate(value, today) {
                    return Err(input_error("Calendar navigation is unavailable"));
                }
                false
            }
            ("tap" | "click", command) if command.starts_with("pick-") => {
                if !picker.navigate(command, today) {
                    return Err(input_error("Choose an available month or year"));
                }
                false
            }
            ("tap" | "click", preset) if preset.starts_with("last-") => {
                if !picker.apply_preset(preset, today) {
                    return Err(input_error("Use a valid preset"));
                }
                true
            }
            _ if value.contains(':') => {
                let Some(time) = picker.time_field_mut() else {
                    return Err(input_error("Choose a time field"));
                };
                if !(time.step_from_action(value) || time.set_segment_from_action(value)) {
                    return Err(input_error("Choose a valid time edit"));
                }
                picker.committed().is_some()
            }
            ("tap" | "click", _) => {
                let day: CalendarDate = value
                    .parse()
                    .map_err(|_| input_error("Choose a calendar day"))?;
                let (accepted, committed) = picker.select_in_dropdown(day);
                if !accepted {
                    return Err(input_error("Choose an available day"));
                }
                committed
            }
            _ => return Err(input_error("Choose a date action")),
        };

        if changed {
            let formatted = self.pickers[id.index()].formatted_iso_value();
            if id.tracks_date_value() {
                self.date_picker_value = formatted;
            } else if id.tracks_time_value() {
                self.date_time_value = formatted;
            }
        }
        Ok(())
    }
}

fn section(id: &str, heading: &str, description: &str, content: Html) -> Html {
    let heading_id = format!("{id}-heading");
    let desc_id = format!("{id}-description");
    let frame_id = format!("{id}-frame");
    let heading = heading.to_owned();
    let description = description.to_owned();
    foundation_ui_runtime::html! {
        <Stack class="kit-combo-section" spacing="0">
            <Text id={heading_id} class="kit-combo-heading">{heading}</Text>
            <Text id={desc_id} class="kit-combo-description">{description}</Text>
            <Stack id={frame_id} class="kit-dp-frame" align="center" spacing="0">
                {content}
            </Stack>
        </Stack>
    }
}

pub(super) fn ensure_gallery<'a, const SERVER: bool>(
    slot: &'a mut Option<Gallery>,
    ctx: &Ctx,
) -> &'a mut Gallery {
    slot.get_or_insert_with(|| Gallery::new::<SERVER>(ctx))
}

pub(super) fn render<const SERVER: bool>(gallery: Option<&Gallery>, ctx: &Ctx, site: Site) -> Html {
    if let Some(gallery) = gallery {
        gallery.render::<SERVER>(ctx, site)
    } else {
        Gallery::new::<SERVER>(ctx).render::<SERVER>(ctx, site)
    }
}

pub(super) fn reset(slot: &mut Option<Gallery>) {
    *slot = None;
}
