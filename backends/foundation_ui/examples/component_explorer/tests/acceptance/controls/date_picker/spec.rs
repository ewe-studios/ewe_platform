//! Define the values and action order for each Date Picker example.

use super::{
    dsl::{DatePickerSteps, Example},
    protocol::DatePickerPanel,
};

pub(super) struct DatePickerSpec<'a, D> {
    driver: &'a mut D,
}

impl<'a, D: DatePickerPanel> DatePickerSpec<'a, D> {
    pub(super) fn new(driver: &'a mut D) -> Self {
        Self { driver }
    }

    pub(super) async fn act_and_observe(&mut self, example: &Example, name: &str) {
        let index = example
            .steps
            .iter()
            .position(|step| step.name == Some(name))
            .expect("Find the named example");
        let (prior, remaining) = example.steps.split_at(index);
        let step = &remaining[0];
        let mut dsl = DatePickerSteps::new(self.driver);
        dsl.given(example, prior).await;
        let result = dsl.when(step).await;
        dsl.then(step.then, result).await;
    }
}

// Name each checked action. An underscore marks a setup action.
macro_rules! date_picker_examples {
    ($register:ident) => {
        use $crate::date_picker::{
            dsl::Observation::{Accepted, Display as Shows, Expanded, Focused, Present},
            protocol::{
                Action::{ClickDay, Enter, Escape, Focus, Increment},
                Display::{DateValue, TimeValue, Value},
                Picker::{
                    Birthday, Custom, Default, Excluded, Filled, Interval, Minute, Plain, Preview,
                    Range, Seconds, Twelve,
                },
                Size::{ExtraSmall, Large, Medium, Small},
                Target::{
                    ChooseSize, Clear, Day, Detail as DetailEntry, MonthView, Next, Open,
                    PickMonth, PickYear, Popup, Preset, Prev, SizeMenu, Time, YearView,
                },
                TimePart::{Hour, Minute as MinutePart, Second},
            },
        };

        $register! {
            SINGLE_AND_PRESETS(Detail, [
                Shows(Value(Default), "2026/12/16"),
                Shows(DateValue, "Value: None"),
            ]) {
                default_opens_anchored_popover_with_presets => Enter(Open(Default)),
                    [Accepted(true), Expanded(Default, true), Present(Popup(Default), true),
                    Present(Preset(Default, 1), true)],
                default_month_picker_navigates_and_steps => Enter(MonthView(Default)),
                    [Accepted(true), Present(PickMonth(Default, 11), true)],
                _ => Enter(PickMonth(Default, 11)), [Accepted(true)],
                _ => Enter(Next(Default)), [Accepted(true)],
                default_preset_yesterday_commits_and_closes => Enter(Preset(Default, 1)),
                    [Accepted(true), Expanded(Default, false), Present(Popup(Default), false),
                    Shows(Value(Default), "2026/12/15"), Shows(DateValue, "Value: Some(\"2026-12-15\")")],
                clearing_default_restores_prompt => Enter(Clear(Default)),
                    [Accepted(true), Shows(Value(Default), "Choose a date"), Shows(DateValue, "Value: None")],
                _ => Enter(Open(Default)), [Accepted(true)],
                _ => Enter(Preset(Default, 7)), [Accepted(true)],
                preset_last_week_commits_and_closes => Enter(Open(Default)),
                    [Accepted(true), Expanded(Default, true), Shows(Value(Default), "2026/12/09")],
                escape_closes_popover_and_restores_focus => Escape,
                    [Expanded(Default, false), Focused(Open(Default)), Shows(Value(Default), "2026/12/09")],
            }

            RANGE_AND_PARTIAL_SELECTION(Detail, [
                Shows(Value(Filled), "2026/12/16 - 2026/12/20"),
                Shows(Value(Range), "Range mode picker"),
            ]) {
                empty_range_opens_anchored_popover => Enter(Open(Range)),
                    [Accepted(true), Expanded(Range, true), Present(Popup(Range), true)],
                first_endpoint_keeps_popover_open => ClickDay(Range, "2026-12-10"),
                    [Expanded(Range, true), Present(Popup(Range), true)],
                second_endpoint_completes_range_and_closes => ClickDay(Range, "2026-12-14"),
                    [Expanded(Range, false), Present(Popup(Range), false), Focused(Open(Range)),
                    Shows(Value(Range), "2026/12/10 - 2026/12/14"),
                    Shows(DateValue, "Value: Some(\"2026-12-10 - 2026-12-14\")")],
                _ => Enter(Open(Range)), [Accepted(true)],
                _ => ClickDay(Range, "2026-12-01"), [],
                escape_preserves_committed_range => Escape,
                    [Expanded(Range, false), Focused(Open(Range)),
                    Shows(Value(Range), "2026/12/10 - 2026/12/14")],
                clearing_range_restores_placeholder => Enter(Clear(Range)),
                    [Accepted(true), Shows(Value(Range), "Range mode picker")],
                _ => Enter(Open(Filled)), [Accepted(true)],
                filled_preset_last_7_days_updates_range => Enter(Preset(Filled, 7)),
                    [Accepted(true), Expanded(Filled, false),
                    Shows(Value(Filled), "2026/12/09 - 2026/12/16")],
            }

            DISABLED_DAYS(Detail, [
                Shows(Value(Interval), "2026/12/16"),
                Shows(Value(Excluded), "2026-12-15"),
                Shows(Value(Custom), "2026/12/16"),
            ]) {
                _ => Enter(Open(Default)), [Accepted(true)],
                default_weekend_day_19_rejects_focus => Focus(Day(Default, "2026-12-19")), [Accepted(false)],
                default_weekday_17_commits_and_closes => ClickDay(Default, "2026-12-17"),
                    [Expanded(Default, false), Shows(Value(Default), "2026/12/17")],
                _ => Enter(Open(Interval)), [Accepted(true)],
                interval_out_of_bounds_day_15_rejects_focus => Focus(Day(Interval, "2026-12-15")), [Accepted(false)],
                interval_allowed_day_20_commits => ClickDay(Interval, "2026-12-20"),
                    [Expanded(Interval, false), Shows(Value(Interval), "2026/12/20")],
                _ => Enter(Open(Excluded)), [Accepted(true)],
                excluded_day_16_rejects_focus => Focus(Day(Excluded, "2026-12-16")), [Accepted(false)],
                excluded_allowed_day_14_commits_iso => ClickDay(Excluded, "2026-12-14"),
                    [Expanded(Excluded, false), Shows(Value(Excluded), "2026-12-14")],
                _ => Enter(Open(Custom)), [Accepted(true)],
                custom_day_5_rejects_focus => Focus(Day(Custom, "2026-12-05")), [Accepted(false)],
                custom_day_6_commits => ClickDay(Custom, "2026-12-06"),
                    [Expanded(Custom, false), Shows(Value(Custom), "2026/12/06")],
            }

            DATE_AND_TIME(Detail, [
                Shows(Value(Minute), "2026/12/16 11:10"),
                Shows(Value(Seconds), "With seconds"),
                Shows(Value(Twelve), "12-hour clock"),
                Shows(TimeValue, "Value: None"),
            ]) {
                _ => Enter(Open(Minute)), [Accepted(true)],
                picking_date_keeps_time_popover_open => ClickDay(Minute, "2026-12-17"),
                    [Expanded(Minute, true), Present(Popup(Minute), true),
                    Shows(Value(Minute), "2026/12/17 11:10"),
                    Shows(TimeValue, "Value: Some(\"2026-12-17 11:10:00\")")],
                _ => Focus(Time(Minute, MinutePart)), [Accepted(true)],
                minute_increment_updates_live => Increment,
                    [Shows(Value(Minute), "2026/12/17 11:11"),
                    Shows(TimeValue, "Value: Some(\"2026-12-17 11:11:00\")")],
                clicking_selected_day_again_closes_popover => ClickDay(Minute, "2026-12-17"),
                    [Expanded(Minute, false), Present(Popup(Minute), false)],
                _ => Enter(Open(Seconds)), [Accepted(true)],
                _ => ClickDay(Seconds, "2026-12-18"), [],
                _ => Focus(Time(Seconds, Second)), [Accepted(true)],
                second_increment_updates_live => Increment,
                    [Shows(Value(Seconds), "2026/12/18 09:00:01"),
                    Shows(TimeValue, "Value: Some(\"2026-12-18 09:00:01\")")],
                _ => Escape, [],
                _ => Enter(Open(Twelve)), [Accepted(true)],
                _ => ClickDay(Twelve, "2026-12-18"), [],
                _ => Focus(Time(Twelve, Hour)), [Accepted(true)],
                _ => Increment, [],
                _ => Focus(Time(Twelve, Hour)), [Accepted(true)],
                _ => Increment, [],
                _ => Focus(Time(Twelve, Hour)), [Accepted(true)],
                twelve_hour_noon_updates_period => Increment,
                    [Shows(Value(Twelve), "2026/12/18 12:00 PM"),
                    Shows(TimeValue, "Value: Some(\"2026-12-18 12:00:00\")")],
            }

            YEAR_RANGE_AND_PLAIN(Detail, [
                Shows(Value(Birthday), "Select birthday"),
                Shows(Value(Plain), "Without appearance"),
            ]) {
                _ => Enter(Open(Birthday)), [Accepted(true)],
                _ => Enter(YearView(Birthday)), [Accepted(true)],
                birthday_year_above_2026_unavailable => Focus(PickYear(Birthday, 2027)), [Accepted(false)],
                _ => Enter(Prev(Birthday)), [Accepted(true)],
                _ => Enter(PickYear(Birthday, 2000)), [Accepted(true)],
                birthday_selects_year_2000_day => ClickDay(Birthday, "2000-12-16"),
                    [Expanded(Birthday, false), Shows(Value(Birthday), "2000/12/16")],
                _ => Enter(SizeMenu), [Accepted(true)],
                _ => Enter(ChooseSize(Small)), [Accepted(true)],
                _ => Enter(SizeMenu), [Accepted(true)],
                _ => Enter(ChooseSize(Large)), [Accepted(true)],
                _ => Enter(SizeMenu), [Accepted(true)],
                _ => Enter(ChooseSize(ExtraSmall)), [Accepted(true)],
                _ => Enter(SizeMenu), [Accepted(true)],
                _ => Enter(ChooseSize(Medium)), [Accepted(true)],
                _ => Enter(Open(Plain)), [Accepted(true)],
                plain_picker_selects_day => ClickDay(Plain, "2026-12-17"),
                    [Expanded(Plain, false), Shows(Value(Plain), "2026/12/17")],
            }

            PREVIEW_RANGE(FilteredGallery, []) {
                _ => Enter(Open(Preview)), [Accepted(true)],
                _ => ClickDay(Preview, "2026-12-10"), [],
                preview_range_completes_on_second_day => ClickDay(Preview, "2026-12-14"),
                    [Expanded(Preview, false), Shows(Value(Preview), "2026/12/10 - 2026/12/14")],
                opening_detail_preserves_range => Enter(DetailEntry),
                    [Accepted(true), Shows(Value(Range), "2026/12/10 - 2026/12/14")],
            }
        }
    };
}

pub(super) use date_picker_examples;
