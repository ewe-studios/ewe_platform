//! Give each retained result one named trigger.

use super::{
    dsl::{SettingsFormsDsl, Start, Step},
    protocol::SettingsForms,
};

pub(super) async fn run<D: SettingsForms>(
    driver: &mut D,
    start: Start,
    steps: &[Step],
    name: &str,
) {
    let index = steps
        .iter()
        .position(|step| step.name == name)
        .expect("Find the named scenario");
    let (prior, remaining) = steps.split_at(index);
    let step = &remaining[0];
    let mut dsl = SettingsFormsDsl::new(driver);
    dsl.given(start, prior).await;
    let accepted = dsl.when(step).await;
    dsl.then(step, accepted).await;
}

// Each name registers a fresh fixture. An underscore marks an input used only for setup.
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
                Key::{Character, Down, Enter as EnterKey, Escape, Left, Right, Up},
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
            SELECT_ALL(Catalog) {
                _ => Enter(ComponentsTab), [],
                _ => SubmitText(ComponentSearch, "inputgroup"), [],
                opening_input_group_shows_the_initial_draft => Enter(Panel(Panel::InputGroup)), [
                    Value(InputGroupQuery, Some("Initial text")),
                ],
                select_all_focuses_the_input_group_field => Enter(InputGroupSelectAll), [
                    Focused(InputGroupQuery),
                ],
                typing_after_select_all_replaces_the_whole_draft => Press(Character('x')), [
                    Value(InputGroupQuery, Some("x")),
                ],
                clicking_locked_input_group_search_leaves_the_count_at_zero => Click(InputGroupLockedSearch), [
                    Text(InputGroupSearchCount, "Searches: 0"),
                ],
                back_from_input_group_keeps_the_replaced_draft_in_preview => Enter(PanelBack), [
                    Value(PreviewInputGroupQuery, Some("x")),
                ],
            }

            STOCK_SEARCH(Catalog) {
                _ => Enter(ComponentsTab), [],
                _ => SubmitText(ComponentSearch, "command"), [],
                _ => Enter(Panel(Panel::Command)), [],
                _ => Focus(StockChooser), [],
                down_on_the_stock_chooser_focuses_its_query => Press(Down), [
                    Focused(StockQuery),
                ],
                a_stock_search_for_zzz_reports_no_stocks => SubmitText(StockQuery, "zzz"), [
                    Text(EmptyStockResult, "No stocks found"),
                ],
                escape_from_empty_stock_results_restores_chooser_focus => Press(Escape), [
                    Focused(StockChooser),
                ],
            }

            BUSY_SAVE(Detail(Panel::Button)) {
                _ => Enter(Save), [
                    Text(SaveStatus, "Save in progress. Activate Finish save to complete."),
                ],
                clicking_busy_save_keeps_one_accepted_activation => Click(Save), [
                    Text(SaveCount, "Accepted activations: 1"),
                ],
                enter_on_finish_after_the_busy_click_ends_the_save => Enter(FinishSave), [
                    Text(SaveStatus, "No save is in progress."),
                ],
            }

            FILES(Detail(Panel::Checkbox)) {
                clicking_notes_selects_one_file => Click(NotesFile), [
                    Text(SelectedFileCount, "Selected 1 of 2"),
                ],
                clicking_all_files_from_a_mixed_selection_selects_two_files => Click(AllFiles), [
                    Text(SelectedFileCount, "Selected 2 of 2"),
                ],
                enter_on_reset_after_selecting_all_files_clears_both => Enter(ResetFiles), [
                    Text(SelectedFileCount, "Selected 0 of 2"),
                ],
            }

            LOCKED_SWITCH(Detail(Panel::Switch)) {
                clicking_the_editable_switch_accepts_one_change => Click(EditableSwitch), [
                    Text(SwitchCount, ONE_CHANGE),
                ],
                clicking_the_locked_switch_leaves_one_accepted_change => Click(LockedSwitch), [
                    Text(SwitchCount, ONE_CHANGE),
                ],
            }

            EXPRESS_DELIVERY(Detail(Panel::Radio)) {
                _ => Enter(Express), [Selected(Express, true)],
                clicking_locked_pickup_preserves_express => Click(LockedPickup), [
                    Selected(Express, true),
                ],
            }

            SETTINGS(Detail(Panel::Settings)) {
                clicking_auto_update_turns_it_on => Click(AutoUpdate), [
                    Text(AutoUpdateStatus, "Auto Update on"),
                ],
                resetting_auto_update_turns_it_off => Enter(SettingsReset), [
                    Text(AutoUpdateStatus, "Auto Update off"),
                ],
            }

            LOGARITHMIC_SLIDER(Detail(Panel::Slider)) {
                _ => Focus(LogarithmicSlider), [],
                pressing_right_on_the_logarithmic_slider_advances_above_ten => Press(Right), [
                    NumberAbove(SliderValue, 10),
                ],
            }

            TOGGLE_FORMATTING(Detail(Panel::Toggle)) {
                clicking_day_shows_day => Click(Day), [Text(CurrentPeriod, "Day")],
                clicking_week_after_day_shows_week => Click(Week), [Text(CurrentPeriod, "Week")],
                _ => Click(ToggleBold), [],
                clicking_italic_keeps_bold_and_the_week_period => Click(ToggleItalic), [
                    Text(CurrentPeriod, "Week"),
                    Text(CurrentFormatting, "Bold, Italic"),
                ],
            }

            TOOLBAR_FONT(Detail(Panel::Toolbar)) {
                clicking_toolbar_bold_turns_it_on => Click(ToolbarBold), [
                    Text(ToolbarBoldStatus, "Bold on"),
                ],
                _ => Focus(FontChooser), [],
                _ => Press(Down), [],
                choosing_serif_after_opening_the_font_menu_with_down_sets_serif => Enter(SerifFont), [
                    Value(ToolbarFont, Some("serif")),
                ],
            }

            FOOD_ITEMS(Detail(Panel::Combobox)) {
                _ => Enter(FoodChooser), [],
                searching_for_bro_shows_broccoli_and_hides_carrot => SubmitText(FoodQuery, "bro"), [
                    Shown(Broccoli, true), Shown(Carrot, false),
                ],
                clicking_filtered_broccoli_leaves_the_field_without_a_committed_value => Click(Broccoli), [
                    Value(Food, None),
                ],
            }

            FRUIT(Detail(Panel::Select)) {
                _ => Enter(FruitChooser), [],
                _ => SubmitText(FruitQuery, "orange"), [],
                enter_on_filtered_orange_commits_the_orange_value => Enter(Orange), [
                    Value(Fruit, Some("orange")),
                ],
            }

            EXPORT(Detail(Panel::DropdownButton)) {
                enter_on_primary_export_uses_the_default => Enter(PrimaryExport), [
                    Text(ExportResult, "Default export"),
                ],
                _ => Enter(ExportMenu), [],
                _ => Enter(MoreExports), [],
                choosing_report_from_more_exports_changes_the_result => Enter(Report), [
                    Text(ExportResult, "Report exported"),
                ],
            }

            SEARCH_MENU(Detail(Panel::Menu)) {
                _ => Enter(OpenMenu), [],
                choosing_search_from_the_menu_reports_search_opened => Enter(SearchCommand), [
                    Text(MenuResult, "Search opened"),
                ],
            }

            NATIVE_MENU(Detail(Panel::NativeMenu)) {
                _ => Enter(OpenNativeMenu), [],
                _ => Enter(MoreNativeCommands), [],
                clicking_the_locked_native_command_leaves_no_result => Click(LockedNativeCommand), [
                    Text(NativeMenuResult, "No command yet"),
                ],
                choosing_the_nested_native_report_after_the_locked_click_reports_export => Enter(NativeReport), [
                    Text(NativeMenuResult, "Report exported"),
                ],
            }

            KEY_HINTS(Catalog) {
                _ => Enter(ComponentsTab), [],
                opening_kbd_shows_plus_minus_and_escape_hints => Enter(Panel(Panel::Kbd)), [
                    EndsWith(PlusHint, '+'), EndsWith(MinusHint, '-'), EscapeSpelling(EscapeHint),
                ],
            }

            DATE_RANGE(Detail(Panel::DatePicker)) {
                _ => Enter(DateRange), [],
                _ => Enter(February29), [],
                confirmation_refuses_focus_when_only_february_29_is_selected => Focus(ConfirmRange), [
                    FocusRefused,
                ],
                _ => Enter(March3), [],
                confirming_february_29_through_march_3_reports_the_range => Enter(ConfirmRange), [
                    Text(DateResult, "2028-02-29 – 2028-03-03"),
                ],
            }

            ACCENT_COLOR(Detail(Panel::ColorPicker)) {
                hovering_red_keeps_the_original_accent_color => Hover(RedAccent), [
                    Value(AccentValue, Some("#2457c5")),
                ],
                clicking_red_after_hover_commits_the_red_accent_color => Click(RedAccent), [
                    Value(AccentValue, Some("#a32439")),
                ],
            }

            FORM_LABELS(Detail(Panel::Form)) {
                _ => SubmitText(Email, "ada"), [],
                changing_label_display_keeps_all_three_drafts => Enter(FormLabels), [
                    Value(Email, Some("ada")),
                    Value(Bio, Some("Platform engineer")),
                    Value(Birthday, Some("1995-05-10")),
                ],
            }

            PHONE(Detail(Panel::Input)) {
                submitting_phone_digits_displays_raw_and_formatted_numbers => SubmitText(Phone, "4155550198"), [
                    Text(PhoneDigits, "4155550198"), Text(FormattedPhone, "(415)-555-0198"),
                ],
            }

            CLAMP_QUANTITY(Detail(Panel::NumberInput)) {
                _ => Enter(QuantityIncrease), [],
                _ => Enter(QuantityIncrease), [],
                a_pointer_increase_after_two_enter_presses_leaves_quantity_at_ten => Click(QuantityIncrease), [
                    Value(NumberQuantity, Some("10")),
                ],
            }

            OTP(Detail(Panel::OtpInput)) {
                entering_the_six_code_digits_shows_a_count_of_six => SubmitText(OtpCode, "123456"), [
                    Text(OtpCount, "6"),
                ],
                _ => Click(LockedOtpCode), [],
                typing_seven_after_clicking_the_locked_code_keeps_the_count_at_six => Press(Character('7')), [
                    Text(OtpCount, "6"),
                ],
            }

            REASON(Detail(Panel::Questionnaire)) {
                opening_the_error_example_reports_missing_detail => Enter(QuestionnaireErrorExample), [
                    Text(ReasonError, "Enter more detail"),
                ],
                _ => Focus(ProfileReason), [],
                _ => Press(Character('x')), [],
                _ => Press(EnterKey), [],
                submitting_the_corrected_reason_keeps_email_and_the_new_answer => Enter(ProfileSubmit), [
                    Contains(QuestionnaireResult, "email"), Contains(QuestionnaireResult, "x"),
                ],
            }

            STARS(Detail(Panel::Rating)) {
                _ => Enter(FourthStar), [Selected(FourthStar, true), Selected(LockedSecondStar, true)],
                clicking_a_locked_fifth_star_keeps_the_editable_fourth_and_locked_second => Click(LockedFifthStar), [
                    Selected(FourthStar, true), Selected(LockedSecondStar, true),
                ],
            }

            DICTATION(Detail(Panel::Speech)) {
                _ => Enter(StartDictation), [],
                canceling_sample_dictation_hides_the_transcript => Enter(CancelDictation), [
                    Shown(Transcript, false),
                ],
            }

            STEPS(Detail(Panel::Stepper)) {
                _ => Enter(SecondStep), [],
                changing_the_stepper_axis_keeps_the_second_step_selected => Enter(StepperAxis), [
                    Selected(SecondStep, true),
                ],
            }

            TEXTAREA(Detail(Panel::Textarea)) {
                _ => SubmitText(TextNotes, "a"), [],
                adding_chat_text_counts_only_its_own_character => SubmitText(Chat, "b"), [
                    Text(ChatCount, "1"),
                ],
                _ => Enter(PanelBack), [],
                reopening_textarea_after_back_restores_the_notes_draft => Enter(Panel(Panel::Textarea)), [
                    Value(TextNotes, Some("a\n")),
                ],
            }

            SECONDS(Detail(Panel::TimeField)) {
                _ => Focus(AppointmentSeconds), [],
                up_on_appointment_seconds_changes_them_to_one => Press(Up), [
                    Text(AppointmentSeconds, "01"),
                ],
                _ => Focus(TimeReset), [],
                _ => Click(LockedSeconds), [],
                up_after_clicking_locked_seconds_preserves_both_values => Press(Up), [
                    Text(LockedSeconds, "00"), Text(AppointmentSeconds, "01"),
                ],
            }

            PREFERENCE_ON(PreferenceStory(Editable)) {
                clicking_the_product_updates_preference_accepts_one_change => Click(ProductUpdates), [
                    Text(AcceptedPreferences, ONE_CHANGE),
                ],
            }

            PREFERENCE_LOCKED_OFF(PreferenceStory(LockedOff)) {
                clicking_the_locked_off_preference_accepts_no_changes => Click(ProductUpdates), [
                    Text(AcceptedPreferences, ZERO_CHANGES),
                ],
            }

            PREFERENCE_LOCKED_ON(PreferenceStory(LockedOn)) {
                clicking_the_locked_on_preference_accepts_no_changes => Click(ProductUpdates), [
                    Text(AcceptedPreferences, ZERO_CHANGES),
                ],
            }

            QUANTITY_RANGE(Quantity(Range)) {
                _ => Erase(OrderQuantity), [],
                the_quantity_range_story_rejects_2001_and_keeps_the_customer => SubmitText(OrderQuantity, "2001"), [
                    Text(QuantityFeedback, OUT_OF_RANGE), CustomerRetained,
                ],
                _ => EraseTyped("2001"), [],
                the_quantity_range_story_accepts_1250_after_2001 => SubmitText(OrderQuantity, "1250"), [
                    Text(OrderReceipt, RECEIPT), Text(AcceptedOrders, ONE_ORDER),
                ],
            }

            QUANTITY_CORRECTION(Quantity(Correction)) {
                _ => Erase(OrderQuantity), [],
                the_quantity_correction_story_rejects_2001_and_keeps_the_customer => SubmitText(OrderQuantity, "2001"), [
                    Text(QuantityFeedback, OUT_OF_RANGE), CustomerRetained,
                ],
                _ => EraseTyped("2001"), [],
                the_quantity_correction_story_accepts_1250_after_2001 => SubmitText(OrderQuantity, "1250"), [
                    Text(OrderReceipt, RECEIPT), Text(AcceptedOrders, ONE_ORDER),
                ],
            }

            QUANTITY_TRAILING_TEXT(Quantity(TrailingText)) {
                _ => Erase(OrderQuantity), [],
                the_trailing_text_story_rejects_15x_and_keeps_the_customer => SubmitText(OrderQuantity, "15x"), [
                    Text(QuantityFeedback, EXTRA_TEXT), CustomerRetained,
                ],
                _ => EraseTyped("15x"), [],
                the_trailing_text_story_accepts_1250_after_15x => SubmitText(OrderQuantity, "1250"), [
                    Text(OrderReceipt, RECEIPT), Text(AcceptedOrders, ONE_ORDER),
                ],
            }

            SECTION_TABS(Catalog) {
                _ => Focus(ComponentsTab), [],
                right_moves_focus_to_stories_without_changing_the_section => Press(Right), [
                    Focused(StoriesTab), Text(SectionTitle, "Components"),
                ],
                enter_on_the_stories_tab_opens_stories => Press(EnterKey), [
                    Text(SectionTitle, "Stories"),
                ],
                _ => Focus(StoriesTab), [],
                left_moves_focus_to_components_without_changing_the_section => Press(Left), [
                    Focused(ComponentsTab), Text(SectionTitle, "Stories"),
                ],
                enter_on_the_components_tab_opens_components => Press(EnterKey), [
                    Text(SectionTitle, "Components"),
                ],
            }

            RELATED_STORY(Catalog) {
                _ => Enter(ComponentsTab), [],
                _ => SubmitText(ComponentSearch, "check"), [],
                _ => Click(Panel(Panel::Checkbox)), [],
                _ => Click(NotesFile), [],
                _ => Enter(RelatedProductUpdates), [],
                changing_product_updates_from_checkbox_records_one_change => Click(ProductUpdates), [
                    Text(AcceptedPreferences, ONE_CHANGE),
                ],
                returning_from_related_settings_keeps_the_partial_file_selection => Enter(StoryBack), [
                    Text(SelectedFileCount, "Selected 1 of 2"), Selected(NotesFile, true),
                    Selected(PhotosFile, false),
                ],
                back_from_checkbox_restores_search_and_focus_after_the_related_story => Enter(PanelBack), [
                    Value(ComponentSearch, Some("check")), Focused(Panel(Panel::Checkbox)),
                ],
            }

            CATEGORIES(Catalog) {
                _ => Enter(ComponentCategory), [],
                _ => Enter(SettingsCategory), [],
                _ => Enter(StoriesTab), [],
                _ => Enter(StoryCategory), [],
                choosing_forms_in_stories_shows_quantity_and_hides_product_updates => Enter(FormsCategory), [
                    Shown(QuantityCase(Range), true), Shown(Preference(Editable), false),
                ],
                returning_to_components_keeps_the_settings_category => Enter(ComponentsTab), [
                    Text(ComponentCategory, "Settings"),
                ],
                returning_to_stories_keeps_the_forms_category => Enter(StoriesTab), [
                    Text(StoryCategory, "Forms"),
                ],
            }
        }
    };
}

pub(super) use examples;
