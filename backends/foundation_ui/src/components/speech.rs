//! Named controls for an application speech input.

use alloc::{
    borrow::{Cow, ToOwned},
    format, vec,
};

use foundation_ui_traits::{Html, HtmlText};

use crate::shared::speech::SpeechState;

use super::Button;

/// A speech input whose application owns its recognizer and accepted text.
#[derive(Clone, Debug)]
pub struct Speech {
    name: Cow<'static, str>,
    label: HtmlText,
    start: Button,
    cancel: Button,
}

impl Speech {
    /// Name the input and its independent start and cancellation actions.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        start_action: impl Into<Cow<'static, str>>,
        cancel_action: impl Into<Cow<'static, str>>,
    ) -> Self {
        let name = name.into();
        let start = Button::new(format!("{name}-start"), "Start recognition", start_action)
            .with_value("start");
        let cancel = Button::new(
            format!("{name}-cancel"),
            "Cancel recognition",
            cancel_action,
        )
        .with_value("cancel");
        Self {
            name,
            label: label.into(),
            start,
            cancel,
        }
    }

    /// Enable only the action that applies to the current attempt.
    #[must_use]
    pub fn render(&self, state: &SpeechState, enabled: bool) -> Html {
        let mut group = Html::view_element(
            "Stack",
            vec![
                ("id".into(), self.name.clone().into()),
                ("a11y_label".into(), self.label.clone()),
            ],
            false,
        );
        group
            .children
            .push(self.start.render(enabled && !state.listening()));
        group
            .children
            .push(self.cancel.render(enabled && state.listening()));
        if let Some(transcript) = state.transcript() {
            let mut result = Html::view_element(
                "Text",
                vec![("id".into(), format!("{}-transcript", self.name).into())],
                false,
            );
            let mut value = Html::new();
            value.text = Some(transcript.to_owned().into());
            result.children.push(value);
            group.children.push(result);
        }
        group
    }
}
