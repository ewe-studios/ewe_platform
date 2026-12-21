//! Check that size changes keep edits and reset restores the selected size.

macro_rules! size_examples {
    ($register:ident) => {
        use $crate::input::{
            dsl::Observation::{AllEqual, Selected},
            protocol::{
                Action::{Activate, Focus, Press},
                Field::{Message, Search},
                Key::Character,
                Readout::MessageCount,
                Size,
                Target::{Input, Reset, Size as Choice},
                Value::{Draft, Text},
            },
        };

        const KEEP_DRAFTS: $crate::input::dsl::Observation = AllEqual(&[
            (Draft(Message), "x"),
            (Draft(Search), "q"),
            (Text(MessageCount), "Submissions: 0"),
        ]);

        $register! {
            SIZES(InputAtReviewWidths, []) {
                _ => Focus(Input(Message), true), [],
                _ => Press(Character('x')), [],
                _ => Focus(Input(Search), true), [],
                _ => Press(Character('q')), [],
                extra_small_size_keeps_both_drafts_and_does_not_submit => Activate(Choice(Size::ExtraSmall), true), [
                    Selected(Choice(Size::ExtraSmall)), KEEP_DRAFTS,
                ],
                small_size_keeps_both_drafts_and_does_not_submit => Activate(Choice(Size::Small), true), [
                    Selected(Choice(Size::Small)), KEEP_DRAFTS,
                ],
                medium_size_keeps_both_drafts_and_does_not_submit => Activate(Choice(Size::Medium), true), [
                    Selected(Choice(Size::Medium)), KEEP_DRAFTS,
                ],
                large_size_keeps_both_drafts_and_does_not_submit => Activate(Choice(Size::Large), true), [
                    Selected(Choice(Size::Large)), KEEP_DRAFTS,
                ],
                reset_selects_medium_size => Activate(Reset, true), [Selected(Choice(Size::Medium))],
            }
        }
    };
}

pub(in crate::input) use size_examples;
