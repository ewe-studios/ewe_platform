//! Open a fresh Button gallery for each scenario and parameter.

use foundation_core::valtron::{block_on_future_scoped, valtron_test};

use super::{
    protocol::{
        ButtonSize, Example, GalleryOption, Key, ADDITIONAL_ACTIONS, PROGRESS, SIZES, VARIANTS,
    },
    spec::{ButtonVariantsSpec, Unavailable},
};
use crate::simulated_button_variants::{DesktopButtonVariants, REVIEW_WIDTHS};

const NARROW_REFERENCE: &[f32] = &[REVIEW_WIDTHS[1]];

macro_rules! register_case {
    ($server:literal, $name:ident, $scenario:ident($($argument:expr),* $(,)?)) => {
        register_case!($server, $name, &[], $scenario($($argument),*));
    };
    ($server:literal, $name:ident, $widths:expr, $scenario:ident($($argument:expr),* $(,)?)) => {
        register_case!($server, $name, () in [()], $widths, $scenario($($argument),*));
    };
    ($server:literal, $name:ident, $parameters:pat in $cases:expr, $widths:expr, $scenario:ident($($argument:expr),* $(,)?)) => {
        #[valtron_test]
        fn $name() {
            block_on_future_scoped(async {
                for $parameters in $cases {
                    let mut panel = DesktopButtonVariants::open($server, $widths).await;
                    ButtonVariantsSpec::new(&mut panel).$scenario($($argument),*).await;
                }
            });
        }
    };
}

macro_rules! register_delivery_mode {
    ($name:ident, $server:literal) => {
        mod $name {
            use super::*;
            use GalleryOption::{Disabled, Loading, Selected};
            use Unavailable::{DisabledWithOptions, LoadingWithOptions};

            register_case!(
                $server,
                variant_labels_at_both_widths,
                (example, width) in VARIANTS.iter().flat_map(|example| REVIEW_WIDTHS.map(|width| (example, width))),
                review_widths_through(width),
                variant_shows_its_label(example)
            );
            register_case!(
                $server,
                keyboard_actions_record_each_variant_and_count,
                (index, example) in VARIANTS.iter().enumerate(),
                &REVIEW_WIDTHS,
                keyboard_action_records_variant_and_count(&VARIANTS[..index], example)
            );
            register_case!(
                $server,
                disabled_variants_reject_focus,
                example in &VARIANTS,
                &[],
                unavailable_variant_rejects_focus(example.variant, Unavailable::Disabled)
            );
            register_case!(
                $server,
                disabled_variants_reject_invoke,
                example in &VARIANTS,
                &[],
                unavailable_variant_rejects_invoke(example.variant, Unavailable::Disabled)
            );
            register_case!(
                $server,
                disabled_variants_with_other_options_reject_focus,
                example in &VARIANTS,
                &[],
                unavailable_variant_rejects_focus(example.variant, DisabledWithOptions)
            );
            register_case!(
                $server,
                disabled_variants_with_other_options_reject_invoke,
                example in &VARIANTS,
                &[],
                unavailable_variant_rejects_invoke(example.variant, DisabledWithOptions)
            );
            register_case!(
                $server,
                loading_variants_reject_focus_after_disabled_clears,
                example in &VARIANTS,
                &[],
                unavailable_variant_rejects_focus(example.variant, LoadingWithOptions)
            );
            register_case!(
                $server,
                loading_variants_reject_invoke_after_disabled_clears,
                example in &VARIANTS,
                &[],
                unavailable_variant_rejects_invoke(example.variant, LoadingWithOptions)
            );
            register_case!($server, primary_starts_unselected, primary_starts_unselected());
            register_case!(
                $server,
                disabled_can_turn_on,
                shared_option_changes_independently(&[], Disabled)
            );
            register_case!(
                $server,
                loading_can_turn_on_while_disabled,
                shared_option_changes_independently(&[Disabled], Loading)
            );
            register_case!(
                $server,
                selected_can_turn_on_while_disabled_and_loading,
                shared_option_changes_independently(&[Disabled, Loading], Selected)
            );
            register_case!(
                $server,
                compact_preserves_selected_disabled_variants,
                compact_preserves_selected_disabled_variants()
            );
            register_case!(
                $server,
                clearing_disabled_keeps_loading,
                clearing_disabled_keeps_loading()
            );
            register_case!(
                $server,
                clearing_loading_keeps_selected_and_compact,
                clearing_loading_keeps_selected_and_compact()
            );
            register_case!(
                $server,
                enter_works_after_clearing_disabled_and_loading,
                enter_works_after_clearing_disabled_and_loading()
            );
            register_case!($server, reset_clears_selection_and_count, reset_clears_selection_and_count());
            register_case!(
                $server,
                progress_shows_each_percentage,
                (progress, percent) in PROGRESS,
                NARROW_REFERENCE,
                progress_shows_percentage(progress, percent)
            );
            register_case!(
                $server,
                progress_rejects_invoke,
                (progress, _) in PROGRESS,
                NARROW_REFERENCE,
                progress_rejects_invoke(progress)
            );
            register_case!($server, info_icon_accepts_focus_at_rest, NARROW_REFERENCE, info_icon_accepts_focus_at_rest());
            register_case!($server, loading_info_icon_accepts_focus, NARROW_REFERENCE, loading_info_icon_accepts_focus());
            register_case!($server, disabled_info_icon_rejects_focus, NARROW_REFERENCE, disabled_info_icon_rejects_focus());
            register_case!($server, info_icon_has_no_action_at_rest, NARROW_REFERENCE, info_icon_has_no_action(&[]));
            register_case!($server, loading_info_icon_has_no_action, NARROW_REFERENCE, info_icon_has_no_action(&[Loading]));
            register_case!($server, search_icon_shows_its_name, NARROW_REFERENCE, search_icon_shows_its_name());
            register_case!(
                $server,
                first_tab_moves_to_vertical_two,
                NARROW_REFERENCE,
                vertical_group_follows_tab_order(&[], Key::Tab, Example::VerticalTwo)
            );
            register_case!(
                $server,
                second_tab_moves_to_vertical_three,
                NARROW_REFERENCE,
                vertical_group_follows_tab_order(&[Key::Tab], Key::Tab, Example::VerticalThree)
            );
            register_case!(
                $server,
                shift_tab_moves_back_to_vertical_two,
                NARROW_REFERENCE,
                vertical_group_follows_tab_order(&[Key::Tab, Key::Tab], Key::ShiftTab, Example::VerticalTwo)
            );
            register_case!(
                $server,
                shadow_starts_selected_and_can_clear,
                NARROW_REFERENCE,
                shadow_starts_selected_and_can_clear()
            );
            register_case!(
                $server,
                reference_examples_accept_invoke,
                (index, example) in ADDITIONAL_ACTIONS.into_iter().enumerate(),
                NARROW_REFERENCE,
                reference_example_accepts_invoke(&ADDITIONAL_ACTIONS[..index], example)
            );
            register_case!(
                $server,
                pointer_activates_final_example_after_scrolling,
                NARROW_REFERENCE,
                pointer_activates_final_example_after_scrolling()
            );
            register_case!(
                $server,
                single_choice_selects_disabled,
                single_choice_selects_disabled()
            );
            register_case!(
                $server,
                single_choice_replaces_disabled_with_selected,
                single_choice_replaces_disabled_with_selected()
            );
            register_case!(
                $server,
                multiple_choices_keep_selected_when_adding_compact,
                multiple_choices_keep_selected_when_adding_compact()
            );
            register_case!(
                $server,
                multiple_choices_keep_selected_when_clearing_compact,
                multiple_choices_keep_selected_when_clearing_compact()
            );
            register_case!(
                $server,
                each_size_choice_selects_only_its_size_at_both_widths,
                (index, size, width) in SIZES.into_iter().enumerate()
                    .flat_map(|(index, size)| REVIEW_WIDTHS.map(|width| (index, size, width))),
                review_widths_through(width),
                size_choice_selects_only_its_size(
                    (width == REVIEW_WIDTHS[1]).then_some(ButtonSize::Large),
                    &SIZES[..index],
                    size,
                )
            );
        }
    };
}

register_delivery_mode!(desktop_local, false);
register_delivery_mode!(desktop_in_process_server, true);

fn review_widths_through(width: f32) -> &'static [f32] {
    if width == REVIEW_WIDTHS[0] {
        &REVIEW_WIDTHS[..1]
    } else {
        &REVIEW_WIDTHS
    }
}
