//! Resolve authored messages in the language set by the render context.
//! The `context` feature provides `text!` and context lookup.
//! Message and catalog pattern types use only `core` and `alloc`.

#![no_std]

extern crate alloc;

use alloc::{
    borrow::Cow,
    boxed::Box,
    string::{String, ToString},
    sync::Arc,
    vec,
    vec::Vec,
};
use core::fmt;

#[cfg(feature = "context")]
use foundation_context::Ctx;

mod number;
mod pattern;

pub use number::{NumberError, NumberFormat};
pub use pattern::{pattern_arguments, PatternError};
use pattern::{pattern_parts, PatternPart};

/// Identifies one complete authored message within a package.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct MessageKey {
    namespace: &'static str,
    id: &'static str,
    source: &'static str,
}

impl MessageKey {
    /// Uses the complete source pattern as the identifier.
    #[must_use]
    pub const fn from_source(namespace: &'static str, source: &'static str) -> Self {
        Self::new(namespace, source, source)
    }

    /// Assigns a stable identifier to a complete source pattern.
    #[must_use]
    pub const fn new(namespace: &'static str, id: &'static str, source: &'static str) -> Self {
        Self {
            namespace,
            id,
            source,
        }
    }

    /// The package that owns the message.
    #[must_use]
    pub const fn namespace(self) -> &'static str {
        self.namespace
    }

    /// The message identifier within the package.
    #[must_use]
    pub const fn id(self) -> &'static str {
        self.id
    }

    /// The author's complete source pattern.
    #[must_use]
    pub const fn source(self) -> &'static str {
        self.source
    }
}

/// A named display value substituted after pattern lookup.
#[derive(Clone, Eq, PartialEq)]
pub struct Argument {
    name: &'static str,
    value: String,
}

impl Argument {
    /// Prepares the value for local display.
    #[must_use]
    pub fn new(name: &'static str, value: impl fmt::Display) -> Self {
        Self {
            name,
            value: value.to_string(),
        }
    }
}

impl fmt::Debug for Argument {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Argument")
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

/// A complete authored pattern and its local display values.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Message {
    key: MessageKey,
    arguments: Vec<Argument>,
}

impl Message {
    /// Creates a message that has no named arguments.
    #[must_use]
    pub const fn from_key(key: MessageKey) -> Self {
        Self {
            key,
            arguments: Vec::new(),
        }
    }

    /// Creates a message that substitutes values at named positions such as `{name}`.
    #[must_use]
    pub fn new(key: MessageKey, arguments: impl Into<Vec<Argument>>) -> Self {
        Self {
            key,
            arguments: arguments.into(),
        }
    }

    /// The key that a catalog uses to find this message.
    #[must_use]
    pub const fn key(&self) -> MessageKey {
        self.key
    }

    /// Formats display text from the complete source pattern.
    /// An invalid source pattern displays the literal source.
    #[must_use]
    pub fn source_text(&self) -> Cow<'static, str> {
        let source = self.key.source();
        if self.arguments.is_empty() {
            return Cow::Borrowed(source);
        }
        self.format(Cow::Borrowed(source))
            .unwrap_or(Cow::Borrowed(source))
    }

    fn format<'pattern>(&self, pattern: Cow<'pattern, str>) -> Option<Cow<'pattern, str>> {
        if !pattern.contains(['{', '}']) {
            return self.arguments.is_empty().then_some(pattern);
        }
        let mut output = String::with_capacity(pattern.len());
        let mut used = vec![false; self.arguments.len()];
        for part in pattern_parts(&pattern) {
            match part.ok()? {
                PatternPart::Text(text) => output.push_str(text),
                PatternPart::Argument(name) => {
                    let (index, argument) = self
                        .arguments
                        .iter()
                        .enumerate()
                        .find(|(_, argument)| argument.name == name)?;
                    output.push_str(&argument.value);
                    used[index] = true;
                }
            }
        }
        used.into_iter()
            .all(|used| used)
            .then_some(Cow::Owned(output))
    }
}

/// Returns the namespace that identifies the calling package.
/// A package build script can set `FOUNDATION_I18N_NAMESPACE` for a catalog.
#[macro_export]
macro_rules! package_namespace {
    () => {
        match ::core::option_env!("FOUNDATION_I18N_NAMESPACE") {
            ::core::option::Option::Some(namespace) => namespace,
            ::core::option::Option::None => ::core::env!("CARGO_PKG_NAME"),
        }
    };
}

/// Looks up complete patterns in one immutable catalog snapshot.
pub trait Resolver: Send + Sync + 'static {
    /// Returns the pattern for the language and message, if available.
    /// The lookup must use only data that is already in memory.
    fn pattern(&self, language: &str, message: MessageKey) -> Option<Cow<'_, str>>;
}

/// The language and catalog revision that a render uses together.
#[derive(Clone)]
pub struct RenderLanguage {
    language: Box<str>,
    revision: u64,
    resolver: Arc<dyn Resolver>,
}

impl RenderLanguage {
    /// Binds a language tag and an immutable catalog snapshot.
    #[must_use]
    pub fn new(language: impl Into<Box<str>>, revision: u64, resolver: Arc<dyn Resolver>) -> Self {
        Self {
            language: language.into(),
            revision,
            resolver,
        }
    }

    /// The language tag selected for this render.
    #[must_use]
    pub fn language(&self) -> &str {
        &self.language
    }

    /// The revision of the catalog bound to this render.
    #[must_use]
    pub const fn revision(&self) -> u64 {
        self.revision
    }

    /// Formats the catalog pattern for this language.
    /// A missing or incompatible pattern uses the source pattern.
    #[must_use]
    pub fn resolve(&self, message: &Message) -> Cow<'_, str> {
        self.resolver
            .pattern(self.language(), message.key())
            .and_then(|pattern| message.format(pattern))
            .unwrap_or_else(|| message.source_text())
    }
}

/// Resolves a complete message in the context. An unconfigured context uses the source.
#[must_use]
#[cfg(feature = "context")]
pub fn resolve(ctx: &Ctx, message: &Message) -> Cow<'static, str> {
    ctx.get::<RenderLanguage>().map_or_else(
        || message.source_text(),
        |language| Cow::Owned(language.resolve(message).into_owned()),
    )
}

/// Resolves an authored message in the render context.
/// The source pattern is a string literal in the calling package.
/// Set `key = "id"` before the source pattern to assign a stable identifier.
/// Pass `name = value` after the source pattern for each named argument.
/// Use doubled braces for literal braces in catalog patterns.
#[macro_export]
#[cfg(feature = "context")]
macro_rules! text {
    ($ctx:expr, key = $key:literal, $source:literal $(, $name:ident = $value:expr)* $(,)?) => {
        $crate::resolve($ctx, &$crate::Message::new(
            $crate::MessageKey::new($crate::package_namespace!(), $key, $source),
            [$($crate::Argument::new(stringify!($name), $value)),*],
        ))
    };
    ($ctx:expr, $source:literal $(, $name:ident = $value:expr)* $(,)?) => {
        $crate::text!($ctx, key = $source, $source $(, $name = $value)*)
    };
}
