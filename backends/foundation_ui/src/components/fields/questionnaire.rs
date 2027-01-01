//! Multi-step questionnaire state, validation, navigation, and themed rendering.

use alloc::{
    borrow::{Cow, ToOwned},
    collections::{BTreeMap, BTreeSet},
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};
use core::fmt::Write as _;

use foundation_ui_traits::{Html, HtmlText};

use super::super::{
    collections::{named, text},
    Button, TextInput,
};
use super::FOCUS_ON_UPDATE_CLASS;

/// Marks a multi-step questionnaire interaction container for keyboard routing.
pub const QUESTIONNAIRE_GROUP_CLASS: &str = "questionnaire-group";

/// Marks the focusable group header or surface outside text input.
pub const QUESTIONNAIRE_FOCUS_CLASS: &str = "questionnaire-group-focus";

/// Marks an enabled or disabled choice button inside a questionnaire step.
pub const QUESTIONNAIRE_CHOICE_CLASS: &str = "questionnaire-choice";

/// Marks a single-choice radio-style questionnaire option.
pub const QUESTIONNAIRE_RADIO_CHOICE_CLASS: &str = "questionnaire-radio-choice";

/// Marks the freeform text input inside a questionnaire step.
pub const QUESTIONNAIRE_FREEFORM_CLASS: &str = "questionnaire-freeform";

/// Marks a questionnaire step whose current answer permits advancing.
pub const QUESTIONNAIRE_CAN_CONFIRM_CLASS: &str = "questionnaire-can-confirm";

/// Marks a questionnaire step that has a selected choice or non-empty freeform draft.
pub const QUESTIONNAIRE_HAS_ANSWER_CLASS: &str = "questionnaire-has-answer";

/// Marks the primary confirmation button (`Next` or `Submit`).
pub const QUESTIONNAIRE_CONFIRM_BTN_CLASS: &str = "questionnaire-confirm-btn";

/// Marks the backward navigation button (`Previous`).
pub const QUESTIONNAIRE_PREV_BTN_CLASS: &str = "questionnaire-prev-btn";

/// Prefix for choice shortcut classes (e.g. `questionnaire-shortcut-a`).
pub const QUESTIONNAIRE_SHORTCUT_PREFIX: &str = "questionnaire-shortcut-";

/// Check icon asset path for multiple-choice selections.
pub const QUESTIONNAIRE_CHECK_ICON: &str = "/explorer-media/check.svg";

/// Visual scale for questionnaire fields, choice indicators, and shortcut badges.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum QuestionnaireSize {
    /// Extra-small controls (20px input, 16px badge, 4px gap, 12px indicator).
    XSmall,
    /// Small controls (24px input, 18px badge, 6px gap, 14px indicator).
    Small,
    /// Medium controls (32px input, 20px badge, 8px gap, 16px indicator).
    #[default]
    Medium,
    /// Large controls (44px input, 24px badge, 10px gap, 18px indicator).
    Large,
}

impl QuestionnaireSize {
    /// Return the CSS size suffix used in explorer theme rules.
    #[must_use]
    pub const fn suffix(self) -> &'static str {
        match self {
            Self::XSmall => "xs",
            Self::Small => "sm",
            Self::Medium => "md",
            Self::Large => "lg",
        }
    }

    /// Return the text input height in logical pixels.
    #[must_use]
    pub const fn field_height(self) -> u16 {
        match self {
            Self::XSmall => 20,
            Self::Small => 24,
            Self::Medium => 32,
            Self::Large => 44,
        }
    }

    /// Return the shortcut badge side in logical pixels.
    #[must_use]
    pub const fn badge_side(self) -> u16 {
        match self {
            Self::XSmall => 16,
            Self::Small => 18,
            Self::Medium => 20,
            Self::Large => 24,
        }
    }

    /// Return the vertical gap between choice rows in logical pixels.
    #[must_use]
    pub const fn choice_gap(self) -> u16 {
        match self {
            Self::XSmall => 4,
            Self::Small => 6,
            Self::Medium => 8,
            Self::Large => 10,
        }
    }

    /// Return the leading indicator side in logical pixels.
    #[must_use]
    pub const fn indicator_side(self) -> u16 {
        match self {
            Self::XSmall => 12,
            Self::Small => 14,
            Self::Medium => 16,
            Self::Large => 18,
        }
    }
}

/// Answer selection mode for a questionnaire item.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum QuestionKind {
    /// Choose at most one preset choice.
    #[default]
    SingleChoice,
    /// Choose zero or more preset choices.
    MultipleChoice,
}

/// Validation status for one question item.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum QuestionStatus {
    /// No answer or skip has been recorded.
    #[default]
    Unanswered,
    /// At least one choice or non-empty freeform answer is recorded.
    Answered,
    /// The optional question was explicitly skipped.
    Skipped,
}

impl QuestionStatus {
    /// Return the human-readable label matching the Kit navigation state view.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Unanswered => "Unanswered",
            Self::Answered => "Answered",
            Self::Skipped => "Skipped",
        }
    }
}

/// One selectable option in a question.
#[derive(Clone, Debug)]
pub struct QuestionChoice {
    pub(crate) key: String,
    pub(crate) label: HtmlText,
    pub(crate) description: Option<HtmlText>,
    pub(crate) shortcut: Option<HtmlText>,
    pub(crate) disabled: bool,
    pub(crate) custom_indicator: bool,
    pub(crate) muted_opacity: bool,
}

impl QuestionChoice {
    /// Define a choice with its key and visible label.
    #[must_use]
    pub fn new(key: impl Into<String>, label: impl Into<HtmlText>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            description: None,
            shortcut: None,
            disabled: false,
            custom_indicator: false,
            muted_opacity: false,
        }
    }

    /// Add supporting description text under the choice label.
    #[must_use]
    pub fn with_description(mut self, description: impl Into<HtmlText>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Add a trailing keyboard shortcut badge (for example `A` or `1`).
    #[must_use]
    pub fn with_shortcut(mut self, shortcut: impl Into<HtmlText>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// Disable selection and keyboard activation for this choice.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Render a solid muted/primary circular indicator instead of a standard radio ring.
    #[must_use]
    pub const fn with_custom_indicator(mut self) -> Self {
        self.custom_indicator = true;
        self
    }

    /// Apply 65 percent opacity to the indicator and shortcut badge when unselected.
    #[must_use]
    pub const fn with_muted_opacity(mut self) -> Self {
        self.muted_opacity = true;
        self
    }
}

/// Built-in validation rule for freeform or choice answers.
#[derive(Clone, Debug, Default)]
pub enum QuestionRule {
    /// Only the required-answer check applies.
    #[default]
    None,
    /// Require at least `min` trimmed characters when an answer is present.
    MinLength {
        min: usize,
        message: Cow<'static, str>,
    },
}

/// Recorded choices and optional freeform text for one question.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct QuestionnaireAnswer {
    /// Selected choice keys in selection order.
    pub choices: Vec<String>,
    /// Trimmed freeform answer text, if non-empty.
    pub freeform: Option<String>,
}

impl QuestionnaireAnswer {
    /// Return true when neither a choice nor non-empty freeform text is present.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.choices.is_empty()
            && self
                .freeform
                .as_deref()
                .is_none_or(|value| value.trim().is_empty())
    }

    /// Format the answer summary matching the Kit `QuestionnaireAnswer` debug string.
    #[must_use]
    pub fn summary(&self) -> String {
        let mut out = String::from("QuestionnaireAnswer { choices: [");
        for (idx, choice) in self.choices.iter().enumerate() {
            if idx > 0 {
                out.push_str(", ");
            }
            let _ = write!(out, "\"{choice}\"");
        }
        out.push_str("], freeform: ");
        match &self.freeform {
            Some(text) => {
                let _ = write!(out, "Some(\"{text}\")");
            }
            None => out.push_str("None"),
        }
        out.push_str(" }");
        out
    }
}

/// Current navigation action availability for a questionnaire.
#[expect(
    clippy::struct_excessive_bools,
    reason = "Independent questionnaire navigation availability flags"
)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct QuestionnaireNavigationState {
    /// Whether an earlier enabled question exists.
    pub previous: bool,
    /// Whether a later enabled question exists.
    pub next: bool,
    /// Whether the active question is optional and may be skipped.
    pub skip: bool,
    /// Whether the active question is the last enabled question.
    pub submit: bool,
    /// Whether the active question is optional or already has a non-empty answer.
    pub can_confirm: bool,
}

impl QuestionnaireNavigationState {
    /// Format the navigation summary matching the Kit status line.
    #[must_use]
    pub fn summary(&self) -> String {
        format!(
            "Navigation: previous={} · next={} · skip={} · submit={} · can_confirm={}",
            self.previous, self.next, self.skip, self.submit, self.can_confirm
        )
    }
}

/// Customizable labels for questionnaire navigation buttons.
#[derive(Clone, Debug)]
pub struct QuestionnaireActionLabels {
    /// Label for stepping backward.
    pub previous: HtmlText,
    /// Label for skipping an optional item.
    pub skip: HtmlText,
    /// Label for advancing to the next enabled item.
    pub next: HtmlText,
    /// Label for submitting on the final enabled item.
    pub submit: HtmlText,
}

impl Default for QuestionnaireActionLabels {
    fn default() -> Self {
        Self {
            previous: "Previous".into(),
            skip: "Skip".into(),
            next: "Next".into(),
            submit: "Submit".into(),
        }
    }
}

/// Outcome returned when activating a choice inside a multi-step questionnaire.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChoiceOutcome {
    /// The item or choice did not accept the selection (unknown or disabled).
    Ignored,
    /// Multiple choice toggled without changing the active item.
    Toggled,
    /// Single choice selected a new option and armed the 150ms confirmation hold.
    SelectedPendingHold(u64),
    /// Single choice re-selected the active option and confirmed immediately.
    ConfirmedImmediately,
}

/// Outcome returned when confirming or skipping the active item.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ConfirmOutcome {
    /// Validation failed on the active item with the displayed message.
    Invalid(String),
    /// Moved to the next enabled question key.
    Advanced(String),
    /// Completed the final enabled question and submitted answers.
    Submitted,
}

/// Options controlling the rendered presentation of a multi-step questionnaire step.
#[expect(
    clippy::struct_excessive_bools,
    reason = "Independent questionnaire layout and wiring toggles"
)]
#[derive(Clone, Debug)]
pub struct QuestionnaireRenderOptions {
    /// Show `"Question X of Y"` above the question title.
    pub show_progress: bool,
    /// Constrain inner width to 448px instead of 600px.
    pub narrow_column: bool,
    /// Expand the freeform text input to fill the full column width.
    pub full_column_input: bool,
    /// Apply full-width flow or keep standard container sizing.
    pub show_freeform_error_inline: bool,
    /// Optional cancel button (`(id, label, value)`) placed before navigation actions.
    pub cancel_button: Option<(Cow<'static, str>, HtmlText, Cow<'static, str>)>,
    /// Value prefix emitted on action buttons/inputs (useful when multiple questionnaires share an action).
    pub value_prefix: Cow<'static, str>,
    /// Optional clickable group focus button ID and label (`"Letters"`, `"Numbers"`).
    pub focus_group_header: Option<(Cow<'static, str>, HtmlText)>,
    /// Optional custom description under a choice is rendered with extra compact spacing.
    pub custom_choice_layout: bool,
    /// Omit the `ewe:on:change` live update or keep it bound.
    pub live_draft_change: bool,
}

impl Default for QuestionnaireRenderOptions {
    fn default() -> Self {
        Self {
            show_progress: true,
            narrow_column: false,
            full_column_input: false,
            show_freeform_error_inline: true,
            cancel_button: None,
            value_prefix: Cow::Borrowed(""),
            focus_group_header: None,
            custom_choice_layout: false,
            live_draft_change: true,
        }
    }
}

/// One named required or optional item in a questionnaire.
#[derive(Clone, Debug)]
pub struct Question {
    pub(crate) key: String,
    pub(crate) label: HtmlText,
    pub(crate) description: Option<HtmlText>,
    pub(crate) required: bool,
    pub(crate) kind: QuestionKind,
    pub(crate) choices: Vec<QuestionChoice>,
    pub(crate) freeform_placeholder: Option<HtmlText>,
    pub(crate) rule: QuestionRule,
    pub(crate) enabled: bool,
}

impl Question {
    /// Define an item that must have a valid answer.
    #[must_use]
    pub fn required(key: impl Into<String>, label: impl Into<HtmlText>) -> Self {
        Self {
            required: true,
            ..Self::optional(key, label)
        }
    }

    /// Define an item that may be left empty.
    #[must_use]
    pub fn optional(key: impl Into<String>, label: impl Into<HtmlText>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            description: None,
            required: false,
            kind: QuestionKind::SingleChoice,
            choices: Vec::new(),
            freeform_placeholder: None,
            rule: QuestionRule::None,
            enabled: true,
        }
    }

    /// Add supporting description text under the question title.
    #[must_use]
    pub fn with_description(mut self, description: impl Into<HtmlText>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Allow multiple preset choices to be checked on this item.
    #[must_use]
    pub const fn with_multiple_choices(mut self) -> Self {
        self.kind = QuestionKind::MultipleChoice;
        self
    }

    /// Add a freeform text input alongside choices or on its own.
    #[must_use]
    pub fn with_freeform(mut self, placeholder: impl Into<HtmlText>) -> Self {
        self.freeform_placeholder = Some(placeholder.into());
        self
    }

    /// Set a validation rule for answers on this item.
    #[must_use]
    pub fn with_rule(mut self, rule: QuestionRule) -> Self {
        self.rule = rule;
        self
    }

    /// Set whether this item is currently included in enabled flow steps.
    #[must_use]
    pub const fn with_enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Add a validated choice and its display label.
    #[must_use]
    pub fn with_choice(self, key: impl Into<String>, label: impl Into<HtmlText>) -> Self {
        self.with_choice_item(QuestionChoice::new(key, label))
    }

    /// Add a configured `QuestionChoice` item.
    #[must_use]
    pub fn with_choice_item(mut self, choice: QuestionChoice) -> Self {
        if !self
            .choices
            .iter()
            .any(|existing| existing.key == choice.key)
        {
            self.choices.push(choice);
        }
        self
    }
}

/// A named questionnaire with ordered validation, multi-step navigation, and retained answers.
#[derive(Clone, Debug)]
pub struct Questionnaire {
    name: Cow<'static, str>,
    label: HtmlText,
    action: Cow<'static, str>,
    questions: Vec<Question>,
    answers: BTreeMap<String, String>,
    step_answers: BTreeMap<String, QuestionnaireAnswer>,
    drafts: BTreeMap<String, String>,
    skipped: BTreeSet<String>,
    errors: BTreeMap<String, HtmlText>,
    current: usize,
    complete: bool,
    size: QuestionnaireSize,
    action_labels: QuestionnaireActionLabels,
    events: Vec<String>,
    pending_hold: Option<(String, u64)>,
    hold_generation: u64,
}

impl Questionnaire {
    /// Create an empty questionnaire. Question keys must be unique.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        questions: impl IntoIterator<Item = Question>,
        action: impl Into<Cow<'static, str>>,
    ) -> Self {
        let questions: Vec<Question> = questions.into_iter().collect();
        let first_enabled = questions.iter().position(|q| q.enabled).unwrap_or(0);
        Self {
            name: name.into(),
            label: label.into(),
            action: action.into(),
            questions,
            answers: BTreeMap::new(),
            step_answers: BTreeMap::new(),
            drafts: BTreeMap::new(),
            skipped: BTreeSet::new(),
            errors: BTreeMap::new(),
            current: first_enabled,
            complete: false,
            size: QuestionnaireSize::Medium,
            action_labels: QuestionnaireActionLabels::default(),
            events: Vec::new(),
            pending_hold: None,
            hold_generation: 0,
        }
    }

    /// Update the visual control size.
    pub const fn set_size(&mut self, size: QuestionnaireSize) {
        self.size = size;
    }

    /// Return the configured visual control size.
    #[must_use]
    pub const fn size(&self) -> QuestionnaireSize {
        self.size
    }

    /// Customize navigation button labels.
    pub fn set_action_labels(&mut self, labels: QuestionnaireActionLabels) {
        self.action_labels = labels;
    }

    /// Accept one permitted answer and clear the previous error for that item.
    pub fn answer(&mut self, key: &str, value: &str) -> bool {
        let Some(question) = self.questions.iter().find(|question| question.key == key) else {
            return false;
        };
        if !question.choices.is_empty()
            && !question.choices.iter().any(|choice| choice.key == value)
        {
            return false;
        }
        if self.answers.get(key).is_some_and(|answer| answer == value) {
            return false;
        }
        self.answers.insert(String::from(key), String::from(value));
        let entry = self.step_answers.entry(String::from(key)).or_default();
        if question.choices.is_empty() {
            let trimmed = value.trim();
            entry.freeform = (!trimmed.is_empty()).then(|| String::from(trimmed));
            self.drafts.insert(String::from(key), String::from(value));
        } else {
            entry.choices = vec![String::from(value)];
        }
        self.skipped.remove(key);
        self.errors.remove(key);
        true
    }

    /// Apply an external error to a known item without changing any answer.
    pub fn external_error(&mut self, key: &str, message: impl Into<HtmlText>) -> bool {
        if !self.questions.iter().any(|question| question.key == key) {
            return false;
        }
        self.errors.insert(String::from(key), message.into());
        true
    }

    /// Clear any error attached to `key` without modifying saved answers.
    pub fn clear_error(&mut self, key: &str) -> bool {
        self.errors.remove(key).is_some()
    }

    /// Read the active error message for `key`, if any.
    #[must_use]
    pub fn error_for(&self, key: &str) -> Option<&str> {
        self.errors.get(key).map(AsRef::as_ref)
    }

    /// Enable or disable an item dynamically while keeping saved answers intact.
    pub fn set_item_enabled(&mut self, key: &str, enabled: bool) -> bool {
        let Some(index) = self.questions.iter().position(|q| q.key == key) else {
            return false;
        };
        if self.questions[index].enabled == enabled {
            return true;
        }
        self.questions[index].enabled = enabled;
        if !enabled && self.current == index {
            if let Some(next) = self.enabled_indices().into_iter().next() {
                self.current = next;
                self.cancel_hold();
            }
        }
        true
    }

    /// Move focus/active step directly to `key` if that item is enabled.
    pub fn set_current(&mut self, key: &str) -> bool {
        let Some(index) = self
            .questions
            .iter()
            .position(|q| q.key == key && q.enabled)
        else {
            return false;
        };
        self.cancel_hold();
        self.current = index;
        self.complete = false;
        self.push_event(format!("Current item changed to {key}"));
        true
    }

    /// Return the key of the currently active enabled question.
    #[must_use]
    pub fn current_key(&self) -> Option<&str> {
        self.questions
            .get(self.current)
            .filter(|q| q.enabled)
            .map(|q| q.key.as_str())
    }

    /// Return all enabled question keys in display order.
    #[must_use]
    pub fn enabled_keys(&self) -> Vec<&str> {
        self.questions
            .iter()
            .filter(|q| q.enabled)
            .map(|q| q.key.as_str())
            .collect()
    }

    /// Return the number of enabled items.
    #[must_use]
    pub fn enabled_count(&self) -> usize {
        self.questions.iter().filter(|q| q.enabled).count()
    }

    /// Return whether the questionnaire has completed submission.
    #[must_use]
    pub const fn is_complete(&self) -> bool {
        self.complete
    }

    /// Return the current status for `key`.
    #[must_use]
    pub fn item_status(&self, key: &str) -> QuestionStatus {
        if self.skipped.contains(key) {
            return QuestionStatus::Skipped;
        }
        if !self.answer_for(key).is_empty() {
            return QuestionStatus::Answered;
        }
        QuestionStatus::Unanswered
    }

    /// Return the current choices and freeform value for `key`.
    #[must_use]
    pub fn answer_for(&self, key: &str) -> QuestionnaireAnswer {
        self.step_answers.get(key).cloned().unwrap_or_default()
    }

    /// Return the current raw freeform draft for `key`.
    #[must_use]
    pub fn draft_for(&self, key: &str) -> &str {
        self.drafts.get(key).map_or("", String::as_str)
    }

    /// Return the recent event log entries (at most four).
    #[must_use]
    pub fn events(&self) -> &[String] {
        &self.events
    }

    /// Return whether a 150ms single-choice confirmation hold is pending.
    #[must_use]
    pub fn pending_hold(&self) -> Option<(&str, u64)> {
        self.pending_hold
            .as_ref()
            .map(|(key, gen)| (key.as_str(), *gen))
    }

    /// Compute the current `QuestionnaireNavigationState`.
    #[must_use]
    pub fn navigation_state(&self) -> QuestionnaireNavigationState {
        let enabled = self.enabled_indices();
        let pos = enabled.iter().position(|&idx| idx == self.current);
        let Some(pos) = pos else {
            return QuestionnaireNavigationState::default();
        };
        let current_question = &self.questions[self.current];
        let previous = pos > 0;
        let has_next = pos + 1 < enabled.len();
        let submit = !has_next;
        let skip = !current_question.required;
        let can_confirm =
            !current_question.required || !self.answer_for(&current_question.key).is_empty();
        QuestionnaireNavigationState {
            previous,
            next: has_next,
            skip,
            submit,
            can_confirm,
        }
    }

    /// Pre-seed a choice and/or freeform draft without triggering navigation or events.
    pub fn seed_answer(
        &mut self,
        key: &str,
        choices: impl IntoIterator<Item = String>,
        freeform_draft: Option<&str>,
    ) -> bool {
        if !self.questions.iter().any(|q| q.key == key) {
            return false;
        }
        let choices: Vec<String> = choices.into_iter().collect();
        let trimmed = freeform_draft
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(String::from);
        if let Some(raw) = freeform_draft {
            self.drafts.insert(String::from(key), String::from(raw));
        }
        if let Some(first) = choices.first().or(trimmed.as_ref()) {
            self.answers.insert(String::from(key), first.clone());
        }
        self.step_answers.insert(
            String::from(key),
            QuestionnaireAnswer {
                choices,
                freeform: trimmed,
            },
        );
        self.skipped.remove(key);
        self.errors.remove(key);
        true
    }

    /// Activate a choice on the active question (`single` arms a 150ms hold or confirms re-selection;
    /// `multiple` toggles selection without advancing).
    pub fn select_choice(&mut self, choice_key: &str, immediate_single: bool) -> ChoiceOutcome {
        let Some(question) = self.questions.get(self.current).filter(|q| q.enabled) else {
            return ChoiceOutcome::Ignored;
        };
        let key = question.key.clone();
        let kind = question.kind;
        let Some(choice) = question.choices.iter().find(|c| c.key == choice_key) else {
            return ChoiceOutcome::Ignored;
        };
        if choice.disabled {
            return ChoiceOutcome::Ignored;
        }
        self.skipped.remove(&key);
        self.errors.remove(&key);

        match kind {
            QuestionKind::MultipleChoice => {
                let entry = self.step_answers.entry(key.clone()).or_default();
                if let Some(pos) = entry.choices.iter().position(|c| c == choice_key) {
                    entry.choices.remove(pos);
                } else {
                    entry.choices.push(String::from(choice_key));
                }
                self.push_event(format!("Toggled {choice_key} on {key}"));
                ChoiceOutcome::Toggled
            }
            QuestionKind::SingleChoice => {
                let already_selected = self
                    .step_answers
                    .get(&key)
                    .is_some_and(|ans| ans.choices.as_slice() == [choice_key]);
                let entry = self.step_answers.entry(key.clone()).or_default();
                entry.choices = vec![String::from(choice_key)];
                self.answers.insert(key.clone(), String::from(choice_key));
                if already_selected || immediate_single {
                    self.cancel_hold();
                    self.push_event(format!("Selected {choice_key} on {key}"));
                    let _ = self.confirm_current();
                    ChoiceOutcome::ConfirmedImmediately
                } else {
                    self.hold_generation = self.hold_generation.saturating_add(1);
                    let gen = self.hold_generation;
                    self.pending_hold = Some((key.clone(), gen));
                    self.push_event(format!("Selected {choice_key} on {key}"));
                    ChoiceOutcome::SelectedPendingHold(gen)
                }
            }
        }
    }

    /// Confirm a pending 150ms hold if the active question and generation still match.
    pub fn confirm_hold(&mut self, generation: u64) -> Option<ConfirmOutcome> {
        let (held_key, held_gen) = self.pending_hold.as_ref()?;
        if *held_gen != generation || self.current_key() != Some(held_key.as_str()) {
            return None;
        }
        self.pending_hold = None;
        Some(self.confirm_current())
    }

    /// Update the freeform draft text for `key`.
    pub fn set_freeform_draft(&mut self, key: &str, draft: &str) -> bool {
        let Some(question) = self.questions.iter().find(|q| q.key == key) else {
            return false;
        };
        self.drafts.insert(String::from(key), String::from(draft));
        let trimmed = draft.trim();
        let entry = self.step_answers.entry(String::from(key)).or_default();
        entry.freeform = (!trimmed.is_empty()).then(|| String::from(trimmed));
        if !trimmed.is_empty() {
            self.skipped.remove(key);
            self.errors.remove(key);
            if question.choices.is_empty() {
                self.answers
                    .insert(String::from(key), String::from(trimmed));
            }
        } else if question.choices.is_empty() {
            self.answers.remove(key);
        }
        true
    }

    /// Validate the active question and advance to the next enabled item or submit.
    pub fn confirm_current(&mut self) -> ConfirmOutcome {
        self.cancel_hold();
        let Some(question) = self
            .questions
            .get(self.current)
            .filter(|q| q.enabled)
            .cloned()
        else {
            return ConfirmOutcome::Invalid(String::from("No active question"));
        };
        if let Some(error) = self.validate_question(&question) {
            self.errors
                .insert(question.key.clone(), error.clone().into());
            self.push_event(format!("Validation failed on {}", question.key));
            return ConfirmOutcome::Invalid(error);
        }
        self.errors.remove(&question.key);
        self.skipped.remove(&question.key);
        let enabled = self.enabled_indices();
        let pos = enabled.iter().position(|&idx| idx == self.current);
        if let Some(pos) = pos {
            if let Some(&next_idx) = enabled.get(pos + 1) {
                let next_key = self.questions[next_idx].key.clone();
                self.current = next_idx;
                self.push_event(format!("Advanced to {next_key}"));
                return ConfirmOutcome::Advanced(next_key);
            }
        }
        self.complete = true;
        self.push_event(String::from("Submitted questionnaire"));
        ConfirmOutcome::Submitted
    }

    /// Skip the active optional question, clearing its answer and advancing or submitting.
    pub fn skip_current(&mut self) -> Option<ConfirmOutcome> {
        self.cancel_hold();
        let question = self.questions.get(self.current).filter(|q| q.enabled)?;
        if question.required {
            return None;
        }
        let key = question.key.clone();
        self.answers.remove(&key);
        self.step_answers.remove(&key);
        self.drafts.remove(&key);
        self.errors.remove(&key);
        self.skipped.insert(key.clone());
        let enabled = self.enabled_indices();
        let pos = enabled.iter().position(|&idx| idx == self.current);
        if let Some(pos) = pos {
            if let Some(&next_idx) = enabled.get(pos + 1) {
                let next_key = self.questions[next_idx].key.clone();
                self.current = next_idx;
                self.push_event(format!("Skipped {key}; advanced to {next_key}"));
                return Some(ConfirmOutcome::Advanced(next_key));
            }
        }
        self.complete = true;
        self.push_event(format!("Skipped {key}; submitted"));
        Some(ConfirmOutcome::Submitted)
    }

    /// Return to the preceding enabled question while preserving all saved answers and drafts.
    pub fn previous(&mut self) -> bool {
        self.cancel_hold();
        let enabled = self.enabled_indices();
        let Some(pos) = enabled.iter().position(|&idx| idx == self.current) else {
            return false;
        };
        if pos == 0 {
            return false;
        }
        let prev_idx = enabled[pos - 1];
        let prev_key = self.questions[prev_idx].key.clone();
        self.current = prev_idx;
        self.complete = false;
        self.push_event(format!("Returned to {prev_key}"));
        true
    }

    /// Clear any external error on `key`, select `choice_key`, and confirm/submit.
    pub fn fix_and_submit(&mut self, key: &str, choice_key: &str) -> ConfirmOutcome {
        self.errors.remove(key);
        let _ = self.set_current(key);
        let entry = self.step_answers.entry(String::from(key)).or_default();
        entry.choices = vec![String::from(choice_key)];
        self.answers
            .insert(String::from(key), String::from(choice_key));
        self.confirm_current()
    }

    fn cancel_hold(&mut self) {
        self.pending_hold = None;
        self.hold_generation = self.hold_generation.saturating_add(1);
    }

    fn push_event(&mut self, event: String) {
        self.events.push(event);
        if self.events.len() > 4 {
            let drain = self.events.len() - 4;
            self.events.drain(0..drain);
        }
    }

    fn enabled_indices(&self) -> Vec<usize> {
        self.questions
            .iter()
            .enumerate()
            .filter_map(|(idx, q)| q.enabled.then_some(idx))
            .collect()
    }

    fn validate_question(&self, question: &Question) -> Option<String> {
        if let Some(external) = self.errors.get(&question.key) {
            return Some(String::from(external.as_ref()));
        }
        let answer = self.answer_for(&question.key);
        if question.required && answer.is_empty() {
            return Some(String::from("Choose an answer to continue."));
        }
        if let QuestionRule::MinLength { min, message } = &question.rule {
            let text_len = answer
                .freeform
                .as_deref()
                .map_or(0, |text| text.trim().chars().count());
            if answer.choices.is_empty() && text_len > 0 && text_len < *min {
                return Some(String::from(message.as_ref()));
            }
        }
        None
    }

    /// Validate in display order. Return the first invalid key or all accepted answers.
    /// # Errors
    /// Return the key of the first item with a missing answer or an external error.
    pub fn validate(&self) -> Result<&BTreeMap<String, String>, String> {
        for question in &self.questions {
            if !question.enabled {
                continue;
            }
            let missing = question.required
                && self
                    .answers
                    .get(&question.key)
                    .is_none_or(|answer| answer.trim().is_empty());
            if missing || self.errors.contains_key(&question.key) {
                return Err(question.key.clone());
            }
        }
        Ok(&self.answers)
    }

    /// Activation value sent by the questionnaire submit control.
    pub const SUBMIT: &'static str = "submit";

    /// Render the submit action and request focus on a known invalid question.
    #[must_use]
    pub fn render_form(&self, submit_label: impl Into<HtmlText>, invalid: Option<&str>) -> Html {
        let mut form = self.render();
        for (question, item) in self.questions.iter().zip(&mut form.children) {
            if invalid == Some(question.key.as_str()) {
                if let Some(control) = item.children.first_mut() {
                    control
                        .attributes
                        .push(("class".into(), FOCUS_ON_UPDATE_CLASS.into()));
                }
                break;
            }
        }
        form.children.push(
            Button::new(
                format!("{}-submit", self.name),
                submit_label,
                self.action.clone(),
            )
            .with_value(Self::SUBMIT)
            .render(true),
        );
        form
    }

    /// Render each question and its own validation message.
    #[must_use]
    pub fn render(&self) -> Html {
        let mut form = named("Stack", self.name.clone(), Some(self.label.clone()));
        for question in &self.questions {
            let name = format!("{}-{}", self.name, question.key);
            let value = self.answers.get(&question.key);
            let mut item = named(
                "Stack",
                format!("{name}-item"),
                Some(question.label.clone()),
            );
            if question.choices.is_empty() {
                item.children.push(
                    TextInput::new(name.clone(), question.label.clone())
                        .with_submit(self.action.clone())
                        .render(value.cloned().unwrap_or_default()),
                );
            } else {
                item.children.extend(question.choices.iter().map(|choice| {
                    Button::new(
                        format!("{name}-{}", choice.key),
                        choice.label.clone(),
                        self.action.clone(),
                    )
                    .with_value(choice.key.clone())
                    .with_selected(value == Some(&choice.key))
                    .render(!choice.disabled)
                }));
            }
            if let Some(message) = self.errors.get(&question.key) {
                let mut message = text(message.clone());
                message
                    .attributes
                    .push(("id".into(), format!("{name}-error").into()));
                item.children.push(message);
            }
            form.children.push(item);
        }
        form
    }

    /// Render the active step of a multi-step Kit questionnaire with full styling and keyboard hooks.
    #[must_use]
    pub fn render_step(&self, attach_state: bool, options: &QuestionnaireRenderOptions) -> Html {
        let enabled = self.enabled_indices();
        let pos = enabled
            .iter()
            .position(|&idx| idx == self.current)
            .unwrap_or(0);
        let total = enabled.len().max(1);
        let Some(question) = self.questions.get(self.current) else {
            return named("Stack", self.name.clone(), Some(self.label.clone()));
        };
        let nav = self.navigation_state();
        let has_answer = !self.answer_for(&question.key).is_empty();
        let has_error = self.errors.contains_key(&question.key);
        let prefix = options.value_prefix.as_ref();
        let size_suffix = self.size.suffix();

        let mut children = self.render_step_header(question, pos, total, options);
        if let Some(choices_stack) =
            self.render_choices_group(question, has_error, attach_state, options)
        {
            children.push(choices_stack);
        }
        if let Some(freeform) =
            self.render_freeform_input(question, has_error, attach_state, options)
        {
            children.push(freeform);
        }
        if let Some(message) = self.errors.get(&question.key) {
            let mut error = text(message.clone());
            error.attributes.extend([
                ("id".into(), format!("{}-error", self.name).into()),
                ("class".into(), "q-error-text".into()),
            ]);
            children.push(error);
        }
        children.push(self.render_footer(nav, attach_state, prefix, options));
        if let Some(hold_wrap) = self.render_hold_timer(question, attach_state, prefix) {
            children.push(hold_wrap);
        }

        let mut root = Html::view_element(
            "Stack",
            vec![
                ("id".into(), self.name.clone().into()),
                ("a11y_label".into(), self.label.clone()),
                (
                    "class".into(),
                    step_root_classes(size_suffix, nav, has_answer, options).into(),
                ),
                ("spacing".into(), "12".into()),
            ],
            false,
        );
        root.children = children;
        root
    }

    fn render_step_header(
        &self,
        question: &Question,
        pos: usize,
        total: usize,
        options: &QuestionnaireRenderOptions,
    ) -> Vec<Html> {
        let mut children = Vec::new();
        if let Some((focus_id, focus_label)) = &options.focus_group_header {
            let focus_btn = Button::passive(focus_id.clone(), focus_label.clone())
                .with_utility_classes(format!("q-focus-header {QUESTIONNAIRE_FOCUS_CLASS}"))
                .render(true);
            children.push(focus_btn);
        }
        if options.show_progress {
            let mut progress = text(format!("Question {} of {total}", pos + 1).into());
            progress.attributes.extend([
                ("id".into(), format!("{}-progress", self.name).into()),
                ("class".into(), "q-progress".into()),
            ]);
            children.push(progress);
        }
        let mut title = text(question.label.clone());
        title.attributes.extend([
            ("id".into(), format!("{}-title", self.name).into()),
            ("class".into(), "q-title".into()),
        ]);
        children.push(title);
        if let Some(desc) = &question.description {
            let mut description = text(desc.clone());
            description.attributes.extend([
                ("id".into(), format!("{}-description", self.name).into()),
                ("class".into(), "q-description".into()),
            ]);
            children.push(description);
        }
        children
    }

    fn render_choices_group(
        &self,
        question: &Question,
        has_error: bool,
        attach_state: bool,
        options: &QuestionnaireRenderOptions,
    ) -> Option<Html> {
        if question.choices.is_empty() {
            return None;
        }
        let answer = self.answer_for(&question.key);
        let size_suffix = self.size.suffix();
        let mut choices_stack = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("{}-choices", self.name).into()),
                (
                    "class".into(),
                    format!("q-choices q-gap-{size_suffix}").into(),
                ),
                ("spacing".into(), self.size.choice_gap().to_string().into()),
            ],
            false,
        );
        for choice in &question.choices {
            let selected = answer.choices.iter().any(|c| c == &choice.key);
            choices_stack.children.push(self.render_choice_row(
                question,
                choice,
                selected,
                has_error,
                attach_state,
                options,
            ));
        }
        Some(choices_stack)
    }

    fn render_freeform_input(
        &self,
        question: &Question,
        has_error: bool,
        attach_state: bool,
        options: &QuestionnaireRenderOptions,
    ) -> Option<Html> {
        let placeholder = question.freeform_placeholder.as_ref()?;
        let size_suffix = self.size.suffix();
        let mut input_classes =
            format!("{QUESTIONNAIRE_FREEFORM_CLASS} q-input q-input-{size_suffix}");
        if has_error {
            input_classes.push_str(" q-input-error");
        }
        if options.full_column_input {
            input_classes.push_str(" kit-textarea-col");
        }
        let mut input = TextInput::new(format!("{}-freeform", self.name), question.label.clone())
            .with_placeholder(placeholder.clone())
            .with_utility_classes(input_classes);
        if options.live_draft_change {
            input = input.with_change(self.action.clone());
        }
        input = input.with_submit(self.action.clone());
        if attach_state {
            input = input.with_action_state();
        }
        Some(input.render_enabled(self.draft_for(&question.key).to_owned(), true))
    }

    fn render_hold_timer(
        &self,
        question: &Question,
        attach_state: bool,
        prefix: &str,
    ) -> Option<Html> {
        let (held_key, gen) = self.pending_hold.as_ref()?;
        if held_key != &question.key {
            return None;
        }
        let mut step_btn = Button::new(
            format!("{}-hold-step", self.name),
            "Confirm choice",
            self.action.clone(),
        )
        .with_value(format!("{prefix}hold:{gen}"))
        .with_utility_classes("progress-step");
        if attach_state {
            step_btn = step_btn.with_action_state();
        }
        let mut hold_wrap = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("{}-hold", self.name).into()),
                (
                    "class".into(),
                    "progress-interval-ms-150 kit-combo-commands".into(),
                ),
            ],
            false,
        );
        hold_wrap.children.push(step_btn.render(true));
        Some(hold_wrap)
    }

    fn render_choice_row(
        &self,
        question: &Question,
        choice: &QuestionChoice,
        selected: bool,
        has_error: bool,
        attach_state: bool,
        options: &QuestionnaireRenderOptions,
    ) -> Html {
        let size_suffix = self.size.suffix();
        let choice_id = format!("{}-{}-{}", self.name, question.key, choice.key);
        let prefix = options.value_prefix.as_ref();

        let indicator = self.render_choice_indicator(question, choice, &choice_id, selected);
        let copy_col = render_choice_copy(choice, &choice_id, options.custom_choice_layout);

        let mut row_children = vec![indicator, copy_col];
        if let Some(shortcut) = &choice.shortcut {
            row_children.push(render_choice_shortcut(
                shortcut,
                &choice_id,
                size_suffix,
                choice.muted_opacity && !selected,
            ));
        }

        let face_spacing = if options.custom_choice_layout {
            "8"
        } else {
            "10"
        };
        let mut face = Html::view_element(
            "Stack",
            vec![
                ("class".into(), "q-choice-face".into()),
                ("axis".into(), "horizontal".into()),
                ("align".into(), "center".into()),
                ("spacing".into(), face_spacing.into()),
            ],
            false,
        );
        face.children = row_children;

        let mut btn_classes = format!(
            "{QUESTIONNAIRE_CHOICE_CLASS} q-choice-row q-choice-{size_suffix} selected-face"
        );
        if question.kind == QuestionKind::SingleChoice {
            btn_classes.push(' ');
            btn_classes.push_str(QUESTIONNAIRE_RADIO_CHOICE_CLASS);
        }
        if selected {
            btn_classes.push_str(" q-choice-selected");
        }
        if has_error {
            btn_classes.push_str(" q-choice-error");
        }
        if choice.disabled {
            btn_classes.push_str(" q-choice-disabled");
        }
        if let Some(shortcut) = &choice.shortcut {
            let lower = shortcut.as_ref().to_ascii_lowercase();
            let _ = write!(btn_classes, " {QUESTIONNAIRE_SHORTCUT_PREFIX}{lower}");
        }

        let mut button = Button::new(choice_id, choice.label.clone(), self.action.clone())
            .with_value(format!("{prefix}choice:{}", choice.key))
            .with_selected(selected)
            .with_utility_classes(btn_classes);
        if attach_state {
            button = button.with_action_state();
        }
        button.render_with_content(face, !choice.disabled)
    }

    fn render_choice_indicator(
        &self,
        question: &Question,
        choice: &QuestionChoice,
        choice_id: &str,
        selected: bool,
    ) -> Html {
        let size_suffix = self.size.suffix();
        let indicator_id = format!("{choice_id}-indicator");
        if choice.custom_indicator {
            let mut ind_class = format!("q-indicator-custom q-ind-{size_suffix}");
            if selected {
                ind_class.push_str(" q-indicator-custom-selected");
            } else if choice.muted_opacity {
                ind_class.push_str(" q-muted-65");
            }
            return Html::view_element(
                "Stack",
                vec![
                    ("id".into(), indicator_id.into()),
                    ("class".into(), ind_class.into()),
                ],
                false,
            );
        }
        if question.kind == QuestionKind::MultipleChoice {
            let mut ind_class = format!("q-indicator-check q-ind-{size_suffix}");
            if selected {
                ind_class.push_str(" q-indicator-check-selected");
            }
            let mut box_node = Html::view_element(
                "Stack",
                vec![
                    ("id".into(), indicator_id.into()),
                    ("class".into(), ind_class.into()),
                    ("align".into(), "center".into()),
                ],
                false,
            );
            if selected {
                let side = self.size.indicator_side().saturating_sub(4).max(8);
                box_node.children.push(Button::icon_asset(
                    format!("{choice_id}-check-icon"),
                    QUESTIONNAIRE_CHECK_ICON,
                    side,
                    "q-check-glyph",
                ));
            }
            return box_node;
        }
        let mut ind_class = format!("q-indicator-radio q-ind-{size_suffix}");
        if selected {
            ind_class.push_str(" q-indicator-radio-selected");
        } else if choice.muted_opacity {
            ind_class.push_str(" q-muted-65");
        }
        let mut ring = Html::view_element(
            "Stack",
            vec![
                ("id".into(), indicator_id.into()),
                ("class".into(), ind_class.into()),
                ("align".into(), "center".into()),
            ],
            false,
        );
        if selected {
            ring.children.push(Html::view_element(
                "Stack",
                vec![(
                    "class".into(),
                    format!("q-indicator-radio-dot q-dot-{size_suffix}").into(),
                )],
                false,
            ));
        }
        ring
    }

    fn render_footer(
        &self,
        nav: QuestionnaireNavigationState,
        attach_state: bool,
        prefix: &str,
        options: &QuestionnaireRenderOptions,
    ) -> Html {
        let mut left_children = Vec::new();
        if nav.previous {
            let mut prev = Button::new(
                format!("{}-previous", self.name),
                self.action_labels.previous.clone(),
                self.action.clone(),
            )
            .with_value(format!("{prefix}previous"))
            .with_utility_classes(format!("q-btn-outline {QUESTIONNAIRE_PREV_BTN_CLASS}"));
            if attach_state {
                prev = prev.with_action_state();
            }
            left_children.push(prev.render(true));
        }
        let mut left = Html::view_element(
            "Stack",
            vec![
                ("axis".into(), "horizontal".into()),
                ("spacing".into(), "8".into()),
            ],
            false,
        );
        left.children = left_children;

        let spacer = Html::view_element(
            "Stack",
            vec![("class".into(), "q-footer-spacer".into())],
            false,
        );

        let mut right_children = Vec::new();
        if let Some((cancel_id, cancel_label, cancel_value)) = &options.cancel_button {
            let mut cancel =
                Button::cancel(cancel_id.clone(), cancel_label.clone(), self.action.clone())
                    .with_value(cancel_value.clone())
                    .with_utility_classes("q-btn-outline");
            if attach_state {
                cancel = cancel.with_action_state();
            }
            right_children.push(cancel.render(true));
        }
        if nav.skip {
            let mut skip = Button::new(
                format!("{}-skip", self.name),
                self.action_labels.skip.clone(),
                self.action.clone(),
            )
            .with_value(format!("{prefix}skip"))
            .with_utility_classes("q-btn-outline");
            if attach_state {
                skip = skip.with_action_state();
            }
            right_children.push(skip.render(true));
        }
        if nav.next || nav.submit {
            let label = if nav.submit {
                self.action_labels.submit.clone()
            } else {
                self.action_labels.next.clone()
            };
            let mut confirm =
                Button::new(format!("{}-confirm", self.name), label, self.action.clone())
                    .with_value(format!("{prefix}confirm"))
                    .with_utility_classes(format!(
                        "q-btn-primary {QUESTIONNAIRE_CONFIRM_BTN_CLASS}"
                    ));
            if attach_state {
                confirm = confirm.with_action_state();
            }
            right_children.push(confirm.render(true));
        }

        let mut right = Html::view_element(
            "Stack",
            vec![
                ("axis".into(), "horizontal".into()),
                ("spacing".into(), "8".into()),
            ],
            false,
        );
        right.children = right_children;

        let mut footer = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("{}-footer", self.name).into()),
                ("class".into(), "q-footer".into()),
                ("axis".into(), "horizontal".into()),
                ("align".into(), "center".into()),
            ],
            false,
        );
        footer.children = vec![left, spacer, right];
        footer
    }
}

fn step_root_classes(
    size_suffix: &str,
    nav: QuestionnaireNavigationState,
    has_answer: bool,
    options: &QuestionnaireRenderOptions,
) -> String {
    let mut root_classes = format!(
        "{QUESTIONNAIRE_GROUP_CLASS} q-column q-size-{size_suffix} {}",
        if options.narrow_column {
            "q-width-448"
        } else {
            "q-width-600"
        }
    );
    if nav.can_confirm {
        root_classes.push(' ');
        root_classes.push_str(QUESTIONNAIRE_CAN_CONFIRM_CLASS);
    }
    if has_answer {
        root_classes.push(' ');
        root_classes.push_str(QUESTIONNAIRE_HAS_ANSWER_CLASS);
    }
    if nav.previous {
        root_classes.push_str(" questionnaire-has-previous");
    }
    if nav.next || nav.submit {
        root_classes.push_str(" questionnaire-has-next");
    }
    root_classes
}

fn render_choice_copy(choice: &QuestionChoice, choice_id: &str, custom_layout: bool) -> Html {
    let mut label_node = text(choice.label.clone());
    label_node.attributes.extend([
        ("id".into(), format!("{choice_id}-label").into()),
        ("class".into(), "q-choice-label".into()),
    ]);
    let mut copy_children = vec![label_node];
    if let Some(desc) = &choice.description {
        let mut desc_node = text(desc.clone());
        desc_node.attributes.extend([
            ("id".into(), format!("{choice_id}-description").into()),
            ("class".into(), "q-choice-description".into()),
        ]);
        copy_children.push(desc_node);
    }
    let copy_spacing = if custom_layout { "4" } else { "2" };
    let mut copy_col = Html::view_element(
        "Stack",
        vec![
            ("class".into(), "q-choice-copy".into()),
            ("spacing".into(), copy_spacing.into()),
        ],
        false,
    );
    copy_col.children = copy_children;
    copy_col
}

fn render_choice_shortcut(
    shortcut: &HtmlText,
    choice_id: &str,
    size_suffix: &str,
    muted: bool,
) -> Html {
    let mut badge_class = format!("q-shortcut q-badge-{size_suffix}");
    if muted {
        badge_class.push_str(" q-muted-65");
    }
    let mut badge_text = text(shortcut.clone());
    badge_text
        .attributes
        .push(("class".into(), "q-shortcut-text".into()));
    let mut badge = Html::view_element(
        "Stack",
        vec![
            ("id".into(), format!("{choice_id}-shortcut").into()),
            ("class".into(), badge_class.into()),
            ("align".into(), "center".into()),
        ],
        false,
    );
    badge.children.push(badge_text);
    badge
}
