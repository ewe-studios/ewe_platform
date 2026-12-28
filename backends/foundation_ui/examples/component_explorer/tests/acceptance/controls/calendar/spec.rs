//! Define the named Calendar actions and their expected results.

use super::dsl::{Calendar, Step};
use super::protocol::CalendarPanel;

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
        let mut calendar = Calendar(self.0);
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
            protocol::{Check::*, Example::*, Input::*, Item::*},
        };
        const FIFTEENTH: super::protocol::Item = Day(Single, 2026, 12, 15);
        const TUESDAY: super::protocol::Item = Day(Disabled, 2026, 12, 15);
        const DECEMBER: &[&str] = &["December 2026"];
        const WINTER: &[&str] = &["December 2026", "January 2027", "February 2027"];
        $register! {
            OPEN {
                open_calendar => Inspect, [Expect(Months(Single, DECEMBER)), Expect(Months(Multiple, WINTER)), Expect(Months(Disabled, DECEMBER))],
            }
            PAGE_DESCRIPTION {
                page_description => Inspect, [Expect(PageDescription)],
            }
            ORDER {
                section_order_and_alignment => Inspect, [Expect(SectionOrder)],
            }
            SINGLE_FRAME {
                single_month_geometry => Inspect, [Expect(GridGeometry(Single))],
            }
            MULTIPLE_FRAME {
                multiple_months_geometry => Inspect, [Expect(GridGeometry(Multiple))],
            }
            DISABLED_FRAME {
                disabled_dates_geometry => Inspect, [Expect(GridGeometry(Disabled))],
            }
            ARROWS {
                navigation_icons_and_placement => Inspect, [Expect(Navigation)],
            }
            EXTRAS {
                exclude_extra_controls => Inspect, [Expect(NoExtraControls)],
            }
            COPY {
                headings_and_descriptions => Inspect, [Expect(SectionText)],
            }
            UNSELECTED_TODAY_IN_LIGHT {
                _ => Appearance { dark: false }, [Accepted(true)],
                unselected_today_in_light => Inspect, [Expect(Today(Single,None)),Expect(Selection(Single,2026,12,31,None))],
            }
            SELECTED_TODAY_IN_LIGHT {
                _ => Appearance { dark: false }, [Accepted(true)],
                selected_today_in_light => Click(Day(Single,2026,12,16)), [Expect(Today(Single,Some(16))),Expect(Selection(Single,2026,12,31,Some(16)))],
            }
            ADJACENT_SELECTION_IN_LIGHT {
                _ => Appearance { dark: false }, [Accepted(true)],
                adjacent_selection_in_light => Click(Day(Single,2026,12,15)), [Expect(Today(Single,Some(15))),Expect(Selection(Single,2026,12,31,Some(15)))],
            }
            DISABLED_TODAY_IN_LIGHT {
                _ => Appearance { dark: false }, [Accepted(true)],
                disabled_today_in_light => Inspect, [Expect(Today(Disabled,None)),Expect(Selection(Disabled,2026,12,31,None))],
            }
            UNSELECTED_TODAY_IN_DARK {
                _ => Appearance { dark: true }, [Accepted(true)],
                unselected_today_in_dark => Inspect, [Expect(Today(Single,None)),Expect(Selection(Single,2026,12,31,None))],
            }
            SELECTED_TODAY_IN_DARK {
                _ => Appearance { dark: true }, [Accepted(true)],
                selected_today_in_dark => Click(Day(Single,2026,12,16)), [Expect(Today(Single,Some(16))),Expect(Selection(Single,2026,12,31,Some(16)))],
            }
            ADJACENT_SELECTION_IN_DARK {
                _ => Appearance { dark: true }, [Accepted(true)],
                adjacent_selection_in_dark => Click(Day(Single,2026,12,15)), [Expect(Today(Single,Some(15))),Expect(Selection(Single,2026,12,31,Some(15)))],
            }
            DISABLED_TODAY_IN_DARK {
                _ => Appearance { dark: true }, [Accepted(true)],
                disabled_today_in_dark => Inspect, [Expect(Today(Disabled,None)),Expect(Selection(Disabled,2026,12,31,None))],
            }
            INITIAL {
                today_without_selection => Inspect, [
                    Expect(Selection(Single,2026,12,31,None)), Expect(Today(Single,None)),
                    Expect(Selection(Multiple,2026,12,31,None)), Expect(Selection(Multiple,2027,1,31,None)), Expect(Selection(Multiple,2027,2,28,None)), Expect(Today(Multiple,None)),
                    Expect(Selection(Disabled,2026,12,31,None)), Expect(Today(Disabled,None))],
            }
            FIRST_WEEK {
                november_precedes_december => Inspect, [Expect(Week([Day(Single,2026,11,29),Day(Single,2026,11,30),Day(Single,2026,12,1)])), Expect(Today(Single,None))],
            }
            SINGLE {
                select_december_fifteen => Click(FIFTEENTH), [Expect(Selection(Single,2026,12,31,Some(15))),Expect(Selection(Multiple,2026,12,31,None)),Expect(Selection(Disabled,2026,12,31,None))],
                compare_adjacent_days => Inspect, [Expect(Today(Single,Some(15))),Expect(Selection(Single,2026,12,31,Some(15)))],
            }
            PAGING {
                next_crosses_year => Activate(Next(Single)), [Accepted(true),Expect(Months(Single,&["January 2027"])),Expect(Months(Multiple,WINTER)),Expect(Months(Disabled,DECEMBER))],
                previous_restores_december => Activate(Previous(Single)), [Accepted(true),Expect(Months(Single,DECEMBER)),Expect(Months(Multiple,WINTER)),Expect(Months(Disabled,DECEMBER))],
            }
            RECURRING {
                _ => Reveal(Disabled), [Accepted(true)],
                select_available_tuesday => Click(TUESDAY), [Expect(Selection(Disabled,2026,12,31,Some(15)))],
                reject_wednesday => Click(Day(Disabled,2026,12,16)), [Expect(Blocked(Day(Disabled,2026,12,16))),Expect(Selection(Disabled,2026,12,31,Some(15)))],
                reject_saturday => Click(Day(Disabled,2026,12,19)), [Expect(Blocked(Day(Disabled,2026,12,19))),Expect(Selection(Disabled,2026,12,31,Some(15)))],
                reject_sunday => Click(Day(Disabled,2026,12,20)), [Expect(Blocked(Day(Disabled,2026,12,20))),Expect(Selection(Disabled,2026,12,31,Some(15)))],
            }
            WIDE {
                _ => Reveal(Multiple), [Accepted(true)],
                advance_three_months_by_one => Activate(Next(Multiple)), [Accepted(true),Expect(Months(Multiple,&["January 2027","February 2027","March 2027"])),Expect(Months(Single,DECEMBER)),Expect(Months(Disabled,DECEMBER))],
                select_multiple_month_day => Click(Day(Multiple, 2027, 1, 15)), [Expect(Selection(Multiple,2027,1,31,Some(15))),Expect(Selection(Single,2026,12,31,None)),Expect(Selection(Disabled,2026,12,31,None))],
            }
            SCROLL {
                _ => NarrowWindow, [Accepted(true)],
                _ => Reveal(Multiple), [Accepted(true)],
                scroll_to_february => ScrollToFebruary, [Expect(FebruaryInView),Expect(Months(Single,DECEMBER)),Expect(Months(Disabled,DECEMBER))],
            }
            MONTHS {
                show_twelve_months => Activate(MonthPicker), [Accepted(true),Expect(Choices(false))],
                choose_february => Activate(PickMonth(2)), [Accepted(true),Expect(Months(Single,&["February 2026"])),Expect(Selection(Single,2026,2,28,None)),Expect(Months(Multiple,WINTER)),Expect(Months(Disabled,DECEMBER))],
            }
            YEARS {
                show_twenty_years => Activate(YearPicker), [Accepted(true),Expect(Choices(true))],
                choose_year_2028 => Activate(PickYear(2028)), [Accepted(true),Expect(Months(Single,&["December 2028"])),Expect(Months(Multiple,WINTER)),Expect(Months(Disabled,DECEMBER))],
            }
            LEAP {
                _ => Activate(YearPicker), [Accepted(true)],
                _ => Activate(PickYear(2028)), [Accepted(true)],
                _ => Activate(MonthPicker), [Accepted(true)],
                _ => Activate(PickMonth(2)), [Accepted(true),Expect(Months(Single,&["February 2028"]))],
                inspect_final_week => Inspect, [Expect(Week([Day(Single,2028,2,28),Day(Single,2028,2,29),Day(Single,2028,3,1)]))],
                select_leap_day => Click(Day(Single,2028,2,29)), [Expect(Selection(Single,2028,2,29,Some(29))),Expect(Week([Day(Single,2028,2,28),Day(Single,2028,2,29),Day(Single,2028,3,1)]))],
            }
            RIGHT {
                _ => Focus(FIFTEENTH), [Accepted(true),Focused(FIFTEENTH)],
                right_moves_without_selection => Key("right"), [Focused(Day(Single,2026,12,16)),Expect(Selection(Single,2026,12,31,None))],
            }
            VERTICAL {
                _ => Focus(FIFTEENTH), [Accepted(true),Focused(FIFTEENTH)],
                down_moves_one_week => Key("down"), [Focused(Day(Single,2026,12,22)),Expect(Selection(Single,2026,12,31,None))],
                up_returns_one_week => Key("up"), [Focused(FIFTEENTH),Expect(Selection(Single,2026,12,31,None))],
            }
            SPACE {
                _ => Focus(FIFTEENTH), [Accepted(true),Focused(FIFTEENTH)],
                space_selects_only_single => Key("space"), [Expect(Selection(Single,2026,12,31,Some(15))),Expect(Selection(Multiple,2026,12,31,None)),Expect(Selection(Disabled,2026,12,31,None))],
            }
        }
    };
}

pub(super) use calendar_scenarios;
