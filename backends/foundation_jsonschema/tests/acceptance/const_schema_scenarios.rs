//! Acceptance scenarios for `ConstSchema` and `Validatable`.

use std::collections::BTreeMap;
#[cfg(feature = "std")]
use std::collections::HashMap;

use foundation_jsonschema::{ConstProperty, ConstSchema, ConstType, Draft, JsonSchema, Validatable};
use serde_json::json;

use crate::infra::ConstSchemaDriver;

const ITEM_SCHEMA: ConstSchema = ConstSchema::string().with_min_length(1);
const TAG_PAIR_SCHEMA: ConstSchema =
    ConstSchema::tuple(&[ConstSchema::string(), ConstSchema::integer()]);
const ORDER_PROPS: &[ConstProperty] = &[
    ConstProperty::new("id", &ConstSchema::string().with_format("uuid"))
        .with_description("Unique order identifier."),
    ConstProperty::new("items", &ConstSchema::array(&ITEM_SCHEMA)),
    ConstProperty::new("pair", &TAG_PAIR_SCHEMA),
    ConstProperty::new(
        "count",
        &ConstSchema::integer().with_minimum(1.0).with_maximum(100.0),
    ),
];
const ORDER_SCHEMA: ConstSchema = ConstSchema::object()
    .with_title("Order")
    .with_description("Customer order payload.")
    .with_properties(ORDER_PROPS)
    .with_required(&["id", "items", "count"]);

#[test]
fn scenario_const_schema_renders_draft_2020_12_and_validates_instances() {
    ConstSchemaDriver::check_definition(&ORDER_SCHEMA).expect("order schema is valid");

    let rendered = ConstSchemaDriver::render_default(&ORDER_SCHEMA);
    assert_eq!(rendered["type"], "object");
    assert_eq!(rendered["title"], "Order");
    assert_eq!(rendered["description"], "Customer order payload.");
    assert_eq!(
        rendered["properties"]["id"]["description"],
        "Unique order identifier."
    );
    assert_eq!(rendered["properties"]["items"]["type"], "array");
    assert_eq!(rendered["properties"]["items"]["items"]["type"], "string");
    assert_eq!(rendered["properties"]["pair"]["type"], "array");
    assert_eq!(
        rendered["properties"]["pair"]["prefixItems"]
            .as_array()
            .expect("prefixItems array")
            .len(),
        2
    );

    let valid_payload = json!({
        "id": "550e8400-e29b-41d4-a716-446655440000",
        "items": ["book", "pen"],
        "pair": ["label", 42],
        "count": 5
    });
    assert!(ConstSchemaDriver::validate_instance(&ORDER_SCHEMA, &valid_payload).is_ok());

    let invalid_payload = json!({
        "id": "550e8400-e29b-41d4-a716-446655440000",
        "items": [""],
        "pair": ["label", "not-an-integer"],
        "count": 0
    });
    let errors = ConstSchemaDriver::validate_instance(&ORDER_SCHEMA, &invalid_payload)
        .expect_err("invalid payload must fail");
    assert!(errors.len() >= 3);
}

#[test]
fn scenario_const_schema_maps_prefix_items_for_draft_7() {
    const TUPLE_WITH_TAIL: ConstSchema = ConstSchema::new(ConstType::Array)
        .with_prefix_items(&[ConstSchema::string(), ConstSchema::integer()])
        .with_items(&ConstSchema::boolean());

    let draft_2020 = ConstSchemaDriver::render_for_draft(&TUPLE_WITH_TAIL, Draft::Draft202012);
    assert!(draft_2020["prefixItems"].is_array());
    assert_eq!(draft_2020["items"]["type"], "boolean");

    let draft_7 = ConstSchemaDriver::render_for_draft(&TUPLE_WITH_TAIL, Draft::Draft7);
    assert!(draft_7.get("prefixItems").is_none());
    assert!(draft_7["items"].is_array());
    assert_eq!(draft_7["items"][0]["type"], "string");
    assert_eq!(draft_7["items"][1]["type"], "integer");
    assert_eq!(draft_7["additionalItems"]["type"], "boolean");
}

#[test]
fn scenario_const_schema_rejects_invalid_definitions() {
    const BAD_LENGTH: ConstSchema = ConstSchema::string().with_min_length(10).with_max_length(5);
    const BAD_RANGE: ConstSchema = ConstSchema::number().with_minimum(10.0).with_maximum(2.0);
    const DUP_PROPS: &[ConstProperty] = &[
        ConstProperty::new("id", &ConstSchema::string()),
        ConstProperty::new("id", &ConstSchema::integer()),
    ];
    const BAD_OBJ: ConstSchema = ConstSchema::object().with_properties(DUP_PROPS);

    assert!(ConstSchemaDriver::check_definition(&BAD_LENGTH).is_err());
    assert!(ConstSchemaDriver::check_definition(&BAD_RANGE).is_err());
    assert!(ConstSchemaDriver::check_definition(&BAD_OBJ).is_err());
}

#[test]
fn scenario_validatable_standard_primitives_and_containers() {
    assert_eq!(bool::SCHEMA.schema_type, ConstType::Boolean);
    assert!(bool::validate_value(&json!(true)).is_ok());
    assert!(bool::validate_value(&json!("true")).is_err());

    assert_eq!(u32::json_schema()["format"], "uint32");
    assert!(u32::validate_value(&json!(42)).is_ok());
    assert!(u32::validate_value(&json!(-1)).is_err());

    assert_eq!(i64::json_schema()["format"], "int64");
    assert!(i64::validate_value(&json!(-42)).is_ok());
    assert!(i64::validate_value(&json!(3.25)).is_err());

    assert_eq!(f64::json_schema()["format"], "float64");
    assert!(f64::validate_value(&json!(3.5)).is_ok());
    assert!(f64::validate_value(&json!("3.5")).is_err());

    assert!(String::validate_value(&json!("hello")).is_ok());
    assert!(<&str>::validate_value(&json!("world")).is_ok());
    assert!(String::validate_value(&json!(123)).is_err());

    assert!(Option::<String>::validate_value(&json!(null)).is_ok());
    assert!(Option::<String>::validate_value(&json!("ok")).is_ok());
    assert!(Option::<String>::validate_value(&json!(99)).is_err());

    assert!(Vec::<i32>::validate_value(&json!([1, 2, 3])).is_ok());
    assert!(Vec::<i32>::validate_value(&json!([1, "two"])).is_err());

    assert!(BTreeMap::<String, u16>::validate_value(&json!({"a": 1, "b": 2})).is_ok());
    assert!(BTreeMap::<String, u16>::validate_value(&json!({"a": "bad"})).is_err());

    #[cfg(feature = "std")]
    {
        assert!(HashMap::<String, bool>::validate_value(&json!({"flag": true})).is_ok());
        assert!(HashMap::<String, bool>::validate_value(&json!({"flag": 1})).is_err());
    }

    assert!(<(String, i32)>::validate_value(&json!(["ok", 7])).is_ok());
    assert!(<(String, i32)>::validate_value(&json!([7, "ok"])).is_err());
    assert!(<(String, i32)>::validate_value(&json!(["only-one"])).is_err());
}
