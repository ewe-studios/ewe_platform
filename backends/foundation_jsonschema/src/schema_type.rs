//! Schema generation (`JsonSchema`) and compile-time validation (`Validatable`).

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use serde_json::Value;

use crate::const_schema::ConstSchema;
use crate::draft::Draft;
use crate::error::ValidationError;
use crate::options::ValidationOptions;

/// Generate a standard JSON Schema representation for a Rust type.
///
/// Implemented automatically via `#[derive(JsonSchema)]` in `foundation_macros`.
pub trait JsonSchema {
    /// Returns the JSON Schema for this type as a `serde_json::Value`.
    fn json_schema() -> Value;
}

/// Associate a compile-time `ConstSchema` with a Rust type and validate JSON values.
pub trait Validatable {
    /// Compile-time JSON Schema definition for this type.
    const SCHEMA: ConstSchema;

    /// Validate a `serde_json::Value` against `Self::SCHEMA`.
    ///
    /// # Errors
    ///
    /// Returns all validation errors when the input does not match `Self::SCHEMA`.
    fn validate_value(input: &Value) -> Result<(), Vec<ValidationError>> {
        validate_const_schema(&Self::SCHEMA, input)
    }
}

/// Validate a JSON instance against a `ConstSchema`.
///
/// # Errors
///
/// Returns schema compilation errors or all instance validation errors.
pub fn validate_const_schema(
    schema: &ConstSchema,
    input: &Value,
) -> Result<(), Vec<ValidationError>> {
    let rendered = schema.to_value_for_draft(Draft::Draft202012);
    let validator = match ValidationOptions::new()
        .with_draft(Draft::Draft202012)
        .build(&rendered)
    {
        Ok(v) => v,
        Err(err) => return Err(alloc::vec![err]),
    };

    let errors: Vec<ValidationError> = validator.iter_errors(input).collect();
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

macro_rules! impl_validatable_primitive {
    ($ty:ty, $schema:expr) => {
        impl Validatable for $ty {
            const SCHEMA: ConstSchema = $schema;
        }

        impl JsonSchema for $ty {
            fn json_schema() -> Value {
                <Self as Validatable>::SCHEMA.to_value()
            }
        }
    };
}

impl_validatable_primitive!((), ConstSchema::null());
impl_validatable_primitive!(bool, ConstSchema::boolean());
impl_validatable_primitive!(
    i8,
    ConstSchema::integer()
        .with_format("int8")
        .with_minimum(i8::MIN as f64)
        .with_maximum(i8::MAX as f64)
);
impl_validatable_primitive!(
    i16,
    ConstSchema::integer()
        .with_format("int16")
        .with_minimum(i16::MIN as f64)
        .with_maximum(i16::MAX as f64)
);
impl_validatable_primitive!(
    i32,
    ConstSchema::integer()
        .with_format("int32")
        .with_minimum(i32::MIN as f64)
        .with_maximum(i32::MAX as f64)
);
impl_validatable_primitive!(i64, ConstSchema::integer().with_format("int64"));
impl_validatable_primitive!(isize, ConstSchema::integer().with_format("int64"));
impl_validatable_primitive!(
    u8,
    ConstSchema::integer()
        .with_format("uint8")
        .with_minimum(0.0)
        .with_maximum(u8::MAX as f64)
);
impl_validatable_primitive!(
    u16,
    ConstSchema::integer()
        .with_format("uint16")
        .with_minimum(0.0)
        .with_maximum(u16::MAX as f64)
);
impl_validatable_primitive!(
    u32,
    ConstSchema::integer()
        .with_format("uint32")
        .with_minimum(0.0)
        .with_maximum(u32::MAX as f64)
);
impl_validatable_primitive!(
    u64,
    ConstSchema::integer()
        .with_format("uint64")
        .with_minimum(0.0)
);
impl_validatable_primitive!(
    usize,
    ConstSchema::integer()
        .with_format("uint64")
        .with_minimum(0.0)
);
impl_validatable_primitive!(f32, ConstSchema::number().with_format("float32"));
impl_validatable_primitive!(f64, ConstSchema::number().with_format("float64"));
impl_validatable_primitive!(String, ConstSchema::string());
impl_validatable_primitive!(&str, ConstSchema::string());
impl_validatable_primitive!(Value, ConstSchema::any());

impl<T: Validatable> Validatable for Option<T> {
    const SCHEMA: ConstSchema = T::SCHEMA;

    fn validate_value(input: &Value) -> Result<(), Vec<ValidationError>> {
        if input.is_null() {
            Ok(())
        } else {
            T::validate_value(input)
        }
    }
}

impl<T: Validatable> JsonSchema for Option<T> {
    fn json_schema() -> Value {
        <Self as Validatable>::SCHEMA.to_value()
    }
}

impl<T: Validatable> Validatable for Vec<T> {
    const SCHEMA: ConstSchema = ConstSchema::array(&T::SCHEMA);
}

impl<T: Validatable> JsonSchema for Vec<T> {
    fn json_schema() -> Value {
        <Self as Validatable>::SCHEMA.to_value()
    }
}

impl<V: Validatable> Validatable for BTreeMap<String, V> {
    const SCHEMA: ConstSchema = ConstSchema::object().with_additional_properties(&V::SCHEMA);
}

impl<V: Validatable> JsonSchema for BTreeMap<String, V> {
    fn json_schema() -> Value {
        <Self as Validatable>::SCHEMA.to_value()
    }
}

#[cfg(feature = "std")]
impl<V: Validatable, S> Validatable for std::collections::HashMap<String, V, S> {
    const SCHEMA: ConstSchema = ConstSchema::object().with_additional_properties(&V::SCHEMA);
}

#[cfg(feature = "std")]
impl<V: Validatable, S> JsonSchema for std::collections::HashMap<String, V, S> {
    fn json_schema() -> Value {
        <Self as Validatable>::SCHEMA.to_value()
    }
}

macro_rules! impl_validatable_tuple {
    ($( $name:ident ),+ $(,)?) => {
        impl<$( $name: Validatable ),+> Validatable for ($( $name, )+) {
            const SCHEMA: ConstSchema = ConstSchema::tuple(&[ $( $name::SCHEMA ),+ ]);
        }

        impl<$( $name: Validatable ),+> JsonSchema for ($( $name, )+) {
            fn json_schema() -> Value {
                <Self as Validatable>::SCHEMA.to_value()
            }
        }
    };
}

impl_validatable_tuple!(T0);
impl_validatable_tuple!(T0, T1);
impl_validatable_tuple!(T0, T1, T2);
impl_validatable_tuple!(T0, T1, T2, T3);
impl_validatable_tuple!(T0, T1, T2, T3, T4);
impl_validatable_tuple!(T0, T1, T2, T3, T4, T5);
