//! Acceptance scenarios for JSON-RPC 2.0 batching.

use foundation_jsonrpc::{
    JsonRpcCodecError, JsonRpcDialect, JsonRpcId, JsonRpcMessage, JsonRpcNotification,
    JsonRpcPayload, JsonRpcRequest,
};
use serde_json::json;

use crate::infra::JsonRpcBatchDriver;

#[test]
fn decodes_and_encodes_mixed_batch_of_requests_and_notifications() {
    let mut driver = JsonRpcBatchDriver::new(JsonRpcDialect::Strict2_0, 10);
    let wire = br#"[
        {"jsonrpc":"2.0","id":1,"method":"tools/list"},
        {"jsonrpc":"2.0","method":"notifications/initialized"},
        {"jsonrpc":"2.0","id":"req-2","method":"ping","params":{"echo":true}}
    ]"#;

    driver.decode_payload(wire);

    let decoded = driver
        .last_decoded()
        .expect("decoded result must be recorded")
        .as_ref()
        .expect("mixed batch must decode");

    let expected = JsonRpcPayload::Batch(vec![
        JsonRpcMessage::Request(JsonRpcRequest::new(JsonRpcId::Number(1), "tools/list", None)),
        JsonRpcMessage::Notification(JsonRpcNotification::new("notifications/initialized", None)),
        JsonRpcMessage::Request(JsonRpcRequest::new(
            JsonRpcId::String(String::from("req-2")),
            "ping",
            Some(json!({ "echo": true })),
        )),
    ]);
    assert_eq!(decoded, &expected);

    driver.encode_payload(&expected);
    let encoded = driver
        .last_encoded()
        .expect("encoded result must be recorded")
        .as_ref()
        .expect("batch must encode");

    let roundtrip = JsonRpcPayload::from_json_slice_payload(encoded, JsonRpcDialect::Strict2_0, 10)
        .expect("encoded batch must roundtrip");
    assert_eq!(roundtrip, expected);
}

#[test]
fn rejects_empty_batch_array_per_jsonrpc_spec() {
    let mut driver = JsonRpcBatchDriver::new(JsonRpcDialect::Strict2_0, 10);
    driver.decode_payload(b"[]");

    let err = driver
        .last_decoded()
        .expect("decoded result must be recorded")
        .as_ref()
        .expect_err("empty batch array must fail");
    assert!(matches!(err, JsonRpcCodecError::ProtocolViolation { .. }));

    let empty_batch = JsonRpcPayload::Batch(Vec::new());
    driver.encode_payload(&empty_batch);
    let enc_err = driver
        .last_encoded()
        .expect("encoded result must be recorded")
        .as_ref()
        .expect_err("encoding empty batch must fail");
    assert!(matches!(
        enc_err,
        JsonRpcCodecError::ProtocolViolation { .. }
    ));
}

#[test]
fn rejects_batch_exceeding_configured_max_batch_size() {
    let mut driver = JsonRpcBatchDriver::new(JsonRpcDialect::Strict2_0, 2);
    let wire = br#"[
        {"jsonrpc":"2.0","id":1,"method":"a"},
        {"jsonrpc":"2.0","id":2,"method":"b"},
        {"jsonrpc":"2.0","id":3,"method":"c"}
    ]"#;

    driver.decode_payload(wire);

    let err = driver
        .last_decoded()
        .expect("decoded result must be recorded")
        .as_ref()
        .expect_err("oversized batch must fail");
    assert_eq!(
        err,
        &JsonRpcCodecError::BatchTooLarge {
            actual: 3,
            limit: 2
        }
    );
}

#[test]
fn preserves_single_message_payload_and_legacy_dialect_compatibility() {
    let mut driver = JsonRpcBatchDriver::new(JsonRpcDialect::OptionalVersion, 4);
    let wire = br#"{"id":7,"method":"ping"}"#;

    driver.decode_payload(wire);
    let decoded = driver
        .last_decoded()
        .expect("decoded result must be recorded")
        .as_ref()
        .expect("single payload must decode");

    let legacy = driver
        .decode_single_legacy(wire)
        .expect("legacy decoder must remain compatible");
    assert_eq!(decoded, &JsonRpcPayload::Single(legacy));
}
