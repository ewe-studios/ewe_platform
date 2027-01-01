//! Acceptance scenarios for rich `#[derive(JsonSchema)]`.

#![allow(dead_code)]

use std::collections::{BTreeMap, HashMap};

use foundation_macros::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::infra::DeriveSchemaDriver;

/// Street address for a customer.
#[derive(Serialize, Deserialize, JsonSchema)]
struct Address {
    /// Street name and number.
    street: String,
    /// Postal code string.
    zip: String,
}

/// Customer account record.
#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct Account {
    /// Primary identifier.
    #[serde(rename = "accountId")]
    id: String,
    /// Primary mailing address.
    primary_address: Address,
    /// Optional backup address.
    backup_address: Option<Address>,
    /// Ordered tags.
    tags: Vec<String>,
    /// Coordinate pair.
    coords: (f64, f64),
    /// Metadata lookup table.
    metadata: BTreeMap<String, String>,
    /// Feature flags map.
    flags: HashMap<String, bool>,
    /// Retry limit with default value.
    #[serde(default)]
    retry_limit: u32,
    /// Internal runtime cache excluded from JSON.
    #[serde(skip)]
    internal_cache: u64,
}

#[test]
fn scenario_nested_struct_containers_serde_and_docs() {
    DeriveSchemaDriver::check_definition::<Account>().expect("account schema is valid");

    let schema = DeriveSchemaDriver::schema_of::<Account>();
    assert_eq!(schema["type"], "object");
    assert_eq!(schema["description"], "Customer account record.");

    let props = &schema["properties"];
    assert_eq!(props["accountId"]["type"], "string");
    assert_eq!(props["accountId"]["description"], "Primary identifier.");
    assert_eq!(props["primaryAddress"]["type"], "object");
    assert_eq!(
        props["primaryAddress"]["properties"]["street"]["type"],
        "string"
    );
    assert_eq!(
        props["primaryAddress"]["properties"]["street"]["description"],
        "Street name and number."
    );
    assert_eq!(props["tags"]["type"], "array");
    assert_eq!(props["tags"]["items"]["type"], "string");
    assert_eq!(props["coords"]["type"], "array");
    assert_eq!(
        props["coords"]["prefixItems"]
            .as_array()
            .expect("prefixItems")
            .len(),
        2
    );
    assert_eq!(props["metadata"]["type"], "object");
    assert_eq!(props["metadata"]["additionalProperties"]["type"], "string");
    assert_eq!(props["flags"]["additionalProperties"]["type"], "boolean");
    assert!(props.get("internalCache").is_none());
    assert!(props.get("internal_cache").is_none());

    let required: Vec<&str> = schema["required"]
        .as_array()
        .expect("required array")
        .iter()
        .map(|v| v.as_str().expect("string"))
        .collect();
    assert!(required.contains(&"accountId"));
    assert!(required.contains(&"primaryAddress"));
    assert!(required.contains(&"tags"));
    assert!(required.contains(&"coords"));
    assert!(!required.contains(&"backupAddress"));
    assert!(!required.contains(&"retryLimit"));

    let valid_json = json!({
        "accountId": "acc-1",
        "primaryAddress": { "street": "123 Main", "zip": "10001" },
        "tags": ["vip"],
        "coords": [40.7, -74.0],
        "metadata": { "tier": "gold" },
        "flags": { "beta": true }
    });
    assert!(DeriveSchemaDriver::validate_json::<Account>(&valid_json).is_ok());

    let invalid_nested = json!({
        "accountId": "acc-1",
        "primaryAddress": { "street": 123, "zip": "10001" },
        "tags": ["vip"],
        "coords": [40.7, -74.0],
        "metadata": {},
        "flags": {}
    });
    assert!(DeriveSchemaDriver::validate_json::<Account>(&invalid_nested).is_err());
}

/// Processing state for a job.
#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
enum JobState {
    Pending,
    InProgress,
    #[serde(rename = "done")]
    Completed,
}

#[test]
fn scenario_unit_enum_validates_allowed_strings() {
    DeriveSchemaDriver::check_definition::<JobState>().expect("job state schema is valid");

    let schema = DeriveSchemaDriver::schema_of::<JobState>();
    assert_eq!(schema["type"], "string");
    assert_eq!(schema["enum"], json!(["pending", "in_progress", "done"]));

    assert!(DeriveSchemaDriver::validate_roundtrip(&JobState::Pending).is_ok());
    assert!(DeriveSchemaDriver::validate_roundtrip(&JobState::InProgress).is_ok());
    assert!(DeriveSchemaDriver::validate_roundtrip(&JobState::Completed).is_ok());
    assert!(DeriveSchemaDriver::validate_json::<JobState>(&json!("unknown")).is_err());
}

#[derive(Serialize, Deserialize, JsonSchema)]
enum ExternalEvent {
    Ping,
    Text(String),
    Pair(String, u32),
    Metric { name: String, value: f64 },
}

#[test]
fn scenario_externally_tagged_enum_roundtrip_validation() {
    DeriveSchemaDriver::check_definition::<ExternalEvent>().expect("external enum schema is valid");

    let schema = DeriveSchemaDriver::schema_of::<ExternalEvent>();
    assert_eq!(schema["oneOf"].as_array().expect("oneOf").len(), 4);

    assert!(DeriveSchemaDriver::validate_roundtrip(&ExternalEvent::Ping).is_ok());
    assert!(
        DeriveSchemaDriver::validate_roundtrip(&ExternalEvent::Text("hello".to_owned())).is_ok()
    );
    assert!(
        DeriveSchemaDriver::validate_roundtrip(&ExternalEvent::Pair("k".to_owned(), 7)).is_ok()
    );
    assert!(
        DeriveSchemaDriver::validate_roundtrip(&ExternalEvent::Metric {
            name: "cpu".to_owned(),
            value: 0.5,
        })
        .is_ok()
    );
    assert!(DeriveSchemaDriver::validate_json::<ExternalEvent>(&json!({"Other": 1})).is_err());
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case")]
enum InternalCommand {
    Reset,
    SetLimit { limit: u32 },
    UpdateAddress(Address),
}

#[test]
fn scenario_internally_tagged_enum_roundtrip_validation() {
    DeriveSchemaDriver::check_definition::<InternalCommand>()
        .expect("internal enum schema is valid");

    let schema = DeriveSchemaDriver::schema_of::<InternalCommand>();
    assert_eq!(schema["oneOf"].as_array().expect("oneOf").len(), 3);

    assert!(DeriveSchemaDriver::validate_roundtrip(&InternalCommand::Reset).is_ok());
    assert!(
        DeriveSchemaDriver::validate_roundtrip(&InternalCommand::SetLimit { limit: 10 }).is_ok()
    );
    assert!(
        DeriveSchemaDriver::validate_roundtrip(&InternalCommand::UpdateAddress(Address {
            street: "1 Way".to_owned(),
            zip: "02101".to_owned(),
        }))
        .is_ok()
    );
    assert!(
        DeriveSchemaDriver::validate_json::<InternalCommand>(&json!({"type": "missing"})).is_err()
    );
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", content = "payload")]
enum AdjacentMessage {
    Heartbeat,
    Count(u32),
    Range(u32, u32),
    Note { text: String },
}

#[test]
fn scenario_adjacently_tagged_enum_roundtrip_validation() {
    DeriveSchemaDriver::check_definition::<AdjacentMessage>()
        .expect("adjacent enum schema is valid");

    let schema = DeriveSchemaDriver::schema_of::<AdjacentMessage>();
    assert_eq!(schema["oneOf"].as_array().expect("oneOf").len(), 4);

    assert!(DeriveSchemaDriver::validate_roundtrip(&AdjacentMessage::Heartbeat).is_ok());
    assert!(DeriveSchemaDriver::validate_roundtrip(&AdjacentMessage::Count(3)).is_ok());
    assert!(DeriveSchemaDriver::validate_roundtrip(&AdjacentMessage::Range(1, 5)).is_ok());
    assert!(
        DeriveSchemaDriver::validate_roundtrip(&AdjacentMessage::Note {
            text: "hi".to_owned(),
        })
        .is_ok()
    );
    assert!(
        DeriveSchemaDriver::validate_json::<AdjacentMessage>(&json!({"kind": "Count"})).is_err()
    );
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
enum UntaggedValue {
    Flag(bool),
    Label(String),
    Record { code: i32 },
}

#[test]
fn scenario_untagged_enum_roundtrip_validation() {
    DeriveSchemaDriver::check_definition::<UntaggedValue>().expect("untagged enum schema is valid");

    assert!(DeriveSchemaDriver::validate_roundtrip(&UntaggedValue::Flag(true)).is_ok());
    assert!(
        DeriveSchemaDriver::validate_roundtrip(&UntaggedValue::Label("ok".to_owned())).is_ok()
    );
    assert!(DeriveSchemaDriver::validate_roundtrip(&UntaggedValue::Record { code: 200 }).is_ok());
    assert!(DeriveSchemaDriver::validate_json::<UntaggedValue>(&json!([1, 2])).is_err());
}

#[derive(Serialize, Deserialize, JsonSchema)]
struct Envelope<T> {
    data: T,
}

#[test]
fn scenario_generic_struct_delegates_to_type_parameter_schema() {
    let schema = DeriveSchemaDriver::schema_of::<Envelope<Address>>();
    assert_eq!(schema["properties"]["data"]["type"], "object");
    assert_eq!(
        schema["properties"]["data"]["properties"]["zip"]["type"],
        "string"
    );
    assert!(
        DeriveSchemaDriver::validate_json::<Envelope<Address>>(
            &json!({"data": {"street": "A", "zip": "B"}})
        )
        .is_ok()
    );
    assert!(
        DeriveSchemaDriver::validate_json::<Envelope<Address>>(&json!({"data": "wrong"})).is_err()
    );
}
