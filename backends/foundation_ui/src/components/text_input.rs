use alloc::{borrow::Cow, vec};

use foundation_ui_traits::{Html, HtmlText};

/// A named editable field with an optional application action for submission.
#[derive(Clone, Debug)]
pub struct TextInput {
    name: Cow<'static, str>,
    accessibility_label: HtmlText,
    submit: Option<Cow<'static, str>>,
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
        self.render_as("TextInput", draft, enabled)
    }

    pub(super) fn render_as(
        &self,
        kind: &'static str,
        draft: impl Into<HtmlText>,
        enabled: bool,
    ) -> Html {
        let mut attributes = vec![
            ("id".into(), self.name.clone().into()),
            ("a11y_label".into(), self.accessibility_label.clone()),
            ("value".into(), draft.into()),
        ];
        if !enabled {
            attributes.push(("enabled".into(), "false".into()));
        }
        if let Some(reference) = self.submit.as_ref().filter(|_| enabled) {
            attributes.push(("ewe:on:submit".into(), reference.clone().into()));
        }
        Html::view_element(kind, attributes, self.attach_state && enabled)
    }
}
