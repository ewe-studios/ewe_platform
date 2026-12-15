//! Describe clearing, correction, formatting, locked fields, and independent drafts.

macro_rules! review_examples {
    ($register:ident) => {
        use $crate::input::{
            dsl::Observation::{
                AllAppended, AllEqual, AllRestored, AnnouncesRole, AnnouncesText, Appended, Contains, Equals,
                Focused, LongerThan, Same, Save,
            },
            protocol::{
                Action::{Activate, Click, Focus, Observe, Press, Type},
                Clear,
                Field::{
                    Centered, Colored, Currency, Customer, Disabled, Email, Message, Password,
                    Pattern, Phone, Plain, Prefilled, PreviewMessage, Quantity, ReadOnly,
                    RightAligned, Validation,
                },
                InputRole,
                Key::{Backspace, Character, Enter, Escape},
                Readout::{
                    AcceptedOrders, FocusedValue, FormattedCurrency, FormattedPattern, FormattedPhone,
                    MessageCount, MessageStatus, OrderReceipt, PatternCode, PhoneDigits,
                    QuantityFeedback,
                },
                Target::{Back, Clear as ClearButton, Detail, Input, Reset, RevealPassword},
                Value::{Draft, Text},
            },
        };

        const CLEARED_MESSAGE: $crate::input::dsl::Observation = AllEqual(&[
            (Draft(Message), ""),
            (Text(MessageStatus), "Last submitted text: saved"),
            (Text(MessageCount), "Submissions: 1"),
            (Text(PhoneDigits), "4155550198"),
            (Text(FormattedPhone), "(415)-555-0198"),
        ]);

        $register! {
            CLEAR_MESSAGE(Input, []) {
                _ => Focus(Input(Phone), true), [],
                _ => Type("4155550198"), [],
                _ => Press(Enter), [],
                _ => Focus(Input(Message), true), [],
                _ => Type("saved"), [],
                message_entry_keeps_the_submitted_draft => Press(Enter), [
                    Equals(Draft(Message), "saved"),
                ],
                _ => Focus(Input(Message), true), [],
                _ => Press(Character('x')), [Contains(Draft(Message), "x", true)],
                escape_clears_only_the_message_draft => Press(Escape), [
                    CLEARED_MESSAGE, Focused(Input(Message)),
                ],
                _ => Focus(Input(Message), true), [],
                _ => Press(Character('x')), [Contains(Draft(Message), "x", true)],
                keyboard_clear_keeps_the_submission_and_phone => Activate(ClearButton(Clear::Message), true), [
                    CLEARED_MESSAGE, Focused(Input(Message)),
                ],
                _ => Focus(Input(Message), true), [],
                _ => Press(Character('x')), [Contains(Draft(Message), "x", true)],
                pointer_clear_keeps_the_submission_and_phone => Click(ClearButton(Clear::Message)), [
                    CLEARED_MESSAGE, Focused(Input(Message)),
                ],
                back_returns_to_an_empty_gallery_draft => Activate(Back, true), [
                    Equals(Draft(PreviewMessage), ""),
                ],
                _ => Focus(Input(PreviewMessage), true), [],
                typing_changes_the_gallery_draft => Press(Character('x')), [
                    Equals(Draft(PreviewMessage), "x"),
                ],
                _ => Press(Escape), [],
                opening_input_after_gallery_escape_shows_an_empty_draft => Activate(Detail, true), [
                    Equals(Draft(Message), ""),
                ],
                _ => Focus(Input(Phone), true), [],
                escape_in_phone_preserves_the_phone_digits => Press(Escape), [
                    Equals(Text(PhoneDigits), "4155550198"),
                ],
                panel_reset_clears_the_phone_and_submission_count => Activate(Reset, true), [
                    Equals(Text(MessageCount), "Submissions: 0"), Equals(Draft(Phone), ""),
                ],
            }

            CORRECT_QUANTITY(QuantityCorrection, []) {
                _ => Focus(Input(Customer), true), [],
                _ => Type("ada"), [],
                escape_keeps_the_typed_customer_name => Press(Escape), [
                    Equals(Draft(Customer), "ada"),
                ],
                _ => Focus(Input(Quantity), true), [],
                _ => Type("2001"), [],
                out_of_range_quantity_keeps_the_name_and_explains_the_error => Press(Enter), [
                    Equals(Draft(Customer), "ada"), Equals(Draft(Quantity), "2001"),
                    Equals(Text(QuantityFeedback), "Quantity must be between 1 and 2000."),
                    Equals(Text(AcceptedOrders), "Accepted orders: 0"),
                ],
                _ => Press(Backspace), [],
                corrected_quantity_submits_once_and_keeps_the_name => Press(Enter), [
                    Equals(Text(OrderReceipt), "Order quantity: 200"),
                    Equals(Text(AcceptedOrders), "Accepted orders: 1"),
                    Equals(Draft(Customer), "ada"),
                    Equals(Text(QuantityFeedback), "Enter a quantity from 1 to 2000."),
                ],
            }

            PHONE_EDITS(Input, []) {
                _ => Focus(Input(Phone), true), [],
                _ => Type("415x55501989"), [],
                phone_entry_discards_a_letter_and_an_extra_digit => Press(Enter), [
                    Equals(Draft(Phone), "4155550198"),
                ],
                deleting_the_last_phone_digit_updates_both_readouts => Press(Backspace), [
                    Equals(Text(PhoneDigits), "415555019"),
                    Equals(Text(FormattedPhone), "(415)-555-019"),
                ],
                replacing_the_last_phone_digit_updates_format_without_submitting_a_message => Press(Character('2')), [
                    Equals(Text(FormattedPhone), "(415)-555-0192"),
                    Equals(Text(MessageCount), "Submissions: 0"),
                ],
            }

            FORMATTED_EDITS(Input, []) {
                _ => Focus(Input(Currency), true), [],
                _ => Type("12345.6789"), [],
                currency_keeps_three_fraction_digits_and_groups_thousands => Press(Enter), [
                    Equals(Draft(Currency), "12345.678"),
                    Equals(Text(FormattedCurrency), "12,345.678"),
                ],
                _ => Focus(Input(Pattern), true), [],
                _ => Type("1abc2z3defx"), [],
                pattern_entry_filters_invalid_characters_and_inserts_separators => Press(Enter), [
                    Equals(Text(PatternCode), "abc2z3def"), Equals(Text(FormattedPattern), "abc-2z3-def"),
                ],
                _ => Press(Backspace), [],
                pattern_rejects_a_digit_in_the_last_letter_position => Press(Character('9')), [
                    Equals(Text(PatternCode), "abc2z3de"),
                ],
                _ => Focus(Input(Validation), true), [],
                _ => Type("12x.5"), [],
                validation_filters_letters_and_keeps_the_currency_display => Press(Enter), [
                    Equals(Draft(Validation), "12.5"), Equals(Text(FormattedCurrency), "12,345.678"),
                ],
                reset_empties_currency_pattern_and_validation => Activate(Reset, true), [
                    Equals(Draft(Currency), ""), Equals(Draft(Pattern), ""), Equals(Draft(Validation), ""),
                ],
            }

            LOCKS_AND_PASSWORD(Input, [LongerThan(Draft(Disabled), 0), Save(Draft(Disabled))]) {
                disabled_field_rejects_focus_and_preserves_its_value => Focus(Input(Disabled), false), [
                    Same(Draft(Disabled)),
                ],
                _ => Observe, [LongerThan(Draft(ReadOnly), 0), Save(Draft(ReadOnly))],
                read_only_field_accepts_focus => Focus(Input(ReadOnly), true), [],
                read_only_field_ignores_typing => Press(Character('x')), [Same(Draft(ReadOnly))],
                read_only_field_ignores_backspace => Press(Backspace), [Same(Draft(ReadOnly))],
                read_only_field_ignores_escape => Press(Escape), [Same(Draft(ReadOnly))],
                _ => Focus(Input(Password), true), [],
                _ => Type("sample42"), [],
                password_entry_keeps_the_draft_private => Press(Enter), [
                    Equals(Draft(Password), "sample42"), AnnouncesText("sample42", false),
                ],
                revealing_the_password_keeps_its_draft => Activate(RevealPassword, true), [
                    AnnouncesText("sample42", true), Equals(Draft(Password), "sample42"),
                ],
                masking_the_password_again_keeps_its_draft => Activate(RevealPassword, true), [
                    AnnouncesText("sample42", false), Equals(Draft(Password), "sample42"),
                ],
                reset_empties_the_password => Activate(Reset, true), [Equals(Draft(Password), "")],
            }

            FOCUSED_VALUE(Input, []) {
                _ => Focus(Input(Message), true), [],
                focused_readout_shows_unsubmitted_message_text => Press(Character('x')), [
                    Equals(Text(FocusedValue), "x"),
                ],
                _ => Focus(Input(Phone), true), [],
                focused_readout_shows_unsubmitted_phone_digits => Press(Character('4')), [
                    Equals(Text(FocusedValue), "4"),
                ],
                returning_focus_to_the_message_restores_its_readout => Focus(Input(Message), true), [
                    Equals(Text(FocusedValue), "x"),
                ],
                _ => Focus(Input(Password), true), [],
                _ => Type("secret"), [],
                focused_readout_hides_the_password => Press(Enter), [
                    Equals(Text(FocusedValue), "No public value"),
                ],
                focused_readout_uses_the_fallback_on_a_button => Focus(Reset, true), [
                    Equals(Text(FocusedValue), "No public value"),
                ],
            }

            DEFAULT_FIELDS(Input, [
                Contains(Draft(Prefilled), "世界", true),
                Save(Draft(Prefilled)),
                AnnouncesRole(Email, InputRole::Email),
            ]) {
                _ => Focus(Input(Email), true), [],
                _ => Type("a@b.c"), [],
                clearing_prefilled_text_returns_focus_and_preserves_other_drafts => Activate(ClearButton(Clear::Prefilled), true), [
                    Equals(Draft(Prefilled), ""), Focused(Input(Prefilled)),
                    Equals(Draft(Email), "a@b.c"), Equals(Draft(Message), ""),
                ],
                reset_restores_the_prefilled_text_and_empties_email => Activate(Reset, true), [
                    Same(Draft(Prefilled)), Equals(Draft(Email), ""),
                ],
            }

            APPEARANCE_FIELDS(Input, [Save(Draft(Centered))]) {
                _ => Focus(Input(Centered), true), [],
                centered_field_accepts_editing => Press(Character('x')), [Appended(Centered, "x")],
                _ => Observe, [Save(Draft(RightAligned))],
                _ => Focus(Input(RightAligned), true), [],
                right_aligned_field_accepts_editing => Press(Character('x')), [Appended(RightAligned, "x")],
                _ => Observe, [Save(Draft(Plain))],
                _ => Focus(Input(Plain), true), [],
                plain_field_accepts_editing => Press(Character('x')), [Appended(Plain, "x")],
                _ => Observe, [Save(Draft(Colored))],
                _ => Focus(Input(Colored), true), [],
                colored_field_accepts_editing_and_other_appearance_drafts_keep_their_edits => Press(Character('x')), [
                    Appended(Colored, "x"), AllAppended(&[Centered, RightAligned, Plain, Colored], "x"),
                ],
                reset_restores_the_four_appearance_drafts => Activate(Reset, true), [
                    AllRestored(&[Centered, RightAligned, Plain, Colored]),
                ],
            }
        }
    };
}

pub(in crate::input) use review_examples;
