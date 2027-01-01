//! Demonstrate independent drafts and validated form controls.

mod calendar_gallery;
mod color_gallery;
mod date_picker_gallery;
mod form_gallery;
mod input_group_gallery;
mod numbers;
mod otp_input_gallery;
mod picker_gallery;
mod questionnaire_gallery;
mod speech_gallery;
mod stars;
mod textarea_gallery;
mod time_field_gallery;

use std::{borrow::Cow, num::NonZeroUsize};

use crate::components::{
    fields::{
        Calendar, CalendarDate, CalendarMonth, CalendarMonthSection, CalendarMonthStyle,
        CalendarNavigation, CalendarView, ColorPicker, DatePicker, DatePickerDropdownLabels,
        DatePickerPreset, DatePickerSize, DateRange, HourCycle, RgbColor, Time, TimeField,
        TimeFieldLabels,
    },
    menus::{Menu, MenuCommand, MenuEntry, MenuPopupPlacement},
    Button, Dialog, NumberInput, Radio, Rating, Step, Stepper, TextInput,
};
use foundation_context::Ctx;
use foundation_ui_runtime::{
    action::{
        ActionError, ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError,
    },
    view::{
        template_types::{Html, HtmlText},
        typed_action_reference, RenderPlatform,
    },
};
use foundation_ui_wire::{MountSurface, NodeKind};

use super::{
    sample_actions::{self, Family, Update},
    Category, Panel, Site,
};
use crate::stories::explorer::document::{input_error, with_state, Document};

#[derive(Debug, Default)]
pub(super) struct State {
    calendar: [Option<CalendarDate>; 4],
    calendar_today: Option<CalendarDate>,
    calendar_navigation: [Option<CalendarNavigation>; 4],
    calendar_focus: Option<(CalendarExample, CalendarView)>,
    calendar_day_focus: Option<(CalendarExample, CalendarDate)>,
    color: Option<ColorPicker>,
    picker: color_gallery::Gallery,
    date_gallery: Option<date_picker_gallery::Gallery>,
    form: form_gallery::Gallery,
    input_group: input_group_gallery::Gallery,
    number: numbers::Numbers,
    otp_input: otp_input_gallery::Gallery,
    picker_gallery: picker_gallery::Gallery,
    questionnaire_gallery: Option<questionnaire_gallery::Gallery>,
    rating: stars::Stars,
    speech_gallery: speech_gallery::Gallery,
    stepper: StepperSample,
    textarea: textarea_gallery::Gallery,
    time_gallery: Option<time_field_gallery::Gallery>,
}

fn date(year: u16, month: u8, day: u8) -> CalendarDate {
    CalendarDate::new(year, month, day).expect("Use a valid sample date")
}

fn month_label(month: CalendarMonth, ctx: &Ctx) -> Cow<'static, str> {
    match month.month() {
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

fn weekday_labels(ctx: &Ctx) -> [HtmlText; 7] {
    [
        foundation_i18n::text!(ctx, "Sun").into(),
        foundation_i18n::text!(ctx, "Mon").into(),
        foundation_i18n::text!(ctx, "Tue").into(),
        foundation_i18n::text!(ctx, "Wed").into(),
        foundation_i18n::text!(ctx, "Thu").into(),
        foundation_i18n::text!(ctx, "Fri").into(),
        foundation_i18n::text!(ctx, "Sat").into(),
    ]
}

fn month_sections(months: &[CalendarMonth], ctx: &Ctx) -> Vec<CalendarMonthSection> {
    months
        .iter()
        .map(|&month| {
            let label = month_label(month, ctx);
            let year = month.year().to_string();
            let title = foundation_i18n::text!(
                ctx,
                "{month} {year}",
                month = label.as_ref(),
                year = year.as_str()
            );
            CalendarMonthSection::new(month, title)
        })
        .collect()
}

fn format_day_label(ctx: &Ctx, month: &str, number: u8) -> HtmlText {
    let number = number.to_string();
    foundation_i18n::text!(
        ctx,
        "{month}, day {number}",
        month = month,
        number = number.as_str()
    )
    .into()
}

const fn sample_month(year: u16, month: u8) -> CalendarMonth {
    let Some(value) = CalendarMonth::new(year, month) else {
        panic!("Use a valid calendar month");
    };
    value
}

const MONTHS: [CalendarMonth; 3] = [
    sample_month(2028, 2),
    sample_month(2028, 3),
    sample_month(2028, 4),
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
            Site::Detail => &[Self::Single, Self::Multiple, Self::Disabled],
        }
    }

    const fn section(self) -> &'static str {
        match self {
            Self::TwoMonths => "calendar-travel",
            _ => self.name(),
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

    fn navigation(self, today: CalendarDate) -> CalendarNavigation {
        let visible = match self {
            Self::Multiple => 3,
            Self::TwoMonths => 2,
            Self::Single | Self::Disabled => 1,
        };
        CalendarNavigation::new(today)
            .with_visible_months(NonZeroUsize::new(visible).expect("Visible months nonzero"))
            .with_picker_enabled(matches!(self, Self::Single | Self::Disabled))
    }

    fn months(self, first: CalendarMonth) -> Vec<CalendarMonth> {
        match self {
            Self::TwoMonths => MONTHS[..2].to_vec(),
            _ => self.navigation(first.first_date()).visible_months(),
        }
    }
}

fn blocked_day() -> CalendarDate {
    date(2028, 3, 2)
}

fn calendar<const SERVER: bool>(
    example: CalendarExample,
    action: String,
    selected: Option<CalendarDate>,
) -> Calendar {
    let mut calendar = Calendar::new(example.name(), "Travel days", action);
    if SERVER {
        calendar = calendar.with_action_state();
    }
    calendar = match example {
        CalendarExample::TwoMonths => calendar
            .with_bounds(DateRange::new(date(2028, 2, 1), date(2028, 3, 31)))
            .with_disabled([blocked_day()]),
        CalendarExample::Disabled => calendar.with_disabled_weekdays([0, 3, 6]),
        CalendarExample::Single | CalendarExample::Multiple => calendar,
    };
    if let Some(selected) = selected {
        calendar.select(selected);
    }
    calendar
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
            ("Stepper", "size") => {
                state.stepper.size_menu = !state.stepper.size_menu;
                state.stepper.options_menu = false;
            }
            ("Stepper", "options") => {
                state.stepper.options_menu = !state.stepper.options_menu;
                state.stepper.size_menu = false;
            }
            ("Stepper", "axis") => {
                state.stepper.vertical = !state.stepper.vertical;
                state.stepper.options_menu = false;
            }
            ("Stepper", "disabled") => {
                state.stepper.disabled = !state.stepper.disabled;
                state.stepper.options_menu = false;
            }
            ("Calendar", command) => change_calendar_navigation(state, command)
                .ok_or_else(|| input_error("Choose an available calendar command"))?,
            ("ColorPicker", "reset") => state.color = None,
            ("ColorPicker", command) => state
                .picker
                .command(command)
                .ok_or_else(|| input_error("Choose an available picker action"))?,
            ("DatePicker", "reset") => date_picker_gallery::reset(&mut state.date_gallery),
            ("Form", "reset") => state.form.reset(),
            ("InputGroup", "reset") => state.input_group.reset(),
            ("NumberInput", "reset") => state.number = State::default().number,
            ("OtpInput", "reset") => state.otp_input.reset(),
            ("Picker", "reset") => state.picker_gallery.reset(),
            ("Questionnaire", "reset") => state.questionnaire_gallery = None,
            ("Rating", "reset") => state.rating = State::default().rating,
            ("Stepper", "reset") => state.stepper = StepperSample::default(),
            ("Stepper", command) => {
                state.stepper.size = STEP_SIZES
                    .iter()
                    .find(|(name, _, _)| *name == command)
                    .ok_or_else(|| input_error("Choose a step size"))?;
                state.stepper.size_menu = false;
            }
            ("Speech", "reset") => state.speech_gallery.reset(),
            ("Textarea", "reset") => state.textarea.reset(),
            ("TimeField", "reset") => state.time_gallery = None,
            _ => return Err(input_error("Use a named forms command")),
        }
        Ok(Update::Replace)
    }
}

fn change_calendar_navigation(state: &mut State, command: &str) -> Option<()> {
    state.calendar_focus = None;
    state.calendar_day_focus = None;
    let (section, command) = command.split_once('-')?;
    let example = CalendarExample::ALL
        .into_iter()
        .find(|example| example.section().strip_prefix("calendar-") == Some(section))?;
    let navigation = state.calendar_navigation[example as usize].as_mut()?;
    match command {
        "previous" => navigation.step(false).then_some(()),
        "next" => navigation.step(true).then_some(()),
        "month" => navigation.toggle_picker(CalendarView::Months).then_some(()),
        "year" => navigation.toggle_picker(CalendarView::Years).then_some(()),
        command => {
            let view = navigation.choose(command.strip_prefix("pick-")?)?;
            state.calendar_focus = Some((example, view));
            Some(())
        }
    }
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
            let visible = CalendarMonth::from_date(day);
            let weekday = day.sunday_index();
            (visible, day.day() - weekday.min(3).min(day.day() - 1))
        });
        let section = month_sections(&[visible], ctx)
            .into_iter()
            .next()
            .expect("Preview has one month")
            .with_day_range(first_day, Some(4));
        return calendar::<SERVER>(example, action, selected).render_month_grid_with(
            &weekday_labels(ctx),
            &[section],
            &CalendarMonthStyle::preview(),
            |month, number| format_day_label(ctx, month, number),
        );
    }
    calendar_gallery::render::<SERVER>(state, ctx, &action)
}

fn entry_control<const SERVER: bool>(
    state: &State,
    ctx: &Ctx,
    site: Site,
    key: &str,
    action: &str,
) -> Html {
    match key {
        "NumberInput" => state.number.render(ctx, site, action),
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
    items: &'static [(&'static str, &'static str, Option<&'static str>)],
    description: Option<&'static str>,
}

const STEP_GROUPS: [StepGroup; 4] = [
    StepGroup {
        name: "stepper-steps",
        title: "Horizontal Stepper",
        items: &[
            ("stepper-first", "Step 1", None),
            ("stepper-second", "Step 2", None),
            ("stepper-third", "Step 3", None),
        ],
        description: None,
    },
    StepGroup {
        name: "stepper-icons",
        title: "Icon Stepper",
        items: &[
            (
                "stepper-order",
                "Order Details",
                Some("/explorer-media/calendar.svg"),
            ),
            (
                "stepper-shipping",
                "Shipping",
                Some("/explorer-media/inbox.svg"),
            ),
            (
                "stepper-preview",
                "Preview",
                Some("/explorer-media/frame.svg"),
            ),
            ("stepper-finish", "Finish", Some("/explorer-media/info.svg")),
        ],
        description: None,
    },
    StepGroup {
        name: "stepper-vertical",
        title: "Vertical Stepper",
        items: &[
            (
                "stepper-building",
                "Step 1",
                Some("/explorer-media/layout-dashboard.svg"),
            ),
            (
                "stepper-asterisk",
                "Step 2",
                Some("/explorer-media/asterisk.svg"),
            ),
            (
                "stepper-folder",
                "Step 3",
                Some("/explorer-media/folder.svg"),
            ),
            (
                "stepper-check",
                "Step 4",
                Some("/explorer-media/circle-check.svg"),
            ),
        ],
        description: Some("Description"),
    },
    StepGroup {
        name: "stepper-center",
        title: "Text Center",
        items: &[
            ("stepper-center-1", "Step 1", None),
            ("stepper-center-2", "Step 2", None),
            ("stepper-center-3", "Step 3", None),
        ],
        description: Some("Desc"),
    },
];

#[allow(clippy::struct_excessive_bools)]
#[derive(Debug)]
struct StepperSample {
    current: [&'static str; 4],
    size: &'static StepSize,
    vertical: bool,
    disabled: bool,
    size_menu: bool,
    options_menu: bool,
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
            size_menu: false,
            options_menu: false,
        }
    }
}

fn stepper_section(id: &str, title: &str, body: Html) -> Html {
    let heading = format!("{id}-heading");
    let frame = format!("{id}-frame");
    let title = title.to_owned();
    foundation_ui_runtime::html! {
        <Stack class="kit-combo-section" spacing="0">
            <Text id={heading} class="kit-combo-heading">{title}</Text>
            <Stack id={frame} class="kit-combo-frame" align="center">
                <Stack class="kit-stepper-frame-inner" align="center">
                    {body}
                </Stack>
            </Stack>
        </Stack>
    }
}

#[allow(clippy::too_many_lines)]
fn stepper_sample<const SERVER: bool>(
    state: &StepperSample,
    ctx: &Ctx,
    site: Site,
    action: &str,
) -> Html {
    let mobile = crate::stories::explorer::document::is_mobile_platform(ctx);
    let step_size = match state.size.0 {
        "size-xsmall" => crate::components::RadioSize::XSmall,
        "size-small" => crate::components::RadioSize::Small,
        "size-medium" => crate::components::RadioSize::Medium,
        _ => crate::components::RadioSize::Large,
    };
    let render_group = |index: usize, vertical: bool, centered: bool| {
        let group = &STEP_GROUPS[index];
        let steps = group
            .items
            .iter()
            .enumerate()
            .map(|(offset, &(name, label, icon))| {
                let mut step = Step::new(name, label, !state.disabled);
                if let Some(prefix) = group.description {
                    step = step.with_description(format!("{prefix} for step {}.", offset + 1));
                }
                if let Some(asset) = icon {
                    step = step.with_icon(asset);
                }
                step
            })
            .collect();
        let mut stepper = Stepper::new(group.name, group.title, action.to_owned(), steps)
            .with_size(step_size)
            .with_mobile_layout(mobile);
        if centered {
            stepper = stepper.with_text_center(true);
        }
        if SERVER {
            stepper = stepper.with_action_state();
        }
        stepper.render_steps(state.current[index], vertical)
    };
    let primary = render_group(0, state.vertical, false);
    if matches!(site, Site::Preview) {
        return primary;
    }

    let size_trigger = sample_actions::button::<SERVER, Commands>(
        "Stepper",
        "size",
        format!("Size: {}", state.size.1),
    )
    .with_utility_classes("kit-alert-trigger");
    let size_entries = STEP_SIZES
        .iter()
        .map(|size| {
            let mut item = MenuCommand::new(
                sample_actions::name("Stepper", size.0),
                size.1,
                sample_actions::action::<SERVER, Commands>(),
                sample_actions::value("Stepper", size.0),
            )
            .with_checked(size == state.size)
            .with_utility_classes("kit-alert-choice");
            if SERVER {
                item = item.with_action_state();
            }
            MenuEntry::Command(item)
        })
        .collect();
    let size_menu = Menu::new("stepper-size-menu", "Size", size_trigger, size_entries)
        .with_popup_id("stepper-size-choices")
        .with_popup_anchor("stepper-size")
        .with_popup_placement(MenuPopupPlacement::Dropdown)
        .with_popup_classes("kit-alert-menu popup-top-right popup-gap-4")
        .render(state.size_menu);

    let options_trigger =
        sample_actions::button::<SERVER, Commands>("Stepper", "options", "Options")
            .with_utility_classes("kit-alert-trigger");
    let mut disabled_item = MenuCommand::checkbox(
        sample_actions::name("Stepper", "disabled"),
        "Disabled",
        sample_actions::action::<SERVER, Commands>(),
        sample_actions::value("Stepper", "disabled"),
        state.disabled,
    )
    .with_utility_classes("kit-alert-choice");
    let mut axis_item = MenuCommand::checkbox(
        sample_actions::name("Stepper", "axis"),
        "Vertical",
        sample_actions::action::<SERVER, Commands>(),
        sample_actions::value("Stepper", "axis"),
        state.vertical,
    )
    .with_utility_classes("kit-alert-choice");
    if SERVER {
        disabled_item = disabled_item.with_action_state();
        axis_item = axis_item.with_action_state();
    }
    let options_menu = Menu::new(
        "stepper-options-menu",
        "Options",
        options_trigger,
        vec![
            MenuEntry::Command(disabled_item),
            MenuEntry::Command(axis_item),
        ],
    )
    .with_popup_id("stepper-options-choices")
    .with_popup_anchor("stepper-options")
    .with_popup_placement(MenuPopupPlacement::Dropdown)
    .with_popup_classes("kit-alert-menu popup-top-right popup-gap-4")
    .render(state.options_menu);

    let heading = if state.vertical {
        "Vertical Stepper"
    } else {
        "Horizontal Stepper"
    };
    let primary_sec = stepper_section("stepper-sec-primary", heading, primary);
    let icons_sec = stepper_section(
        "stepper-sec-icons",
        "Icon Stepper",
        render_group(1, false, false),
    );
    let vertical_sec = stepper_section(
        "stepper-sec-vertical",
        "Vertical Stepper",
        foundation_ui_runtime::html! {
            <Stack class="kit-stepper-vertical-center" align="center">
                {render_group(2, true, false)}
            </Stack>
        },
    );
    let center_sec = stepper_section(
        "stepper-sec-center",
        "Text Center",
        render_group(3, false, true),
    );
    foundation_ui_runtime::html! {
        <Stack class="kit-stepper-page" spacing="12">
            <Stack class="example-toolbar" axis="horizontal" spacing="8">{size_menu}{options_menu}</Stack>
            <Stack class="kit-stepper-page" spacing="16">
                {primary_sec}
                {icons_sec}
                {vertical_sec}
                {center_sec}
            </Stack>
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
        "ColorPicker" if matches!(site, Site::Detail) => return state.picker.render::<SERVER>(),
        "ColorPicker" => state
            .color
            .clone()
            .unwrap_or_else(|| color_picker(action))
            .render_hover_palette(colors(), "Preview color"),
        "DatePicker" => {
            return date_picker_gallery::render::<SERVER>(state.date_gallery.as_ref(), ctx, site);
        }
        "Form" => return state.form.render::<SERVER>(site, ctx),
        "InputGroup" => return state.input_group.render::<SERVER>(site),
        "NumberInput" => entry_control::<SERVER>(state, ctx, site, key, &action),
        "OtpInput" => return state.otp_input.render::<SERVER>(site),
        "Picker" => state.picker_gallery.render::<SERVER>(site),
        "Questionnaire" => {
            if let Some(gallery) = state.questionnaire_gallery.as_ref() {
                gallery.render::<SERVER>(site)
            } else {
                questionnaire_gallery::Gallery::new::<SERVER>().render::<SERVER>(site)
            }
        }
        "Rating" => state.rating.render::<SERVER>(),
        "Speech" => state.speech_gallery.render::<SERVER>(site),
        "Stepper" => stepper_sample::<SERVER>(&state.stepper, ctx, site, &action),
        "Textarea" => return state.textarea.render::<SERVER>(site),
        "TimeField" => {
            if let Some(gallery) = state.time_gallery.as_ref() {
                gallery.render::<SERVER>(site)
            } else {
                time_field_gallery::Gallery::new::<SERVER>().render::<SERVER>(site)
            }
        }
        _ => unreachable!("Render a registered forms panel"),
    };
    if matches!(site, Site::Preview)
        || matches!(
            key,
            "Calendar"
                | "DatePicker"
                | "NumberInput"
                | "Picker"
                | "Rating"
                | "Questionnaire"
                | "Speech"
                | "Stepper"
                | "TimeField"
        )
    {
        return content;
    }
    let reset = button("reset", "Reset example");
    foundation_ui_runtime::html! { <Stack>{content}{reset}</Stack> }
}

fn fields(key: &str) -> &'static [&'static str] {
    match key {
        "ColorPicker" => &[
            "color-picker-first",
            "color-picker-second",
            "color-picker-hex",
            "color-picker-hue",
            "color-picker-saturation",
            "color-picker-lightness",
            "color-picker-alpha",
            "color-picker-accent-value",
            "color-picker-accent-blue",
            "color-picker-accent-red",
            "color-sheet-inline-alpha",
            "color-sheet-popup-alpha",
            "color-sheet-inline-wheel",
            "color-sheet-popup-wheel",
        ],
        "NumberInput" => numbers::FIELDS,
        "Rating" => &[
            "rating-stars-1",
            "rating-stars-2",
            "rating-stars-3",
            "rating-stars-4",
            "rating-stars-5",
            "rating-green-1",
            "rating-green-2",
            "rating-green-3",
            "rating-green-4",
            "rating-green-5",
            "rating-size",
            "rating-size-extra-small",
            "rating-size-small",
            "rating-size-medium",
            "rating-size-large",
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
                let source = match event.event_name.as_str() {
                    "tap" | "click" => event.input_value.as_str(),
                    "calendar-focus" if matches!(site, Site::Detail) => {
                        let Some((source, _)) = event.input_value.split_once('/') else {
                            return false;
                        };
                        source
                    }
                    _ => return false,
                };
                source.parse::<CalendarDate>().is_ok()
                    && site.owns(document, &format!("{prefix}-{source}"), event)
            };
            let calendar_field = match panel.key {
                "Calendar" => CalendarExample::for_site(site)
                    .iter()
                    .map(|example| example.name())
                    .find(|prefix| owns_day(*prefix)),
                "ColorPicker"
                    if matches!(site, Site::Detail)
                        && color_gallery::swatch(&event.input_value).is_some()
                        && site.owns(
                            document,
                            event
                                .input_value
                                .strip_suffix("/dark")
                                .unwrap_or(&event.input_value),
                            event,
                        ) =>
                {
                    Some("swatch")
                }
                "DatePicker" => date_picker_gallery::Gallery::locate(site, document, event),
                "Questionnaire"
                    if document
                        .panel_state
                        .forms_samples
                        .questionnaire_gallery
                        .as_ref()
                        .is_some_and(|g| g.owns(site, document, event))
                        || questionnaire_gallery::Gallery::new::<false>()
                            .owns(site, document, event) =>
                {
                    Some("questionnaire")
                }
                "Picker" if picker_gallery::Gallery::owns(site, document, event) => Some("picker"),
                "Speech" if speech_gallery::Gallery::owns(site, document, event) => Some("speech"),
                "TimeField" if time_field_gallery::Gallery::owns(site, document, event) => {
                    Some("time-field")
                }
                "Stepper" => STEP_GROUPS
                    .iter()
                    .flat_map(|group| group.items)
                    .map(|&(name, _, _)| name)
                    .find(|name| site.owns(document, name, event)),
                _ => None,
            };
            Some((site, panel.key, field.or(calendar_field)?))
        })
        .ok_or_else(|| input_error("Use a named forms control"))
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
            let example = CalendarExample::ALL
                .into_iter()
                .find(|example| example.name() == field)
                .ok_or_else(|| input_error("Choose a named calendar day"))?;
            if event == "calendar-focus" {
                return calendar_gallery::move_focus(state, example, value);
            }
            let chosen: CalendarDate = value
                .parse()
                .map_err(|_| input_error("Choose a calendar day"))?;
            if !calendar::<SERVER>(example, action::<SERVER>(), None).select(chosen) {
                return Err(input_error("Choose an available calendar day"));
            }
            state.calendar[example as usize] = Some(chosen);
            state.calendar_focus = None;
            state.calendar_day_focus = None;
        }
        "ColorPicker" => {
            let picker = state
                .color
                .get_or_insert_with(|| color_picker(action::<SERVER>()));
            picker.edit(value);
        }
        "DatePicker" => {
            unreachable!("DatePicker routes through date_picker_gallery::Gallery::interact")
        }
        _ => unreachable!("Dispatch a registered calendar or color control"),
    }
    Ok(())
}

struct LocalChange;
struct ServerChange;

impl RenderPlatform for LocalChange {
    type State = ();
    type Input = String;
    const NAME: &'static str = "explorer_forms_change";
    fn web(
        &self,
        ctx: &Context,
        event: Interaction<()>,
    ) -> impl std::future::Future<Output = ActionResult> {
        std::future::ready(change_form::<false, _>(ctx, "", &event))
    }
}

impl RenderPlatform for ServerChange {
    type State = String;
    type Input = String;
    const NAME: &'static str = "explorer_forms_change";
    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }
    fn web(
        &self,
        ctx: &Context,
        event: Interaction<String>,
    ) -> impl std::future::Future<Output = ActionResult> {
        std::future::ready(change_form::<true, _>(ctx, &event.state, &event))
    }
}

pub(super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    sample_actions::register::<SERVER, Commands>(actions)?;
    form_gallery::register::<SERVER>(actions)?;
    input_group_gallery::register::<SERVER>(actions)?;
    otp_input_gallery::register::<SERVER>(actions)?;
    textarea_gallery::register::<SERVER>(actions)?;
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
    foundation_i18n::text!(ctx, "A calendar to select a date or date range.")
}

fn title_color(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "ColorPicker")
}

fn description_color(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Choose and preview a color value.")
}

fn title_date(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "DatePicker")
}

fn description_date(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "A date picker to select a date or date range.")
}

fn title_form(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Form")
}

fn description_form(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Form to collect multiple inputs.")
}

fn title_input_group(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "InputGroup")
}

fn description_input_group(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(
        ctx,
        "Compose inputs and textareas with icons, text, actions, and toolbars in one frame."
    )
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
    foundation_i18n::text!(
        ctx,
        "Enter short verification and recovery codes with clear grouping and masking controls."
    )
}

fn title_picker(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Picker")
}

fn description_picker(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(
        ctx,
        "Native operating system file, folder, save, image, color, font, menu, and notification controls."
    )
}

fn title_questionnaire(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Questionnaire")
}

fn description_questionnaire(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(
        ctx,
        "Composable multi-step questions with answers, validation, progress, and navigation."
    )
}

fn title_rating(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Rating")
}

fn description_rating(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "A simple interactive star rating component.")
}

fn title_speech(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Speech")
}

fn description_speech(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(
        ctx,
        "Dictate text through the system recognizer or your own."
    )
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
    foundation_i18n::text!(ctx, "Input with multi-line mode.")
}

fn title_time(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "TimeField")
}

fn description_time(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(
        ctx,
        "Edit a time of day segment by segment, on a 24-hour or 12-hour clock."
    )
}

pub(super) const PANELS: &[Panel] = &[
    Panel::new(
        "Calendar",
        title_calendar,
        description_calendar,
        "",
        Category::Forms,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "ColorPicker",
        title_color,
        description_color,
        "",
        Category::Forms,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "DatePicker",
        title_date,
        description_date,
        "",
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
        "",
        Category::Forms,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "NumberInput",
        title_number,
        description_number,
        "",
        Category::Forms,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "OtpInput",
        title_otp,
        description_otp,
        "",
        Category::Forms,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Picker",
        title_picker,
        description_picker,
        "",
        Category::Forms,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Questionnaire",
        title_questionnaire,
        description_questionnaire,
        "",
        Category::Forms,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Rating",
        title_rating,
        description_rating,
        "",
        Category::Forms,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Speech",
        title_speech,
        description_speech,
        "",
        Category::Forms,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Stepper",
        title_stepper,
        description_stepper,
        "",
        Category::Forms,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Textarea",
        title_textarea,
        description_textarea,
        "",
        Category::Forms,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "TimeField",
        title_time,
        description_time,
        "",
        Category::Forms,
        [render::<false>, render::<true>],
    ),
];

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
            "ColorPicker" if matches!(site, Site::Detail) => {
                if !state
                    .picker
                    .interact(field, value, &event.event_name)
                    .ok_or_else(|| input_error("Use the open color picker"))?
                {
                    return Ok(());
                }
            }
            "Calendar" | "ColorPicker" => {
                change_date::<SERVER>(state, key, field, value, &event.event_name)?;
            }
            "DatePicker" => {
                date_picker_gallery::ensure_gallery::<SERVER>(&mut state.date_gallery, ctx.inner())
                    .interact::<SERVER>(field, value, &event.event_name)?;
            }
            "NumberInput" => {
                return numbers::change::<SERVER>(
                    ctx,
                    document,
                    site,
                    field,
                    &event.event_name,
                    value,
                );
            }
            "Picker" => {
                return picker_gallery::interact::<SERVER, _>(ctx, document, site, event);
            }
            "Questionnaire" => {
                return questionnaire_gallery::interact::<SERVER, _>(ctx, document, site, event);
            }
            "Speech" => {
                return speech_gallery::interact::<SERVER, _>(ctx, document, site, event);
            }
            "Rating" => {
                if !matches!(event.event_name.as_str(), "tap" | "click")
                    || field != value
                    || !state.rating.activate(field)
                {
                    return Err(input_error("Choose a star or size"));
                }
            }
            "Stepper" => {
                if state.stepper.disabled
                    || field != value
                    || !matches!(event.event_name.as_str(), "tap" | "click")
                {
                    return Err(input_error("Choose an enabled step"));
                }
                let group = STEP_GROUPS
                    .iter()
                    .position(|group| group.items.iter().any(|&(name, _, _)| name == field))
                    .ok_or_else(|| input_error("Choose a named step"))?;
                state.stepper.current[group] = field;
            }
            "TimeField" => {
                return time_field_gallery::interact::<SERVER, _>(ctx, document, site, event);
            }
            _ => return Err(input_error("Use a named forms control")),
        }
        site.replace::<SERVER>(ctx, document, key)
    })?
}
