//! Lay out the independent Calendar examples.

use super::{
    calendar, input_error, month_label, sample_actions, CalendarDate, CalendarExample,
    CalendarMonth, CalendarNavigation, CalendarView, Commands, Cow, Ctx, Html, Site, State,
};
use chrono::Datelike;
use foundation_ui_runtime::action::ActionResult;

fn resolve_today(
    ctx: &Ctx,
) -> Result<
    CalendarDate,
    foundation_errstacks::ErrorTrace<foundation_ui_runtime::action::ActionError>,
> {
    if let Some(day) = ctx.get::<crate::stories::explorer::CalendarToday>() {
        return Ok(day.0);
    }
    let seconds = foundation_compact::time::unix_seconds(ctx.clock().wall_now());
    let local = chrono::DateTime::from_timestamp(seconds, 0)
        .ok_or_else(|| input_error("Calendar clock outside the supported range"))?;
    #[cfg(not(target_family = "wasm"))]
    let local = local.with_timezone(&chrono::Local);
    let year = u16::try_from(local.year()).map_err(|_| input_error("Invalid Calendar year"))?;
    CalendarDate::new(
        year,
        u8::try_from(local.month()).expect("Use a month"),
        u8::try_from(local.day()).expect("Use a day"),
    )
    .ok_or_else(|| input_error("Invalid Calendar date"))
}

impl super::super::State {
    pub(crate) fn prepare_calendar(&mut self, key: &str, ctx: &Ctx) -> ActionResult {
        let state = &mut self.forms_samples;
        if key != "Calendar" || state.calendar_today.is_some() {
            return Ok(());
        }
        let today = resolve_today(ctx)?;
        state.calendar_today = Some(today);
        for example in CalendarExample::ALL {
            state.calendar_navigation[example as usize] = Some(example.navigation(today));
        }
        Ok(())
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
    let label = match (navigation.view(), forward) {
        (CalendarView::Years, false) => foundation_i18n::text!(ctx, "Previous years"),
        (CalendarView::Years, true) => foundation_i18n::text!(ctx, "Next years"),
        (_, false) => foundation_i18n::text!(ctx, "Previous month"),
        (_, true) => foundation_i18n::text!(ctx, "Next month"),
    };
    let rtl = ctx
        .get::<foundation_i18n::RenderLanguage>()
        .is_some_and(|locale| locale.language() == "ar");
    let name = format!("{}-{action}-icon", example.name());
    let source = if forward == rtl {
        "/explorer-media/chevron-left.svg"
    } else {
        "/explorer-media/chevron-right.svg"
    };
    let icon = foundation_ui_runtime::html! { <Image id={name} class="icon-tint decorative-icon kit-calendar-symbol" source={source} width="16" height="16"/> };
    sample_actions::button::<SERVER, Commands>("Calendar", &format!("{section}-{action}"), label)
        .with_utility_classes("kit-calendar-trigger kit-calendar-arrow center-face")
        .render_with_content(icon, navigation.can_step(forward))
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
                    "kit-calendar-trigger center-face selected-face focus-on-update"
                } else {
                    "kit-calendar-trigger center-face selected-face"
                };
                sample_actions::button::<SERVER, Commands>(
                    "Calendar",
                    &format!("{section}-{name}"),
                    label,
                )
                .with_selected(navigation.view() == view)
                .with_utility_classes(focus)
                .render(true)
            };
            let first = navigation.first();
            let month = selector("month", month_label(first, ctx), CalendarView::Months);
            let year = selector("year", first.year().to_string().into(), CalendarView::Years);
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
    let wide = matches!(example, CalendarExample::Multiple);
    let titles = wide.then(|| multi_titles(ctx, navigation.first()));
    let class = if wide {
        "kit-calendar-nav kit-calendar-wide-nav"
    } else {
        "kit-calendar-nav"
    };
    let selector_spacing = if wide { "0" } else { "20" };
    Some(foundation_ui_runtime::html! {
        <Stack class={class} axis="horizontal" spacing="0">
            {previous}<Stack class="kit-calendar-selectors" axis="horizontal" spacing={selector_spacing}>{selectors}{titles}</Stack>{next}
        </Stack>
    })
}

fn calendar_picker<const SERVER: bool>(
    ctx: &Ctx,
    example: CalendarExample,
    navigation: CalendarNavigation,
) -> Option<Html> {
    let heading = match navigation.view() {
        CalendarView::Days => return None,
        CalendarView::Months => foundation_i18n::text!(ctx, "Choose a month"),
        CalendarView::Years => foundation_i18n::text!(ctx, "Choose a year"),
    };
    let section = example
        .section()
        .strip_prefix("calendar-")
        .expect("Name the example");
    let year = navigation.first().year();
    let name = format!("{}-picker", example.section());
    navigation.render_picker(name, heading.into(), |view, value, selected| {
        let (target, label): (&'static str, Cow<'static, str>) = match view {
            CalendarView::Months => (
                "month",
                month_label(
                    CalendarMonth::new(year, u8::try_from(value).expect("Use a month"))
                        .expect("Use a valid month"),
                    ctx,
                ),
            ),
            CalendarView::Years | CalendarView::Days => ("year", value.to_string().into()),
        };
        sample_actions::button::<SERVER, Commands>(
            "Calendar",
            &format!("{section}-pick-{target}-{value}"),
            label,
        )
        .with_selected(selected)
        .with_utility_classes("kit-calendar-trigger center-face selected-face")
        .render(true)
    })
}

fn multi_titles(ctx: &Ctx, first: CalendarMonth) -> Html {
    let axis = if crate::stories::explorer::document::is_mobile_platform(ctx) {
        "vertical"
    } else {
        "horizontal"
    };
    let titles = CalendarExample::Multiple
        .months(first)
        .into_iter()
        .map(|month| {
            let id = format!("calendar-multiple-{}-title", month.key());
            let label = month_label(month, ctx);
            let year = month.year().to_string();
            let title = foundation_i18n::text!(
                ctx,
                "{month} {year}",
                month = label.as_ref(),
                year = year.as_str()
            );
            foundation_ui_runtime::html! {
                <Stack class="kit-calendar-title-slot" align="center">
                    <Text id={id} class="kit-calendar-title">{title}</Text>
                </Stack>
            }
        })
        .collect::<Vec<_>>();
    foundation_ui_runtime::html! {<Stack axis={axis} spacing="0">{titles}</Stack>}
}

fn month_grid(
    ctx: &Ctx,
    example: CalendarExample,
    month: CalendarMonth,
    control: &crate::components::fields::Calendar,
) -> Html {
    let days = control.render_month(month.first_date());
    let labels = [
        foundation_i18n::text!(ctx, "Su"),
        foundation_i18n::text!(ctx, "Mo"),
        foundation_i18n::text!(ctx, "Tu"),
        foundation_i18n::text!(ctx, "We"),
        foundation_i18n::text!(ctx, "Th"),
        foundation_i18n::text!(ctx, "Fr"),
        foundation_i18n::text!(ctx, "Sa"),
    ];
    let weekdays = labels
        .into_iter()
        .map(|day| {
            foundation_ui_runtime::html! {<Text class="kit-calendar-weekday">{day}</Text>}
        })
        .collect::<Vec<_>>();
    let id = format!("{}-{}", example.name(), month.key());
    foundation_ui_runtime::html! {
        <Stack id={id} class="kit-calendar-month" spacing="0">
            <Stack axis="horizontal" spacing="0">{weekdays}</Stack>
            {days}
        </Stack>
    }
}

fn days<const SERVER: bool>(
    state: &State,
    ctx: &Ctx,
    example: CalendarExample,
    first: CalendarMonth,
    action: &str,
) -> Html {
    let today = state
        .calendar_today
        .unwrap_or_else(|| resolve_today(ctx).expect("Use the supplied date"));
    let mobile = crate::stories::explorer::document::is_mobile_platform(ctx);
    let mut control =
        calendar::<SERVER>(example, action.to_owned(), state.calendar[example as usize])
            .with_today(today)
            .with_mobile_layout(mobile);
    if matches!(example, CalendarExample::Multiple) {
        control = control.with_scoped_adjacent();
    }
    if let Some((_, day)) = state
        .calendar_day_focus
        .filter(|(owner, _)| *owner == example)
    {
        control = control.with_focus_date(day);
    }
    let grids = example
        .months(first)
        .into_iter()
        .map(|month| month_grid(ctx, example, month, &control))
        .collect::<Vec<_>>();
    let grid_spacing = if matches!(example, CalendarExample::Multiple) {
        "15"
    } else {
        "16"
    };
    control.render_month_grids(grids, grid_spacing)
}

pub(super) fn move_focus(state: &mut State, example: CalendarExample, input: &str) -> ActionResult {
    let invalid = || input_error("Choose a reachable calendar date");
    let (source, target) = input.split_once('/').ok_or_else(invalid)?;
    let source: CalendarDate = source.parse().map_err(|_| invalid())?;
    let target: CalendarDate = target.parse().map_err(|_| invalid())?;
    let nav = state.calendar_navigation[example as usize]
        .as_mut()
        .ok_or_else(invalid)?;
    let index = |date: CalendarDate| i32::from(date.year()) * 12 + i32::from(date.month());
    let shift = index(target) - index(source);
    if !matches!(shift.abs(), 1 | 12)
        || !matches!(nav.view(), CalendarView::Days)
        || matches!(example, CalendarExample::TwoMonths)
        || (example == CalendarExample::Disabled && matches!(target.sunday_index(), 0 | 3 | 6))
    {
        return Err(invalid());
    }
    nav.step_months(shift).ok_or_else(invalid)?;
    state.calendar_focus = None;
    state.calendar_day_focus = Some((example, target));
    Ok(())
}

fn example_body<const SERVER: bool>(
    state: &State,
    ctx: &Ctx,
    example: CalendarExample,
    action: &str,
) -> Html {
    let index = example as usize;
    let navigation = state.calendar_navigation[index].unwrap_or_else(|| {
        let today = state
            .calendar_today
            .unwrap_or_else(|| resolve_today(ctx).expect("Use the supplied date"));
        example.navigation(today)
    });
    let wide = matches!(example, CalendarExample::Multiple);
    let bar = calendar_navigation_bar::<SERVER>(ctx, example, navigation, state.calendar_focus);
    let view = calendar_picker::<SERVER>(ctx, example, navigation)
        .unwrap_or_else(|| days::<SERVER>(state, ctx, example, navigation.first(), action));
    let id = example.name();
    let class = if wide {
        "calendar-days calendar-paging kit-calendar kit-calendar-wide"
    } else {
        "calendar-days calendar-paging kit-calendar"
    };
    let card = foundation_ui_runtime::html! {
        <Stack id={id} class={class} spacing="2" align="center">{bar}{view}</Stack>
    };
    if wide {
        foundation_ui_runtime::html! {
            <Scroll id="calendar-multiple-viewport" class="kit-calendar-scroll preserve-viewport">{card}</Scroll>
        }
    } else {
        card
    }
}

pub(super) fn render<const SERVER: bool>(state: &State, ctx: &Ctx, action: &str) -> Html {
    let sections = CalendarExample::for_site(Site::Detail)
        .iter()
        .copied()
        .map(|example| {
            let title = example.title(ctx);
            let description = example.description(ctx);
            let prefix = example.name();
            let heading = format!("{prefix}-heading");
            let caption = format!("{prefix}-description");
            let frame = format!("{prefix}-frame");
            let body = example_body::<SERVER>(state, ctx, example, action);
            foundation_ui_runtime::html! {
                <Stack class="kit-calendar-section" spacing="0">
                    <Text id={heading} class="kit-calendar-heading">{title}</Text>
                    <Text id={caption} class="kit-calendar-description">{description}</Text>
                    <Stack id={frame} class="kit-calendar-frame" align="center">{body}</Stack>
                </Stack>
            }
        })
        .collect::<Vec<_>>();
    foundation_ui_runtime::html! {<Stack class="kit-calendar-section" spacing="36">{sections}</Stack>}
}
