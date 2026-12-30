//! Define the actions and outcomes for each Dialog example.

use super::{
    dsl::{DialogSteps, Example},
    protocol::DialogPanel,
};

pub(super) struct DialogSpec<'a, D> {
    driver: &'a mut D,
}

impl<'a, D: DialogPanel> DialogSpec<'a, D> {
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
        let mut dsl = DialogSteps::new(self.driver);
        dsl.given(prior).await;
        dsl.when(step).await;
        dsl.then(step.then).await;
    }
}

// Name each checked action beside its observations. An underscore marks setup.
macro_rules! dialog_examples {
    ($register:ident) => {
        use $crate::dialog::{
            dsl::Observation::{
                Checked, Clipboard, Closed, DraftContains, DraftPreserved, DraftValue, Focused,
                Geometry, Selected, Text, Visible,
            },
            protocol::{
                Action::{Click, ClickBackdrop, Enter, Focus, Key, Type, Wheel},
                Key::{Copy, End, Escape, Home, SelectAll, ShiftTab, Tab, X},
                Layout::{CancelReachable, ConfirmReachable, FirstRowVisible, LastRowVisible},
                Target::{
                    ActionNotice, Birth, Brief, Cancel, Compact, Confirm, Content, Count,
                    CustomHeading, Draft, DraftStatus, EntranceFade, EntranceFadeSlide,
                    EntranceNone, EntranceSlide, FocusHeading, HeaderClose, Message, Notes, Open,
                    OpenHeading, OptClosable, OptCloseButton, OptKeyboard, OptOverlay, Options,
                    OptionsMenu, Other, Padding, PaddingHeading, Reply, Reset, Restart, Rows,
                    RunAction, Scroll, ScrollHeading, SelectableText, ShareAccess, ShareBody,
                    ShareCancel, ShareChoices, ShareClose, ShareConfirm, ShareConfirmed, ShareEdit,
                    ShareFile, ShareNote, ShareOpen, ShareRecipient, ShareReset, ShareSavedNote,
                    ShareView, Style, StyleHeading, Table, TableHeading, TableRow2, TextHeading,
                    Title, Untitled, UntitledHeading, WidthHeading,
                },
            },
        };

        $register! {
            DEFAULT(Standard) {
                _ => Type(Draft, "keep"), [],
                _ => Focus(Draft), [],
                unsent_letter_stays_in_draft => Key(X), [DraftContains(Draft, 'x')],
                pointer_opens_form_with_birth_field => Click(Open), [Visible(Birth, true)],
                _ => Type(Reply, "reply"), [],
                _ => Type(Birth, "20000101"), [],
                _ => Enter(Other), [],
                escape_restores_inner_opener_and_preserves_form_fields => Key(Escape),
                    [Focused(Other), DraftValue(Reply, "reply"), DraftValue(Birth, "20000101")],
                pointer_cancel_restores_opener_and_keeps_unsent_draft => Click(Cancel),
                    [Closed(Open, "Cancelled"), DraftPreserved, Text(DraftStatus, "Draft: keep")],
                keyboard_reopens_original_dialog => Enter(Open), [Visible(Content, true)],
                _ => Type(Reply, "saved"), [],
                _ => Type(Birth, "19991231"), [],
                keyboard_confirm_closes_original_dialog => Enter(Confirm), [Closed(Open, "Confirmed")],
                reopened_form_keeps_confirmed_fields => Enter(Open),
                    [DraftValue(Reply, "saved"), DraftValue(Birth, "19991231")],
                _ => Type(Reply, "discard"), [],
                header_close_cancels_and_restores_opener => Click(HeaderClose),
                    [Closed(Open, "Cancelled")],
                reopened_form_discards_header_closed_edit => Enter(Open),
                    [DraftValue(Reply, "saved")],
                _ => Click(Cancel), [Closed(Open, "Cancelled")],
                run_action_dispatches_notice_after_dialog_closes => Click(RunAction),
                    [Text(ActionNotice, "You have clicked the TestAction."), Text(DraftStatus, "Draft: keep")],
            }
            SECTIONS(Standard) {
                all_section_headings_match_panel_cards => Enter(Reset),
                    [
                        Text(OpenHeading, "Default"),
                        Text(CustomHeading, "Custom actions"),
                        Text(ScrollHeading, "Scrollable"),
                        Text(TableHeading, "Data table"),
                        Text(UntitledHeading, "Without title"),
                        Text(PaddingHeading, "Padding"),
                        Text(StyleHeading, "Custom style"),
                        Text(WidthHeading, "Custom content"),
                        Text(TextHeading, "Selectable text"),
                        Text(FocusHeading, "Focus return check"),
                    ],
            }
            CHOICES(Standard) {
                untitled_opens_without_title => Enter(Untitled),
                    [Visible(Content, true), Visible(Title, false)],
                escape_cancels_untitled_dialog => Key(Escape), [Closed(Untitled, "Cancelled")],
                restart_opens_with_later_action => Enter(Restart),
                    [Visible(Content, true), Text(Cancel, "Later")],
                escape_keeps_restart_open_and_decisions_unchanged => Key(Escape),
                    [Visible(Content, true), Text(Count, "Decisions: 1")],
                pointer_later_postpones_restart => Click(Cancel), [Closed(Restart, "Restart postponed")],
                _ => Enter(Restart), [Visible(Content, true)],
                keyboard_confirm_requests_restart_and_counts_decision => Enter(Confirm),
                    [Closed(Restart, "Restart requested"), Text(Count, "Decisions: 3")],
                reset_clears_decision_count => Enter(Reset), [Text(Count, "Decisions: 0")],
            }
            OPTIONS_AND_POLICY(Standard) {
                options_menu_exposes_default_flags_and_entrance => Click(Options),
                    [
                        Visible(OptionsMenu, true),
                        Checked(OptOverlay, true),
                        Checked(OptClosable, true),
                        Checked(OptCloseButton, true),
                        Checked(OptKeyboard, true),
                        Checked(EntranceSlide, true),
                        Checked(EntranceFade, false),
                        Checked(EntranceFadeSlide, false),
                        Checked(EntranceNone, false),
                    ],
                _ => Click(EntranceFade), [Visible(OptionsMenu, false)],
                _ => Click(Options), [Checked(EntranceFade, true), Checked(EntranceSlide, false)],
                _ => Click(EntranceFadeSlide), [Visible(OptionsMenu, false)],
                _ => Click(Options), [Checked(EntranceFadeSlide, true)],
                _ => Click(EntranceNone), [Visible(OptionsMenu, false)],
                _ => Click(Options), [Checked(EntranceNone, true)],
                _ => Click(EntranceSlide), [Visible(OptionsMenu, false)],
                _ => Click(Open), [Visible(Content, true), Visible(HeaderClose, true)],
                backdrop_click_dismisses_closable_dialog => ClickBackdrop,
                    [Closed(Open, "Cancelled")],
                _ => Click(Options), [Visible(OptionsMenu, true)],
                _ => Click(OptClosable), [Visible(OptionsMenu, false)],
                _ => Click(Options), [Checked(OptClosable, false)],
                _ => Click(OptCloseButton), [Visible(OptionsMenu, false)],
                _ => Click(Options), [Checked(OptCloseButton, false)],
                _ => Click(OptKeyboard), [Visible(OptionsMenu, false)],
                _ => Click(Options), [Checked(OptKeyboard, false)],
                _ => Click(OptOverlay), [Visible(OptionsMenu, false)],
                _ => Click(Open), [Visible(Content, true), Visible(HeaderClose, false)],
                locked_dialog_blocks_escape => Key(Escape), [Visible(Content, true)],
                locked_dialog_blocks_backdrop_click => ClickBackdrop, [Visible(Content, true)],
                explicit_cancel_closes_locked_dialog => Click(Cancel), [Closed(Open, "Cancelled")],
            }
            SHARE_FORM(Standard) {
                share_opens_with_file_recipient_and_default_access => Click(ShareOpen),
                    [
                        Visible(ShareBody, true),
                        Text(ShareFile, "Project brief.pdf"),
                        Text(ShareRecipient, "Maya Chen"),
                        Text(ShareAccess, "Can view"),
                    ],
                _ => Click(ShareAccess), [Visible(ShareChoices, true)],
                _ => Click(ShareEdit), [Visible(ShareChoices, false), Text(ShareAccess, "Can edit")],
                _ => Click(ShareCancel), [Visible(ShareBody, false)],
                cancel_discards_share_access_change => Click(ShareOpen),
                    [Visible(ShareBody, true), Text(ShareAccess, "Can view")],
                _ => Click(ShareAccess), [Visible(ShareChoices, true)],
                _ => Click(ShareView), [Visible(ShareChoices, false), Text(ShareAccess, "Can view")],
                _ => Click(ShareAccess), [Visible(ShareChoices, true)],
                _ => Click(ShareEdit), [Text(ShareAccess, "Can edit")],
                _ => Type(ShareNote, "Please review"), [],
                confirm_persists_share_access_and_note => Click(ShareConfirm),
                    [
                        Visible(ShareBody, false),
                        Text(ShareConfirmed, "Sample access: Can edit"),
                        Text(ShareSavedNote, "Please review"),
                    ],
                _ => Click(ShareOpen), [Visible(ShareBody, true), Text(ShareAccess, "Can edit")],
                header_close_closes_share_dialog => Click(ShareClose), [Visible(ShareBody, false)],
                reset_clears_share_confirmation => Click(ShareReset), [Visible(ShareConfirmed, false)],
            }
            SCROLL(Resized) {
                scroll_opens_at_first_row => Enter(Scroll),
                    [Visible(Content, true), Geometry(FirstRowVisible), Focused(Rows)],
                wheel_shows_final_row_and_keeps_actions_reachable => Wheel,
                    [Geometry(LastRowVisible), Focused(Rows), Geometry(CancelReachable), Geometry(ConfirmReachable)],
                home_returns_to_first_row => Key(Home), [Geometry(FirstRowVisible)],
                end_returns_to_last_row => Key(End), [Geometry(LastRowVisible)],
                tab_focuses_cancel_without_moving_final_row => Key(Tab),
                    [Focused(Cancel), Geometry(LastRowVisible)],
                pointer_confirm_closes_scroll_dialog => Click(Confirm), [Closed(Scroll, "Confirmed")],
            }
            TABLE_AND_MESSAGE(Standard) {
                table_opens_with_notes_unselected => Enter(Table), [Visible(Content, true), Selected(Notes, false)],
                pointer_selects_notes => Click(Notes), [Selected(Notes, true)],
                keyboard_selects_brief_and_clears_notes => Enter(Brief), [Selected(Brief, true), Selected(Notes, false)],
                pointer_selects_extra_row_and_clears_brief => Click(TableRow2), [Selected(TableRow2, true), Selected(Brief, false)],
                escape_cancels_table => Key(Escape), [Closed(Table, "Cancelled")],
                selectable_text_opens_with_message_focused => Enter(SelectableText),
                    [Visible(Content, true), Focused(Message)],
                tab_from_message_focuses_cancel => Key(Tab), [Focused(Cancel)],
                shift_tab_from_cancel_focuses_message => Key(ShiftTab), [Focused(Message)],
                pointer_keeps_focus_on_message => Click(Message), [Focused(Message)],
                _ => Key(SelectAll), [],
                copy_reads_only_the_selected_message => Key(Copy), [Clipboard("Select this message.")],
                keyboard_confirm_closes_selectable_text => Enter(Confirm), [Closed(SelectableText, "Confirmed")],
            }
            STYLES(Resized) {
                padded_dialog_keeps_cancel_in_reach => Enter(Padding),
                    [Visible(Content, true), Geometry(CancelReachable)],
                keyboard_cancel_closes_padded_dialog => Enter(Cancel), [Closed(Padding, "Cancelled")],
                styled_dialog_keeps_cancel_in_reach => Enter(Style),
                    [Visible(Content, true), Geometry(CancelReachable)],
                keyboard_cancel_closes_styled_dialog => Enter(Cancel), [Closed(Style, "Cancelled")],
                compact_dialog_keeps_cancel_in_reach => Enter(Compact),
                    [Visible(Content, true), Geometry(CancelReachable)],
                pointer_done_closes_compact_dialog => Click(Confirm), [Closed(Compact, "Done")],
            }
        }
    };
}

pub(super) use dialog_examples;
