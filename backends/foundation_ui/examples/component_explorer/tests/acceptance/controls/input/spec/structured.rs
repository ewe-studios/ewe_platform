//! Describe content purposes, composed actions, tokens, and suggestions.

macro_rules! structured_examples {
    ($register:ident) => {
        use $crate::input::{
            dsl::Observation::{
                AllAppended, AnnouncesRole, Appended, Contains, ContainsIgnoringCase, Equals,
                Focused, LongerThan, Masked, Same, Save, Selected, Visible,
            },
            protocol::{
                Action::{Activate, Focus, Observe, Press, Type},
                Clear,
                Content,
                Field::{
                    Completion, ComposedSearch, Content as ContentField, Context as ContextField,
                    DisabledSearch, FilteredSearch, List, Message, Search, Tokens,
                },
                InputRole,
                Key::{
                    Backspace, Character, Copy, Delete, Down, Enter, Escape, ExtendSelectionLeft,
                    OpenContextMenu, Undo, Up,
                },
                MenuCommand,
                Readout::{ContextStatus, MessageCount, References, SubmittedCompletion, SubmittedList},
                Target::{Clear as ClearButton, Context, FirstCompletion, FirstMatch, Input, Reset, SecondMatch, Token},
                TokenAction,
                Value::{Clipboard, Draft, Text},
            },
        };

        $register! {
            CONTENT_TYPES(Input, []) {
                _ => Observe, [LongerThan(Draft(ContentField(Content::Name)), 0), Save(Draft(ContentField(Content::Name)))],
                _ => Focus(Input(ContentField(Content::Name)), true), [],
                name_uses_its_label_and_keeps_the_edit => Press(Character('7')), [
                    Appended(ContentField(Content::Name), "7"), AnnouncesRole(ContentField(Content::Name), InputRole::Text),
                ],
                _ => Observe, [LongerThan(Draft(ContentField(Content::Username)), 0), Save(Draft(ContentField(Content::Username)))],
                _ => Focus(Input(ContentField(Content::Username)), true), [],
                username_uses_its_label_and_keeps_the_edit => Press(Character('7')), [
                    Appended(ContentField(Content::Username), "7"), AnnouncesRole(ContentField(Content::Username), InputRole::Text),
                ],
                _ => Observe, [
                    LongerThan(Draft(ContentField(Content::CurrentPassword)), 0), Save(Draft(ContentField(Content::CurrentPassword))),
                    Masked(ContentField(Content::CurrentPassword)),
                ],
                _ => Focus(Input(ContentField(Content::CurrentPassword)), true), [],
                current_password_uses_its_label_and_masks_the_edit => Press(Character('7')), [
                    Appended(ContentField(Content::CurrentPassword), "7"),
                    AnnouncesRole(ContentField(Content::CurrentPassword), InputRole::Password), Masked(ContentField(Content::CurrentPassword)),
                ],
                _ => Observe, [
                    LongerThan(Draft(ContentField(Content::NewPassword)), 0), Save(Draft(ContentField(Content::NewPassword))),
                    Masked(ContentField(Content::NewPassword)),
                ],
                _ => Focus(Input(ContentField(Content::NewPassword)), true), [],
                new_password_uses_its_label_and_masks_the_edit => Press(Character('7')), [
                    Appended(ContentField(Content::NewPassword), "7"),
                    AnnouncesRole(ContentField(Content::NewPassword), InputRole::Password), Masked(ContentField(Content::NewPassword)),
                ],
                _ => Observe, [LongerThan(Draft(ContentField(Content::OneTimeCode)), 0), Save(Draft(ContentField(Content::OneTimeCode)))],
                _ => Focus(Input(ContentField(Content::OneTimeCode)), true), [],
                one_time_code_uses_its_label_and_keeps_the_edit => Press(Character('7')), [
                    Appended(ContentField(Content::OneTimeCode), "7"), AnnouncesRole(ContentField(Content::OneTimeCode), InputRole::Text),
                ],
                _ => Observe, [LongerThan(Draft(ContentField(Content::Email)), 0), Save(Draft(ContentField(Content::Email)))],
                _ => Focus(Input(ContentField(Content::Email)), true), [],
                content_email_uses_its_label_and_announces_its_role => Press(Character('7')), [
                    Appended(ContentField(Content::Email), "7"), AnnouncesRole(ContentField(Content::Email), InputRole::Email),
                ],
                _ => Observe, [LongerThan(Draft(ContentField(Content::Telephone)), 0), Save(Draft(ContentField(Content::Telephone)))],
                _ => Focus(Input(ContentField(Content::Telephone)), true), [],
                telephone_uses_its_label_and_announces_its_role => Press(Character('7')), [
                    Appended(ContentField(Content::Telephone), "7"), AnnouncesRole(ContentField(Content::Telephone), InputRole::Phone),
                ],
                _ => Observe, [LongerThan(Draft(ContentField(Content::Url)), 0), Save(Draft(ContentField(Content::Url)))],
                _ => Focus(Input(ContentField(Content::Url)), true), [],
                web_address_uses_its_label_and_announces_its_role => Press(Character('7')), [
                    Appended(ContentField(Content::Url), "7"), AnnouncesRole(ContentField(Content::Url), InputRole::Url),
                ],
                _ => Observe, [LongerThan(Draft(ContentField(Content::Card)), 0), Save(Draft(ContentField(Content::Card)))],
                _ => Focus(Input(ContentField(Content::Card)), true), [],
                card_number_uses_its_label_and_keeps_the_edit => Press(Character('7')), [
                    Appended(ContentField(Content::Card), "7"), AnnouncesRole(ContentField(Content::Card), InputRole::Text),
                ],
                _ => Observe, [LongerThan(Draft(ContentField(Content::Expiration)), 0), Save(Draft(ContentField(Content::Expiration)))],
                _ => Focus(Input(ContentField(Content::Expiration)), true), [],
                card_expiration_uses_its_label_and_keeps_the_edit => Press(Character('7')), [
                    Appended(ContentField(Content::Expiration), "7"), AnnouncesRole(ContentField(Content::Expiration), InputRole::Text),
                ],
                _ => Observe, [
                    LongerThan(Draft(ContentField(Content::SecurityCode)), 0), Save(Draft(ContentField(Content::SecurityCode))),
                    Masked(ContentField(Content::SecurityCode)),
                ],
                _ => Focus(Input(ContentField(Content::SecurityCode)), true), [],
                card_security_code_uses_its_label_and_masks_the_edit => Press(Character('7')), [
                    Appended(ContentField(Content::SecurityCode), "7"),
                    AnnouncesRole(ContentField(Content::SecurityCode), InputRole::Password), Masked(ContentField(Content::SecurityCode)),
                ],
                _ => Observe, [LongerThan(Draft(ContentField(Content::PostalCode)), 0), Save(Draft(ContentField(Content::PostalCode)))],
                _ => Focus(Input(ContentField(Content::PostalCode)), true), [],
                postal_code_uses_its_label_and_all_content_drafts_keep_their_edits => Press(Character('7')), [
                    Appended(ContentField(Content::PostalCode), "7"), AnnouncesRole(ContentField(Content::PostalCode), InputRole::Text),
                    AllAppended(&[
                        ContentField(Content::Name), ContentField(Content::Username), ContentField(Content::CurrentPassword),
                        ContentField(Content::NewPassword), ContentField(Content::OneTimeCode), ContentField(Content::Email),
                        ContentField(Content::Telephone), ContentField(Content::Url), ContentField(Content::Card),
                        ContentField(Content::Expiration), ContentField(Content::SecurityCode), ContentField(Content::PostalCode),
                    ], "7"),
                ],
            }

            COMPOSED_SEARCH(Input, []) {
                _ => Focus(Input(Search), true), [],
                _ => Press(Character('q')), [],
                _ => Focus(Input(FilteredSearch), true), [],
                _ => Type("a1!"), [],
                filtered_search_passes_letters_and_digits => Press(Character('b')), [
                    Equals(Draft(FilteredSearch), "a1b"), Save(Draft(DisabledSearch)),
                ],
                disabled_search_rejects_focus => Focus(Input(DisabledSearch), false), [],
                disabled_search_rejects_its_clear_action => Activate(ClearButton(Clear::DisabledSearch), false), [],
                composed_clear_restores_focus_and_preserves_other_values => Activate(ClearButton(Clear::ComposedSearch), true), [
                    Focused(Input(ComposedSearch)), Equals(Draft(ComposedSearch), ""),
                    Equals(Draft(Search), "q"), Same(Draft(DisabledSearch)),
                ],
            }

            CONTEXT_COMMANDS(Input, []) {
                _ => Focus(Input(ContextField), true), [],
                _ => Press(Character('q')), [],
                _ => Press(OpenContextMenu), [],
                custom_menu_action_reports_the_field_text_and_returns_focus => Activate(Context(MenuCommand::Custom), true), [
                    Focused(Input(ContextField)), Contains(Text(ContextStatus), "q", true),
                ],
                _ => Press(OpenContextMenu), [],
                copy_menu_action_copies_the_field_text_and_returns_focus => Activate(Context(MenuCommand::Copy), true), [
                    Equals(Clipboard, "q"), Focused(Input(ContextField)),
                ],
                _ => Press(Backspace), [],
                _ => Press(Character('a')), [],
                _ => Press(OpenContextMenu), [],
                paste_menu_action_changes_only_its_field => Activate(Context(MenuCommand::Paste), true), [
                    Equals(Draft(ContextField), "aq"), Equals(Draft(Message), ""),
                ],
                _ => Press(OpenContextMenu), [],
                escape_closes_the_context_menu_and_returns_focus => Press(Escape), [
                    Focused(Input(ContextField)), Visible(Context(MenuCommand::Copy), false),
                ],
            }

            TOKEN_STATES(Input, [
                Contains(Text(References), "person", true), Contains(Text(References), "image", true),
                Save(Text(References)),
            ]) {
                _ => Activate(Token(TokenAction::Save), true), [],
                _ => Focus(Input(Tokens), true), [],
                backspace_removes_the_image_reference_only => Press(Backspace), [
                    Contains(Text(References), "person", true), Contains(Text(References), "image", false),
                ],
                restore_recovers_the_same_references => Activate(Token(TokenAction::Restore), true), [
                    Same(Text(References)),
                ],
                _ => Activate(Token(TokenAction::ReadOnly), true), [],
                read_only_token_editor_accepts_focus => Focus(Input(Tokens), true), [],
                read_only_token_editor_keeps_the_references => Press(Backspace), [
                    Same(Text(References)),
                ],
                _ => Activate(Token(TokenAction::Disable), true), [],
                disabled_token_editor_rejects_focus => Focus(Input(Tokens), false), [],
            }

            SUGGESTIONS_AND_COMPLETION(Input, []) {
                _ => Focus(Input(List), true), [],
                matching_query_opens_the_suggestion_list => Type("gpu"), [Visible(FirstMatch, true)],
                escape_dismisses_suggestions_and_keeps_the_query => Press(Escape), [
                    Visible(FirstMatch, false), Equals(Draft(List), "gpu"),
                ],
                _ => Press(Character('i')), [],
                choosing_a_result_inserts_the_match_and_returns_focus => Activate(FirstMatch, true), [
                    Focused(Input(List)), ContainsIgnoringCase(Draft(List), "gpui"),
                ],
                _ => Focus(Input(Completion), true), [],
                dollar_opens_variable_completion => Press(Character('$')), [Visible(FirstCompletion, true)],
                enter_accepts_variable_completion_without_submitting_the_message => Press(Enter), [
                    LongerThan(Draft(Completion), 1), Visible(FirstCompletion, false),
                    Equals(Text(MessageCount), "Submissions: 0"),
                ],
            }

            TOKEN_KEYBOARD(Input, [Save(Text(References)), Save(Draft(Tokens))]) {
                _ => Focus(Input(Tokens), true), [],
                _ => Press(ExtendSelectionLeft), [],
                copying_the_selection_copies_the_whole_image_label => Press(Copy), [Equals(Clipboard, "[Image 1]")],
                deleting_the_selected_token_removes_its_image_reference => Press(Delete), [
                    Contains(Text(References), "image", false),
                ],
                undo_restores_the_token_draft_and_references => Press(Undo), [
                    Same(Draft(Tokens)), Same(Text(References)),
                ],
            }

            SUGGESTION_KEYS(Input, []) {
                _ => Focus(Input(List), true), [],
                _ => Type("gpu"), [],
                _ => Press(Down), [],
                second_down_selects_the_second_search_match => Press(Down), [Selected(SecondMatch)],
                up_selects_the_first_search_match => Press(Up), [Selected(FirstMatch)],
                enter_accepts_the_selected_search_match => Press(Enter), [Equals(Draft(List), "GPUI Kit")],
                _ => Activate(Reset, true), [],
                _ => Focus(Input(List), true), [],
                _ => Type("xz"), [],
                enter_submits_unrestricted_list_text => Press(Enter), [Equals(Text(SubmittedList), "xz")],
                _ => Focus(Input(Completion), true), [],
                _ => Type("ab"), [],
                enter_submits_unrestricted_completion_text_without_submitting_the_message => Press(Enter), [
                    Equals(Text(SubmittedCompletion), "ab"), Equals(Text(MessageCount), "Submissions: 0"),
                ],
            }
        }
    };
}

pub(in crate::input) use structured_examples;
