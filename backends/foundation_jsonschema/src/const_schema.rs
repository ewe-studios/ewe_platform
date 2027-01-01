//! Compile-time JSON Schema definitions (`ConstSchema`).
//!
//! This module defines `const`-constructible JSON Schema types that work in
//! both `std` and `no_std + alloc` builds.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use serde_json::{Map, Number, Value};

use crate::draft::Draft;
use crate::error::{ValidationError, ValidationErrorBuilder, ValidationErrorKind};
use crate::paths::Location;

/// Primitive or compound JSON Schema type tag for `ConstSchema`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ConstType {
    /// JSON `null` value.
    Null,
    /// JSON boolean value.
    Boolean,
    /// JSON integer number.
    Integer,
    /// JSON floating-point or integer number.
    Number,
    /// JSON string value.
    String,
    /// JSON array value.
    Array,
    /// JSON object value.
    Object,
    /// Any JSON value (no `"type"` keyword emitted).
    Any,
}

impl ConstType {
    /// Return the JSON Schema `"type"` keyword string, or `None` for `Any`.
    #[must_use]
    pub const fn as_str(self) -> Option<&'static str> {
        match self {
            Self::Null => Some("null"),
            Self::Boolean => Some("boolean"),
            Self::Integer => Some("integer"),
            Self::Number => Some("number"),
            Self::String => Some("string"),
            Self::Array => Some("array"),
            Self::Object => Some("object"),
            Self::Any => None,
        }
    }
}

/// Named property definition inside a `ConstSchema` object.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConstProperty {
    /// Wire property name in the JSON object.
    pub name: &'static str,
    /// Schema for the property value.
    pub schema: &'static ConstSchema,
    /// Optional human-readable description for this property.
    pub description: Option<&'static str>,
}

impl ConstProperty {
    /// Create a property definition without a description.
    #[must_use]
    pub const fn new(name: &'static str, schema: &'static ConstSchema) -> Self {
        Self {
            name,
            schema,
            description: None,
        }
    }

    /// Attach a description to this property.
    #[must_use]
    pub const fn with_description(mut self, description: &'static str) -> Self {
        self.description = Some(description);
        self
    }
}

/// Compile-time JSON Schema definition.
///
/// Construct schemas with `const fn` builders and render them to
/// `serde_json::Value` for Draft 2020-12 or earlier drafts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConstSchema {
    /// JSON Schema `"type"` keyword.
    pub schema_type: ConstType,
    /// Optional `"title"` annotation.
    pub title: Option<&'static str>,
    /// Optional `"description"` annotation.
    pub description: Option<&'static str>,
    /// Object `"properties"` definitions.
    pub properties: &'static [ConstProperty],
    /// Object `"required"` property names.
    pub required: &'static [&'static str],
    /// Array `"items"` schema for homogeneous arrays or trailing tuple items.
    pub items: Option<&'static ConstSchema>,
    /// Draft 2020-12 `"prefixItems"` positional tuple schemas.
    pub prefix_items: &'static [ConstSchema],
    /// Object `"additionalProperties"` schema for map-like values.
    pub additional_properties: Option<&'static ConstSchema>,
    /// Optional boolean `"additionalProperties"` flag when no schema is set.
    pub additional_properties_allowed: Option<bool>,
    /// Composition `"oneOf"` subschemas.
    pub one_of: &'static [ConstSchema],
    /// Composition `"anyOf"` subschemas.
    pub any_of: &'static [ConstSchema],
    /// Composition `"allOf"` subschemas.
    pub all_of: &'static [ConstSchema],
    /// Optional `"format"` annotation.
    pub format: Option<&'static str>,
    /// Allowed string `"enum"` values.
    pub enum_values: &'static [&'static str],
    /// Single exact string `"const"` value.
    pub const_value: Option<&'static str>,
    /// Minimum string length (`"minLength"`).
    pub min_length: Option<u64>,
    /// Maximum string length (`"maxLength"`).
    pub max_length: Option<u64>,
    /// Minimum numeric value (`"minimum"`).
    pub minimum: Option<f64>,
    /// Maximum numeric value (`"maximum"`).
    pub maximum: Option<f64>,
    /// Minimum array length (`"minItems"`).
    pub min_items: Option<u64>,
    /// Maximum array length (`"maxItems"`).
    pub max_items: Option<u64>,
}

impl ConstSchema {
    /// Create a minimal schema with the given `ConstType`.
    #[must_use]
    pub const fn new(schema_type: ConstType) -> Self {
        Self {
            schema_type,
            title: None,
            description: None,
            properties: &[],
            required: &[],
            items: None,
            prefix_items: &[],
            additional_properties: None,
            additional_properties_allowed: None,
            one_of: &[],
            any_of: &[],
            all_of: &[],
            format: None,
            enum_values: &[],
            const_value: None,
            min_length: None,
            max_length: None,
            minimum: None,
            maximum: None,
            min_items: None,
            max_items: None,
        }
    }

    /// Create an object schema.
    #[must_use]
    pub const fn object() -> Self {
        Self::new(ConstType::Object)
    }

    /// Create a string schema.
    #[must_use]
    pub const fn string() -> Self {
        Self::new(ConstType::String)
    }

    /// Create an integer schema.
    #[must_use]
    pub const fn integer() -> Self {
        Self::new(ConstType::Integer)
    }

    /// Create a number schema.
    #[must_use]
    pub const fn number() -> Self {
        Self::new(ConstType::Number)
    }

    /// Create a boolean schema.
    #[must_use]
    pub const fn boolean() -> Self {
        Self::new(ConstType::Boolean)
    }

    /// Create a null schema.
    #[must_use]
    pub const fn null() -> Self {
        Self::new(ConstType::Null)
    }

    /// Create an unconstrained schema that accepts any JSON value.
    #[must_use]
    pub const fn any() -> Self {
        Self::new(ConstType::Any)
    }

    /// Create a homogeneous array schema.
    #[must_use]
    pub const fn array(items: &'static ConstSchema) -> Self {
        Self::new(ConstType::Array).with_items(items)
    }

    /// Create a fixed-length positional tuple schema.
    #[must_use]
    pub const fn tuple(prefix_items: &'static [ConstSchema]) -> Self {
        let len = prefix_items.len() as u64;
        Self::new(ConstType::Array)
            .with_prefix_items(prefix_items)
            .with_min_items(len)
            .with_max_items(len)
    }

    /// Create a `"oneOf"` composition schema.
    #[must_use]
    pub const fn one_of(variants: &'static [ConstSchema]) -> Self {
        let mut schema = Self::new(ConstType::Any);
        schema.one_of = variants;
        schema
    }

    /// Create an `"anyOf"` composition schema.
    #[must_use]
    pub const fn any_of(variants: &'static [ConstSchema]) -> Self {
        let mut schema = Self::new(ConstType::Any);
        schema.any_of = variants;
        schema
    }

    /// Create an `"allOf"` composition schema.
    #[must_use]
    pub const fn all_of(variants: &'static [ConstSchema]) -> Self {
        let mut schema = Self::new(ConstType::Any);
        schema.all_of = variants;
        schema
    }

    /// Set the `"title"` annotation.
    #[must_use]
    pub const fn with_title(mut self, title: &'static str) -> Self {
        self.title = Some(title);
        self
    }

    /// Set the `"description"` annotation.
    #[must_use]
    pub const fn with_description(mut self, description: &'static str) -> Self {
        self.description = Some(description);
        self
    }

    /// Set the object `"properties"`.
    #[must_use]
    pub const fn with_properties(mut self, properties: &'static [ConstProperty]) -> Self {
        self.properties = properties;
        self
    }

    /// Set the object `"required"` property names.
    #[must_use]
    pub const fn with_required(mut self, required: &'static [&'static str]) -> Self {
        self.required = required;
        self
    }

    /// Set the array `"items"` schema.
    #[must_use]
    pub const fn with_items(mut self, items: &'static ConstSchema) -> Self {
        self.items = Some(items);
        self
    }

    /// Set the array `"prefixItems"` positional schemas.
    #[must_use]
    pub const fn with_prefix_items(mut self, prefix_items: &'static [ConstSchema]) -> Self {
        self.prefix_items = prefix_items;
        self
    }

    /// Set the object `"additionalProperties"` schema.
    #[must_use]
    pub const fn with_additional_properties(mut self, schema: &'static ConstSchema) -> Self {
        self.additional_properties = Some(schema);
        self
    }

    /// Set the boolean `"additionalProperties"` flag.
    #[must_use]
    pub const fn with_additional_properties_allowed(mut self, allowed: bool) -> Self {
        self.additional_properties_allowed = Some(allowed);
        self
    }

    /// Set the `"format"` annotation.
    #[must_use]
    pub const fn with_format(mut self, format: &'static str) -> Self {
        self.format = Some(format);
        self
    }

    /// Set the allowed `"enum"` string values.
    #[must_use]
    pub const fn with_enum_values(mut self, values: &'static [&'static str]) -> Self {
        self.enum_values = values;
        self
    }

    /// Set the exact `"const"` string value.
    #[must_use]
    pub const fn with_const_value(mut self, value: &'static str) -> Self {
        self.const_value = Some(value);
        self
    }

    /// Set the `"minLength"` constraint.
    #[must_use]
    pub const fn with_min_length(mut self, min_length: u64) -> Self {
        self.min_length = Some(min_length);
        self
    }

    /// Set the `"maxLength"` constraint.
    #[must_use]
    pub const fn with_max_length(mut self, max_length: u64) -> Self {
        self.max_length = Some(max_length);
        self
    }

    /// Set the `"minimum"` numeric constraint.
    #[must_use]
    pub const fn with_minimum(mut self, minimum: f64) -> Self {
        self.minimum = Some(minimum);
        self
    }

    /// Set the `"maximum"` numeric constraint.
    #[must_use]
    pub const fn with_maximum(mut self, maximum: f64) -> Self {
        self.maximum = Some(maximum);
        self
    }

    /// Set the `"minItems"` array length constraint.
    #[must_use]
    pub const fn with_min_items(mut self, min_items: u64) -> Self {
        self.min_items = Some(min_items);
        self
    }

    /// Set the `"maxItems"` array length constraint.
    #[must_use]
    pub const fn with_max_items(mut self, max_items: u64) -> Self {
        self.max_items = Some(max_items);
        self
    }

    /// Render this schema as a Draft 2020-12 `serde_json::Value`.
    #[must_use]
    pub fn to_value(&self) -> Value {
        self.to_value_for_draft(Draft::Draft202012)
    }

    /// Render this schema as a `serde_json::Value` for the target `Draft`.
    ///
    /// Maps `prefix_items` to `"prefixItems"` on Draft 2020-12 and to
    /// `"items": [...]` (with trailing `items` as `"additionalItems"`) on
    /// earlier drafts.
    #[must_use]
    pub fn to_value_for_draft(&self, draft: Draft) -> Value {
        let mut map = Map::new();

        if let Some(type_str) = self.schema_type.as_str() {
            map.insert(String::from("type"), Value::String(String::from(type_str)));
        }

        if let Some(title) = self.title {
            map.insert(String::from("title"), Value::String(String::from(title)));
        }

        if let Some(description) = self.description {
            map.insert(
                String::from("description"),
                Value::String(String::from(description)),
            );
        }

        if let Some(format) = self.format {
            map.insert(String::from("format"), Value::String(String::from(format)));
        }

        if let Some(const_val) = self.const_value {
            if draft == Draft::Draft4 {
                map.insert(
                    String::from("enum"),
                    Value::Array(alloc::vec![Value::String(String::from(const_val))]),
                );
            } else {
                map.insert(
                    String::from("const"),
                    Value::String(String::from(const_val)),
                );
            }
        }

        if !self.enum_values.is_empty() {
            let values = self
                .enum_values
                .iter()
                .map(|v| Value::String(String::from(*v)))
                .collect();
            map.insert(String::from("enum"), Value::Array(values));
        }

        if let Some(min_len) = self.min_length {
            map.insert(String::from("minLength"), Value::Number(Number::from(min_len)));
        }

        if let Some(max_len) = self.max_length {
            map.insert(String::from("maxLength"), Value::Number(Number::from(max_len)));
        }

        if let Some(min) = self.minimum {
            if let Some(num) = Number::from_f64(min) {
                map.insert(String::from("minimum"), Value::Number(num));
            }
        }

        if let Some(max) = self.maximum {
            if let Some(num) = Number::from_f64(max) {
                map.insert(String::from("maximum"), Value::Number(num));
            }
        }

        if let Some(min_items) = self.min_items {
            map.insert(
                String::from("minItems"),
                Value::Number(Number::from(min_items)),
            );
        }

        if let Some(max_items) = self.max_items {
            map.insert(
                String::from("maxItems"),
                Value::Number(Number::from(max_items)),
            );
        }

        self.insert_object_keywords(&mut map, draft);
        self.insert_array_keywords(&mut map, draft);
        self.insert_composition_keywords(&mut map, draft);

        Value::Object(map)
    }

    fn insert_object_keywords(&self, map: &mut Map<String, Value>, draft: Draft) {
        if !self.properties.is_empty() {
            let mut props = Map::new();
            for prop in self.properties {
                let mut prop_val = prop.schema.to_value_for_draft(draft);
                if let Some(desc) = prop.description {
                    if let Value::Object(ref mut obj) = prop_val {
                        obj.insert(
                            String::from("description"),
                            Value::String(String::from(desc)),
                        );
                    }
                }
                props.insert(String::from(prop.name), prop_val);
            }
            map.insert(String::from("properties"), Value::Object(props));
        }

        if !self.required.is_empty() {
            let req = self
                .required
                .iter()
                .map(|r| Value::String(String::from(*r)))
                .collect();
            map.insert(String::from("required"), Value::Array(req));
        } else if self.schema_type == ConstType::Object
            && !self.properties.is_empty()
            && draft != Draft::Draft4
        {
            map.insert(String::from("required"), Value::Array(Vec::new()));
        }

        if let Some(add_schema) = self.additional_properties {
            map.insert(
                String::from("additionalProperties"),
                add_schema.to_value_for_draft(draft),
            );
        } else if let Some(allowed) = self.additional_properties_allowed {
            map.insert(String::from("additionalProperties"), Value::Bool(allowed));
        }
    }

    fn insert_array_keywords(&self, map: &mut Map<String, Value>, draft: Draft) {
        match draft {
            Draft::Draft202012 => {
                if !self.prefix_items.is_empty() {
                    let prefix = self
                        .prefix_items
                        .iter()
                        .map(|s| s.to_value_for_draft(draft))
                        .collect();
                    map.insert(String::from("prefixItems"), Value::Array(prefix));
                }
                if let Some(items) = self.items {
                    map.insert(String::from("items"), items.to_value_for_draft(draft));
                }
            }
            Draft::Draft4 | Draft::Draft6 | Draft::Draft7 | Draft::Draft201909 => {
                if !self.prefix_items.is_empty() {
                    let prefix = self
                        .prefix_items
                        .iter()
                        .map(|s| s.to_value_for_draft(draft))
                        .collect();
                    map.insert(String::from("items"), Value::Array(prefix));
                    if let Some(trailing) = self.items {
                        map.insert(
                            String::from("additionalItems"),
                            trailing.to_value_for_draft(draft),
                        );
                    }
                } else if let Some(items) = self.items {
                    map.insert(String::from("items"), items.to_value_for_draft(draft));
                }
            }
        }
    }

    fn insert_composition_keywords(&self, map: &mut Map<String, Value>, draft: Draft) {
        if !self.one_of.is_empty() {
            let variants = self
                .one_of
                .iter()
                .map(|s| s.to_value_for_draft(draft))
                .collect();
            map.insert(String::from("oneOf"), Value::Array(variants));
        }

        if !self.any_of.is_empty() {
            let variants = self
                .any_of
                .iter()
                .map(|s| s.to_value_for_draft(draft))
                .collect();
            map.insert(String::from("anyOf"), Value::Array(variants));
        }

        if !self.all_of.is_empty() {
            let variants = self
                .all_of
                .iter()
                .map(|s| s.to_value_for_draft(draft))
                .collect();
            map.insert(String::from("allOf"), Value::Array(variants));
        }
    }

    /// Check that this schema definition is structurally valid.
    ///
    /// # Errors
    ///
    /// Returns a `ValidationError` if bounds are inverted, non-finite, or if
    /// duplicate property, required, or enum names exist.
    pub fn validate_definition(&self) -> Result<(), ValidationError> {
        self.check_numeric_and_length_bounds()?;
        self.check_duplicates()?;

        for prop in self.properties {
            prop.schema.validate_definition()?;
        }
        if let Some(items) = self.items {
            items.validate_definition()?;
        }
        for prefix in self.prefix_items {
            prefix.validate_definition()?;
        }
        if let Some(additional) = self.additional_properties {
            additional.validate_definition()?;
        }
        for sub in self.one_of {
            sub.validate_definition()?;
        }
        for sub in self.any_of {
            sub.validate_definition()?;
        }
        for sub in self.all_of {
            sub.validate_definition()?;
        }

        Ok(())
    }

    fn check_numeric_and_length_bounds(&self) -> Result<(), ValidationError> {
        if let (Some(min), Some(max)) = (self.min_length, self.max_length) {
            if min > max {
                return Err(schema_error(format!(
                    "minLength ({min}) exceeds maxLength ({max})"
                )));
            }
        }

        if let Some(min) = self.minimum {
            if !min.is_finite() {
                return Err(schema_error(String::from("minimum must be finite")));
            }
        }

        if let Some(max) = self.maximum {
            if !max.is_finite() {
                return Err(schema_error(String::from("maximum must be finite")));
            }
        }

        if let (Some(min), Some(max)) = (self.minimum, self.maximum) {
            if min > max {
                return Err(schema_error(format!(
                    "minimum ({min}) exceeds maximum ({max})"
                )));
            }
        }

        if let (Some(min), Some(max)) = (self.min_items, self.max_items) {
            if min > max {
                return Err(schema_error(format!(
                    "minItems ({min}) exceeds maxItems ({max})"
                )));
            }
        }

        Ok(())
    }

    fn check_duplicates(&self) -> Result<(), ValidationError> {
        for (idx, prop) in self.properties.iter().enumerate() {
            for other in &self.properties[idx + 1..] {
                if prop.name == other.name {
                    return Err(schema_error(format!(
                        "duplicate property name '{}'",
                        prop.name
                    )));
                }
            }
        }

        for (idx, req) in self.required.iter().enumerate() {
            for other in &self.required[idx + 1..] {
                if req == other {
                    return Err(schema_error(format!(
                        "duplicate required property '{req}'"
                    )));
                }
            }
        }

        for (idx, val) in self.enum_values.iter().enumerate() {
            for other in &self.enum_values[idx + 1..] {
                if val == other {
                    return Err(schema_error(format!("duplicate enum value '{val}'")));
                }
            }
        }

        Ok(())
    }
}

fn schema_error(reason: String) -> ValidationError {
    ValidationErrorBuilder::new(Location::new(), Location::new())
        .build(ValidationErrorKind::Schema { reason })
}
