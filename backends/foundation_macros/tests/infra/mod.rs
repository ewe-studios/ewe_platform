//! Shared acceptance driver for `#[derive(JsonSchema)]` scenarios.

use foundation_jsonschema::{JsonSchema, Validatable, ValidationError};
use serde::Serialize;
use serde_json::Value;

/// Drives schema generation and validation for derived types.
pub struct DeriveSchemaDriver;

impl DeriveSchemaDriver {
    /// Return the JSON Schema value for type `T`.
    #[must_use]
    pub fn schema_of<T: JsonSchema>() -> Value {
        T::json_schema()
    }

    /// Check that `T::SCHEMA` has a valid definition.
    pub fn check_definition<T: Validatable>() -> Result<(), ValidationError> {
        T::SCHEMA.validate_definition()
    }

    /// Validate a raw JSON value against `T::SCHEMA`.
    pub fn validate_json<T: Validatable>(value: &Value) -> Result<(), Vec<ValidationError>> {
        T::validate_value(value)
    }

    /// Serialize a Rust value and validate it against `T::SCHEMA`.
    pub fn validate_roundtrip<T: Serialize + Validatable>(
        value: &T,
    ) -> Result<(), Vec<ValidationError>> {
        let json = serde_json::to_value(value).expect("serialize value to JSON");
        T::validate_value(&json)
    }
}
