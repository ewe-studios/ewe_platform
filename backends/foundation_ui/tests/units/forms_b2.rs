use foundation_ui::{
    components::{
        fields::{
            ChoiceOutcome, ConfirmOutcome, HourCycle, Question, QuestionChoice, QuestionRule,
            QuestionStatus, Questionnaire, QuestionnaireActionLabels, QuestionnaireRenderOptions,
            QuestionnaireSize, Time, TimeField, TimeFieldLabels, TimeFieldSize, TimeSegment,
        },
        SpeechButton, SpeechInput, SPEECH_MIC_ICON,
    },
    shared::speech::{
        ScriptedSpeechRecognizer, SpeechDictationState, SpeechLevelMeter, SpeechPhase,
        SPEECH_LEVEL_WINDOW_SAMPLES, SPEECH_SCRIPT_WORD_SAMPLES,
    },
};

fn time_labels() -> TimeFieldLabels {
    TimeFieldLabels {
        hour: "Hours".into(),
        minute: "Minutes".into(),
        second: "Seconds".into(),
    }
}

#[test]
fn questionnaire_retains_earlier_answers_across_correction_and_previous() {
    let q1 = Question::required("name", "Name");
    let q2 = Question::required("runtime", "Runtime")
        .with_choice("local", "Local")
        .with_choice("cloud", "Cloud");
    let mut form = Questionnaire::new("q", "App", [q1, q2], "host:q");
    form.set_freeform_draft("name", "Pat");
    assert_eq!(
        form.confirm_current(),
        ConfirmOutcome::Advanced(String::from("runtime"))
    );
    form.external_error("runtime", "Choose a supported runtime");
    assert_eq!(
        form.confirm_current(),
        ConfirmOutcome::Invalid(String::from("Choose a supported runtime"))
    );
    assert_eq!(form.error_for("runtime"), Some("Choose a supported runtime"));
    assert_eq!(form.error_for("name"), None);

    assert_eq!(form.fix_and_submit("runtime", "cloud"), ConfirmOutcome::Submitted);
    assert!(form.is_complete());
    assert_eq!(form.answer_for("name").freeform.as_deref(), Some("Pat"));
    assert_eq!(form.answer_for("runtime").choices, vec!["cloud"]);
    assert_eq!(form.error_for("runtime"), None);
}

#[test]
fn questionnaire_hold_cancels_when_current_question_changes_and_disabled_choice_is_ignored() {
    let q1 = Question::required("direction", "Direction")
        .with_choice_item(QuestionChoice::new("delegation", "Delegation").with_shortcut("A"))
        .with_choice_item(QuestionChoice::new("prompts", "Question prompts").with_shortcut("B"));
    let q2 = Question::required("tools", "Tools")
        .with_multiple_choices()
        .with_choice_item(QuestionChoice::new("editor", "Editor"))
        .with_choice_item(QuestionChoice::new("browser", "Browser").with_disabled(true));
    let q3 = Question::optional("tone", "Tone").with_choice("direct", "Direct");

    let mut form = Questionnaire::new("q", "Flow", [q1, q2, q3], "host:q");
    form.seed_answer("direction", [String::from("delegation")], None);

    let ChoiceOutcome::SelectedPendingHold(gen) = form.select_choice("prompts", false) else {
        panic!("Changed single choice must arm hold");
    };
    assert!(form.set_current("tools"));
    assert_eq!(form.confirm_hold(gen), None);
    assert_eq!(form.current_key(), Some("tools"));

    assert_eq!(form.select_choice("browser", false), ChoiceOutcome::Ignored);
    assert_eq!(form.select_choice("editor", false), ChoiceOutcome::Toggled);
    assert_eq!(form.answer_for("tools").choices, vec!["editor"]);

    assert!(form.set_current("tone"));
    assert_eq!(form.skip_current(), Some(ConfirmOutcome::Submitted));
    assert_eq!(form.item_status("tone"), QuestionStatus::Skipped);
}

#[test]
fn questionnaire_validation_custom_labels_and_sizes() {
    let q1 = Question::required("handle", "Handle")
        .with_freeform("At least 3")
        .with_rule(QuestionRule::MinLength {
            min: 3,
            message: "Use at least three characters.".into(),
        });
    let mut form = Questionnaire::new("q", "Val", [q1], "host:q");
    form.set_size(QuestionnaireSize::Large);
    form.set_action_labels(QuestionnaireActionLabels {
        previous: "Back".into(),
        skip: "Not now".into(),
        next: "Continue".into(),
        submit: "Finish".into(),
    });
    assert_eq!(
        form.confirm_current(),
        ConfirmOutcome::Invalid(String::from("Choose an answer to continue."))
    );
    form.set_freeform_draft("handle", "ab");
    assert_eq!(
        form.confirm_current(),
        ConfirmOutcome::Invalid(String::from("Use at least three characters."))
    );
    form.set_freeform_draft("handle", "abc");
    assert_eq!(form.confirm_current(), ConfirmOutcome::Submitted);
    let html = form.render_step(false, &QuestionnaireRenderOptions::default());
    let debug = format!("{html:?}");
    assert!(debug.contains("q-size-lg"));
}

#[test]
fn time_field_segments_period_invalid_and_disabled() {
    let mut tf = TimeField::new("tf", "Time", Time::new(9, 30, 0).unwrap(), "host:tf")
        .with_size(TimeFieldSize::Small)
        .with_invalid(true);
    tf.set_seconds(true);
    assert!(tf.step(TimeSegment::Second, 1));
    assert_eq!(tf.display(), "09:30:01");

    let mut twelve = TimeField::new("t12", "12h", Time::new(11, 30, 0).unwrap(), "host:t12");
    twelve.set_hour_cycle(HourCycle::Twelve);
    assert_eq!(twelve.display(), "11:30 AM");
    assert!(twelve.step_from_action("hour:up"));
    assert_eq!(twelve.display(), "12:30 PM");
    assert!(twelve.set_segment_from_action("period:am"));
    assert_eq!(twelve.display(), "00:30 AM".replace("00:", "12:"));

    let html = format!("{:?}", twelve.render_segmented(time_labels()));
    assert!(html.contains("t12-period"));
    assert!(html.contains("time-period-segment"));

    twelve.set_enabled(false);
    assert!(!twelve.set_segment_from_action("period:pm"));
    assert!(!twelve.step_from_action("minute:up"));

    let invalid_html = format!("{:?}", tf.render_segmented(time_labels()));
    assert!(invalid_html.contains("time-field-invalid"));
    assert!(invalid_html.contains("time-field-sm"));
}

#[test]
fn speech_dictation_cancel_stop_levels_and_rendering() {
    let mut meter = SpeechLevelMeter::new(16);
    meter.push_synthetic(SPEECH_LEVEL_WINDOW_SAMPLES / 2, 0.5);
    assert_eq!(meter.levels().len(), 0);
    meter.push_synthetic(SPEECH_LEVEL_WINDOW_SAMPLES / 2, 0.5);
    assert_eq!(meter.levels().len(), 1);

    let mut scripted = ScriptedSpeechRecognizer::default();
    assert_eq!(scripted.advance(SPEECH_SCRIPT_WORD_SAMPLES), "Speech");
    assert_eq!(
        scripted.advance(SPEECH_SCRIPT_WORD_SAMPLES * 2),
        "Speech input turns"
    );

    let mut state = SpeechDictationState::new();
    state.set_draft("Plan");
    let attempt = state.start().expect("Start active attempt");
    state.feed_scripted(SPEECH_SCRIPT_WORD_SAMPLES * 2);
    assert_eq!(state.partial_transcript(), "Speech input");
    assert_eq!(state.draft(), "Plan");

    assert!(state.cancel());
    assert_eq!(state.phase(), SpeechPhase::Idle);
    assert_eq!(state.draft(), "Plan");
    assert_eq!(state.partial_transcript(), "");
    assert_eq!(state.final_commits(), 0);
    assert!(!state.complete_final(attempt, "Late result"));

    let _ = state.start().unwrap();
    state.feed_scripted(SPEECH_SCRIPT_WORD_SAMPLES * 2);
    assert!(state.request_stop());
    assert_eq!(state.phase(), SpeechPhase::Stopping);
    assert!(state.stop_and_commit_partial());
    assert_eq!(state.draft(), "Plan Speech input");
    assert_eq!(state.final_commits(), 1);

    state.fail("Microphone unavailable");
    assert_eq!(
        state.error_message(),
        Some("speech recognition failed: Microphone unavailable")
    );
    assert_eq!(state.draft(), "Plan Speech input");

    let idle_btn = SpeechButton::new("mic", "host:mic").render(SpeechPhase::Idle, &[], true);
    assert!(format!("{idle_btn:?}").contains(SPEECH_MIC_ICON));
    let disabled_btn = SpeechButton::new("mic", "host:mic").render(SpeechPhase::Idle, &[], false);
    assert!(format!("{disabled_btn:?}").contains("Dictation unavailable"));

    let mut active = SpeechDictationState::new();
    let _ = active.start().unwrap();
    active.feed_scripted(SPEECH_SCRIPT_WORD_SAMPLES);
    let rendered = format!(
        "{:?}",
        SpeechInput::new("sp", "Speech", "host:ch", "host:mic").render(&active, true)
    );
    assert!(rendered.contains("sp-suffix-wave"));
    assert!(rendered.contains("sp-liquid-wave"));
    assert!(rendered.contains("sp-transcript"));
}
