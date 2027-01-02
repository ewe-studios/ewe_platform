//! Unit tests covering `ConstSchema`, `ConstProperty`, `ConstType`, and `Validatable`.

use std::collections::BTreeMap;
#[cfg(feature = "std")]
use std::collections::HashMap;

use foundation_jsonschema::{
    validate_const_schema, ConstProperty, ConstSchema, ConstType, Draft, JsonSchema, Validatable,
};
use serde_json::{json, Value};

#[test]
fn const_type_as_str_covers_all_variants() {
    assert_eq!(ConstType::Null.as_str(), Some("null"));
    assert_eq!(ConstType::Boolean.as_str(), Some("boolean"));
    assert_eq!(ConstType::Integer.as_str(), Some("integer"));
    assert_eq!(ConstType::Number.as_str(), Some("number"));
    assert_eq!(ConstType::String.as_str(), Some("string"));
    assert_eq!(ConstType::Array.as_str(), Some("array"));
    assert_eq!(ConstType::Object.as_str(), Some("object"));
    assert_eq!(ConstType::Any.as_str(), None);
}

#[test]
fn const_schema_builders_and_draft_rendering() {
    const STRICT_OBJ: ConstSchema = ConstSchema::object()
        .with_title("Strict")
        .with_description("Strict object")
        .with_properties(&[ConstProperty::new(
            "kind",
            &ConstSchema::string().with_const_value("fixed"),
        )
        .with_description("Kind tag")])
        .with_required(&[])
        .with_additional_properties_allowed(false);
    const COMPOSED: ConstSchema = ConstSchema::any_of(&[
        ConstSchema::string().with_enum_values(&["a", "b"]),
        ConstSchema::all_of(&[ConstSchema::integer().with_minimum(0.0).with_maximum(10.0)]),
    ]);

    let d2020 = STRICT_OBJ.to_value_for_draft(Draft::Draft202012);
    assert_eq!(d2020["title"], "Strict");
    assert_eq!(d2020["description"], "Strict object");
    assert_eq!(d2020["properties"]["kind"]["const"], "fixed");
    assert_eq!(d2020["properties"]["kind"]["description"], "Kind tag");
    assert_eq!(d2020["required"], json!([]));
    assert_eq!(d2020["additionalProperties"], false);

    let d4 = STRICT_OBJ.to_value_for_draft(Draft::Draft4);
    assert_eq!(d4["properties"]["kind"]["enum"], json!(["fixed"]));
    assert!(d4["properties"]["kind"].get("const").is_none());
    assert!(d4.get("required").is_none());

    let composed_val = COMPOSED.to_value();
    assert_eq!(composed_val["anyOf"][0]["enum"], json!(["a", "b"]));
    assert_eq!(composed_val["anyOf"][1]["allOf"][0]["minimum"], 0.0);
    assert_eq!(composed_val["anyOf"][1]["allOf"][0]["maximum"], 10.0);
    assert!(validate_const_schema(&COMPOSED, &json!("a")).is_ok());
    assert!(validate_const_schema(&COMPOSED, &json!(5)).is_ok());
    assert!(validate_const_schema(&COMPOSED, &json!(99)).is_err());
}

#[test]
fn const_schema_draft_mapping_for_arrays_and_tuples() {
    const HOMOGENEOUS: ConstSchema = ConstSchema::array(&ConstSchema::integer())
        .with_min_items(1)
        .with_max_items(3);
    const TUPLE: ConstSchema =
        ConstSchema::tuple(&[ConstSchema::boolean(), ConstSchema::string()]);

    for draft in [
        Draft::Draft4,
        Draft::Draft6,
        Draft::Draft7,
        Draft::Draft201909,
        Draft::Draft202012,
    ] {
        let v = HOMOGENEOUS.to_value_for_draft(draft);
        assert_eq!(v["type"], "array");
        assert_eq!(v["items"]["type"], "integer");
        assert_eq!(v["minItems"], 1);
        assert_eq!(v["maxItems"], 3);
    }

    let v2020 = TUPLE.to_value_for_draft(Draft::Draft202012);
    assert_eq!(v2020["prefixItems"][0]["type"], "boolean");
    assert_eq!(v2020["prefixItems"][1]["type"], "string");
    assert_eq!(v2020["minItems"], 2);
    assert_eq!(v2020["maxItems"], 2);

    let v7 = TUPLE.to_value_for_draft(Draft::Draft7);
    assert_eq!(v7["items"][0]["type"], "boolean");
    assert_eq!(v7["items"][1]["type"], "string");
    assert!(v7.get("prefixItems").is_none());
}

#[test]
fn validate_definition_catches_all_structural_errors() {
    const INVALID_CHILD: ConstSchema = ConstSchema::string().with_min_length(9).with_max_length(1);
    const INVALID_PROP: &[ConstProperty] = &[ConstProperty::new("bad", &INVALID_CHILD)];

    assert!(ConstSchema::string()
        .with_min_length(5)
        .with_max_length(3)
        .validate_definition()
        .is_err());
    assert!(ConstSchema::number()
        .with_minimum(f64::NAN)
        .validate_definition()
        .is_err());
    assert!(ConstSchema::number()
        .with_maximum(f64::INFINITY)
        .validate_definition()
        .is_err());
    assert!(ConstSchema::number()
        .with_minimum(5.0)
        .with_maximum(1.0)
        .validate_definition()
        .is_err());
    assert!(ConstSchema::new(ConstType::Array)
        .with_min_items(4)
        .with_max_items(2)
        .validate_definition()
        .is_err());
    assert!(ConstSchema::object()
        .with_required(&["a", "a"])
        .validate_definition()
        .is_err());
    assert!(ConstSchema::string()
        .with_enum_values(&["x", "x"])
        .validate_definition()
        .is_err());

    assert!(ConstSchema::array(&INVALID_CHILD)
        .validate_definition()
        .is_err());
    assert!(ConstSchema::tuple(&[INVALID_CHILD])
        .validate_definition()
        .is_err());
    assert!(ConstSchema::object()
        .with_additional_properties(&INVALID_CHILD)
        .validate_definition()
        .is_err());
    assert!(ConstSchema::one_of(&[INVALID_CHILD])
        .validate_definition()
        .is_err());
    assert!(ConstSchema::any_of(&[INVALID_CHILD])
        .validate_definition()
        .is_err());
    assert!(ConstSchema::all_of(&[INVALID_CHILD])
        .validate_definition()
        .is_err());
    assert!(ConstSchema::object()
        .with_properties(INVALID_PROP)
        .validate_definition()
        .is_err());
}

#[test]
fn validatable_covers_all_numeric_primitives_and_tuples() {
    assert!(<()>::validate_value(&json!(null)).is_ok());
    assert!(<()>::validate_value(&json!(1)).is_err());
    assert!(Value::validate_value(&json!({"any": [1, true, null]})).is_ok());

    assert!(i8::validate_value(&json!(-128)).is_ok());
    assert!(i8::validate_value(&json!(128)).is_err());
    assert!(i16::validate_value(&json!(32767)).is_ok());
    assert!(i16::validate_value(&json!(40000)).is_err());
    assert!(i32::validate_value(&json!(-100)).is_ok());
    assert!(isize::validate_value(&json!(-5)).is_ok());
    assert!(u8::validate_value(&json!(255)).is_ok());
    assert!(u8::validate_value(&json!(256)).is_err());
    assert!(u16::validate_value(&json!(65535)).is_ok());
    assert!(u64::validate_value(&json!(0)).is_ok());
    assert!(u64::validate_value(&json!(-1)).is_err());
    assert!(usize::validate_value(&json!(10)).is_ok());
    assert!(f32::validate_value(&json!(1.25)).is_ok());

    assert_eq!(<()>::json_schema()["type"], "null");
    assert_eq!(<Vec<u8>>::json_schema()["type"], "array");
    assert_eq!(<BTreeMap<String, i32>>::json_schema()["type"], "object");
    #[cfg(feature = "std")]
    assert_eq!(<HashMap<String, i32>>::json_schema()["type"], "object");
    assert_eq!(<Option<bool>>::json_schema()["type"], "boolean");

    assert!(<(i32,)>::validate_value(&json!([1])).is_ok());
    assert!(<(i32, bool, String)>::validate_value(&json!([1, true, "x"])).is_ok());
    assert!(<(i32, bool, String, u8)>::validate_value(&json!([1, true, "x", 2])).is_ok());
    assert!(<(i32, bool, String, u8, f64)>::validate_value(&json!([1, true, "x", 2, 1.5])).is_ok());
    assert!(
        <(i32, bool, String, u8, f64, ())>::validate_value(&json!([1, true, "x", 2, 1.5, null]))
            .is_ok()
    );
}
