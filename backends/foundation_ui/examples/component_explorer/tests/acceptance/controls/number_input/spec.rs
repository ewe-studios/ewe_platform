//! Define the values and action order for each Number Input example.

use super::{
    dsl::{Example, NumberInputSteps},
    protocol::NumberInputPanel,
};

pub(super) struct NumberInputSpec<'a, D> {
    driver: &'a mut D,
}

impl<'a, D: NumberInputPanel> NumberInputSpec<'a, D> {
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
        let mut dsl = NumberInputSteps::new(self.driver);
        dsl.given(example, prior).await;
        let result = dsl.when(step).await;
        dsl.then(step.then, result).await;
    }
}

// Name each checked action beside its observations. An underscore marks setup.
macro_rules! number_input_examples {
    ($register:ident) => {
        use $crate::number_input::{
            dsl::Observation::{Accepted, DetailEntryFocused, Draft, HelpVisible},
            protocol::{
                Action::{Clear, Click, Enter, Focus, Invoke, Key, Type},
                Direction::{Decrease, Increase},
                Field::{Custom, Default, Disabled, Formatted, Preview, Quantity, Range, Suffix},
                Target::{Back, Detail, Help, Input, Reset, Step as Button},
            },
        };

        $register! {
            SIGNED(Detail, [Draft(Default, "1")]) {
                pointer_decrease_reaches_zero => Click(Button(Default, Decrease)), [Draft(Default, "0")],
                another_decrease_reaches_negative_one => Enter(Button(Default, Decrease)), [Accepted(true), Draft(Default, "-1")],
                clearing_signed_input_leaves_empty_draft => Clear(Default), [Draft(Default, "")],
                _ => Type(Default, "42"), [],
                letter_stays_in_signed_draft => Key("x"), [Draft(Default, "42x")],
                signed_step_uses_last_valid_edit_and_leaves_other_fields_unchanged => Enter(Button(Default, Increase)), [Accepted(true),
                Draft(Default, "43"),
                Draft(Range, "10"),
                Draft(Quantity, "8"),],
            }

            DISABLED(Detail, [Draft(Disabled, "100")]) {
                disabled_input_rejects_focus => Focus(Input(Disabled)), [Accepted(false)],
                disabled_input_rejects_invocation => Invoke(Input(Disabled)), [Accepted(false)],
                _ => Click(Input(Disabled)), [],
                disabled_input_rejects_typing_after_click => Key("7"), [Draft(Disabled, "100")],
                disabled_decrease_rejects_focus => Focus(Button(Disabled, Decrease)), [Accepted(false)],
                disabled_decrease_rejects_invocation => Invoke(Button(Disabled, Decrease)), [Accepted(false)],
                _ => Click(Button(Disabled, Decrease)), [],
                disabled_decrease_ignores_click_and_following_key => Key("7"), [Draft(Disabled, "100")],
                disabled_increase_rejects_focus => Focus(Button(Disabled, Increase)), [Accepted(false)],
                disabled_increase_rejects_invocation => Invoke(Button(Disabled, Increase)), [Accepted(false)],
                _ => Click(Button(Disabled, Increase)), [],
                disabled_increase_ignores_click_and_following_key => Key("7"), [Draft(Disabled, "100")],
            }

            SUFFIX(Detail, [Draft(Suffix, "")]) {
                suffix_keeps_only_digits => Type(Suffix, "2x5"), [Draft(Suffix, "25")],
                suffix_help_opens_without_changing_draft => Enter(Help), [Accepted(true), HelpVisible, Draft(Suffix, "25")],
                suffix_increase_steps_from_typed_value => Enter(Button(Suffix, Increase)), [Accepted(true), Draft(Suffix, "26")],
                clearing_suffix_leaves_empty_draft => Clear(Suffix), [Draft(Suffix, "")],
                empty_suffix_increases_from_zero => Enter(Button(Suffix, Increase)), [Accepted(true), Draft(Suffix, "1")],
                suffix_decreases_to_zero => Enter(Button(Suffix, Decrease)), [Accepted(true), Draft(Suffix, "0")],
                suffix_rejects_decrease_below_zero => Enter(Button(Suffix, Decrease)), [Accepted(false), Draft(Suffix, "0")],
            }

            RANGE(Detail, [Draft(Range, "10")]) {
                range_rejects_increase_at_maximum => Enter(Button(Range, Increase)), [Accepted(false), Draft(Range, "10")],
                range_decreases_from_maximum => Enter(Button(Range, Decrease)), [Accepted(true), Draft(Range, "9")],
                range_increases_to_maximum => Enter(Button(Range, Increase)), [Accepted(true), Draft(Range, "10")],
                clearing_range_leaves_empty_draft => Clear(Range), [Draft(Range, "")],
                _ => Type(Range, "0"), [],
                range_rejects_decrease_at_zero => Enter(Button(Range, Decrease)), [Accepted(false), Draft(Range, "0")],
                range_increases_from_zero => Enter(Button(Range, Increase)), [Accepted(true), Draft(Range, "1")],
                range_displays_out_of_range_draft => Type(Range, "1"), [Draft(Range, "11")],
                range_rejects_increase_from_out_of_range_draft => Enter(Button(Range, Increase)), [Accepted(false), Draft(Range, "11")],
                range_rejects_decrease_from_out_of_range_draft => Enter(Button(Range, Decrease)), [Accepted(false), Draft(Range, "11")],
                _ => Focus(Input(Range)), [Accepted(true)],
                _ => Key("backspace"), [],
                range_increases_after_out_of_range_digit_is_removed => Enter(Button(Range, Increase)), [Accepted(true), Draft(Range, "2")],
            }

            FORMATTED(Detail, [Draft(Formatted, "1234.56")]) {
                formatted_increase_adds_one_hundred => Enter(Button(Formatted, Increase)), [Accepted(true), Draft(Formatted, "1334.56")],
                formatted_decrease_subtracts_one_hundred => Enter(Button(Formatted, Decrease)), [Accepted(true), Draft(Formatted, "1234.56")],
                clearing_formatted_input_leaves_empty_draft => Clear(Formatted), [Draft(Formatted, "")],
                formatted_edit_keeps_two_decimal_places => Type(Formatted, "99.999"), [Draft(Formatted, "99.99")],
                formatted_decrease_stops_at_zero => Enter(Button(Formatted, Decrease)), [Accepted(true), Draft(Formatted, "0.00")],
                formatted_rejects_decrease_below_zero => Enter(Button(Formatted, Decrease)), [Accepted(false), Draft(Formatted, "0.00")],
                formatted_increase_from_zero_keeps_two_decimal_places => Enter(Button(Formatted, Increase)), [Accepted(true), Draft(Formatted, "100.00")],
            }

            CUSTOM(Detail, [Draft(Custom, "0.9")]) {
                custom_small_increase_reaches_one => Enter(Button(Custom, Increase)), [Accepted(true), Draft(Custom, "1.0")],
                custom_large_increase_reaches_one_point_five => Enter(Button(Custom, Increase)), [Accepted(true), Draft(Custom, "1.5")],
                custom_large_decrease_returns_to_one => Enter(Button(Custom, Decrease)), [Accepted(true), Draft(Custom, "1.0")],
                custom_small_decrease_returns_to_point_nine => Enter(Button(Custom, Decrease)), [Accepted(true), Draft(Custom, "0.9")],
                custom_reset_restores_custom_and_default_values => Enter(Reset), [Accepted(true), Draft(Custom, "0.9"), Draft(Default, "1")],
            }

            QUANTITY(FilteredGallery, []) {
                gallery_preview_increases_to_nine => Enter(Button(Preview, Increase)), [Accepted(true), Draft(Preview, "9")],
                opening_quantity_detail_keeps_preview_value => Enter(Detail), [Accepted(true), Draft(Quantity, "9")],
                quantity_increases_at_narrow_width_after_resize => Enter(Button(Quantity, Increase)), [Accepted(true), Draft(Quantity, "10")],
                back_returns_to_updated_preview_and_restores_focus => Enter(Back), [Accepted(true), Draft(Preview, "10"), DetailEntryFocused],
                reopening_quantity_detail_succeeds => Enter(Detail), [Accepted(true)],
                quantity_reset_restores_eight => Enter(Reset), [Accepted(true), Draft(Quantity, "8")],
            }
        }
    };
}

pub(super) use number_input_examples;
