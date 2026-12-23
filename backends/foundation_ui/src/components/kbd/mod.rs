//! Keyboard shortcut keycap presentation with no command binding.

use alloc::{borrow::Cow, format, vec};

use foundation_ui_traits::{Html, HtmlText};

/// Visual treatment for a keyboard shortcut keycap.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum KbdStyle {
    /// Plain keycap without an emphasized border.
    #[default]
    Plain,
    /// Outlined keycap for emphasis on dense surfaces.
    Outlined,
}

impl KbdStyle {
    const fn class(self) -> &'static str {
        match self {
            Self::Plain => "kbd-plain",
            Self::Outlined => "kbd-outlined",
        }
    }
}

/// A named keyboard shortcut keycap that displays a key or literal text.
///
/// Kbd displays passive text and binds no command.
#[derive(Clone, Debug)]
pub struct Kbd {
    name: Cow<'static, str>,
    label: HtmlText,
    style: KbdStyle,
    utility_classes: Option<Cow<'static, str>>,
}

impl Kbd {
    /// Create a named plain keycap with the supplied display text.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, label: impl Into<HtmlText>) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            style: KbdStyle::Plain,
            utility_classes: None,
        }
    }

    /// Set the visual style for this keycap.
    #[must_use]
    pub const fn with_style(mut self, style: KbdStyle) -> Self {
        self.style = style;
        self
    }

    /// Use the plain keycap style.
    #[must_use]
    pub const fn plain(mut self) -> Self {
        self.style = KbdStyle::Plain;
        self
    }

    /// Use the outlined keycap style.
    #[must_use]
    pub const fn outlined(mut self) -> Self {
        self.style = KbdStyle::Outlined;
        self
    }

    /// Append caller-owned utility classes after the keycap classes.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = Some(classes.into());
        self
    }

    /// Render the keycap as a passive `Text` node with its style classes.
    #[must_use]
    pub fn render(&self) -> Html {
        let mut classes = format!("kbd {}", self.style.class());
        if let Some(extra) = self
            .utility_classes
            .as_deref()
            .filter(|extra| !extra.is_empty())
        {
            classes.push(' ');
            classes.push_str(extra);
        }
        let mut node = Html::view_element(
            "Text",
            vec![
                ("id".into(), self.name.clone().into()),
                ("class".into(), classes.into()),
            ],
            false,
        );
        let mut text = Html::new();
        text.text = Some(self.label.clone());
        node.children.push(text);
        node
    }
}
