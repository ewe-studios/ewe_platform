//! Define the values and action order for each Popover example.

use super::{
    dsl::{Example, Observation, PopoverSteps, Step},
    protocol::{Action, Control, PopoverPanel},
};

pub(super) struct PopoverSpec<'a, D> {
    driver: &'a mut D,
}

impl<'a, D: PopoverPanel> PopoverSpec<'a, D> {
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
        let mut dsl = PopoverSteps::new(self.driver);
        dsl.given(example, prior).await;
        let result = dsl.when(step).await;
        dsl.then(step.then, result).await;
    }
}

pub(super) const fn boundary_steps(free: &'static str, bounded: &'static str) -> [Step; 4] {
    [
        Step {
            name: None,
            action: Action::Enter(Control::Free),
            then: &[Observation::Accepted(true)],
        },
        Step {
            name: Some(free),
            action: Action::Escape,
            then: &[Observation::ClosedAt(Control::Free)],
        },
        Step {
            name: None,
            action: Action::Enter(Control::Bounded),
            then: &[Observation::Accepted(true)],
        },
        Step {
            name: Some(bounded),
            action: Action::Escape,
            then: &[Observation::ClosedAt(Control::Bounded)],
        },
    ]
}

// Name each checked action beside its observations. An underscore marks setup.
macro_rules! popover_examples {
    ($register:ident) => {
        use $crate::popover::{
            dsl::Observation::{Accepted, ArrowEnabled, ClosedAt, Draft, Focus, PopupClosed, Result, Text, Visible},
            protocol::{
                Action::{Click, Confirm, ContextKey, Enter, Escape, OpenPanel, ScrollListToEnd, SecondaryClick, Type, WaitHalfSecond},
                Anchor::{BottomCenter, BottomLeft, BottomRight, LeftCenter, RightCenter, TopCenter, TopLeft, TopRight},
                Control::{Arrow, AsyncMenu, Close, ContextTrigger, Copy, DefaultTrigger, Dismiss, DraftInput, Form, Greeting, List, ListItem, LoadedItem, Loading, Placement, Search, Style, Submit, Submenu},
            },
        };

        $register! {
            DEFAULT(Explorer, []) {
                entering_the_panel_opens_the_default_popup => OpenPanel, [Accepted(true), Text("This popover is open by default when first rendered."), Focus(Close)],
                escape_closes_the_default_popup_and_restores_focus => Escape, [ClosedAt(DefaultTrigger)],
                pointer_opens_the_greeting => Click(Greeting), [Text("Hello, this is a Popover.")],
                pointer_close_returns_focus_to_greeting => Click(Close), [ClosedAt(Greeting)],
                _ => Enter(DefaultTrigger), [Accepted(true)],
                escape_after_reopening_default_restores_focus => Escape, [ClosedAt(DefaultTrigger)],
            }

            FORM(Panel, []) {
                opening_popup_form_focuses_its_input => Enter(Form), [Accepted(true), Focus(DraftInput), Text("Click submit to dismiss the popover.")],
                _ => Type("keep"), [],
                escape_closes_the_edited_form_and_restores_focus => Escape, [ClosedAt(Form)],
                reopening_popup_form_reads_the_unsaved_draft => Click(Form), [Draft("keep")],
                submitting_popup_form_closes_it_and_restores_focus => Click(Submit), [ClosedAt(Form)],
            }

            LIST(Panel, []) {
                opening_the_list_focuses_search_and_offers_ten_items => Enter(List), [Accepted(true), Focus(Search), Text("Item 0"), Text("Item 1"), Text("Item 2"), Text("Item 3"), Text("Item 4"), Text("Item 5"), Text("Item 6"), Text("Item 7"), Text("Item 8"), Text("Item 9")],
                _ => ScrollListToEnd, [],
                selecting_the_last_item_closes_the_list_and_restores_focus => Click(ListItem(9)), [ClosedAt(List)],
                _ => Enter(List), [Accepted(true)],
                typing_seven_filters_the_list_and_keeps_search_focus => Type("7"), [Visible(ListItem(6), false), Text("Item 7"), Focus(Search)],
                enter_confirms_the_filtered_choice_and_restores_focus => Confirm, [ClosedAt(List)],
                _ => Enter(List), [Accepted(true)],
                escape_cancels_the_list_and_restores_focus => Escape, [ClosedAt(List)],
            }

            CONTEXT(Explorer, []) {
                _ => OpenPanel, [Accepted(true)],
                pointer_close_returns_focus_to_default => Click(Close), [ClosedAt(DefaultTrigger)],
                primary_click_leaves_the_context_popup_closed => Click(ContextTrigger), [PopupClosed],
                secondary_click_opens_the_context_popup => SecondaryClick(ContextTrigger), [Text("Hello, this is a Popover on the Bottom Right.")],
                dismiss_reports_the_action_and_restores_focus => Click(Dismiss), [ClosedAt(ContextTrigger), Result("You have clicked dismiss via DismissEvent.")],
                context_key_opens_the_dismiss_action => ContextKey, [Visible(Dismiss, true)],
                escape_closes_the_context_popup_and_restores_focus => Escape, [ClosedAt(ContextTrigger)],
            }

            STYLE(Panel, []) {
                _ => Enter(Greeting), [Accepted(true)],
                _ => Escape, [],
                styled_popup_shows_its_description => Enter(Style), [Accepted(true), Text("A styled Popover with custom background and text color.")],
                escape_closes_the_styled_popup_and_restores_focus => Escape, [ClosedAt(Style)],
            }

            ASYNC_MENU(Panel, []) {
                _ => Enter(AsyncMenu), [Accepted(true)],
                choosing_copy_reports_its_result_and_restores_focus => Click(Copy), [ClosedAt(AsyncMenu), Result("You have clicked copy")],
                _ => Enter(AsyncMenu), [Accepted(true)],
                _ => Enter(Submenu), [Accepted(true)],
                _ => WaitHalfSecond, [],
                escape_closes_a_loading_submenu_and_restores_focus => Escape, [ClosedAt(AsyncMenu)],
                _ => Enter(AsyncMenu), [Accepted(true)],
                opening_submenu_one_shows_loading => Enter(Submenu), [Accepted(true), Text("Loading...")],
                loading_one_rejects_activation => Enter(Loading), [Accepted(false), Visible(LoadedItem(1), false)],
                submenu_one_keeps_loading_halfway => WaitHalfSecond, [Text("Loading...")],
                submenu_one_shows_three_choices_after_loading => WaitHalfSecond, [Visible(Loading, false), Text("Loaded Item 1"), Text("Loaded Item 2"), Text("Loaded Item 3")],
                loaded_item_one_reports_its_result_and_restores_focus => Enter(LoadedItem(1)), [Accepted(true), ClosedAt(AsyncMenu), Result("You have clicked info: 1")],
                _ => Enter(AsyncMenu), [Accepted(true)],
                opening_submenu_two_shows_loading => Enter(Submenu), [Accepted(true), Text("Loading...")],
                loading_two_rejects_activation => Enter(Loading), [Accepted(false), Visible(LoadedItem(1), false)],
                submenu_two_keeps_loading_halfway => WaitHalfSecond, [Text("Loading...")],
                submenu_two_shows_three_choices_after_loading => WaitHalfSecond, [Visible(Loading, false), Text("Loaded Item 1"), Text("Loaded Item 2"), Text("Loaded Item 3")],
                loaded_item_two_reports_its_result_and_restores_focus => Enter(LoadedItem(2)), [Accepted(true), ClosedAt(AsyncMenu), Result("You have clicked info: 2")],
                _ => Enter(AsyncMenu), [Accepted(true)],
                opening_submenu_three_shows_loading => Enter(Submenu), [Accepted(true), Text("Loading...")],
                loading_three_rejects_activation => Enter(Loading), [Accepted(false), Visible(LoadedItem(1), false)],
                submenu_three_keeps_loading_halfway => WaitHalfSecond, [Text("Loading...")],
                submenu_three_shows_three_choices_after_loading => WaitHalfSecond, [Visible(Loading, false), Text("Loaded Item 1"), Text("Loaded Item 2"), Text("Loaded Item 3")],
                loaded_item_three_reports_its_result_and_restores_focus => Enter(LoadedItem(3)), [Accepted(true), ClosedAt(AsyncMenu), Result("You have clicked info: 3")],
            }

            ANCHORS(Panel, [ArrowEnabled(false)]) {
                top_left_opens_with_arrow_off => Enter(Placement(TopLeft)), [Accepted(true), Text("Popover content")],
                escape_restores_top_left_trigger_with_arrow_off => Escape, [ClosedAt(Placement(TopLeft))],
                top_center_opens_with_arrow_off => Enter(Placement(TopCenter)), [Accepted(true), Text("Popover content")],
                escape_restores_top_center_trigger_with_arrow_off => Escape, [ClosedAt(Placement(TopCenter))],
                top_right_opens_with_arrow_off => Enter(Placement(TopRight)), [Accepted(true), Text("Popover content")],
                escape_restores_top_right_trigger_with_arrow_off => Escape, [ClosedAt(Placement(TopRight))],
                left_center_opens_with_arrow_off => Enter(Placement(LeftCenter)), [Accepted(true), Text("Popover content")],
                escape_restores_left_center_trigger_with_arrow_off => Escape, [ClosedAt(Placement(LeftCenter))],
                right_center_opens_with_arrow_off => Enter(Placement(RightCenter)), [Accepted(true), Text("Popover content")],
                escape_restores_right_center_trigger_with_arrow_off => Escape, [ClosedAt(Placement(RightCenter))],
                bottom_left_opens_with_arrow_off => Enter(Placement(BottomLeft)), [Accepted(true), Text("Popover content")],
                escape_restores_bottom_left_trigger_with_arrow_off => Escape, [ClosedAt(Placement(BottomLeft))],
                bottom_center_opens_with_arrow_off => Enter(Placement(BottomCenter)), [Accepted(true), Text("Popover content")],
                escape_restores_bottom_center_trigger_with_arrow_off => Escape, [ClosedAt(Placement(BottomCenter))],
                bottom_right_opens_with_arrow_off => Enter(Placement(BottomRight)), [Accepted(true), Text("Popover content")],
                escape_restores_bottom_right_trigger_with_arrow_off => Escape, [ClosedAt(Placement(BottomRight))],
                pointer_enables_the_arrow => Click(Arrow), [ArrowEnabled(true)],
                top_left_opens_with_arrow_on => Enter(Placement(TopLeft)), [Accepted(true), Text("Popover content")],
                escape_restores_top_left_trigger_with_arrow_on => Escape, [ClosedAt(Placement(TopLeft))],
                top_center_opens_with_arrow_on => Enter(Placement(TopCenter)), [Accepted(true), Text("Popover content")],
                escape_restores_top_center_trigger_with_arrow_on => Escape, [ClosedAt(Placement(TopCenter))],
                top_right_opens_with_arrow_on => Enter(Placement(TopRight)), [Accepted(true), Text("Popover content")],
                escape_restores_top_right_trigger_with_arrow_on => Escape, [ClosedAt(Placement(TopRight))],
                left_center_opens_with_arrow_on => Enter(Placement(LeftCenter)), [Accepted(true), Text("Popover content")],
                escape_restores_left_center_trigger_with_arrow_on => Escape, [ClosedAt(Placement(LeftCenter))],
                right_center_opens_with_arrow_on => Enter(Placement(RightCenter)), [Accepted(true), Text("Popover content")],
                escape_restores_right_center_trigger_with_arrow_on => Escape, [ClosedAt(Placement(RightCenter))],
                bottom_left_opens_with_arrow_on => Enter(Placement(BottomLeft)), [Accepted(true), Text("Popover content")],
                escape_restores_bottom_left_trigger_with_arrow_on => Escape, [ClosedAt(Placement(BottomLeft))],
                bottom_center_opens_with_arrow_on => Enter(Placement(BottomCenter)), [Accepted(true), Text("Popover content")],
                escape_restores_bottom_center_trigger_with_arrow_on => Escape, [ClosedAt(Placement(BottomCenter))],
                bottom_right_opens_with_arrow_on => Enter(Placement(BottomRight)), [Accepted(true), Text("Popover content")],
                escape_restores_bottom_right_trigger_with_arrow_on => Escape, [ClosedAt(Placement(BottomRight))],
            }

            ; boundary {
                WIDE(WidePanel, escape_restores_free_trigger_at_wide_width, escape_restores_bounded_trigger_at_wide_width)
                NARROW(NarrowPanel, escape_restores_free_trigger_at_narrow_width, escape_restores_bounded_trigger_at_narrow_width)
            }
        }
    };
}

pub(super) use popover_examples;
