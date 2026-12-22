//! Give each retained result one named trigger.

use super::{
    dsl::{SettingsFormsDsl, Start, Step},
    protocol::SettingsForms,
};

pub(super) fn run<D: SettingsForms>(driver: &mut D, start: Start, steps: &[Step], name: &str) {
    let mut dsl = SettingsFormsDsl::new(driver, steps, name);
    dsl.given_the_starting_view_and_prior_inputs(start);
    dsl.when_i_perform_the_named_action();
    dsl.then_the_observations_match_the_example();
}

// Each scenario starts with a fresh fixture. It replays prior actions in the same group.
macro_rules! examples {
    ($register:ident) => {
        use $crate::settings_workflows::{
            dsl::{
                Observation::{Contains, CustomerRetained, EndsWith, EscapeHint as EscapeSpelling, Focused,
                    FocusRefused, NumberAbove, Selected, Shown, Text, Value},
                Start::{Catalog, Panel as Detail, Preference as PreferenceStory, Quantity},
            },
            protocol::{
                Action::{Click, Enter, Erase, EraseTyped, Focus, Hover, Press, SubmitText},
                Key::{Character, Down, Enter as EnterKey, Left, Right, Up},
                Panel,
                Preference::{Editable, LockedOff, LockedOn},
                QuantityCase::{Correction, Range, TrailingText},
                Target::*,
            },
        };

        const OUT_OF_RANGE: &str = "Quantity must be between 1 and 2000.";
        const EXTRA_TEXT: &str = "Quantity must contain a whole number.";
        const RECEIPT: &str = "Order quantity: 1250";
        const ONE_ORDER: &str = "Accepted orders: 1";
        const ONE_CHANGE: &str = "Accepted changes: 1";
        const ZERO_CHANGES: &str = "Accepted changes: 0";

        $register! {
            SELECT_ALL {
                Given Catalog;

                Scenario opening_input_group_shows_the_initial_draft:
                    Given Enter(ComponentsTab);
                    Given SubmitText(ComponentSearch, "inputgroup");
                    When Enter(Panel(Panel::InputGroup));
                    Then [
                        Value(InputGroupQuery, Some("Initial text")),
                    ];

                Scenario select_all_focuses_the_input_group_field:
                    When Enter(InputGroupSelectAll);
                    Then [
                        Focused(InputGroupQuery),
                    ];

                Scenario typing_after_select_all_replaces_the_whole_draft:
                    When Press(Character('x'));
                    Then [
                        Value(InputGroupQuery, Some("x")),
                    ];

                Scenario clicking_locked_input_group_search_leaves_the_count_at_zero:
                    When Click(InputGroupLockedSearch);
                    Then [
                        Text(InputGroupSearchCount, "Searches: 0"),
                    ];

                Scenario back_from_input_group_keeps_the_replaced_draft_in_preview:
                    When Enter(PanelBack);
                    Then [
                        Value(PreviewInputGroupQuery, Some("x")),
                    ];
            }

            BUSY_SAVE {
                Given Catalog;

                Scenario starting_save_reports_work_in_progress:
                    Given Enter(ComponentsTab);
                    Given SubmitText(ComponentSearch, "button");
                    When Enter(Save);
                    Then [
                        Text(SaveStatus, "Save in progress. Activate Finish save to complete."),
                    ];

                Scenario clicking_busy_save_keeps_one_accepted_activation:
                    When Click(Save);
                    Then [
                        Text(SaveCount, "Accepted activations: 1"),
                    ];

                Scenario enter_on_finish_after_the_busy_click_ends_the_save:
                    When Enter(FinishSave);
                    Then [
                        Text(SaveStatus, "No save is in progress."),
                    ];
            }

            LOCKED_SWITCH {
                Given Detail(Panel::Switch);

                Scenario clicking_the_editable_switch_accepts_one_change:
                    When Click(EditableSwitch);
                    Then [
                        Text(SwitchCount, ONE_CHANGE),
                    ];

                Scenario clicking_the_locked_switch_leaves_one_accepted_change:
                    When Click(LockedSwitch);
                    Then [
                        Text(SwitchCount, ONE_CHANGE),
                    ];
            }

            EXPRESS_DELIVERY {
                Given Detail(Panel::Radio);

                Scenario enter_on_express_selects_express:
                    When Enter(Express);
                    Then [Selected(Express, true)];

                Scenario clicking_locked_pickup_preserves_express:
                    When Click(LockedPickup);
                    Then [
                        Selected(Express, true),
                    ];
            }

            SETTINGS {
                Given Detail(Panel::Settings);

                Scenario clicking_auto_update_turns_it_on:
                    When Click(AutoUpdate);
                    Then [
                        Text(AutoUpdateStatus, "Auto Update on"),
                    ];

                Scenario resetting_auto_update_turns_it_off:
                    When Enter(SettingsReset);
                    Then [
                        Text(AutoUpdateStatus, "Auto Update off"),
                    ];
            }

            LOGARITHMIC_SLIDER {
                Given Detail(Panel::Slider);

                Scenario pressing_right_on_the_logarithmic_slider_advances_above_ten:
                    Given Focus(LogarithmicSlider);
                    When Press(Right);
                    Then [
                        NumberAbove(SliderValue, 10),
                    ];
            }

            TOGGLE_FORMATTING {
                Given Detail(Panel::Toggle);

                Scenario clicking_day_shows_day:
                    When Click(Day);
                    Then [Text(CurrentPeriod, "Day")];

                Scenario clicking_week_after_day_shows_week:
                    When Click(Week);
                    Then [Text(CurrentPeriod, "Week")];

                Scenario clicking_italic_keeps_bold_and_the_week_period:
                    Given Click(ToggleBold);
                    When Click(ToggleItalic);
                    Then [
                        Text(CurrentPeriod, "Week"),
                        Text(CurrentFormatting, "Bold, Italic"),
                    ];
            }

            TOOLBAR_FONT {
                Given Detail(Panel::Toolbar);

                Scenario clicking_toolbar_bold_turns_it_on:
                    When Click(ToolbarBold);
                    Then [
                        Text(ToolbarBoldStatus, "Bold on"),
                    ];

                Scenario choosing_serif_after_opening_the_font_menu_with_down_sets_serif:
                    Given Focus(FontChooser);
                    Given Press(Down);
                    When Enter(SerifFont);
                    Then [
                        Value(ToolbarFont, Some("serif")),
                    ];
            }

            FRUIT {
                Given Detail(Panel::Select);

                Scenario enter_on_filtered_orange_commits_the_orange_value:
                    Given Enter(FruitChooser);
                    Given SubmitText(FruitQuery, "orange");
                    When Enter(Orange);
                    Then [
                        Value(Fruit, Some("orange")),
                    ];
            }

            EXPORT {
                Given Catalog;

                Scenario enter_on_primary_export_uses_the_default:
                    Given Enter(ComponentsTab);
                    Given SubmitText(ComponentSearch, "dropdownbutton");
                    When Enter(PrimaryExport);
                    Then [
                        Text(ExportResult, "Default export"),
                    ];

                Scenario choosing_report_from_more_exports_changes_the_result:
                    Given Enter(ExportMenu);
                    Given Enter(MoreExports);
                    When Enter(Report);
                    Then [
                        Text(ExportResult, "Report exported"),
                    ];
            }

            SEARCH_MENU {
                Given Catalog;

                Scenario choosing_search_from_the_menu_reports_search_opened:
                    Given Enter(ComponentsTab);
                    Given SubmitText(ComponentSearch, "menu");
                    Given Enter(OpenMenu);
                    When Enter(SearchCommand);
                    Then [
                        Text(MenuResult, "Search opened"),
                    ];
            }

            NATIVE_MENU {
                Given Detail(Panel::NativeMenu);

                Scenario clicking_the_locked_native_command_leaves_no_result:
                    Given Enter(OpenNativeMenu);
                    Given Enter(MoreNativeCommands);
                    When Click(LockedNativeCommand);
                    Then [
                        Text(NativeMenuResult, "No command yet"),
                    ];

                Scenario choosing_the_nested_native_report_after_the_locked_click_reports_export:
                    When Enter(NativeReport);
                    Then [
                        Text(NativeMenuResult, "Report exported"),
                    ];
            }

            KEY_HINTS {
                Given Catalog;

                Scenario opening_kbd_shows_plus_minus_and_escape_hints:
                    Given Enter(ComponentsTab);
                    When Enter(Panel(Panel::Kbd));
                    Then [
                        EndsWith(PlusHint, '+'), EndsWith(MinusHint, '-'), EscapeSpelling(EscapeHint),
                    ];
            }

            DATE_RANGE {
                Given Detail(Panel::DatePicker);

                Scenario confirmation_refuses_focus_when_only_february_29_is_selected:
                    Given Enter(DateRange);
                    Given Enter(February29);
                    When Focus(ConfirmRange);
                    Then [
                        FocusRefused,
                    ];

                Scenario confirming_february_29_through_march_3_reports_the_range:
                    Given Enter(March3);
                    When Enter(ConfirmRange);
                    Then [
                        Text(DateResult, "2028-02-29 – 2028-03-03"),
                    ];
            }

            ACCENT_COLOR {
                Given Detail(Panel::ColorPicker);

                Scenario hovering_red_keeps_the_original_accent_color:
                    When Hover(RedAccent);
                    Then [
                        Value(AccentValue, Some("#2457c5")),
                    ];

                Scenario clicking_red_after_hover_commits_the_red_accent_color:
                    When Click(RedAccent);
                    Then [
                        Value(AccentValue, Some("#a32439")),
                    ];
            }

            FORM_LABELS {
                Given Detail(Panel::Form);

                Scenario changing_label_display_keeps_all_three_drafts:
                    Given SubmitText(Email, "ada");
                    When Enter(FormLabels);
                    Then [
                        Value(Email, Some("ada")),
                        Value(Bio, Some("Platform engineer")),
                        Value(Birthday, Some("1995-05-10")),
                    ];
            }

            PHONE {
                Given Detail(Panel::Input);

                Scenario submitting_phone_digits_displays_raw_and_formatted_numbers:
                    When SubmitText(Phone, "4155550198");
                    Then [
                        Text(PhoneDigits, "4155550198"), Text(FormattedPhone, "(415)-555-0198"),
                    ];
            }

            CLAMP_QUANTITY {
                Given Detail(Panel::NumberInput);

                Scenario a_pointer_increase_after_two_enter_presses_leaves_quantity_at_ten:
                    Given Enter(QuantityIncrease);
                    Given Enter(QuantityIncrease);
                    When Click(QuantityIncrease);
                    Then [
                        Value(NumberQuantity, Some("10")),
                    ];
            }

            OTP {
                Given Detail(Panel::OtpInput);

                Scenario entering_the_six_code_digits_shows_a_count_of_six:
                    When SubmitText(OtpCode, "123456");
                    Then [
                        Text(OtpCount, "6"),
                    ];

                Scenario typing_seven_after_clicking_the_locked_code_keeps_the_count_at_six:
                    Given Click(LockedOtpCode);
                    When Press(Character('7'));
                    Then [
                        Text(OtpCount, "6"),
                    ];
            }

            REASON {
                Given Detail(Panel::Questionnaire);

                Scenario opening_the_error_example_reports_missing_detail:
                    When Enter(QuestionnaireErrorExample);
                    Then [
                        Text(ReasonError, "Enter more detail"),
                    ];

                Scenario submitting_the_corrected_reason_keeps_email_and_the_new_answer:
                    Given Focus(ProfileReason);
                    Given Press(Character('x'));
                    Given Press(EnterKey);
                    When Enter(ProfileSubmit);
                    Then [
                        Contains(QuestionnaireResult, "email"), Contains(QuestionnaireResult, "x"),
                    ];
            }

            STARS {
                Given Detail(Panel::Rating);

                Scenario choosing_four_stars_leaves_the_locked_rating_at_two:
                    When Enter(FourthStar);
                    Then [Selected(FourthStar, true), Selected(LockedSecondStar, true)];

                Scenario clicking_a_locked_fifth_star_keeps_the_editable_fourth_and_locked_second:
                    When Click(LockedFifthStar);
                    Then [
                        Selected(FourthStar, true), Selected(LockedSecondStar, true),
                    ];
            }

            DICTATION {
                Given Detail(Panel::Speech);

                Scenario canceling_sample_dictation_hides_the_transcript:
                    Given Enter(StartDictation);
                    When Enter(CancelDictation);
                    Then [
                        Shown(Transcript, false),
                    ];
            }

            STEPS {
                Given Detail(Panel::Stepper);

                Scenario changing_the_stepper_axis_keeps_the_second_step_selected:
                    Given Enter(SecondStep);
                    When Enter(StepperAxis);
                    Then [
                        Selected(SecondStep, true),
                    ];
            }

            TEXTAREA {
                Given Detail(Panel::Textarea);

                Scenario adding_chat_text_counts_only_its_own_character:
                    Given SubmitText(TextNotes, "a");
                    When SubmitText(Chat, "b");
                    Then [
                        Text(ChatCount, "1"),
                    ];

                Scenario reopening_textarea_after_back_restores_the_notes_draft:
                    Given Enter(PanelBack);
                    When Enter(Panel(Panel::Textarea));
                    Then [
                        Value(TextNotes, Some("a\n")),
                    ];
            }

            SECONDS {
                Given Detail(Panel::TimeField);

                Scenario up_on_appointment_seconds_changes_them_to_one:
                    Given Focus(AppointmentSeconds);
                    When Press(Up);
                    Then [
                        Text(AppointmentSeconds, "01"),
                    ];

                Scenario up_after_clicking_locked_seconds_preserves_both_values:
                    Given Focus(TimeReset);
                    Given Click(LockedSeconds);
                    When Press(Up);
                    Then [
                        Text(LockedSeconds, "00"), Text(AppointmentSeconds, "01"),
                    ];
            }

            PREFERENCE_ON {
                Given PreferenceStory(Editable);

                Scenario clicking_the_product_updates_preference_accepts_one_change:
                    When Click(ProductUpdates);
                    Then [
                        Text(AcceptedPreferences, ONE_CHANGE),
                    ];
            }

            PREFERENCE_LOCKED_OFF {
                Given PreferenceStory(LockedOff);

                Scenario clicking_the_locked_off_preference_accepts_no_changes:
                    When Click(ProductUpdates);
                    Then [
                        Text(AcceptedPreferences, ZERO_CHANGES),
                    ];
            }

            PREFERENCE_LOCKED_ON {
                Given PreferenceStory(LockedOn);

                Scenario clicking_the_locked_on_preference_accepts_no_changes:
                    When Click(ProductUpdates);
                    Then [
                        Text(AcceptedPreferences, ZERO_CHANGES),
                    ];
            }

            QUANTITY_RANGE {
                Given Quantity(Range);

                Scenario the_quantity_range_story_rejects_2001_and_keeps_the_customer:
                    Given Erase(OrderQuantity);
                    When SubmitText(OrderQuantity, "2001");
                    Then [
                        Text(QuantityFeedback, OUT_OF_RANGE), CustomerRetained,
                    ];

                Scenario the_quantity_range_story_accepts_1250_after_2001:
                    Given EraseTyped("2001");
                    When SubmitText(OrderQuantity, "1250");
                    Then [
                        Text(OrderReceipt, RECEIPT), Text(AcceptedOrders, ONE_ORDER),
                    ];
            }

            QUANTITY_CORRECTION {
                Given Quantity(Correction);

                Scenario the_quantity_correction_story_rejects_2001_and_keeps_the_customer:
                    Given Erase(OrderQuantity);
                    When SubmitText(OrderQuantity, "2001");
                    Then [
                        Text(QuantityFeedback, OUT_OF_RANGE), CustomerRetained,
                    ];

                Scenario the_quantity_correction_story_accepts_1250_after_2001:
                    Given EraseTyped("2001");
                    When SubmitText(OrderQuantity, "1250");
                    Then [
                        Text(OrderReceipt, RECEIPT), Text(AcceptedOrders, ONE_ORDER),
                    ];
            }

            QUANTITY_TRAILING_TEXT {
                Given Quantity(TrailingText);

                Scenario the_trailing_text_story_rejects_15x_and_keeps_the_customer:
                    Given Erase(OrderQuantity);
                    When SubmitText(OrderQuantity, "15x");
                    Then [
                        Text(QuantityFeedback, EXTRA_TEXT), CustomerRetained,
                    ];

                Scenario the_trailing_text_story_accepts_1250_after_15x:
                    Given EraseTyped("15x");
                    When SubmitText(OrderQuantity, "1250");
                    Then [
                        Text(OrderReceipt, RECEIPT), Text(AcceptedOrders, ONE_ORDER),
                    ];
            }

            SECTION_TABS {
                Given Catalog;

                Scenario right_moves_focus_to_stories_without_changing_the_section:
                    Given Focus(ComponentsTab);
                    When Press(Right);
                    Then [
                        Focused(StoriesTab), Text(SectionTitle, "Components"),
                    ];

                Scenario enter_on_the_stories_tab_opens_stories:
                    When Press(EnterKey);
                    Then [
                        Text(SectionTitle, "Stories"),
                    ];

                Scenario left_moves_focus_to_components_without_changing_the_section:
                    Given Focus(StoriesTab);
                    When Press(Left);
                    Then [
                        Focused(ComponentsTab), Text(SectionTitle, "Stories"),
                    ];

                Scenario enter_on_the_components_tab_opens_components:
                    When Press(EnterKey);
                    Then [
                        Text(SectionTitle, "Components"),
                    ];
            }

            CATEGORIES {
                Given Catalog;

                Scenario choosing_forms_in_stories_shows_quantity_and_hides_product_updates:
                    Given Enter(ComponentCategory);
                    Given Enter(SettingsCategory);
                    Given Enter(StoriesTab);
                    Given Enter(StoryCategory);
                    When Enter(FormsCategory);
                    Then [
                        Shown(QuantityCase(Range), true), Shown(Preference(Editable), false),
                    ];

                Scenario returning_to_components_keeps_the_settings_category:
                    When Enter(ComponentsTab);
                    Then [
                        Text(ComponentCategory, "Settings"),
                    ];

                Scenario returning_to_stories_keeps_the_forms_category:
                    When Enter(StoriesTab);
                    Then [
                        Text(StoryCategory, "Forms"),
                    ];
            }
        }
    };
}

pub(super) use examples;
