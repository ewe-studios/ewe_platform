use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write as _,
    fs, io,
    path::Path,
};

use foundation_i18n::pattern_arguments;
use serde::Deserialize;
use toml::Spanned;
use unic_langid::LanguageIdentifier;

use crate::{CatalogError, PackageIndex, SourceLocation, CATALOG_INPUT, FORMAT_VERSION};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CatalogInput {
    version: Spanned<u32>,
    #[serde(default)]
    locales: BTreeMap<String, Spanned<Translations>>,
}

type Translations = BTreeMap<String, Spanned<String>>;

struct Translation<'a> {
    key: &'a str,
    source: &'a str,
    pattern: String,
}

pub(crate) fn compile(root: &Path, index: &PackageIndex) -> Result<String, CatalogError> {
    let contents = match fs::read_to_string(root.join(CATALOG_INPUT)) {
        Ok(contents) => contents,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(generate(&index.namespace, &BTreeMap::new()));
        }
        Err(error) => return Err(CatalogError::at_file(CATALOG_INPUT, error)),
    };
    let translations = validate(&contents, index)?;
    Ok(generate(&index.namespace, &translations))
}

fn validate<'a>(
    contents: &str,
    index: &'a PackageIndex,
) -> Result<BTreeMap<String, Vec<Translation<'a>>>, CatalogError> {
    let catalog: CatalogInput = toml::from_str(contents).map_err(|error: toml::de::Error| {
        let offset = error.span().map_or(0, |span| span.start);
        at_input(contents, offset, error.message())
    })?;
    if *catalog.version.get_ref() != FORMAT_VERSION {
        return Err(at_input(
            contents,
            catalog.version.span().start,
            "unsupported catalog version",
        ));
    }
    let mut translations = BTreeMap::new();
    for (locale, table) in catalog.locales {
        let location = table.span().start;
        let tag = locale
            .parse::<LanguageIdentifier>()
            .ok()
            .filter(|_| !locale.contains('_'))
            .ok_or_else(|| {
                at_input(
                    contents,
                    location,
                    format_args!("invalid locale {locale:?}"),
                )
            })?;
        let tag = tag.to_string();
        if translations.contains_key(&tag) {
            return Err(at_input(
                contents,
                location,
                format_args!("duplicate locale {locale:?}"),
            ));
        }
        let entries = table
            .into_inner()
            .into_iter()
            .map(|(key, pattern)| validate_entry(contents, index, &locale, &key, pattern))
            .collect::<Result<_, _>>()?;
        translations.insert(tag, entries);
    }
    Ok(translations)
}

fn validate_entry<'a>(
    contents: &str,
    index: &'a PackageIndex,
    locale: &str,
    key: &str,
    pattern: Spanned<String>,
) -> Result<Translation<'a>, CatalogError> {
    let offset = pattern.span().start;
    let invalid = |reason: &str| {
        at_input(
            contents,
            offset,
            format_args!("locale {locale:?}, key {key:?}: {reason}"),
        )
    };

    let entry = index
        .messages
        .binary_search_by(|message| message.key.as_str().cmp(key))
        .ok()
        .map(|position| &index.messages[position])
        .ok_or_else(|| invalid("unknown key"))?;
    let pattern = pattern.into_inner();
    let found = pattern_arguments(&pattern)
        .map_err(|error| invalid(&format!("malformed translation pattern: {error}")))?;
    let required: BTreeSet<_> = entry.arguments.iter().map(String::as_str).collect();
    if let Some(name) = found.difference(&required).next() {
        return Err(invalid(&format!("unknown argument {name:?}")));
    }
    if let Some(name) = required.difference(&found).next() {
        return Err(invalid(&format!("missing argument {name:?}")));
    }
    Ok(Translation {
        key: &entry.key,
        source: &entry.source,
        pattern,
    })
}

fn at_input(contents: &str, offset: usize, message: impl std::fmt::Display) -> CatalogError {
    CatalogError::new(
        SourceLocation::at_offset(CATALOG_INPUT, contents, offset),
        message,
    )
}

fn generate(namespace: &str, translations: &BTreeMap<String, Vec<Translation<'_>>>) -> String {
    let mut output = String::from(
        "// Generated from i18n.locales.toml.\n\
         pub struct Catalog;\n\
         type Entries = &'static [(&'static str, &'static str, &'static str)];\n\
         const LOCALES: &[(&str, Entries)] = &[\n",
    );
    for (locale, translations) in translations {
        writeln!(output, "    ({locale:?}, &[").expect("writing to a String succeeds");
        for row in translations {
            writeln!(
                output,
                "        ({:?}, {:?}, {:?}),",
                row.key, row.source, row.pattern
            )
            .expect("writing to a String succeeds");
        }
        output.push_str("    ]),\n");
    }
    output.push_str("];\n\n");
    writeln!(output, "const NAMESPACE: &str = {namespace:?};")
        .expect("writing to a String succeeds");
    output.push_str(
        r"
impl foundation_i18n::Resolver for Catalog {
    fn pattern(
        &self,
        language: &str,
        message: foundation_i18n::MessageKey,
    ) -> Option<std::borrow::Cow<'_, str>> {
        if message.namespace() != NAMESPACE {
            return None;
        }

        let mut requested = language;
        loop {
            if let Some((_, entries)) = LOCALES
                .iter()
                .find(|(tag, _)| requested.eq_ignore_ascii_case(tag))
            {
                if let Ok(index) = entries.binary_search_by(|(key, _, _)| key.cmp(&message.id())) {
                    let (_, source, pattern) = entries[index];
                    if source == message.source() {
                        return Some(std::borrow::Cow::Borrowed(pattern));
                    }
                }
            }
            requested = requested.rsplit_once('-')?.0;
        }
    }
}
",
    );
    output
}
