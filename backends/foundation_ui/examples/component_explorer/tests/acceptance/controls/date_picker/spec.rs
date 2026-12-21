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
            dsl::Observation::{Accepted, Display as Shows, Draft, Expanded, Focused, Unavailable},
            protocol::{
                Action::{ClickDay, ConfirmFocused, Enter, Escape, Focus, Increment, TypeBirthday},
                Display::{Changes, PreviewResult, Result, TimeResult, Value},
                Picker::{Birthday, Custom, Default, Excluded, Filled, Interval, Minute, Plain,
                    Preview, Range, Seconds, Twelve},
                Size::{ExtraSmall, Large, Medium, Small},
                Target::{ChooseSize, Clear, Confirm, Day, Detail as DetailEntry, Open, Preset, Time},
                TimePart::{Hour, Minute as MinutePart, Second},
            },
        };

        $register! {
            PARTIAL_RANGE(Detail, []) {
                empty_range_opens_without_confirm_available => Enter(Open(Range)),
                    [Accepted(true), Expanded(Range, true), Unavailable(Confirm(Range))],
                first_pointer_endpoint_stays_pending => ClickDay(Range, "2028-02-29"),
                    [Draft(Range, "2028-02-29"), Unavailable(Confirm(Range))],
                blocked_range_endpoint_rejects_focus => Focus(Day(Range, "2028-03-02")), [Accepted(false)],
                blocked_range_endpoint_does_not_complete_the_range => ClickDay(Range, "2028-03-02"),
                    [Unavailable(Confirm(Range)), Shows(Changes, "Changes: 0")],
                allowed_endpoint_completes_the_range_draft => Enter(Day(Range, "2028-03-03")),
                    [Accepted(true), Draft(Range, "2028-02-29 – 2028-03-03")],
                confirming_the_range_returns_focus_and_updates_result => Enter(Confirm(Range)),
                    [Accepted(true), Focused(Open(Range)), Expanded(Range, false),
                    Shows(Result, "2028-02-29 – 2028-03-03")],
                _ => Enter(Open(Range)), [Accepted(true)],
                new_first_endpoint_disables_confirm_again => Enter(Day(Range, "2028-03-01")),
                    [Accepted(true), Unavailable(Confirm(Range))],
                escape_preserves_the_confirmed_range_and_neighboring_values => Escape,
                    [Focused(Open(Range)), Shows(Result, "2028-02-29 – 2028-03-03"),
                    Shows(Changes, "Changes: 1"), Shows(Value(Default), "2028-03-08"),
                    Shows(Value(Filled), "2028-03-08 – 2028-03-12")],
            }

            PRESETS(Detail, []) {
                default_last_1_days_updates_value_and_result => Enter(Preset(Default, 1)),
                    [Accepted(true), Shows(Value(Default), "2028-03-07"), Shows(Result, "2028-03-07")],
                default_last_7_days_updates_value_and_result => Enter(Preset(Default, 7)),
                    [Accepted(true), Shows(Value(Default), "2028-03-01"), Shows(Result, "2028-03-01")],
                default_last_30_days_updates_value_and_result => Enter(Preset(Default, 30)),
                    [Accepted(true), Shows(Value(Default), "2028-02-07"), Shows(Result, "2028-02-07")],
                clearing_default_restores_its_prompt => Enter(Clear(Default)),
                    [Accepted(true), Shows(Value(Default), "Choose a date")],
                filled_last_7_days_updates_value_and_result => Enter(Preset(Filled, 7)),
                    [Accepted(true), Shows(Value(Filled), "2028-03-01 – 2028-03-08"), Shows(Result, "2028-03-01 – 2028-03-08")],
                filled_last_14_days_updates_value_and_result => Enter(Preset(Filled, 14)),
                    [Accepted(true), Shows(Value(Filled), "2028-02-23 – 2028-03-08"), Shows(Result, "2028-02-23 – 2028-03-08")],
                filled_last_30_days_updates_value_and_result => Enter(Preset(Filled, 30)),
                    [Accepted(true), Shows(Value(Filled), "2028-02-07 – 2028-03-08"), Shows(Result, "2028-02-07 – 2028-03-08")],
                filled_last_90_days_updates_value_and_result => Enter(Preset(Filled, 90)),
                    [Accepted(true), Shows(Value(Filled), "2027-12-09 – 2028-03-08"), Shows(Result, "2027-12-09 – 2028-03-08")],
                clearing_filled_restores_its_prompt => Enter(Clear(Filled)),
                    [Accepted(true), Shows(Value(Filled), "Range mode picker")],
                range_last_7_days_updates_value_and_result => Enter(Preset(Range, 7)),
                    [Accepted(true), Shows(Value(Range), "2028-03-01 – 2028-03-08"), Shows(Result, "2028-03-01 – 2028-03-08")],
                range_last_14_days_updates_value_and_result => Enter(Preset(Range, 14)),
                    [Accepted(true), Shows(Value(Range), "2028-02-23 – 2028-03-08"), Shows(Result, "2028-02-23 – 2028-03-08")],
                range_last_30_days_updates_value_and_result => Enter(Preset(Range, 30)),
                    [Accepted(true), Shows(Value(Range), "2028-02-07 – 2028-03-08"), Shows(Result, "2028-02-07 – 2028-03-08")],
                range_last_90_days_updates_value_and_result => Enter(Preset(Range, 90)),
                    [Accepted(true), Shows(Value(Range), "2027-12-09 – 2028-03-08"), Shows(Result, "2027-12-09 – 2028-03-08")],
                clearing_range_restores_its_prompt => Enter(Clear(Range)),
                    [Accepted(true), Shows(Value(Range), "Range mode picker")],
                _ => Enter(Open(Filled)), [Accepted(true)],
                _ => Enter(Day(Filled, "2028-02-29")), [Accepted(true)],
                _ => Enter(Day(Filled, "2028-03-08")), [Accepted(true)],
                filled_range_can_confirm_new_dates_after_clear => Enter(Confirm(Filled)),
                    [Accepted(true), Shows(Value(Filled), "2028-02-29 – 2028-03-08")],
            }

            DISABLED_DAYS(Detail, []) {
                _ => Enter(Open(Default)), [Accepted(true)],
                default_blocked_day_11_rejects_focus => Focus(Day(Default, "2028-03-11")), [Accepted(false)],
                default_blocked_day_11_keeps_confirm_unavailable => ClickDay(Default, "2028-03-11"),
                    [Unavailable(Confirm(Default))],
                default_blocked_day_12_rejects_focus => Focus(Day(Default, "2028-03-12")), [Accepted(false)],
                default_blocked_day_12_keeps_confirm_unavailable => ClickDay(Default, "2028-03-12"),
                    [Unavailable(Confirm(Default)), Shows(Changes, "Changes: 0")],
                _ => ClickDay(Default, "2028-03-10"), [],
                default_permitted_day_can_be_confirmed => Enter(Confirm(Default)),
                    [Accepted(true), Shows(Value(Default), "2028-03-10")],
                _ => Enter(Open(Interval)), [Accepted(true)],
                interval_blocked_day_7_rejects_focus => Focus(Day(Interval, "2028-03-07")), [Accepted(false)],
                interval_blocked_day_7_keeps_confirm_unavailable => ClickDay(Interval, "2028-03-07"),
                    [Unavailable(Confirm(Interval))],
                interval_blocked_day_14_rejects_focus => Focus(Day(Interval, "2028-03-14")), [Accepted(false)],
                interval_blocked_day_14_keeps_confirm_unavailable => ClickDay(Interval, "2028-03-14"),
                    [Unavailable(Confirm(Interval)), Shows(Changes, "Changes: 1")],
                _ => ClickDay(Interval, "2028-03-13"), [],
                interval_permitted_day_can_be_confirmed => Enter(Confirm(Interval)),
                    [Accepted(true), Shows(Value(Interval), "2028-03-13")],
                _ => Enter(Open(Excluded)), [Accepted(true)],
                excluded_blocked_day_8_rejects_focus => Focus(Day(Excluded, "2028-03-08")), [Accepted(false)],
                excluded_blocked_day_8_keeps_confirm_unavailable => ClickDay(Excluded, "2028-03-08"),
                    [Unavailable(Confirm(Excluded))],
                excluded_blocked_day_15_rejects_focus => Focus(Day(Excluded, "2028-03-15")), [Accepted(false)],
                excluded_blocked_day_15_keeps_confirm_unavailable => ClickDay(Excluded, "2028-03-15"),
                    [Unavailable(Confirm(Excluded)), Shows(Changes, "Changes: 2")],
                _ => ClickDay(Excluded, "2028-03-16"), [],
                excluded_permitted_day_can_be_confirmed => Enter(Confirm(Excluded)),
                    [Accepted(true), Shows(Value(Excluded), "2028-03-16")],
                _ => Enter(Open(Custom)), [Accepted(true)],
                custom_blocked_day_1_rejects_focus => Focus(Day(Custom, "2028-03-01")), [Accepted(false)],
                custom_blocked_day_1_keeps_confirm_unavailable => ClickDay(Custom, "2028-03-01"),
                    [Unavailable(Confirm(Custom))],
                custom_blocked_day_5_rejects_focus => Focus(Day(Custom, "2028-03-05")), [Accepted(false)],
                custom_blocked_day_5_keeps_confirm_unavailable => ClickDay(Custom, "2028-03-05"),
                    [Unavailable(Confirm(Custom)), Shows(Changes, "Changes: 3")],
                _ => ClickDay(Custom, "2028-03-06"), [],
                custom_permitted_day_can_be_confirmed => Enter(Confirm(Custom)),
                    [Accepted(true), Shows(Value(Custom), "2028-03-06"), Shows(Changes, "Changes: 4")],
            }

            DATE_AND_TIME(Detail, []) {
                _ => Enter(Open(Minute)), [Accepted(true)],
                _ => ClickDay(Minute, "2028-03-09"), [],
                confirming_minute_date_preserves_nine_oclock => Enter(Confirm(Minute)),
                    [Accepted(true), Shows(TimeResult, "2028-03-09 09:00:00")],
                _ => Focus(Time(Minute, MinutePart)), [Accepted(true)],
                minute_increment_keeps_the_date => Increment, [Shows(TimeResult, "2028-03-09 09:01:00")],

                _ => Enter(Open(Seconds)), [Accepted(true)],
                _ => ClickDay(Seconds, "2028-03-09"), [],
                confirming_seconds_date_preserves_nine_oclock => Enter(Confirm(Seconds)),
                    [Accepted(true), Shows(TimeResult, "2028-03-09 09:00:00")],
                _ => Focus(Time(Seconds, Second)), [Accepted(true)],
                second_increment_keeps_the_date => Increment, [Shows(TimeResult, "2028-03-09 09:00:01")],

                _ => Enter(Open(Twelve)), [Accepted(true)],
                _ => ClickDay(Twelve, "2028-03-09"), [],
                confirming_twelve_hour_date_preserves_nine_oclock => Enter(Confirm(Twelve)),
                    [Accepted(true), Shows(TimeResult, "2028-03-09 09:00:00")],
                _ => Focus(Time(Twelve, Hour)), [Accepted(true)],
                hour_increment_reaches_ten => Increment, [Shows(TimeResult, "2028-03-09 10:00:00")],
                _ => Focus(Time(Twelve, Hour)), [Accepted(true)],
                hour_increment_reaches_eleven => Increment, [Shows(TimeResult, "2028-03-09 11:00:00")],
                _ => Focus(Time(Twelve, Hour)), [Accepted(true)],
                hour_increment_at_eleven_changes_period_at_noon => Increment,
                    [Shows(TimeResult, "2028-03-09 12:00:00"), Shows(Value(Twelve), "2028-03-09 12:00 PM")],
                clearing_seconds_restores_its_prompt => Enter(Clear(Seconds)),
                    [Accepted(true), Shows(Value(Seconds), "With seconds")],
                clearing_twelve_hour_value_preserves_minute_value => Enter(Clear(Twelve)),
                    [Accepted(true), Shows(Value(Twelve), "12-hour clock"), Shows(Value(Minute), "2028-03-09 09:01")],
            }

            BIRTHDAY_BELOW(Detail, [Shows(Value(Birthday), "Select birthday")]) {
                _ => Enter(Open(Birthday)), [Accepted(true)],
                _ => TypeBirthday("1926-12-31"), [],
                birthday_before_minimum_blocks_confirm => Focus(Confirm(Birthday)), [Accepted(false)],
            }

            BIRTHDAY_MINIMUM(Detail, [Shows(Value(Birthday), "Select birthday")]) {
                _ => Enter(Open(Birthday)), [Accepted(true)],
                _ => TypeBirthday("1927-01-01"), [],
                minimum_birthday_enables_confirm => Focus(Confirm(Birthday)), [Accepted(true)],
                minimum_birthday_commits => ConfirmFocused, [Shows(Value(Birthday), "1927-01-01")],
            }

            BIRTHDAY_MAXIMUM(Detail, [Shows(Value(Birthday), "Select birthday")]) {
                _ => Enter(Open(Birthday)), [Accepted(true)],
                _ => TypeBirthday("2028-12-31"), [],
                maximum_birthday_enables_confirm => Focus(Confirm(Birthday)), [Accepted(true)],
                maximum_birthday_commits => ConfirmFocused, [Shows(Value(Birthday), "2028-12-31")],
            }

            BIRTHDAY_ABOVE(Detail, [Shows(Value(Birthday), "Select birthday")]) {
                _ => Enter(Open(Birthday)), [Accepted(true)],
                _ => TypeBirthday("2029-01-01"), [],
                birthday_after_maximum_blocks_confirm => Focus(Confirm(Birthday)), [Accepted(false)],
            }

            SIZES(Detail, []) {
                _ => Enter(ChooseSize(ExtraSmall)), [Accepted(true)],
                _ => Enter(ChooseSize(Small)), [Accepted(true)],
                _ => Enter(ChooseSize(Medium)), [Accepted(true)],
                _ => Enter(ChooseSize(Large)), [Accepted(true)],
                _ => Enter(Open(Plain)), [Accepted(true)],
                _ => Enter(Day(Plain, "2028-03-10")), [Accepted(true)],
                plain_picker_confirms_date_after_changing_sizes => Enter(Confirm(Plain)),
                    [Accepted(true), Shows(Value(Plain), "2028-03-10")],
            }

            PREVIEW_RANGE(FilteredGallery, []) {
                _ => Enter(Open(Preview)), [Accepted(true)],
                _ => Enter(Day(Preview, "2028-02-29")), [Accepted(true)],
                _ => Enter(Day(Preview, "2028-03-03")), [Accepted(true)],
                confirming_preview_range_updates_preview_result => Enter(Confirm(Preview)),
                    [Accepted(true), Shows(PreviewResult, "2028-02-29 – 2028-03-03")],
                opening_detail_preserves_confirmed_preview_range => Enter(DetailEntry),
                    [Accepted(true), Shows(Result, "2028-02-29 – 2028-03-03")],
            }
        }
    };
}

pub(super) use date_picker_examples;
