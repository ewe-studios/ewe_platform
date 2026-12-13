use alloc::{borrow::Cow, boxed::Box, string::String};
use core::{fmt, ops::Deref};
use foundation_i18n::{Message, MessageKey, RenderLanguage};

/// Source text with optional authorship that allows catalog lookup.
#[derive(Clone, Eq, PartialEq)]
pub struct HtmlText(Text);

#[derive(Clone, Eq, PartialEq)]
enum Text {
    Raw(Cow<'static, str>),
    Authored(Box<AuthoredText>),
}

#[derive(Clone, Eq, PartialEq)]
struct AuthoredText {
    message: Message,
    source: Cow<'static, str>,
}

impl HtmlText {
    /// Creates display text from a complete authored message.
    pub fn authored(message: Message) -> Self {
        let source = message.source_text();
        Self(Text::Authored(Box::new(AuthoredText { message, source })))
    }

    /// Creates a static attribute from a template literal.
    /// Presentation attributes carry a message. All other attributes keep their source value.
    #[doc(hidden)]
    pub fn template_attribute(name: &str, namespace: &'static str, source: &'static str) -> Self {
        if accepts_author_text(name) && !source.trim().is_empty() {
            Self::authored(Message::from_key(MessageKey::from_source(
                namespace, source,
            )))
        } else {
            Self::from(source)
        }
    }

    /// Formats this text for the current render. Raw text passes through unchanged.
    pub fn resolve<'a>(&'a self, language: Option<&'a RenderLanguage>) -> Cow<'a, str> {
        match (&self.0, language) {
            (Text::Authored(text), Some(language)) => language.resolve(&text.message),
            _ => Cow::Borrowed(self),
        }
    }

    /// Returns the source as an owned string.
    pub fn into_owned(self) -> String {
        self.into_source().into_owned()
    }

    /// Returns the source text with its original ownership.
    pub fn into_source(self) -> Cow<'static, str> {
        self.into_resolved(None)
    }

    /// Formats this text and returns a value that can outlive the render.
    pub fn into_resolved(self, language: Option<&RenderLanguage>) -> Cow<'static, str> {
        match (self.0, language) {
            (Text::Authored(text), Some(language)) => {
                Cow::Owned(language.resolve(&text.message).into_owned())
            }
            (Text::Authored(text), None) => text.source,
            (Text::Raw(text), _) => text,
        }
    }
}

impl Deref for HtmlText {
    type Target = str;

    fn deref(&self) -> &str {
        match &self.0 {
            Text::Raw(text) => text,
            Text::Authored(text) => &text.source,
        }
    }
}

impl AsRef<str> for HtmlText {
    fn as_ref(&self) -> &str {
        self
    }
}

impl PartialEq<str> for HtmlText {
    fn eq(&self, text: &str) -> bool {
        self.as_ref() == text
    }
}

impl fmt::Debug for HtmlText {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.0 {
            Text::Raw(text) => text.fmt(formatter),
            Text::Authored(text) => text.message.fmt(formatter),
        }
    }
}

impl fmt::Display for HtmlText {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self)
    }
}

impl From<Cow<'static, str>> for HtmlText {
    fn from(text: Cow<'static, str>) -> Self {
        Self(Text::Raw(text))
    }
}

impl From<String> for HtmlText {
    fn from(text: String) -> Self {
        Self::from(Cow::Owned(text))
    }
}

impl From<&'static str> for HtmlText {
    fn from(text: &'static str) -> Self {
        Self::from(Cow::Borrowed(text))
    }
}

impl Default for HtmlText {
    fn default() -> Self {
        Self::from("")
    }
}

/// Reports whether an attribute displays an authored message.
pub fn accepts_author_text(name: &str) -> bool {
    ["a11y_label", "aria-label", "alt", "placeholder", "title"]
        .iter()
        .any(|key| key.eq_ignore_ascii_case(name))
}
