use std::{
    borrow::Cow,
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    },
};

use foundation_context::{Ctx, MonotonicClock};
use foundation_i18n::{pattern_arguments, text, Message, MessageKey, RenderLanguage, Resolver};

struct FileCatalog;

impl Resolver for FileCatalog {
    fn pattern(&self, language: &str, message: MessageKey) -> Option<Cow<'_, str>> {
        match (
            language,
            message.namespace(),
            message.id(),
            message.source(),
        ) {
            ("fr", "foundation_i18n", "File", "File") => Some(Cow::Borrowed("Fichier")),
            ("fr", "foundation_i18n", "Hidden", "Hidden") => Some(Cow::Borrowed("")),
            ("fr", "foundation_i18n", "File {name}", "File {name}") => {
                Some(Cow::Borrowed("Fichier {unknown}"))
            }
            ("fr", "foundation_i18n", "braces", "Print {x}") => {
                Some(Cow::Borrowed("Imprimer {unknown}"))
            }
            ("fr", "foundation_i18n", "escaped", "Print {x}") => {
                Some(Cow::Borrowed("Imprimer {{x}}"))
            }
            _ => None,
        }
    }
}

// WHY: A command uses the language of the receiving view.
// WHAT: The resolver selects the French pattern for the complete command.
#[test]
fn resolves_a_command_in_the_render_language() {
    let ctx = Ctx::fixed(Arc::new(MonotonicClock::new()));
    ctx.store(RenderLanguage::new("fr", 1, Arc::new(FileCatalog)));

    assert_eq!(text!(&ctx, "File"), "Fichier");
}

#[derive(Default)]
struct PhotoCatalog {
    lookups: AtomicUsize,
}

impl Resolver for PhotoCatalog {
    fn pattern(&self, language: &str, message: MessageKey) -> Option<Cow<'_, str>> {
        self.lookups.fetch_add(1, Ordering::Relaxed);
        assert_eq!(language, "ja");
        assert_eq!(message.namespace(), "foundation_i18n");
        assert_eq!(message.id(), "photo-counter");
        assert_eq!(message.source(), "Photo {current} of {total}");
        Some(Cow::Borrowed("{total}枚中{current}枚目"))
    }
}

// WHY: Translators can change word order while argument values stay private.
// WHAT: The resolver receives the whole pattern and the formatter reorders the arguments.
#[test]
fn reorders_named_arguments_after_the_lookup() {
    let ctx = Ctx::fixed(Arc::new(MonotonicClock::new()));
    let catalog = Arc::new(PhotoCatalog::default());
    ctx.store(RenderLanguage::new("ja", 1, catalog.clone()));
    let current = ctx.alias("current");
    let total = ctx.alias("total");
    let current = format!("{{total}}{}", current.value());

    let translated = text!(
        &ctx,
        key = "photo-counter",
        "Photo {current} of {total}",
        current = &current,
        total = total.value(),
    );

    assert_eq!(translated, format!("{}枚中{current}枚目", total.value()));
    assert_eq!(catalog.lookups.load(Ordering::Relaxed), 1);
}

// WHY: A missing catalog entry must leave the command usable.
// WHAT: A catalog miss and an unconfigured context both render the source text.
#[test]
fn uses_the_source_when_the_catalog_has_no_message() {
    let ctx = Ctx::fixed(Arc::new(MonotonicClock::new()));
    assert_eq!(text!(&ctx, "File"), "File");

    ctx.store(RenderLanguage::new("fr", 1, Arc::new(FileCatalog)));
    assert_eq!(text!(&ctx, "Open"), "Open");
}

// WHY: A catalog can deliberately omit visible text for a locale.
// WHAT: An empty translation stays empty.
#[test]
fn uses_an_intentionally_empty_translation() {
    let ctx = Ctx::fixed(Arc::new(MonotonicClock::new()));
    ctx.store(RenderLanguage::new("fr", 1, Arc::new(FileCatalog)));

    assert_eq!(text!(&ctx, "Hidden"), "");
}

// WHY: A bad catalog placeholder must leave the file name visible.
// WHAT: An incompatible pattern uses the source with its original arguments.
#[test]
fn uses_the_source_when_a_translation_changes_the_arguments() {
    let ctx = Ctx::fixed(Arc::new(MonotonicClock::new()));
    ctx.store(RenderLanguage::new("fr", 1, Arc::new(FileCatalog)));
    let name = ctx.alias("file");

    assert_eq!(
        text!(&ctx, "File {name}", name = name.value()),
        format!("File {}", name.value())
    );
}

// WHY: A catalog must not introduce a placeholder with no supplied value.
// WHAT: A malformed translation uses the literal source and its braces.
#[test]
fn uses_literal_source_braces_when_a_translation_adds_a_placeholder() {
    let ctx = Ctx::fixed(Arc::new(MonotonicClock::new()));
    ctx.store(RenderLanguage::new("fr", 1, Arc::new(FileCatalog)));

    assert_eq!(text!(&ctx, key = "braces", "Print {x}"), "Print {x}");
}

// WHY: A translation can contain braces as part of its display text.
// WHAT: Doubled catalog braces render as one literal brace each.
#[test]
fn renders_escaped_translation_braces_without_arguments() {
    let ctx = Ctx::fixed(Arc::new(MonotonicClock::new()));
    ctx.store(RenderLanguage::new("fr", 1, Arc::new(FileCatalog)));

    assert_eq!(text!(&ctx, key = "escaped", "Print {x}"), "Imprimer {x}");
}

// WHY: The catalog build must check the same pattern grammar as the renderer.
// WHAT: A scan identifies named arguments and leaves escaped braces as text.
#[test]
fn shares_pattern_argument_validation_with_the_catalog_build() {
    let arguments = pattern_arguments("{{code}} {second} {first} {first}").unwrap();
    assert_eq!(
        arguments.into_iter().collect::<Vec<_>>(),
        ["first", "second"]
    );
    assert!(pattern_arguments("{missing").is_err());
    assert!(pattern_arguments("unexpected }").is_err());
    assert!(pattern_arguments("empty {}").is_err());
}

// WHY: Each receiving view can select a different language.
// WHAT: Overlapping render scopes resolve the command with their own language.
#[test]
fn forked_contexts_can_use_different_languages() {
    let english = Ctx::fixed(Arc::new(MonotonicClock::new()));
    english.store(RenderLanguage::new("en", 1, Arc::new(FileCatalog)));
    let french = english.fork();
    french.store(RenderLanguage::new("fr", 1, Arc::new(FileCatalog)));

    std::thread::scope(|scope| {
        let english = scope.spawn(|| text!(&english, "File"));
        let french = scope.spawn(|| text!(&french, "File"));
        assert_eq!(english.join().unwrap(), "File");
        assert_eq!(french.join().unwrap(), "Fichier");
    });
}

// WHY: A catalog change must take effect between renders.
// WHAT: A started render keeps its snapshot when the context receives a new one.
#[test]
fn an_acquired_snapshot_keeps_its_language_and_revision() {
    let ctx = Ctx::fixed(Arc::new(MonotonicClock::new()));
    ctx.store(RenderLanguage::new("fr", 1, Arc::new(FileCatalog)));
    let snapshot = ctx.get::<RenderLanguage>().unwrap();
    let message = Message::from_key(MessageKey::from_source("foundation_i18n", "File"));

    ctx.store(RenderLanguage::new("en", 2, Arc::new(FileCatalog)));

    assert_eq!(snapshot.language(), "fr");
    assert_eq!(snapshot.revision(), 1);
    assert_eq!(snapshot.resolve(&message), "Fichier");
    assert_eq!(text!(&ctx, "File"), "File");
}
