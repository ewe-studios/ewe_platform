use alloc::{borrow::Cow, vec, vec::Vec};
use core::ops::Range;

use foundation_ui_traits::{Html, HtmlText};

use crate::shared::input_format::{
    atomic_ranges as parse_atomic_ranges, InputFormat, InputPurpose, CLEAR_ON_ESCAPE,
    FOCUSED_VALUE, PUBLIC_DRAFT, READ_ONLY,
};
use crate::shared::phone_mask::{PhoneMask, PHONE_MASK_CLASS, SELECTABLE_INPUT_CLASS};

/// Visual height scale for a `TextInput` field.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TextInputSize {
    /// Extra-small field height.
    XSmall,
    /// Small field height.
    Small,
    /// Standard field height.
    #[default]
    Medium,
    /// Large field height.
    Large,
}

impl TextInputSize {
    /// Return the utility class for this `TextInputSize`.
    #[must_use]
    pub const fn class(self) -> &'static str {
        match self {
            Self::XSmall => "text-input-xsmall",
            Self::Small => "text-input-small",
            Self::Medium => "text-input-medium",
            Self::Large => "text-input-large",
        }
    }
}

/// A named editable field with an optional application action for submission.
#[derive(Clone, Debug)]
pub struct TextInput {
    name: Cow<'static, str>,
    accessibility_label: HtmlText,
    submit: Option<Cow<'static, str>>,
    change: Option<Cow<'static, str>>,
    phone_mask: bool,
    size: Option<TextInputSize>,
    classes: Vec<Cow<'static, str>>,
    placeholder: Option<HtmlText>,
    attach_state: bool,
}

impl TextInput {
    /// Define the field's name and the label that the host announces.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        accessibility_label: impl Into<HtmlText>,
    ) -> Self {
        Self {
            name: name.into(),
            accessibility_label: accessibility_label.into(),
            submit: None,
            change: None,
            phone_mask: false,
            size: None,
            classes: Vec::new(),
            placeholder: None,
            attach_state: false,
        }
    }

    /// Return the stable name of this field.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Send the current value to the registered action when the user submits it.
    #[must_use]
    pub fn with_submit(mut self, action: impl Into<Cow<'static, str>>) -> Self {
        self.submit = Some(action.into());
        self
    }

    /// Send accepted changes to the registered action.
    #[must_use]
    pub fn with_change(mut self, action: impl Into<Cow<'static, str>>) -> Self {
        self.change = Some(action.into());
        self
    }

    /// Display a ten-digit phone mask. Change and submit actions receive raw digits.
    #[must_use]
    pub fn with_phone_mask(mut self) -> Self {
        self.phone_mask = true;
        self
    }

    /// Announce an email address field to desktop assistive technology.
    #[must_use]
    pub fn with_email_role(self) -> Self {
        self.with_purpose(InputPurpose::Email)
    }

    /// Declare the content type and hide passwords and security codes.
    #[must_use]
    pub fn with_purpose(mut self, purpose: InputPurpose) -> Self {
        self.classes.push(purpose.class().into());
        self.masked(matches!(
            purpose,
            InputPurpose::Password
                | InputPurpose::NewPassword
                | InputPurpose::CreditCardSecurityCode
        ))
    }

    /// Render the search field with a leading search icon on desktop.
    #[must_use]
    pub fn with_search_icon(mut self) -> Self {
        self.classes.push("input-search-icon".into());
        self
    }

    /// Apply visual utilities alongside the input's editing options.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        let classes = classes.into();
        if !classes.is_empty() {
            self.classes.push(classes);
        }
        self
    }

    /// Set the field height scale using `TextInputSize`.
    #[must_use]
    pub const fn with_size(mut self, size: TextInputSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Show a hint when the field is empty.
    #[must_use]
    pub fn with_placeholder(mut self, hint: impl Into<HtmlText>) -> Self {
        self.placeholder = Some(hint.into());
        self
    }

    /// Enable local Escape handling for a nonempty desktop draft.
    #[must_use]
    pub fn with_clear_on_escape(mut self) -> Self {
        self.classes.push(CLEAR_ON_ESCAPE.into());
        self
    }

    /// Let a desktop readout show the draft while this unmasked field has focus.
    #[must_use]
    pub fn with_public_draft(mut self) -> Self {
        self.classes.push(PUBLIC_DRAFT.into());
        self
    }

    /// Render the focused public draft or the supplied fallback text.
    #[must_use]
    pub fn focused_value(name: &'static str, fallback: impl Into<HtmlText>) -> Html {
        let mut label = Html::view_element(
            "Text",
            vec![
                ("id".into(), name.into()),
                ("class".into(), FOCUSED_VALUE.into()),
            ],
            false,
        );
        let mut text = Html::new();
        text.text = Some(fallback.into());
        label.children.push(text);
        label
    }

    /// Route Up and Down to named actions while the suggestion controls are mounted.
    #[must_use]
    pub fn with_suggestion_actions(self, previous: &str, next: &str) -> Self {
        self.with_utility_classes(alloc::format!("input-up-{previous} input-down-{next}"))
    }

    /// Bind the secondary mouse button and Shift+F10 to a named menu trigger on desktop.
    #[must_use]
    pub fn with_context_menu(self, trigger: &str) -> Self {
        self.with_utility_classes(alloc::format!("input-context-trigger-{trigger}"))
    }

    /// Paste into this field only after keyboard or pointer activation of this button.
    #[must_use]
    pub fn paste_action(&self, button: super::Button) -> super::Button {
        button
            .with_value(self.name.clone())
            .append_class("input-paste-field")
    }

    /// Highlight the reference at these byte offsets. Backspace removes the full label.
    /// Supply valid, non-overlapping ranges in document order for the current draft.
    #[must_use]
    pub fn with_atomic_range(self, range: Range<usize>) -> Self {
        self.with_local_selection()
            .with_utility_classes(alloc::format!("input-token-{}-{}", range.start, range.end))
    }

    /// Highlight multiple non-overlapping atomic token ranges in document order.
    #[must_use]
    pub fn with_atomic_ranges(
        mut self,
        ranges: impl IntoIterator<Item = Range<usize>>,
    ) -> Self {
        self = self.with_local_selection();
        for range in ranges {
            if !range.is_empty() {
                self = self.with_atomic_range(range);
            }
        }
        self
    }

    /// Resolve non-overlapping byte ranges for registered token labels in `text`.
    #[must_use]
    pub fn resolve_atomic_ranges<T: Clone>(
        text: &str,
        registered: &[(&str, T)],
    ) -> Vec<(T, Range<usize>)> {
        let mut ranges: Vec<(T, Range<usize>)> = registered
            .iter()
            .filter_map(|(label, id)| {
                if label.is_empty() {
                    return None;
                }
                let start = text.find(label)?;
                Some((id.clone(), start..start + label.len()))
            })
            .collect();
        ranges.sort_by_key(|(_, range)| range.start);
        let mut filtered = Vec::with_capacity(ranges.len());
        let mut cursor = 0;
        for (id, range) in ranges {
            if range.start >= cursor {
                cursor = range.end;
                filtered.push((id, range));
            }
        }
        filtered
    }

    /// Read valid non-empty atomic token byte ranges from rendered utility classes.
    pub fn atomic_ranges<'a>(
        classes: &'a str,
        text: &'a str,
    ) -> impl Iterator<Item = Range<usize>> + 'a {
        parse_atomic_ranges(classes, text)
    }

    /// Keep the desktop field focusable while rejecting edits.
    #[must_use]
    pub fn read_only(mut self) -> Self {
        self.classes.push(READ_ONLY.into());
        self
    }

    /// Hide text on screen and in desktop accessibility output.
    /// The application still receives the original editing value.
    #[must_use]
    pub fn masked(mut self, masked: bool) -> Self {
        if masked {
            self.classes.push("masked-input".into());
        }
        self
    }

    /// Check edits on desktop and display the accepted draft in the requested format.
    #[must_use]
    pub fn with_format(mut self, format: InputFormat<'static>) -> Self {
        self.classes.push(format.class());
        self
    }

    /// Enable selection, clipboard shortcuts and edit history on the desktop.
    #[must_use]
    pub fn with_local_selection(mut self) -> Self {
        if !self
            .classes
            .iter()
            .any(|class| class == SELECTABLE_INPUT_CLASS)
        {
            self.classes.push(SELECTABLE_INPUT_CLASS.into());
        }
        self
    }

    /// Attach the signed state that applies to the field's action requests.
    #[must_use]
    pub fn with_action_state(mut self) -> Self {
        self.attach_state = true;
        self
    }

    /// Render the current draft. Keep later validation updates outside the field.
    #[must_use]
    pub fn render(&self, draft: impl Into<HtmlText>) -> Html {
        self.render_enabled(draft, true)
    }

    /// Render the draft with or without editing and submission.
    #[must_use]
    pub fn render_enabled(&self, draft: impl Into<HtmlText>, enabled: bool) -> Html {
        let kind = if self
            .classes
            .iter()
            .any(|class| class == "input-search-icon")
        {
            "SearchInput"
        } else {
            "TextInput"
        };
        self.render_as(kind, draft, enabled)
    }

    pub(super) fn render_as(
        &self,
        kind: &'static str,
        draft: impl Into<HtmlText>,
        enabled: bool,
    ) -> Html {
        let draft = draft.into();
        let draft = if self.phone_mask {
            PhoneMask::raw(draft.as_ref()).into()
        } else {
            draft
        };
        let mut attributes = vec![
            ("id".into(), self.name.clone().into()),
            ("a11y_label".into(), self.accessibility_label.clone()),
            ("value".into(), draft),
        ];
        if let Some(hint) = &self.placeholder {
            attributes.push(("placeholder".into(), hint.clone()));
        }
        let mut classes = self.classes.clone();
        if let Some(size) = self.size {
            classes.push(size.class().into());
        }
        if self.phone_mask {
            classes.push(PHONE_MASK_CLASS.into());
        }
        if !classes.is_empty() {
            attributes.push(("class".into(), classes.join(" ").into()));
        }
        if !enabled {
            attributes.push(("enabled".into(), "false".into()));
        }
        if let Some(reference) = self.change.as_ref().filter(|_| enabled) {
            attributes.push(("ewe:on:change".into(), reference.clone().into()));
        }
        if let Some(reference) = self.submit.as_ref().filter(|_| enabled) {
            attributes.push(("ewe:on:submit".into(), reference.clone().into()));
        }
        Html::view_element(kind, attributes, self.attach_state && enabled)
    }
}
