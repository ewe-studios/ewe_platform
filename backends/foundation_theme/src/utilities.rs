//! A native theme manifest maps each supported utility to its drawing property.
#[cfg(feature = "native-manifest")]
use crate::{auto_dark, GeneratedTheme};
#[cfg(feature = "native-manifest")]
use alloc::{collections::BTreeMap, format, string::String};

pub(super) const PORTABLE_LAYOUT_UTILITIES: &[(&str, &str, &str)] = &[
    ("justify-center", "justify-content", "center"),
    ("max-w-full", "max-width", "100%"),
    ("max-h-full", "max-height", "100%"),
];

/// The property values for each named utility, in light and dark order.
#[cfg(feature = "native-manifest")]
pub type NativeUtilities = BTreeMap<String, BTreeMap<&'static str, [String; 2]>>;

/// The resolved native style values, including property names supplied in a manifest.
#[cfg(feature = "native-manifest")]
pub type NativeStyleValues = BTreeMap<String, BTreeMap<String, [String; 2]>>;

pub(super) fn shared_utilities(category: &str) -> &'static [(&'static str, &'static str)] {
    match category {
        "color" => &[
            ("text", "color"),
            ("bg", "background"),
            ("border", "border-color"),
        ],
        "padding" | "spacing" => &[("p", "padding")],
        "font-size" => &[("text", "font-size")],
        "radius" => &[("rounded", "border-radius")],
        "line-height" => &[("leading", "line-height")],
        _ => &[],
    }
}

#[cfg(feature = "native-manifest")]
impl GeneratedTheme {
    /// Add the named light and dark style values from a native theme manifest.
    ///
    /// # Errors
    /// The manifest must contain a map of classes and property value pairs.
    pub fn with_native_manifest(mut self, manifest: &str) -> Result<Self, serde_json::Error> {
        self.native_styles = Some(serde_json::from_str(manifest)?);
        Ok(self)
    }

    /// Export the same light and dark utility values that the browser stylesheet uses.
    /// Each entry has a property name, a light value, and a dark value.
    ///
    /// # Panics
    /// Serialization to a string cannot fail for this map of string keys and values.
    #[must_use]
    pub fn native_manifest(&self) -> String {
        serde_json::to_string(&self.native_style_values())
            .expect("A map of strings always has a JSON representation")
    }

    /// Resolve the generated utility values with the library's static property names.
    #[must_use]
    pub fn native_utilities(&self) -> NativeUtilities {
        let mut entries = BTreeMap::new();
        for token in self.tokens() {
            let mappings = shared_utilities(&token.category);
            let dark = if token.category == "color" {
                token
                    .dark
                    .as_deref()
                    .map(String::from)
                    .or_else(|| auto_dark(&token.light))
            } else {
                None
            };
            for (prefix, property) in mappings {
                entries
                    .entry(format!("{prefix}-{}", token.name))
                    .or_insert_with(BTreeMap::new)
                    .insert(
                        *property,
                        [
                            String::from(token.light.as_ref()),
                            dark.clone()
                                .unwrap_or_else(|| String::from(token.light.as_ref())),
                        ],
                    );
            }
        }
        for &(class, property, value) in PORTABLE_LAYOUT_UTILITIES {
            entries
                .entry(String::from(class))
                .or_default()
                .insert(property, [String::from(value), String::from(value)]);
        }
        entries
    }

    /// Resolve the generated utility values and apply any application manifest overrides.
    #[must_use]
    pub fn native_style_values(&self) -> NativeStyleValues {
        let mut entries: NativeStyleValues = self
            .native_utilities()
            .into_iter()
            .map(|(class, properties)| {
                let owned = properties
                    .into_iter()
                    .map(|(property, values)| (String::from(property), values))
                    .collect();
                (class, owned)
            })
            .collect();
        if let Some(styles) = &self.native_styles {
            for (class, properties) in styles {
                entries
                    .entry(class.clone())
                    .or_default()
                    .extend(properties.clone());
            }
        }
        entries
    }
}
