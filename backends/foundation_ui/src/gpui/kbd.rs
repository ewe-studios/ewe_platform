//! Format named keyboard hints with GPUI's platform conventions.

use std::borrow::Cow;

use foundation_ui_traits::Html;
use gpui::{Keystroke, OperatingSystem};

/// A named hint for a keyboard chord on the current desktop host.
#[derive(Clone, Debug)]
pub struct Kbd {
    name: Cow<'static, str>,
    label: String,
}

impl Kbd {
    /// Format a key binding using GPUI's host modifier and key names.
    ///
    /// # Errors
    /// Returns an error if the keystroke cannot be parsed or contains no key.
    pub fn parse(
        name: impl Into<Cow<'static, str>>,
        binding: &str,
        os: OperatingSystem,
    ) -> Result<Self, gpui::InvalidKeystrokeError> {
        let chord = Keystroke::parse_with_os(binding, os)?;
        if chord.key.is_empty() {
            return Err(gpui::InvalidKeystrokeError {
                keystroke: binding.to_owned(),
            });
        }
        Ok(Self {
            name: name.into(),
            label: chord.display(os).to_string(),
        })
    }

    /// Render the formatted keyboard hint as named, readable text.
    #[must_use]
    pub fn render(&self) -> Html {
        let mut hint =
            Html::view_element("Text", vec![("id".into(), self.name.clone().into())], false);
        let mut text = Html::new();
        text.text = Some(self.label.clone().into());
        hint.children.push(text);
        hint
    }
}
