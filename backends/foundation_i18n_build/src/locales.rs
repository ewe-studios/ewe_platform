use std::{
    borrow::Cow,
    collections::{btree_map::Entry, BTreeMap, BTreeSet},
    fmt::{self, Write as _},
    fs,
    path::Path,
};

use foundation_i18n::pattern_arguments;
use serde::{de::DeserializeOwned, Deserialize};
use serde_json::value::RawValue;
use toml::Spanned;
use unic_langid::LanguageIdentifier;

use crate::{
    CatalogError, IndexedMessage, PackageIndex, SourceLocation, FORMAT_VERSION,
    JSON_LOCALES_OUTPUT, TOML_LOCALES_OUTPUT,
};

const DEFAULT_LOCALES: [&str; 5] = ["en", "fr", "ja", "yue", "zh"];

type MessageKeys<'a> = BTreeMap<&'a str, &'a IndexedMessage>;
type LocaleMap<'a> = BTreeMap<&'a str, BTreeMap<String, Cow<'a, str>>>;
type TomlRow = BTreeMap<String, Spanned<toml::Value>>;

#[derive(Deserialize)]
struct TomlFormat {
    version: Option<toml::Value>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LegacyCatalog {
    version: Spanned<u32>,
    #[serde(default)]
    locales: BTreeMap<String, Spanned<TomlRow>>,
}

pub(crate) struct CatalogOutputs {
    pub(crate) resolver: String,
    pub(crate) toml: String,
    pub(crate) json: String,
}

pub(crate) fn compile(
    root: &Path,
    out_dir: &Path,
    index: &PackageIndex,
) -> Result<CatalogOutputs, CatalogError> {
    let messages = output_keys(index)?;
    let mut translations: LocaleMap<'_> =
        messages.keys().map(|&key| (key, BTreeMap::new())).collect();

    if let Some(file) = catalog_input(root)? {
        let contents = fs::read_to_string(root.join(file))
            .map_err(|error| CatalogError::at_file(file, error))?;
        let input = Input {
            file,
            contents: &contents,
        };
        match file {
            TOML_LOCALES_OUTPUT => input.read_toml(&messages, &mut translations)?,
            _ => input.read_json(&messages, &mut translations)?,
        }
    }
    for (&key, row) in &mut translations {
        for tag in DEFAULT_LOCALES {
            row.entry(tag.to_owned())
                .or_insert_with(|| Cow::Borrowed(messages[key].source.as_str()));
        }
    }

    let resolver = generate(&index.namespace, &messages, &translations);
    let toml = toml::to_string_pretty(&translations).map_err(|error| {
        CatalogError::at_file(out_dir.join(TOML_LOCALES_OUTPUT).display(), error)
    })?;
    let mut json = serde_json::to_string_pretty(&translations).map_err(|error| {
        CatalogError::at_file(out_dir.join(JSON_LOCALES_OUTPUT).display(), error)
    })?;
    json.push('\n');
    Ok(CatalogOutputs {
        resolver,
        toml,
        json,
    })
}

fn catalog_input(root: &Path) -> Result<Option<&'static str>, CatalogError> {
    let toml = root.join(TOML_LOCALES_OUTPUT);
    let json = root.join(JSON_LOCALES_OUTPUT);
    let exists = |path: &Path| {
        path.try_exists()
            .map_err(|error| CatalogError::at_file(path.display(), error))
    };
    match (exists(&toml)?, exists(&json)?) {
        (true, true) => Err(CatalogError::at_file(
            toml.display(),
            format_args!(
                "conflicting catalog inputs: {} and {}",
                toml.display(),
                json.display()
            ),
        )),
        (true, false) => Ok(Some(TOML_LOCALES_OUTPUT)),
        (false, true) => Ok(Some(JSON_LOCALES_OUTPUT)),
        (false, false) => Ok(None),
    }
}

fn output_keys(index: &PackageIndex) -> Result<MessageKeys<'_>, CatalogError> {
    let mut counts = BTreeMap::new();
    for message in &index.messages {
        *counts.entry(message.source.as_str()).or_insert(0) += 1;
    }
    let mut messages: MessageKeys<'_> = BTreeMap::new();
    for message in &index.messages {
        let key = if counts[message.source.as_str()] == 1 {
            message.source.as_str()
        } else {
            message.key.as_str()
        };
        if let Some(previous) = messages.insert(key, message) {
            return Err(CatalogError::new(
                message.locations[0].clone(),
                format_args!(
                    "ambiguous output key {key:?} for {:?} and {:?}",
                    previous.key, message.key
                ),
            ));
        }
    }
    Ok(messages)
}

struct Input<'a> {
    file: &'static str,
    contents: &'a str,
}

impl<'a> Input<'a> {
    fn error(&self, offset: usize, message: impl fmt::Display) -> CatalogError {
        CatalogError::new(
            SourceLocation::at_offset(self.file, self.contents, offset),
            message,
        )
    }

    fn toml<T: DeserializeOwned>(&self) -> Result<T, CatalogError> {
        toml::from_str(self.contents).map_err(|error: toml::de::Error| {
            self.error(error.span().map_or(0, |span| span.start), error.message())
        })
    }

    fn json<T: Deserialize<'a>>(
        &self,
        data: &'a str,
        context: impl fmt::Display,
    ) -> Result<T, CatalogError> {
        serde_json::from_str(data).map_err(|error| {
            let line_offset: usize = data
                .split_inclusive('\n')
                .take(error.line().saturating_sub(1))
                .map(str::len)
                .sum();
            let offset = self.json_offset(data) + line_offset + error.column().saturating_sub(1);
            self.error(offset, format_args!("{context}: {error}"))
        })
    }

    fn toml_pattern(
        &self,
        locale: &str,
        key: &str,
        pattern: Spanned<toml::Value>,
    ) -> Result<(String, usize), CatalogError> {
        let offset = pattern.span().start;
        let toml::Value::String(pattern) = pattern.into_inner() else {
            return Err(self.error(
                offset,
                format_args!("locale {locale:?}, key {key:?}: expected a translation string"),
            ));
        };
        Ok((pattern, offset))
    }

    fn json_offset(&self, data: &str) -> usize {
        // A borrowed raw value points into the input string.
        data.as_ptr() as usize - self.contents.as_ptr() as usize
    }

    fn read_toml<'index>(
        &self,
        messages: &MessageKeys<'index>,
        translations: &mut LocaleMap<'index>,
    ) -> Result<(), CatalogError> {
        let format: TomlFormat = self.toml()?;
        if format.version.is_some_and(|version| !version.is_table()) {
            return self.read_legacy(messages, translations);
        }
        let catalog: BTreeMap<String, Spanned<TomlRow>> = self.toml()?;
        for (key, row) in catalog {
            let offset = row.span().start;
            let fields = row.into_inner().into_iter().map(|(locale, pattern)| {
                let (pattern, offset) = self.toml_pattern(&locale, &key, pattern)?;
                Ok((locale, pattern, offset))
            });
            self.read_row(&key, offset, fields, messages, translations)?;
        }
        Ok(())
    }

    fn read_json<'index>(
        &self,
        messages: &MessageKeys<'index>,
        translations: &mut LocaleMap<'index>,
    ) -> Result<(), CatalogError> {
        let JsonMap(catalog) = self.json(self.contents, "catalog")?;
        for (key, row) in catalog {
            let JsonMap(entries) = self.json(row.get(), format_args!("key {key:?}"))?;
            let fields = entries.into_iter().map(|(locale, pattern)| {
                let data = pattern.get();
                let pattern = self.json(data, format_args!("locale {locale:?}, key {key:?}"))?;
                Ok((locale, pattern, self.json_offset(data)))
            });
            self.read_row(
                &key,
                self.json_offset(row.get()),
                fields,
                messages,
                translations,
            )?;
        }
        Ok(())
    }

    fn read_row<'index>(
        &self,
        key: &str,
        offset: usize,
        fields: impl IntoIterator<Item = Result<(String, String, usize), CatalogError>>,
        messages: &MessageKeys<'index>,
        translations: &mut LocaleMap<'index>,
    ) -> Result<(), CatalogError> {
        let (&output_key, &entry) = messages
            .get_key_value(key)
            .ok_or_else(|| self.error(offset, format_args!("unknown key {key:?}")))?;
        let mut row = BTreeMap::new();
        for field in fields {
            let (locale, pattern, offset) = field?;
            let tag = canonical_locale(&locale).ok_or_else(|| {
                self.error(
                    offset,
                    format_args!("invalid locale {locale:?} for key {key:?}"),
                )
            })?;
            self.validate_pattern(entry, &locale, key, &pattern, offset)?;
            if row.insert(tag, Cow::Owned(pattern)).is_some() {
                return Err(self.error(
                    offset,
                    format_args!("duplicate locale {locale:?} for key {key:?}"),
                ));
            }
        }
        translations.insert(output_key, row);
        Ok(())
    }

    fn read_legacy<'index>(
        &self,
        messages: &MessageKeys<'index>,
        translations: &mut LocaleMap<'index>,
    ) -> Result<(), CatalogError> {
        let catalog: LegacyCatalog = self.toml()?;
        if *catalog.version.get_ref() != FORMAT_VERSION {
            return Err(self.error(catalog.version.span().start, "unsupported catalog version"));
        }
        let by_id: BTreeMap<_, _> = messages
            .iter()
            .map(|(&key, &message)| (message.key.as_str(), (key, message)))
            .collect();
        let mut locales = BTreeSet::new();
        for (locale, table) in catalog.locales {
            let offset = table.span().start;
            let tag = canonical_locale(&locale)
                .ok_or_else(|| self.error(offset, format_args!("invalid locale {locale:?}")))?;
            if !locales.insert(tag.clone()) {
                return Err(self.error(offset, format_args!("duplicate locale {locale:?}")));
            }
            for (id, pattern) in table.into_inner() {
                let (pattern, offset) = self.toml_pattern(&locale, &id, pattern)?;
                let &(key, entry) = by_id.get(id.as_str()).ok_or_else(|| {
                    self.error(
                        offset,
                        format_args!("locale {locale:?}, key {id:?}: unknown key"),
                    )
                })?;
                self.validate_pattern(entry, &locale, &id, &pattern, offset)?;
                translations
                    .entry(key)
                    .or_default()
                    .insert(tag.clone(), Cow::Owned(pattern));
            }
        }
        Ok(())
    }

    fn validate_pattern(
        &self,
        entry: &IndexedMessage,
        locale: &str,
        key: &str,
        pattern: &str,
        offset: usize,
    ) -> Result<(), CatalogError> {
        let invalid = |reason: &str| {
            self.error(
                offset,
                format_args!("locale {locale:?}, key {key:?}: {reason}"),
            )
        };
        let found = pattern_arguments(pattern)
            .map_err(|error| invalid(&format!("malformed translation pattern: {error}")))?;
        let required: BTreeSet<_> = entry.arguments.iter().map(String::as_str).collect();
        if let Some(name) = found.difference(&required).next() {
            return Err(invalid(&format!("unknown argument {name:?}")));
        }
        if let Some(name) = required.difference(&found).next() {
            return Err(invalid(&format!("missing argument {name:?}")));
        }
        Ok(())
    }
}

fn canonical_locale(locale: &str) -> Option<String> {
    locale
        .parse::<LanguageIdentifier>()
        .ok()
        .filter(|_| !locale.contains('_'))
        .map(|language| language.to_string())
}

/// Reads raw values so diagnostics can identify their positions in the input.
struct JsonMap<'a>(BTreeMap<String, &'a RawValue>);

impl<'de> Deserialize<'de> for JsonMap<'de> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Object;
        impl<'de> serde::de::Visitor<'de> for Object {
            type Value = JsonMap<'de>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a catalog object")
            }

            fn visit_map<A: serde::de::MapAccess<'de>>(
                self,
                mut object: A,
            ) -> Result<Self::Value, A::Error> {
                let mut entries = BTreeMap::new();
                while let Some(key) = object.next_key::<String>()? {
                    match entries.entry(key) {
                        Entry::Vacant(entry) => {
                            entry.insert(object.next_value::<&RawValue>()?);
                        }
                        Entry::Occupied(entry) => {
                            return Err(serde::de::Error::custom(format_args!(
                                "duplicate key {:?}",
                                entry.key()
                            )));
                        }
                    }
                }
                Ok(JsonMap(entries))
            }
        }
        deserializer.deserialize_map(Object)
    }
}

fn generate(namespace: &str, messages: &MessageKeys<'_>, translations: &LocaleMap<'_>) -> String {
    let mut output = String::from(
        "// Generated from the package translation catalog.\n\
         pub struct Catalog;\n\n\
         type Translations = &'static [(&'static str, &'static str)];\n\n\
         const MESSAGES: &[(&str, &str, Translations)] = &[\n",
    );
    let mut rows: Vec<_> = messages
        .iter()
        .map(|(&key, message)| (&message.source, &message.key, &translations[key]))
        .collect();
    rows.sort_unstable_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)));
    for (source, id, row) in rows {
        writeln!(output, "    ({source:?}, {id:?}, &[").expect("writing to a String succeeds");
        for (locale, pattern) in row {
            writeln!(output, "        ({locale:?}, {pattern:?}),")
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

        let index = MESSAGES
            .binary_search_by_key(&(message.source(), message.id()), |(source, key, _)| {
                (*source, *key)
            })
            .ok()?;
        let (_, _, translations) = MESSAGES[index];
        let mut requested = language;
        loop {
            if let Some((_, pattern)) = translations
                .iter()
                .find(|(tag, _)| requested.eq_ignore_ascii_case(tag))
            {
                return Some(std::borrow::Cow::Borrowed(pattern));
            }
            requested = requested.rsplit_once('-')?.0;
        }
    }
}
",
    );
    output
}
