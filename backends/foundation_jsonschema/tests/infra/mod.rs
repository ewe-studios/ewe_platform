//! Shared acceptance test driver for `ConstSchema` and `Validatable`.

use foundation_jsonschema::{ConstSchema, Draft, ValidationError};
use serde_json::Value;

/// Drives schema rendering, structural checks, and value validation.
pub struct ConstSchemaDriver;

impl ConstSchemaDriver {
    /// Render a `ConstSchema` using the default Draft 2020-12 format.
    #[must_use]
    pub fn render_default(schema: &ConstSchema) -> Value {
        schema.to_value()
    }

    /// Render a `ConstSchema` for a specific JSON Schema draft.
    #[must_use]
    pub fn render_for_draft(schema: &ConstSchema, draft: Draft) -> Value {
        schema.to_value_for_draft(draft)
    }

    /// Validate the structure of a `ConstSchema` definition.
    pub fn check_definition(schema: &ConstSchema) -> Result<(), ValidationError> {
        schema.validate_definition()
    }

    /// Validate a JSON instance against a `ConstSchema`.
    pub fn validate_instance(
        schema: &ConstSchema,
        instance: &Value,
    ) -> Result<(), Vec<ValidationError>> {
        foundation_jsonschema::validate_const_schema(schema, instance)
    }
}
