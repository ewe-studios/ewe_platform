//! Define the named Calendar actions and their expected results.

use super::dsl::{Calendar, Step};
use super::protocol::{CalendarPanel, Example::*, Item::Day};

pub(super) const SINGLE_FIRST: super::protocol::Item = Day(Single, 2028, 2, 1);
pub(super) const SINGLE_NEXT: super::protocol::Item = Day(Single, 2028, 2, 2);
pub(super) const SINGLE_THIRD: super::protocol::Item = Day(Single, 2028, 2, 3);
pub(super) const LEAP_DAY: super::protocol::Item = Day(Single, 2028, 2, 29);
pub(super) const JANUARY_END: super::protocol::Item = Day(Single, 2028, 1, 31);
pub(super) const FEBRUARY_FIRST: super::protocol::Item = Day(Multiple, 2028, 2, 1);
pub(super) const APRIL_DATE: super::protocol::Item = Day(Multiple, 2028, 4, 6);
pub(super) const FIRST_AVAILABLE: super::protocol::Item = Day(Disabled, 2028, 2, 1);
pub(super) const NEXT_AVAILABLE: super::protocol::Item = Day(Disabled, 2028, 2, 3);
pub(super) const FRIDAY: super::protocol::Item = Day(Disabled, 2028, 2, 4);
pub(super) const MONDAY: super::protocol::Item = Day(Disabled, 2028, 2, 7);
pub(super) const MARCH_FIRST: super::protocol::Item = Day(Travel, 2028, 3, 1);
pub(super) const MARCH_DISABLED: super::protocol::Item = Day(Travel, 2028, 3, 2);
pub(super) const MARCH_LAST: super::protocol::Item = Day(Travel, 2028, 3, 31);

pub(super) struct CalendarSpec<'a, D>(&'a mut D);

impl<'a, D: CalendarPanel> CalendarSpec<'a, D> {
    pub(super) fn new(driver: &'a mut D) -> Self {
        Self(driver)
    }

    pub(super) async fn act_and_observe(&mut self, steps: &[Step], name: &str) {
        let index = steps
            .iter()
            .position(|step| step.name == Some(name))
            .expect("Find the named Calendar action");
        let (prior, remaining) = steps.split_at(index);
        let mut calendar = Calendar::new(self.0);
        calendar.given(prior).await;
        let step = &remaining[0];
        let accepted = calendar.when(step).await;
        calendar.then(step, accepted).await;
    }
}

macro_rules! calendar_scenarios {
    ($register:ident) => {
        use super::{
            dsl::Observation::*,
            protocol::{Example::*, Input::*, Item::*, Key},
            spec::{
                APRIL_DATE, FEBRUARY_FIRST, FIRST_AVAILABLE, FRIDAY, JANUARY_END, LEAP_DAY,
                MARCH_DISABLED, MARCH_FIRST, MARCH_LAST, MONDAY, NEXT_AVAILABLE, SINGLE_FIRST,
                SINGLE_NEXT, SINGLE_THIRD,
            },
        };

        $register! {
            TRAVEL_REJECTION {
                _ => Activate(Components), [Accepted(true)],
                _ => Activate(Card), [Accepted(true)],
                _ => Reveal(Travel), [Accepted(true)],
                _ => Activate(MARCH_FIRST), [Accepted(true)],
                clicking_the_blocked_travel_date_preserves_march_first => Click(MARCH_DISABLED),
                    [Accepted(true), Selected(MARCH_FIRST, true)],
            }

            TRAVEL_PREVIEW {
                _ => Activate(Components), [Accepted(true)],
                _ => SearchForCalendar, [Accepted(true)],
                preview_activation_selects_march_third => Activate(Day(Preview, 2028, 3, 3)),
                    [Accepted(true), Selected(Day(Preview, 2028, 3, 3), true)],
                opening_detail_shows_the_preview_date => Activate(Card),
                    [Accepted(true), Selected(Day(Travel, 2028, 3, 3), true)],
                _ => Reveal(Travel), [Accepted(true)],
                detail_activation_selects_march_fifth_without_selecting_single => Activate(Day(Travel, 2028, 3, 5)),
                    [Accepted(true), Selected(Day(Travel, 2028, 3, 5), true), Selected(SINGLE_FIRST, false)],
                back_restores_the_travel_preview_date_filter_and_focus => Activate(Back),
                    [Accepted(true), Focused(Card), Value(Search, "calendar"), Selected(Day(Preview, 2028, 3, 5), true)],
            }

            MONTH_NAVIGATION {
                _ => Activate(Components), [Accepted(true)],
                _ => Activate(Card), [Accepted(true)],
                activating_leap_day_selects_it => Activate(LEAP_DAY),
                    [Accepted(true), Selected(LEAP_DAY, true)],
                previous_month_shows_january_and_hides_leap_day => Activate(Previous(Single)),
                    [Accepted(true), Visible(JANUARY_END, true), Visible(LEAP_DAY, false)],
                next_month_restores_february_and_its_chosen_date => Activate(Next(Single)),
                    [Accepted(true), Visible(JANUARY_END, false), Selected(LEAP_DAY, true), Text(MonthPicker, "February")],
            }

            PICKERS {
                _ => Activate(Components), [Accepted(true)],
                _ => Activate(Card), [Accepted(true)],
                _ => Activate(LEAP_DAY), [Accepted(true), Selected(LEAP_DAY, true)],
                month_picker_shows_january_and_december_instead_of_days => Activate(MonthPicker),
                    [Accepted(true), Visible(PickMonth(1), true), Visible(PickMonth(12), true), Visible(LEAP_DAY, false)],
                next_has_no_action_in_the_month_picker => Activate(Next(Single)),
                    [Accepted(false)],
                picking_january_returns_focus_and_shows_its_dates => Activate(PickMonth(1)),
                    [Accepted(true), Focused(MonthPicker), Visible(JANUARY_END, true)],
                year_picker_shows_2028 => Activate(YearPicker),
                    [Accepted(true), Visible(PickYear(2028), true)],
                next_year_page_replaces_2028_with_2040 => Activate(Next(Single)),
                    [Accepted(true), Visible(PickYear(2040), true), Visible(PickYear(2028), false)],
                _ => Activate(Previous(Single)), [Accepted(true)],
                picking_2029_returns_focus_and_shows_january => Activate(PickYear(2029)),
                    [Accepted(true), Focused(YearPicker), Visible(Day(Single, 2029, 1, 31), true)],
                _ => Activate(MonthPicker), [Accepted(true)],
                picking_february_2029_shows_no_leap_day => Activate(PickMonth(2)),
                    [Accepted(true), Visible(Day(Single, 2029, 2, 28), true), Visible(Day(Single, 2029, 2, 29), false)],
                _ => Activate(YearPicker), [Accepted(true)],
                picking_2028_restores_the_selected_leap_day => Activate(PickYear(2028)),
                    [Accepted(true), Selected(LEAP_DAY, true)],
            }

            INDEPENDENT_EXAMPLES {
                _ => Activate(Components), [Accepted(true)],
                _ => Activate(Card), [Accepted(true)],
                _ => Reveal(Multiple), [Accepted(true)],
                next_in_multiple_shows_march_through_may => Activate(Next(Multiple)),
                    [Accepted(true), Visible(Month(Multiple, "february"), false), Visible(Month(Multiple, "march"), true), Visible(Month(Multiple, "april"), true), Visible(Month(Multiple, "may"), true)],
                _ => Reveal(Disabled), [Accepted(true)],
                next_in_disabled_shows_march_first => Activate(Next(Disabled)),
                    [Accepted(true), Visible(Day(Disabled, 2028, 3, 1), true)],
                march_first_in_disabled_refuses_focus => Focus(Day(Disabled, 2028, 3, 1)),
                    [Accepted(false)],
                choosing_march_second_preserves_single_and_travel => Click(Day(Disabled, 2028, 3, 2)),
                    [Accepted(true), Selected(Day(Disabled, 2028, 3, 2), true), Visible(LEAP_DAY, true), Visible(MARCH_LAST, true)],
                resetting_disabled_restores_february_and_leaves_may => Activate(Reset(Disabled)),
                    [Accepted(true), Visible(Day(Disabled, 2028, 3, 1), false), Visible(Day(Disabled, 2028, 2, 29), true), Visible(Month(Multiple, "may"), true)],
            }

            SINGLE_MONTH {
                _ => Activate(Components), [Accepted(true)],
                _ => SearchForCalendar, [Accepted(true)],
                single_example_opens_with_february_inline => Activate(Card),
                    [Accepted(true), Visible(Month(Single, "february"), true), Visible(Month(Single, "march"), false), Visible(ExampleChooser, false)],
                _ => Focus(SINGLE_FIRST), [Accepted(true)],
                right_moves_focus_to_february_second => Key(Key::Right),
                    [Accepted(true), Focused(SINGLE_NEXT)],
                enter_selects_february_second_and_keeps_focus => Key(Key::Enter),
                    [Accepted(true), Selected(SINGLE_NEXT, true), Focused(SINGLE_NEXT)],
                clicking_february_third_exchanges_the_selection => Click(SINGLE_THIRD),
                    [Accepted(true), Selected(SINGLE_THIRD, true), Selected(SINGLE_NEXT, false)],
                single_reset_clears_february_third => Activate(Reset(Single)),
                    [Accepted(true), Selected(SINGLE_THIRD, false)],
                back_from_single_restores_search_and_focus => Activate(Back),
                    [Accepted(true), Value(Search, "calendar"), Focused(Card)],
            }

            THREE_MONTHS {
                _ => Activate(Components), [Accepted(true)],
                _ => Activate(Card), [Accepted(true)],
                clicking_february_first_selects_it_in_single => Click(SINGLE_FIRST),
                    [Accepted(true), Selected(SINGLE_FIRST, true)],
                _ => NarrowWindow, [Accepted(true)],
                _ => Reveal(Multiple), [Accepted(true)],
                clicking_february_first_selects_it_in_multiple => Click(FEBRUARY_FIRST),
                    [Accepted(true), Selected(FEBRUARY_FIRST, true)],
                _ => ScrollOverFebruary, [Accepted(true)],
                _ => ScrollToApril, [Accepted(true)],
                _ => HoverAprilDate, [Accepted(true)],
                clicking_april_sixth_changes_only_the_multiple_selection => Click(APRIL_DATE),
                    [Accepted(true), Selected(APRIL_DATE, true), Selected(FEBRUARY_FIRST, false), Selected(SINGLE_FIRST, true)],
                multiple_reset_clears_april_without_clearing_single => Activate(Reset(Multiple)),
                    [Accepted(true), Selected(SINGLE_FIRST, true), Selected(APRIL_DATE, false)],
            }

            RECURRING_WEEKDAYS {
                _ => Activate(Components), [Accepted(true)],
                _ => Activate(Card), [Accepted(true)],
                _ => Reveal(Disabled), [Accepted(true)],
                clicking_the_first_available_date_selects_it => Click(FIRST_AVAILABLE),
                    [Accepted(true), Selected(FIRST_AVAILABLE, true)],
                disabled_wednesday_february_2_refuses_focus => Focus(Day(Disabled, 2028, 2, 2)),
                    [Accepted(false)],
                clicking_disabled_wednesday_february_2_preserves_the_date => Click(Day(Disabled, 2028, 2, 2)),
                    [Accepted(true), Selected(Day(Disabled, 2028, 2, 2), false), Selected(FIRST_AVAILABLE, true)],
                disabled_saturday_february_5_refuses_focus => Focus(Day(Disabled, 2028, 2, 5)),
                    [Accepted(false)],
                clicking_disabled_saturday_february_5_preserves_the_date => Click(Day(Disabled, 2028, 2, 5)),
                    [Accepted(true), Selected(Day(Disabled, 2028, 2, 5), false), Selected(FIRST_AVAILABLE, true)],
                disabled_sunday_february_6_refuses_focus => Focus(Day(Disabled, 2028, 2, 6)),
                    [Accepted(false)],
                clicking_disabled_sunday_february_6_preserves_the_date => Click(Day(Disabled, 2028, 2, 6)),
                    [Accepted(true), Selected(Day(Disabled, 2028, 2, 6), false), Selected(FIRST_AVAILABLE, true)],
                disabled_wednesday_february_9_refuses_focus => Focus(Day(Disabled, 2028, 2, 9)),
                    [Accepted(false)],
                clicking_disabled_wednesday_february_9_preserves_the_date => Click(Day(Disabled, 2028, 2, 9)),
                    [Accepted(true), Selected(Day(Disabled, 2028, 2, 9), false), Selected(FIRST_AVAILABLE, true)],
                disabled_saturday_february_12_refuses_focus => Focus(Day(Disabled, 2028, 2, 12)),
                    [Accepted(false)],
                clicking_disabled_saturday_february_12_preserves_the_date => Click(Day(Disabled, 2028, 2, 12)),
                    [Accepted(true), Selected(Day(Disabled, 2028, 2, 12), false), Selected(FIRST_AVAILABLE, true)],
                disabled_sunday_february_13_refuses_focus => Focus(Day(Disabled, 2028, 2, 13)),
                    [Accepted(false)],
                clicking_disabled_sunday_february_13_preserves_the_date => Click(Day(Disabled, 2028, 2, 13)),
                    [Accepted(true), Selected(Day(Disabled, 2028, 2, 13), false), Selected(FIRST_AVAILABLE, true)],
                _ => Focus(FIRST_AVAILABLE), [Accepted(true)],
                right_skips_wednesday_to_thursday => Key(Key::Right),
                    [Accepted(true), Focused(NEXT_AVAILABLE)],
                enter_selects_thursday_after_the_wednesday_skip => Key(Key::Enter),
                    [Accepted(true), Selected(NEXT_AVAILABLE, true)],
                _ => Focus(FRIDAY), [Accepted(true)],
                right_skips_the_weekend_to_monday => Key(Key::Right),
                    [Accepted(true), Focused(MONDAY)],
                enter_selects_monday_and_clears_thursday => Key(Key::Enter),
                    [Accepted(true), Selected(MONDAY, true), Selected(NEXT_AVAILABLE, false)],
                left_skips_the_weekend_to_friday => Key(Key::Left),
                    [Accepted(true), Focused(FRIDAY)],
                enter_selects_friday_and_clears_monday => Key(Key::Enter),
                    [Accepted(true), Selected(FRIDAY, true), Selected(MONDAY, false)],
                disabled_example_reset_clears_friday => Activate(Reset(Disabled)),
                    [Accepted(true), Selected(FRIDAY, false)],
            }

            LAST_TRAVEL_DATE {
                _ => Activate(Components), [Accepted(true)],
                _ => Activate(Card), [Accepted(true)],
                _ => NarrowWindow, [Accepted(true)],
                _ => ScrollPageDown, [Accepted(true)],
                clicking_the_last_travel_date_selects_it => Click(MARCH_LAST),
                    [Accepted(true), Selected(MARCH_LAST, true)],
                travel_reset_clears_the_last_date => Activate(Reset(Travel)),
                    [Accepted(true), Selected(MARCH_LAST, false)],
                _ => ScrollPageUp, [Accepted(true)],
                clicking_back_after_scrolling_up_restores_focus => Click(Back),
                    [Accepted(true), Focused(Card)],
            }

            TRAVEL_MONTH_BOUNDARY {
                _ => Activate(Components), [Accepted(true)],
                _ => Activate(Card), [Accepted(true)],
                _ => Reveal(Travel), [Accepted(true)],
                _ => Focus(Day(Travel, 2028, 2, 29)), [Accepted(true)],
                right_moves_focus_from_leap_day_to_march_first => Key(Key::Right),
                    [Accepted(true), Focused(MARCH_FIRST)],
                enter_selects_march_first_after_crossing_the_month => Key(Key::Enter),
                    [Accepted(true), Selected(MARCH_FIRST, true)],
                the_disabled_travel_date_refuses_focus => Focus(MARCH_DISABLED),
                    [Accepted(false)],
            }
        }
    };
}

pub(super) use calendar_scenarios;
