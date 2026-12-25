//! Check public desktop fields with both valid and rejected application input.

use std::num::NonZeroUsize;

use foundation_core::valtron::valtron_test;
use foundation_ui::components::fields::{
    Calendar, CalendarDate, ColorPicker, DatePicker, DateRange, HourCycle, OtpInput, Question,
    Questionnaire, RgbColor, Time, TimeField, TimeSegment,
};
use foundation_ui_runtime::html;
use foundation_ui_wire::NodeKind;

use super::{content::mount, dialog::find};

const ACTION: &str = "host:desktop_content_reset";

fn date(year: u16, month: u8, day: u8) -> CalendarDate {
    CalendarDate::new(year, month, day).expect("Valid test date")
}

// WHY: Disabled days must preserve the current selection across a month boundary.
// WHAT: Reject invalid dates, select the next month's day and decode its stable value.
#[valtron_test]
async fn calendar_keeps_selection_when_a_disabled_day_is_requested() {
    assert!(CalendarDate::new(2025, 2, 29).is_none());
    assert!(CalendarDate::new(2100, 2, 29).is_none());
    assert_eq!(date(2000, 2, 29).to_string(), "2000-02-29");
    let february = date(2028, 2, 29);
    let march = date(2028, 3, 1);
    let disabled = date(2028, 3, 2);
    let mut calendar = Calendar::new("period", "Travel dates", ACTION)
        .with_bounds(DateRange::new(february, disabled))
        .with_disabled([disabled]);
    assert!(calendar.select(february));
    assert!(calendar.select(march));
    assert!(!calendar.select(disabled));
    assert!(!calendar.select(date(2028, 3, 3)));
    assert_eq!(calendar.selected(), Some(march));
    let control = calendar.render([
        (february, "February 29"),
        (march, "March 1"),
        (disabled, "March 2"),
    ]);
    let (_, view, _) = mount(html! { <Stack>{control}</Stack> }).await;
    let chosen = find(view.root(), "period-2028-03-01").unwrap();
    assert_eq!(chosen.tab_selected(), Some(true));
    assert_eq!(chosen.value(), Some("2028-03-01"));
    let disabled = find(view.root(), "period-2028-03-02").unwrap();
    assert!(!disabled.is_enabled());
    assert!(disabled.tap_action().is_none());
}

// WHY: A range must not commit its first endpoint or overwrite an earlier confirmed range.
// WHAT: Reject invalid text, accept two bounded endpoints, and keep the range after cancel.
#[valtron_test]
async fn date_picker_commits_only_a_complete_valid_range() {
    let start = date(2028, 2, 29);
    let end = date(2028, 3, 2);
    let mut picker = DatePicker::range("delivery", "Delivery range", ACTION)
        .with_bounds(DateRange::new(start, end));
    assert!(picker.open());
    assert!(!picker.open());
    assert!(!picker.edit_date("2028-02-30"));
    assert_eq!(picker.draft(), "2028-02-30");
    assert!(!picker.confirm());
    assert!(picker.select(start));
    assert!(!picker.confirm());
    assert!(!picker.edit_date("2028-02-30"));
    assert!(!picker.confirm());
    assert!(!picker.select(date(2028, 3, 3)));
    assert!(picker.select(end));
    assert!(picker.confirm());
    assert_eq!(picker.committed(), Some(DateRange::new(start, end)));
    assert!(picker.open());
    assert!(picker.select(end));
    assert!(picker.cancel());
    assert!(!picker.cancel());
    assert_eq!(picker.committed(), Some(DateRange::new(start, end)));

    let control = picker.render();
    let (_, view, _) = mount(html! { <Stack>{control}</Stack> }).await;
    let picker = find(view.root(), "delivery").unwrap();
    assert_eq!(picker.label(), Some("Delivery range"));
    assert_eq!(picker.value(), Some("2028/02/29 - 2028/03/02"));
    assert_eq!(picker.kind(), NodeKind::TEXT_INPUT);
}

// WHY: Segment changes must keep committed time independent from its display format.
// WHAT: Wrap minutes, reject invalid input and block disabled segments.
#[valtron_test]
async fn time_field_wraps_one_segment_and_keeps_time_across_hour_cycles() {
    let mut time = TimeField::new(
        "appointment",
        "Appointment time",
        Time::new(22, 59, 10).unwrap(),
        ACTION,
    );
    assert!(time.step(TimeSegment::Minute, 1));
    assert_eq!(time.value(), Time::new(22, 0, 10).unwrap());
    assert!(!time.edit("22:60:10"));
    assert_eq!(time.value(), Time::new(22, 0, 10).unwrap());
    time.set_hour_cycle(HourCycle::Twelve);
    time.set_seconds(true);
    assert_eq!(time.display(), "10:00:10 PM");
    assert!(time.edit("10:05:20 PM"));
    assert_eq!(time.value(), Time::new(22, 5, 20).unwrap());
    time.set_enabled(false);
    assert!(!time.step(TimeSegment::Second, 1));
    assert!(!time.edit("11:05:20 PM"));
    let control = time.render();
    let (_, view, _) = mount(html! { <Stack>{control}</Stack> }).await;
    let field = find(view.root(), "appointment").unwrap();
    assert_eq!(field.value(), Some("10:05:20 PM"));
    assert!(field.submit_action().is_none());
}

// WHY: Preview and invalid edits must not overwrite the last accepted color.
// WHAT: Reject invalid hexadecimal text and send a distinct named swatch value.
#[valtron_test]
async fn color_picker_preserves_the_commit_until_a_swatch_is_accepted() {
    let blue = RgbColor::parse("#2457c5").unwrap();
    let red = RgbColor::parse("#a32439").unwrap();
    let mut picker = ColorPicker::new("accent", "Accent color", blue, ACTION);
    picker.preview(red);
    assert_eq!(picker.displayed(), red);
    assert_eq!(picker.committed(), blue);
    assert!(!picker.edit("#bad-hex"));
    assert_eq!(picker.draft(), "#bad-hex");
    assert_eq!(picker.committed(), blue);
    picker.clear_preview();
    assert_eq!(picker.displayed(), blue);
    assert!(picker.choose(red));
    assert!(!picker.choose(red));
    assert_eq!(picker.committed(), red);

    let control = picker.render([("blue", "Blue", blue), ("red", "Red", red)]);
    let (_, view, _) = mount(html! { <Stack>{control}</Stack> }).await;
    let red = find(view.root(), "accent-red").unwrap();
    assert_eq!(red.label(), Some("Red"));
    assert_eq!(red.tab_selected(), Some(true));
    assert_eq!(red.tap_action().unwrap().1.value, "#a32439");
}

// WHY: A complete code must be issued once and must not appear in a desktop frame.
// WHAT: Normalize fullwidth digits across groups, mask the value and reject disabled input.
#[valtron_test]
async fn otp_input_completes_once_and_keeps_the_code_private() {
    let mut otp = OtpInput::new(
        "code",
        "Sign-in code",
        NonZeroUsize::new(6).unwrap(),
        ACTION,
    );
    assert_eq!(otp.input("00９"), None);
    assert_eq!(otp.input("4x"), None);
    assert_eq!(otp.entered(), 3);
    assert_eq!(otp.input("412"), Some("009412".to_owned()));
    assert_eq!(otp.input("1"), None);
    let rendered = otp.render();
    let (_, view, _) = mount(html! { <Stack>{rendered}</Stack> }).await;
    let field = find(view.root(), "code").unwrap();
    assert_eq!(field.label(), Some("Sign-in code"));
    assert_eq!(field.value(), Some("••••••"));
    assert_eq!(field.kind(), NodeKind::TEXT_INPUT);
    assert!(field.is_masked_input());
    assert_eq!(field.display_value(Some("009412")), "••••••");
    assert_eq!(field.display_value(Some("123")), "•••");
    otp.set_enabled(false);
    assert!(!otp.backspace());
    assert_eq!(otp.input("123456"), None);
    let rendered = otp.render();
    let (_, disabled, _) = mount(html! { <Stack>{rendered}</Stack> }).await;
    assert!(!find(disabled.root(), "code").unwrap().is_enabled());
}

// WHY: Fixing one answer must preserve every other answer previously entered.
// WHAT: Show a named external error, correct only that field and verify both submitted values.
#[valtron_test]
async fn questionnaire_keeps_other_answers_during_external_error_correction() {
    let mut form = Questionnaire::new(
        "profile",
        "Profile",
        [
            Question::required("contact", "Contact choice")
                .with_choice("email", "Email")
                .with_choice("phone", "Phone"),
            Question::required("reason", "Reason"),
        ],
        ACTION,
    );
    assert_eq!(form.validate().unwrap_err().as_str(), "contact");
    assert!(!form.answer("contact", "unknown"));
    assert!(form.answer("contact", "email"));
    assert!(form.answer("reason", "Budget"));
    assert!(form.external_error("reason", "Enter more detail"));
    assert_eq!(form.validate().unwrap_err().as_str(), "reason");
    let rendered = form.render();
    let (_, view, _) = mount(html! { <Stack>{rendered}</Stack> }).await;
    assert_eq!(
        find(view.root(), "profile-reason-error").unwrap().text(),
        Some("Enter more detail")
    );
    assert_eq!(
        find(view.root(), "profile-contact-email")
            .unwrap()
            .tab_selected(),
        Some(true)
    );
    assert!(!form.answer("reason", "Budget"));
    assert!(form.answer("reason", "Budget review with team"));
    let answers = form.validate().expect("All accepted answers");
    assert_eq!(answers.get("contact").map(String::as_str), Some("email"));
    assert_eq!(
        answers.get("reason").map(String::as_str),
        Some("Budget review with team")
    );
    let rendered = form.render();
    let (_, corrected, _) = mount(html! { <Stack>{rendered}</Stack> }).await;
    assert!(find(corrected.root(), "profile-reason-error").is_none());
}

// WHY: A verification field must keep partial codes local and submit each completed entry once.
// WHAT: Exercise the desktop entry policy and dispatch its bound action only at completion.
#[valtron_test]
async fn desktop_otp_submits_the_final_digit_or_paste_without_enter() {
    let otp = OtpInput::new(
        "code",
        "Sign-in code",
        NonZeroUsize::new(6).unwrap(),
        ACTION,
    );
    let rendered = otp.render();
    let (core, view, _) = mount(html! { <Stack>{rendered}</Stack> }).await;
    let field = find(view.root(), "code").unwrap();
    let (partial, completion) = field
        .append_otp_digits("", "00９")
        .expect("Accept partial digits");
    assert_eq!(partial, "009");
    assert!(completion.is_none());
    assert!(field.append_otp_digits(&partial, "4x").is_none());
    assert!(field.append_otp_digits(&partial, "4128").is_none());
    let (complete, completion) = field
        .append_otp_digits(&partial, "412")
        .expect("Accept final paste");
    let (action, event) = completion.expect("Submit on the last digit");
    assert_eq!(event.event_name, "submit");
    assert_eq!(event.value, "009412");
    assert_eq!(field.display_value(Some(&complete)), "••••••");
    assert!(field.append_otp_digits(&complete, "1").is_none());
    assert!(core
        .trigger(action.to_owned(), event)
        .await
        .unwrap()
        .is_some());
}

// WHY: A user must not need Enter after typing the final digit.
// WHAT: Send keys through the simulated desktop platform and inspect the application event.
#[cfg(feature = "desktop-headless-tests")]
#[valtron_test]
async fn desktop_otp_submits_through_headless_key_events() {
    use super::content::{clipboard_records, COPY};
    use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

    let otp = OtpInput::new("code", "Sign-in code", NonZeroUsize::new(6).unwrap(), COPY);
    let input = otp.render();
    let (core, view, _) = mount(html! {
        <Stack>{input}<Text id="fixture-feedback">Waiting for code</Text></Stack>
    })
    .await;
    let mut desktop =
        HeadlessDesktop::open_with_core(view, Some(core.clone()), size(px(320.), px(160.)));
    assert_eq!(desktop.focused_name().as_deref(), Some("code"));
    for key in ["0", "0", "9", "4", "1", "enter"] {
        desktop.press_key(key);
    }
    assert_eq!(clipboard_records(&core), Vec::<String>::new());
    desktop.press_key("2");
    desktop.press_key("enter");
    assert_eq!(clipboard_records(&core), ["009412"]);
}
