//! Verify Settings and Forms panel behavior through the simulated desktop.

use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::px;

use super::{explorer, type_into};

#[valtron_test]
async fn forms_select_all_keeps_its_draft_across_the_preview_and_detail() {
    for server in [false, true] {
        let mut desktop = explorer(server).await;
        assert!(desktop.enter_named("catalog-components"));
        type_into(&mut desktop, "component-search", "inputgroup");
        assert!(desktop.enter_named("InputGroup"));
        assert_eq!(
            desktop.named_value("input-group-query").as_deref(),
            Some("Initial text")
        );
        assert!(desktop.enter_named("input-group-select-all"));
        assert_eq!(desktop.focused_name().as_deref(), Some("input-group-query"));
        desktop.press_key("x");
        desktop.redraw();
        assert_eq!(
            desktop.named_value("input-group-query").as_deref(),
            Some("x")
        );
        let locked = desktop.named_bounds("input-group-locked-search").unwrap();
        desktop.pointer_press(locked.center());
        desktop.pointer_release(locked.center());
        desktop.redraw();
        assert_eq!(
            desktop.named_text("input-group-search-count").as_deref(),
            Some("Searches: 0")
        );
        assert!(desktop.enter_named("panel-back"));
        assert_eq!(
            desktop.named_value("gallery-input-group-query").as_deref(),
            Some("x")
        );
    }
}

#[valtron_test]
async fn settings_command_empty_results_keep_the_measured_height_and_return_focus() {
    for server in [false, true] {
        let mut desktop = explorer(server).await;
        assert!(desktop.enter_named("catalog-components"));
        type_into(&mut desktop, "component-search", "command");
        assert!(desktop.enter_named("Command"));
        assert!(desktop.focus_named("command-stock-trigger"));
        desktop.press_key("down");
        desktop.redraw();
        assert_eq!(
            desktop.focused_name().as_deref(),
            Some("command-stock-query")
        );
        let original = desktop.named_bounds("command-stock-results").unwrap();
        assert_eq!(original.size.height, px(320.));
        type_into(&mut desktop, "command-stock-query", "zzz");
        assert_eq!(
            desktop.named_text("command-stock-empty").as_deref(),
            Some("No stocks found")
        );
        assert_eq!(
            desktop
                .named_bounds("command-stock-results")
                .unwrap()
                .size
                .height,
            original.size.height
        );
        desktop.press_key("escape");
        desktop.redraw();
        assert_eq!(
            desktop.focused_name().as_deref(),
            Some("command-stock-trigger")
        );
    }
}

use foundation_ui_native::desktop::HeadlessDesktop;

async fn open_panel(server: bool, key: &str) -> HeadlessDesktop {
    let mut desktop = explorer(server).await;
    assert!(desktop.enter_named("catalog-components"));
    assert!(desktop.enter_named(key), "Open {key}, server = {server}");
    desktop
}

fn activate(desktop: &mut HeadlessDesktop, control: &str) {
    assert!(desktop.enter_named(control), "Activate {control}");
    desktop.redraw();
}

fn click(desktop: &mut HeadlessDesktop, control: &str) {
    let position = desktop
        .named_bounds(control)
        .unwrap_or_else(|| panic!("Measure {control}"))
        .center();
    desktop.pointer_press(position);
    desktop.pointer_release(position);
    desktop.redraw();
}

fn expect_text(desktop: &mut HeadlessDesktop, name: &str, expected: &str) {
    assert_eq!(
        desktop.named_text(name).as_deref(),
        Some(expected),
        "{name}"
    );
}

#[valtron_test]
async fn panel_button_demonstrates_its_outcome() {
    for server in [false, true] {
        let mut button = open_panel(server, "Button").await;
        activate(&mut button, "button-save");
        expect_text(
            &mut button,
            "button-status",
            "Save in progress. Activate Finish save to complete.",
        );
        click(&mut button, "button-save");
        expect_text(
            &mut button,
            "button-activation-count",
            "Accepted activations: 1",
        );
        activate(&mut button, "button-finish");
        expect_text(&mut button, "button-status", "No save is in progress.");
    }
}

#[valtron_test]
async fn panel_checkbox_demonstrates_its_outcome() {
    for server in [false, true] {
        let mut checkbox = open_panel(server, "Checkbox").await;
        click(&mut checkbox, "checkbox-notes");
        expect_text(&mut checkbox, "checkbox-selected-count", "Selected 1 of 2");
        click(&mut checkbox, "checkbox-all");
        expect_text(&mut checkbox, "checkbox-selected-count", "Selected 2 of 2");
        activate(&mut checkbox, "checkbox-reset");
        expect_text(&mut checkbox, "checkbox-selected-count", "Selected 0 of 2");
    }
}

#[valtron_test]
async fn panel_switch_demonstrates_its_outcome() {
    for server in [false, true] {
        let mut switch = open_panel(server, "Switch").await;
        click(&mut switch, "switch-enabled");
        click(&mut switch, "switch-locked");
        expect_text(
            &mut switch,
            "switch-activation-count",
            "Accepted changes: 1",
        );
    }
}

#[valtron_test]
async fn panel_radio_demonstrates_its_outcome() {
    for server in [false, true] {
        let mut radio = open_panel(server, "Radio").await;
        activate(&mut radio, "radio-express");
        click(&mut radio, "radio-pickup");
        assert_eq!(radio.checked_flag("radio-express"), Some(true));
    }
}

#[valtron_test]
async fn panel_settings_demonstrates_its_outcome() {
    for server in [false, true] {
        let mut settings = open_panel(server, "Settings").await;
        click(&mut settings, "settings-auto-update");
        expect_text(
            &mut settings,
            "settings-auto-update-status",
            "Auto Update on",
        );
        activate(&mut settings, "settings-reset");
        expect_text(
            &mut settings,
            "settings-auto-update-status",
            "Auto Update off",
        );
    }
}

#[valtron_test]
async fn panel_slider_demonstrates_its_outcome() {
    for server in [false, true] {
        let mut slider = open_panel(server, "Slider").await;
        assert!(slider.focus_named("slider-logarithmic"));
        slider.press_key("right");
        slider.redraw();
        assert!(
            slider
                .named_text("slider-current")
                .unwrap()
                .parse::<u32>()
                .unwrap()
                > 10,
            "The logarithmic adjustment advances the value"
        );
    }
}

#[valtron_test]
async fn panel_toggle_demonstrates_its_outcome() {
    for server in [false, true] {
        let mut toggle = open_panel(server, "Toggle").await;
        click(&mut toggle, "toggle-day");
        expect_text(&mut toggle, "toggle-current-period", "Day");
        click(&mut toggle, "toggle-week");
        click(&mut toggle, "toggle-bold");
        click(&mut toggle, "toggle-italic");
        expect_text(&mut toggle, "toggle-current-period", "Week");
        expect_text(&mut toggle, "toggle-current-formatting", "Bold, Italic");
    }
}

#[valtron_test]
async fn panel_toolbar_demonstrates_its_outcome() {
    for server in [false, true] {
        let mut palette = open_panel(server, "Toolbar").await;
        click(&mut palette, "toolbar-bold");
        expect_text(&mut palette, "toolbar-bold-status", "Bold on");
        assert!(palette.focus_named("toolbar-font-trigger"));
        palette.press_key("down");
        palette.redraw();
        activate(&mut palette, "toolbar-font-serif");
        assert_eq!(
            palette.named_value("toolbar-font").as_deref(),
            Some("serif")
        );
    }
}

#[valtron_test]
async fn panel_combobox_demonstrates_its_outcome() {
    for server in [false, true] {
        let mut box_panel = open_panel(server, "Combobox").await;
        activate(&mut box_panel, "combobox-food-trigger");
        type_into(&mut box_panel, "combobox-food-query", "bro");
        assert!(box_panel.named_bounds("combobox-food-broccoli").is_some());
        assert!(box_panel.named_bounds("combobox-food-carrot").is_none());
        click(&mut box_panel, "combobox-food-broccoli");
        assert!(box_panel.named_value("combobox-food").is_none());
    }
}

#[valtron_test]
async fn panel_select_demonstrates_its_outcome() {
    for server in [false, true] {
        let mut select = open_panel(server, "Select").await;
        activate(&mut select, "select-fruit-trigger");
        type_into(&mut select, "select-fruit-query", "pear");
        activate(&mut select, "select-fruit-pear");
        assert_eq!(select.named_value("select-fruit").as_deref(), Some("pear"));
    }
}

#[valtron_test]
async fn panel_dropdown_button_demonstrates_its_outcome() {
    for server in [false, true] {
        let mut dropdown = open_panel(server, "DropdownButton").await;
        activate(&mut dropdown, "dropdown-button-primary");
        expect_text(&mut dropdown, "dropdown-button-result", "Default export");
        activate(&mut dropdown, "dropdown-button-open");
        activate(&mut dropdown, "dropdown-button-more");
        activate(&mut dropdown, "dropdown-button-report");
        expect_text(&mut dropdown, "dropdown-button-result", "Report exported");
    }
}

#[valtron_test]
async fn panel_menu_demonstrates_its_outcome() {
    for server in [false, true] {
        let mut menu = open_panel(server, "Menu").await;
        activate(&mut menu, "menu-open");
        activate(&mut menu, "menu-search");
        expect_text(&mut menu, "menu-result", "Search opened");
    }
}

#[valtron_test]
async fn panel_native_menu_demonstrates_its_outcome() {
    for server in [false, true] {
        let mut native = open_panel(server, "NativeMenu").await;
        activate(&mut native, "native-menu-open");
        activate(&mut native, "native-menu-more");
        click(&mut native, "native-menu-locked");
        expect_text(&mut native, "native-menu-result", "No command yet");
        activate(&mut native, "native-menu-report");
        expect_text(&mut native, "native-menu-result", "Report exported");
    }
}

#[valtron_test]
async fn panel_kbd_demonstrates_its_outcome() {
    for server in [false, true] {
        let mut kbd = open_panel(server, "Kbd").await;
        assert!(kbd.named_text("kbd-plus").unwrap().ends_with('+'));
        assert!(kbd.named_text("kbd-minus").unwrap().ends_with('-'));
        let escape = kbd.named_text("kbd-escape").unwrap();
        assert!(
            escape.eq_ignore_ascii_case("escape")
                || escape.eq_ignore_ascii_case("esc")
                || escape == "⎋",
            "{escape}"
        );
    }
}

#[valtron_test]
async fn panel_calendar_demonstrates_its_outcome() {
    for server in [false, true] {
        let mut calendar = open_panel(server, "Calendar").await;
        reveal_calendar_example(&mut calendar, "calendar-travel-heading");
        activate(&mut calendar, "calendar-days-2028-03-01");
        click(&mut calendar, "calendar-days-2028-03-02");
        assert_eq!(
            calendar.selected_flag("calendar-days-2028-03-01"),
            Some(true)
        );
    }
}

#[valtron_test]
async fn panel_date_picker_demonstrates_its_outcome() {
    for server in [false, true] {
        let mut date = open_panel(server, "DatePicker").await;
        activate(&mut date, "date-picker-range-open");
        activate(&mut date, "date-picker-range-calendar-2028-02-29");
        assert!(!date.focus_named("date-picker-range-confirm"));
        activate(&mut date, "date-picker-range-calendar-2028-03-03");
        activate(&mut date, "date-picker-range-confirm");
        expect_text(&mut date, "date-picker-result", "2028-02-29 – 2028-03-03");
    }
}

#[valtron_test]
async fn panel_color_picker_demonstrates_its_outcome() {
    for server in [false, true] {
        let mut color = open_panel(server, "ColorPicker").await;
        let red = color.named_bounds("color-picker-accent-red").unwrap();
        color.pointer_hover(red.center());
        assert_eq!(
            color.named_value("color-picker-accent-value").as_deref(),
            Some("#2457c5")
        );
        click(&mut color, "color-picker-accent-red");
        assert_eq!(
            color.named_value("color-picker-accent-value").as_deref(),
            Some("#a32439")
        );
    }
}

#[valtron_test]
async fn panel_form_demonstrates_its_outcome() {
    for server in [false, true] {
        let mut form = open_panel(server, "Form").await;
        type_into(&mut form, "form-email", "ada");
        activate(&mut form, "form-labels");
        assert_eq!(form.named_value("form-email").as_deref(), Some("ada"));
        assert_eq!(
            form.named_value("form-bio").as_deref(),
            Some("Platform engineer")
        );
        assert_eq!(
            form.named_value("form-birthday").as_deref(),
            Some("1995-05-10")
        );
    }
}

#[valtron_test]
async fn panel_input_demonstrates_its_outcome() {
    for server in [false, true] {
        let mut input = open_panel(server, "Input").await;
        type_into(&mut input, "input-phone", "4155550198");
        expect_text(&mut input, "input-phone-raw", "4155550198");
        expect_text(&mut input, "input-phone-formatted", "(415)-555-0198");
    }
}

#[valtron_test]
async fn panel_number_input_demonstrates_its_outcome() {
    for server in [false, true] {
        let mut number = open_panel(server, "NumberInput").await;
        activate(&mut number, "number-input-quantity-increase");
        activate(&mut number, "number-input-quantity-increase");
        click(&mut number, "number-input-quantity-increase");
        assert_eq!(
            number.named_value("number-input-quantity").as_deref(),
            Some("10")
        );
    }
}

#[valtron_test]
async fn panel_otp_input_demonstrates_its_outcome() {
    for server in [false, true] {
        let mut otp = open_panel(server, "OtpInput").await;
        type_into(&mut otp, "otp-input-code", "123456");
        expect_text(&mut otp, "otp-input-entered", "6");
        click(&mut otp, "otp-input-locked");
        otp.press_key("7");
        expect_text(&mut otp, "otp-input-entered", "6");
    }
}

#[valtron_test]
async fn panel_questionnaire_demonstrates_its_outcome() {
    for server in [false, true] {
        let mut question = open_panel(server, "Questionnaire").await;
        activate(&mut question, "questionnaire-error");
        expect_text(
            &mut question,
            "questionnaire-profile-reason-error",
            "Enter more detail",
        );
        assert!(question.focus_named("questionnaire-profile-reason"));
        question.press_key("x");
        question.press_key("enter");
        activate(&mut question, "questionnaire-profile-submit");
        let result = question.named_text("questionnaire-result").unwrap();
        assert!(result.contains("email") && result.contains('x'));
    }
}

#[valtron_test]
async fn panel_rating_demonstrates_its_outcome() {
    for server in [false, true] {
        let mut rating = open_panel(server, "Rating").await;
        activate(&mut rating, "rating-stars-4");
        click(&mut rating, "rating-locked-5");
        assert_eq!(rating.checked_flag("rating-stars-4"), Some(true));
        assert_eq!(rating.checked_flag("rating-locked-3"), Some(true));
    }
}

#[valtron_test]
async fn panel_speech_demonstrates_its_outcome() {
    for server in [false, true] {
        let mut speech = open_panel(server, "Speech").await;
        activate(&mut speech, "speech-sample-start");
        activate(&mut speech, "speech-sample-cancel");
        assert!(speech.named_bounds("speech-sample-transcript").is_none());
    }
}

#[valtron_test]
async fn panel_stepper_demonstrates_its_outcome() {
    for server in [false, true] {
        let mut step = open_panel(server, "Stepper").await;
        activate(&mut step, "stepper-second");
        activate(&mut step, "stepper-axis");
        assert_eq!(step.checked_flag("stepper-second"), Some(true));
    }
}

#[valtron_test]
async fn panel_textarea_demonstrates_its_outcome() {
    for server in [false, true] {
        let mut textarea = open_panel(server, "Textarea").await;
        type_into(&mut textarea, "textarea-notes", "a");
        type_into(&mut textarea, "textarea-chat", "b");
        expect_text(&mut textarea, "textarea-chat-count", "1");
        activate(&mut textarea, "panel-back");
        activate(&mut textarea, "Textarea");
        assert_eq!(
            textarea.named_value("textarea-notes").as_deref(),
            Some("a\n")
        );
    }
}

#[valtron_test]
async fn panel_time_field_demonstrates_its_outcome() {
    for server in [false, true] {
        let mut time = open_panel(server, "TimeField").await;
        assert!(time.focus_named("time-field-appointment-second"));
        time.press_key("up");
        time.redraw();
        expect_text(&mut time, "time-field-appointment-second", "01");
        assert!(time.focus_named("time-field-reset"));
        click(&mut time, "time-field-locked-second");
        time.press_key("up");
        expect_text(&mut time, "time-field-locked-second", "00");
        expect_text(&mut time, "time-field-appointment-second", "01");
    }
}

#[valtron_test]
async fn settings_and_forms_workflows_retain_their_six_cases_and_results() {
    for server in [false, true] {
        let mut desktop = explorer(server).await;
        activate(&mut desktop, "catalog-stories");
        for (key, enabled) in [
            ("product-updates", true),
            ("locked-updates-off", false),
            ("locked-updates-on", false),
        ] {
            activate(&mut desktop, key);
            click(&mut desktop, "product-updates-switch");
            let expected = if enabled {
                "Accepted changes: 1"
            } else {
                "Accepted changes: 0"
            };
            expect_text(&mut desktop, "accepted-setting-changes", expected);
            activate(&mut desktop, "show-catalog");
        }

        for (key, invalid, message) in [
            (
                "quantity-range",
                "2001",
                "Quantity must be between 1 and 2000.",
            ),
            (
                "quantity-correction",
                "2001",
                "Quantity must be between 1 and 2000.",
            ),
            (
                "quantity-trailing-text",
                "15x",
                "Quantity must contain a whole number.",
            ),
        ] {
            activate(&mut desktop, key);
            let customer = desktop.named_value("customer-name");
            let initial = desktop.named_value("order-quantity").unwrap_or_default();
            assert!(desktop.focus_named("order-quantity"));
            for _ in initial.chars() {
                desktop.press_key("backspace");
            }
            type_into(&mut desktop, "order-quantity", invalid);
            expect_text(&mut desktop, "quantity-feedback", message);
            assert_eq!(desktop.named_value("customer-name"), customer);
            for _ in invalid.chars() {
                desktop.press_key("backspace");
            }
            type_into(&mut desktop, "order-quantity", "1250");
            expect_text(&mut desktop, "order-receipt", "Order quantity: 1250");
            expect_text(&mut desktop, "accepted-order-count", "Accepted orders: 1");
            activate(&mut desktop, "show-catalog");
        }
    }
}

#[valtron_test]
async fn catalog_section_tabs_use_arrows_and_manual_activation() {
    for server in [false, true] {
        let mut desktop = explorer(server).await;
        assert!(desktop.focus_named("catalog-components"));
        desktop.press_key("right");
        assert_eq!(desktop.focused_name().as_deref(), Some("catalog-stories"));
        expect_text(&mut desktop, "catalog-section-title", "Components");
        desktop.press_key("enter");
        desktop.redraw();
        expect_text(&mut desktop, "catalog-section-title", "Stories");

        assert!(desktop.focus_named("catalog-stories"));
        desktop.press_key("left");
        assert_eq!(
            desktop.focused_name().as_deref(),
            Some("catalog-components")
        );
        expect_text(&mut desktop, "catalog-section-title", "Stories");
        desktop.press_key("enter");
        desktop.redraw();
        expect_text(&mut desktop, "catalog-section-title", "Components");
    }
}

#[valtron_test]
async fn checkbox_related_story_preserves_mixed_state_and_returns_to_its_card() {
    for server in [false, true] {
        let mut desktop = explorer(server).await;
        activate(&mut desktop, "catalog-components");
        type_into(&mut desktop, "component-search", "check");
        click(&mut desktop, "Checkbox");
        click(&mut desktop, "checkbox-notes");
        activate(&mut desktop, "related-product-updates");
        click(&mut desktop, "product-updates-switch");
        expect_text(
            &mut desktop,
            "accepted-setting-changes",
            "Accepted changes: 1",
        );
        activate(&mut desktop, "show-catalog");
        expect_text(&mut desktop, "checkbox-selected-count", "Selected 1 of 2");
        assert_eq!(desktop.checked_flag("checkbox-notes"), Some(true));
        assert_eq!(desktop.checked_flag("checkbox-photos"), Some(false));
        let tree: serde_json::Value =
            serde_json::from_str(&desktop.current_accessibility_tree().unwrap()).unwrap();
        let mixed = tree["nodes"]
            .as_object()
            .unwrap()
            .values()
            .map(|node| &node["aria"])
            .find(|aria| aria["label"] == "All files" && aria["role"] == "CheckBox")
            .expect("Find the accessible checkbox");
        if cfg!(target_os = "macos") {
            assert_eq!(mixed["numeric_value"], 2.0);
        } else {
            assert_eq!(mixed["toggled"], "Mixed");
        }
        activate(&mut desktop, "panel-back");
        assert_eq!(
            desktop.named_value("component-search").as_deref(),
            Some("check")
        );
        assert_eq!(desktop.focused_name().as_deref(), Some("Checkbox"));
    }
}

#[valtron_test]
async fn settings_and_forms_details_use_readable_fields_in_both_modes() {
    for server in [false, true] {
        let mut desktop = open_panel(server, "Form").await;
        desktop.resize(foundation_ui_native::desktop::size(px(1320.), px(1000.)));
        let email = desktop.named_bounds("form-email").unwrap();
        assert!(
            (px(280.)..=px(400.)).contains(&email.size.width),
            "Form email width: {email:?}"
        );
        assert!(email.size.height >= px(44.), "Form email height: {email:?}");
        activate(&mut desktop, "panel-back");
        activate(&mut desktop, "catalog-stories");
        activate(&mut desktop, "quantity-range");
        for name in ["customer-name", "order-quantity"] {
            let bounds = desktop.named_bounds(name).unwrap();
            assert!(
                (px(280.)..=px(400.)).contains(&bounds.size.width),
                "{name}: {bounds:?}"
            );
            assert!(bounds.size.height >= px(44.), "{name}: {bounds:?}");
        }
        desktop.resize(foundation_ui_native::desktop::size(px(390.), px(740.)));
        let name = desktop.named_bounds("customer-name").unwrap();
        assert!(
            name.size.width >= px(250.) && name.right() <= px(390.),
            "{name:?}"
        );
    }
}

fn reveal_calendar_example(desktop: &mut HeadlessDesktop, heading: &str) {
    use gpui::{point, ScrollDelta, ScrollEvent};

    let viewport = desktop
        .named_bounds("panel-detail-scroll")
        .expect("Measure example viewport");
    let heading = desktop
        .named_bounds(heading)
        .expect("Measure example heading");
    let distance = (viewport.top() + px(8.) - heading.top()).min(px(0.));
    desktop.scroll_event(ScrollEvent {
        position: point(viewport.left() + px(8.), viewport.top() + px(8.)),
        delta: ScrollDelta::Pixels(point(px(0.), distance)),
        ..Default::default()
    });
}

// WHY: A travel choice stays visible when the reader returns to its card.
// WHAT: Select in the preview, change the date in detail, and inspect the returned card.
#[valtron_test]
async fn calendar_travel_preview_retains_the_latest_detail_date() {
    for server in [false, true] {
        let mut desktop = explorer(server).await;
        activate(&mut desktop, "catalog-components");
        type_into(&mut desktop, "component-search", "calendar");
        let preview_date = "gallery-calendar-days-2028-03-03";
        activate(&mut desktop, preview_date);
        assert_eq!(desktop.selected_flag(preview_date), Some(true));

        activate(&mut desktop, "Calendar");
        assert_eq!(
            desktop.selected_flag("calendar-days-2028-03-03"),
            Some(true)
        );
        reveal_calendar_example(&mut desktop, "calendar-travel-heading");
        let detail_date = "calendar-days-2028-03-05";
        activate(&mut desktop, detail_date);
        assert_eq!(desktop.selected_flag(detail_date), Some(true));
        assert_eq!(
            desktop.selected_flag("calendar-single-2028-02-01"),
            Some(false)
        );
        activate(&mut desktop, "panel-back");
        assert_eq!(desktop.focused_name().as_deref(), Some("Calendar"));
        assert_eq!(
            desktop.named_value("component-search").as_deref(),
            Some("calendar")
        );
        assert_eq!(
            desktop.selected_flag("gallery-calendar-days-2028-03-05"),
            Some(true),
            "The compact preview represents the selected travel date, server={server}"
        );
    }
}

// WHY: Browsing to another month keeps the date the reader selected.
// WHAT: Use the named keyboard month actions and revisit the original selected date.
#[valtron_test]
async fn calendar_month_navigation_keeps_the_selected_date() {
    for server in [false, true] {
        let mut desktop = open_panel(server, "Calendar").await;
        let selected = "calendar-single-2028-02-29";
        activate(&mut desktop, selected);
        assert_eq!(desktop.selected_flag(selected), Some(true));

        activate(&mut desktop, "calendar-single-previous");
        assert!(desktop.named_bounds("calendar-single-2028-01-31").is_some());
        assert!(desktop.named_bounds(selected).is_none());

        activate(&mut desktop, "calendar-single-next");
        assert!(desktop.named_bounds("calendar-single-2028-01-31").is_none());
        assert_eq!(desktop.selected_flag(selected), Some(true));
        assert_eq!(
            desktop.named_text("calendar-single-month").as_deref(),
            Some("February")
        );
    }
}

// WHY: Month and year selection change the visible period, not the chosen date.
// WHAT: Enter both pickers, page years, and return to the original leap day.
#[valtron_test]
async fn calendar_month_navigation_pickers_keep_selection() {
    for server in [false, true] {
        let mut desktop = open_panel(server, "Calendar").await;
        let chosen = "calendar-single-2028-02-29";
        activate(&mut desktop, chosen);
        assert_eq!(desktop.selected_flag(chosen), Some(true));

        activate(&mut desktop, "calendar-single-month");
        assert!(desktop
            .named_bounds("calendar-single-pick-month-1")
            .is_some());
        assert!(desktop
            .named_bounds("calendar-single-pick-month-12")
            .is_some());
        assert!(desktop.named_bounds(chosen).is_none());
        assert!(!desktop.enter_named("calendar-single-next"));
        activate(&mut desktop, "calendar-single-pick-month-1");
        assert_eq!(
            desktop.focused_name().as_deref(),
            Some("calendar-single-month")
        );
        assert!(desktop.named_bounds("calendar-single-2028-01-31").is_some());

        activate(&mut desktop, "calendar-single-year");
        assert!(desktop
            .named_bounds("calendar-single-pick-year-2028")
            .is_some());
        activate(&mut desktop, "calendar-single-next");
        assert!(desktop
            .named_bounds("calendar-single-pick-year-2040")
            .is_some());
        assert!(desktop
            .named_bounds("calendar-single-pick-year-2028")
            .is_none());
        activate(&mut desktop, "calendar-single-previous");
        activate(&mut desktop, "calendar-single-pick-year-2029");
        assert_eq!(
            desktop.focused_name().as_deref(),
            Some("calendar-single-year")
        );
        assert!(desktop.named_bounds("calendar-single-2029-01-31").is_some());

        activate(&mut desktop, "calendar-single-month");
        activate(&mut desktop, "calendar-single-pick-month-2");
        assert!(desktop.named_bounds("calendar-single-2029-02-28").is_some());
        assert!(desktop.named_bounds("calendar-single-2029-02-29").is_none());
        activate(&mut desktop, "calendar-single-year");
        activate(&mut desktop, "calendar-single-pick-year-2028");
        assert_eq!(desktop.selected_flag(chosen), Some(true));
    }
}

// WHY: Each reference Calendar keeps its own period and unavailable weekday rules.
// WHAT: Move the common three-month window, then check a blocked date in a different month.
#[valtron_test]
async fn calendar_month_navigation_keeps_reference_examples_independent() {
    for server in [false, true] {
        let mut desktop = open_panel(server, "Calendar").await;
        reveal_calendar_example(&mut desktop, "calendar-multiple-heading");
        activate(&mut desktop, "calendar-multiple-next");
        assert!(desktop.named_bounds("calendar-multiple-february").is_none());
        for month in ["march", "april", "may"] {
            assert!(desktop
                .named_bounds(&format!("calendar-multiple-{month}"))
                .is_some());
        }

        reveal_calendar_example(&mut desktop, "calendar-disabled-heading");
        activate(&mut desktop, "calendar-disabled-next");
        assert!(desktop
            .named_bounds("calendar-disabled-2028-03-01")
            .is_some());
        assert!(!desktop.focus_named("calendar-disabled-2028-03-01"));
        click(&mut desktop, "calendar-disabled-2028-03-02");
        assert_eq!(
            desktop.selected_flag("calendar-disabled-2028-03-02"),
            Some(true)
        );
        assert!(desktop.named_bounds("calendar-single-2028-02-29").is_some());
        assert!(desktop.named_bounds("calendar-days-2028-03-31").is_some());

        activate(&mut desktop, "calendar-reset-disabled");
        assert!(desktop
            .named_bounds("calendar-disabled-2028-03-01")
            .is_none());
        assert!(desktop
            .named_bounds("calendar-disabled-2028-02-29")
            .is_some());
        assert!(desktop.named_bounds("calendar-multiple-may").is_some());
    }
}

#[valtron_test]
async fn calendar_shows_four_ordered_examples_inline() {
    use gpui::size;

    // WHY: A reader must compare the examples without changing the current view.
    // WHAT: Measure all headings and the centered first month on the same page.
    for server in [false, true] {
        let mut desktop = open_panel(server, "Calendar").await;
        for (width, height) in [(1320., 1000.), (640., 760.)] {
            desktop.resize(size(px(width), px(height)));
            let headings = [
                "calendar-single-heading",
                "calendar-multiple-heading",
                "calendar-disabled-heading",
                "calendar-travel-heading",
            ];
            let bounds = headings.map(|name| {
                desktop
                    .named_bounds(name)
                    .unwrap_or_else(|| panic!("Measure {name}"))
            });
            assert!(bounds.windows(2).all(|rows| rows[0].top() < rows[1].top()));
            assert!(desktop.named_bounds("calendar-example-single").is_none());
            let frame = desktop.named_bounds("calendar-single-frame").unwrap();
            let month = desktop.named_bounds("calendar-single-february").unwrap();
            assert!((month.size.width - px(248.)).abs() <= px(2.));
            assert!((month.center().x - frame.center().x).abs() <= px(2.));
            let day = desktop.named_bounds("calendar-single-2028-02-01").unwrap();
            let next = desktop.named_bounds("calendar-single-2028-02-02").unwrap();
            assert!((next.left() - day.left() - px(32.)).abs() <= px(2.));
            let viewport = desktop.named_bounds("calendar-multiple-viewport").unwrap();
            let april = desktop.named_bounds("calendar-multiple-april").unwrap();
            if width > 1000. {
                assert!(
                    april.right() <= viewport.right(),
                    "{april:?} in {viewport:?}"
                );
            } else {
                assert!(
                    april.right() > viewport.right(),
                    "{april:?} in {viewport:?}"
                );
            }
        }
    }
}

#[valtron_test]
async fn calendar_single_month_selects_dates_with_keyboard_and_pointer() {
    for server in [false, true] {
        let mut desktop = explorer(server).await;
        activate(&mut desktop, "catalog-components");
        type_into(&mut desktop, "component-search", "calendar");
        activate(&mut desktop, "Calendar");
        let first = "calendar-single-2028-02-01";
        let next = "calendar-single-2028-02-02";
        let third = "calendar-single-2028-02-03";
        assert!(desktop.named_bounds("calendar-single-february").is_some());
        assert!(desktop.named_bounds("calendar-single-march").is_none());
        assert!(desktop.focus_named(first));
        desktop.press_key("right");
        assert_eq!(desktop.focused_name().as_deref(), Some(next));
        desktop.press_key("enter");
        desktop.redraw();
        assert_eq!(desktop.selected_flag(next), Some(true));
        assert_eq!(desktop.focused_name().as_deref(), Some(next));
        click(&mut desktop, third);
        assert_eq!(desktop.selected_flag(third), Some(true));
        assert_eq!(desktop.selected_flag(next), Some(false));
        activate(&mut desktop, "calendar-reset-single");
        assert_eq!(desktop.selected_flag(third), Some(false));
        activate(&mut desktop, "panel-back");
        assert_eq!(
            desktop.named_value("component-search").as_deref(),
            Some("calendar")
        );
        assert_eq!(desktop.focused_name().as_deref(), Some("Calendar"));
    }
}

#[valtron_test]
async fn calendar_multiple_months_scrolls_horizontally_and_keeps_one_date() {
    use gpui::{point, size, ScrollDelta, ScrollEvent};

    // WHY: A narrow view must expose the third month without shrinking the dates.
    // WHAT: Send a horizontal scroll, then select a date in the revealed month.
    for server in [false, true] {
        let mut desktop = open_panel(server, "Calendar").await;
        let single = "calendar-single-2028-02-01";
        click(&mut desktop, single);
        assert_eq!(desktop.selected_flag(single), Some(true));
        desktop.resize(size(px(640.), px(760.)));
        reveal_calendar_example(&mut desktop, "calendar-multiple-heading");
        let first = "calendar-multiple-2028-02-01";
        let april = "calendar-multiple-2028-04-06";
        let february = desktop.named_bounds("calendar-multiple-february").unwrap();
        let march = desktop.named_bounds("calendar-multiple-march").unwrap();
        assert_eq!(february.top(), march.top());
        assert!(february.left() < march.left());
        click(&mut desktop, first);
        assert_eq!(desktop.selected_flag(first), Some(true));
        let first_bounds = desktop.named_bounds(first).unwrap();
        desktop.scroll_event(ScrollEvent {
            position: first_bounds.center(),
            delta: ScrollDelta::Pixels(point(px(0.), px(-32.))),
            ..Default::default()
        });
        let first_below = desktop.named_bounds(first).unwrap();
        assert_eq!(
            first_below.left(),
            first_bounds.left(),
            "Keep horizontal offset"
        );
        assert!(
            first_below.top() < first_bounds.top(),
            "Scroll the page vertically"
        );

        let april_before = desktop.named_bounds(april).unwrap();
        desktop.scroll_event(ScrollEvent {
            position: first_below.center(),
            delta: ScrollDelta::Pixels(point(px(-900.), px(0.))),
            ..Default::default()
        });
        let april_after = desktop.named_bounds(april).unwrap();
        let horizontal = desktop.named_bounds("calendar-multiple-viewport").unwrap();
        let vertical = desktop.named_bounds("panel-detail-scroll").unwrap();
        assert!(april_after.left() < april_before.left());
        assert_eq!(
            april_after.top(),
            april_before.top(),
            "Keep the page position"
        );
        assert!(
            horizontal.contains(&april_after.center()),
            "{april_after:?} inside {horizontal:?}"
        );
        assert!(
            vertical.contains(&april_after.center()),
            "{april_after:?} inside {vertical:?}"
        );
        assert!(april_after.right() <= px(640.));
        desktop.pointer_hover(april_after.center());
        click(&mut desktop, april);
        assert_eq!(
            desktop.selected_flag(april),
            Some(true),
            "server={server}, bounds={april_after:?}, focused={:?}, error={:?}",
            desktop.focused_name(),
            desktop.surface_error()
        );
        assert_eq!(desktop.selected_flag(first), Some(false));
        assert!(desktop.named_bounds(april).unwrap().right() <= px(640.));

        assert_eq!(desktop.selected_flag(single), Some(true));
        activate(&mut desktop, "calendar-reset-multiple");
        assert_eq!(desktop.selected_flag(single), Some(true));
        assert_eq!(desktop.selected_flag(april), Some(false));
    }
}

#[valtron_test]
async fn calendar_disabled_matcher_blocks_recurring_weekdays() {
    // WHY: A weekday rule must apply in every week and to each input path.
    // WHAT: Reject pointer focus on blocked dates and skip them with the keyboard.
    for server in [false, true] {
        let mut desktop = open_panel(server, "Calendar").await;
        reveal_calendar_example(&mut desktop, "calendar-disabled-heading");
        let first = "calendar-disabled-2028-02-01";
        let next = "calendar-disabled-2028-02-03";
        click(&mut desktop, first);
        assert_eq!(desktop.selected_flag(first), Some(true));
        let tree: serde_json::Value =
            serde_json::from_str(&desktop.current_accessibility_tree().unwrap()).unwrap();
        let nodes = tree["nodes"].as_object().unwrap();
        let aria_for = |day| {
            let label = format!("Disabled dates: February 2028, day {day}");
            nodes
                .values()
                .map(|node| &node["aria"])
                .find(|aria| aria["role"] == "Button" && aria["label"] == label)
                .unwrap_or_else(|| panic!("Find accessible calendar day {day}"))
        };
        assert_eq!(aria_for(1)["toggled"], "True");
        for day in [2, 5, 6, 9, 12, 13] {
            assert_eq!(aria_for(day)["toggled"], "False");
            let name = format!("calendar-disabled-2028-02-{day:02}");
            assert!(!desktop.focus_named(&name), "{name} must remain disabled");
            click(&mut desktop, &name);
            assert_eq!(desktop.selected_flag(&name), Some(false));
            assert_eq!(desktop.selected_flag(first), Some(true));
        }
        assert!(desktop.focus_named(first));
        desktop.press_key("right");
        assert_eq!(desktop.focused_name().as_deref(), Some(next));
        desktop.press_key("enter");
        desktop.redraw();
        assert_eq!(desktop.selected_flag(next), Some(true));
        let friday = "calendar-disabled-2028-02-04";
        let monday = "calendar-disabled-2028-02-07";
        assert!(desktop.focus_named(friday));
        desktop.press_key("right");
        assert_eq!(desktop.focused_name().as_deref(), Some(monday));
        desktop.press_key("enter");
        desktop.redraw();
        assert_eq!(desktop.selected_flag(monday), Some(true));
        assert_eq!(desktop.selected_flag(next), Some(false));

        desktop.press_key("left");
        assert_eq!(desktop.focused_name().as_deref(), Some(friday));
        desktop.press_key("enter");
        desktop.redraw();
        assert_eq!(desktop.selected_flag(friday), Some(true));
        assert_eq!(desktop.selected_flag(monday), Some(false));
        activate(&mut desktop, "calendar-reset-disabled");
        assert_eq!(desktop.selected_flag(friday), Some(false));
    }
}

#[valtron_test]
async fn calendar_detail_scrolls_to_the_last_date_in_a_narrow_window() {
    use gpui::{point, size, ScrollDelta, ScrollEvent};

    for server in [false, true] {
        let mut desktop = open_panel(server, "Calendar").await;
        desktop.resize(size(px(640.), px(760.)));
        let first = desktop.named_bounds("calendar-single-2028-02-01").unwrap();
        let viewport = desktop.named_bounds("panel-detail-scroll").unwrap();
        let title = desktop.named_bounds("panel-title").unwrap();
        let last = "calendar-days-2028-03-31";
        desktop.scroll_event(ScrollEvent {
            position: first.center(),
            delta: ScrollDelta::Pixels(point(px(0.), px(-2000.))),
            ..Default::default()
        });
        let last_bounds = desktop.named_bounds(last).unwrap();
        assert!(
            last_bounds.bottom() <= viewport.bottom() && last_bounds.top() >= viewport.top(),
            "Last date: {last_bounds:?}"
        );
        assert_eq!(desktop.named_bounds("panel-title"), Some(title));
        click(&mut desktop, last);
        assert_eq!(desktop.selected_flag(last), Some(true));

        activate(&mut desktop, "calendar-reset");
        assert_eq!(desktop.selected_flag(last), Some(false));
        let last_bounds = desktop.named_bounds(last).unwrap();
        desktop.scroll_event(ScrollEvent {
            position: last_bounds.center(),
            delta: ScrollDelta::Pixels(point(px(0.), px(2000.))),
            ..Default::default()
        });
        click(&mut desktop, "panel-back");
        assert_eq!(desktop.focused_name().as_deref(), Some("Calendar"));
    }
}

#[valtron_test]
async fn calendar_detail_aligns_weekday_columns_in_two_months() {
    for server in [false, true] {
        let mut desktop = open_panel(server, "Calendar").await;
        reveal_calendar_example(&mut desktop, "calendar-travel-heading");
        let first = desktop.named_bounds("calendar-days-2028-02-01").unwrap();
        let next = desktop.named_bounds("calendar-days-2028-02-02").unwrap();
        let following_week = desktop.named_bounds("calendar-days-2028-02-08").unwrap();
        assert_eq!(first.top(), next.top());
        assert!(first.left() < next.left());
        assert_eq!(first.left(), following_week.left());
        assert!(first.top() < following_week.top());
        assert!(desktop.focus_named("calendar-days-2028-02-29"));
        desktop.press_key("right");
        assert_eq!(
            desktop.focused_name().as_deref(),
            Some("calendar-days-2028-03-01")
        );
        desktop.press_key("enter");
        desktop.redraw();
        assert_eq!(
            desktop.selected_flag("calendar-days-2028-03-01"),
            Some(true)
        );
        assert!(!desktop.focus_named("calendar-days-2028-03-02"));
    }
}

#[valtron_test]
async fn catalog_categories_remain_independent_between_sections() {
    for server in [false, true] {
        let mut desktop = explorer(server).await;
        activate(&mut desktop, "gallery-category");
        activate(&mut desktop, "category-settings");
        activate(&mut desktop, "catalog-stories");
        activate(&mut desktop, "story-category");
        activate(&mut desktop, "story-category-forms");
        assert!(desktop.named_bounds("quantity-range").is_some());
        assert!(desktop.named_bounds("product-updates").is_none());
        activate(&mut desktop, "catalog-components");
        expect_text(&mut desktop, "gallery-category", "Settings");
        activate(&mut desktop, "catalog-stories");
        expect_text(&mut desktop, "story-category", "Forms");
    }
}
