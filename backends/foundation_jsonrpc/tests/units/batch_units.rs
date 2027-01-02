//! Unit tests for JSON-RPC 2.0 batch encoding, decoding, and boundary limits.

use foundation_jsonrpc::{
    from_json_slice_payload, to_json_vec_payload, JsonRpcCodecError, JsonRpcDialect, JsonRpcError,
    JsonRpcId, JsonRpcMessage, JsonRpcNotification, JsonRpcPayload, JsonRpcRequest,
    JsonRpcResponse,
};
use serde_json::json;

#[test]
fn free_functions_roundtrip_single_and_batch_payloads() {
    let single = JsonRpcPayload::Single(JsonRpcMessage::Response(JsonRpcResponse::ok(
        JsonRpcId::Number(1),
        json!({"ok": true}),
    )));
    let bytes = to_json_vec_payload(&single).expect("encode single");
    let decoded =
        from_json_slice_payload(&bytes, JsonRpcDialect::Strict2_0, 1).expect("decode single");
    assert_eq!(decoded, single);

    let batch = JsonRpcPayload::Batch(vec![
        JsonRpcMessage::Request(JsonRpcRequest::new(JsonRpcId::Number(1), "m1", None)),
        JsonRpcMessage::Response(JsonRpcResponse::err(
            JsonRpcId::String(String::from("2")),
            JsonRpcError::new(-32601, "not found"),
        )),
        JsonRpcMessage::Notification(JsonRpcNotification::new("n1", Some(json!([1, 2])))),
    ]);
    let batch_bytes = to_json_vec_payload(&batch).expect("encode batch");
    let decoded_batch =
        from_json_slice_payload(&batch_bytes, JsonRpcDialect::Strict2_0, 3).expect("decode batch");
    assert_eq!(decoded_batch, batch);
}

#[test]
fn batch_boundary_exact_limit_succeeds_and_plus_one_fails() {
    let req = JsonRpcMessage::Request(JsonRpcRequest::new(JsonRpcId::Number(1), "ping", None));
    let exact = JsonRpcPayload::Batch(vec![req.clone(), req.clone()]);
    let exact_bytes = exact.to_json_vec_payload().expect("encode exact");
    assert_eq!(
        JsonRpcPayload::from_json_slice_payload(&exact_bytes, JsonRpcDialect::Strict2_0, 2)
            .expect("exact limit must succeed"),
        exact
    );
    assert_eq!(
        JsonRpcPayload::from_json_slice_payload(&exact_bytes, JsonRpcDialect::Strict2_0, 1),
        Err(JsonRpcCodecError::BatchTooLarge {
            actual: 2,
            limit: 1
        })
    );
}

#[test]
fn batch_rejects_primitives_invalid_json_and_invalid_element() {
    for raw in [b"123".as_slice(), b"\"str\"", b"true", b"null"] {
        assert!(matches!(
            from_json_slice_payload(raw, JsonRpcDialect::Strict2_0, 8),
            Err(JsonRpcCodecError::ProtocolViolation { .. })
        ));
    }

    assert!(matches!(
        from_json_slice_payload(b"[{\"jsonrpc\":\"2.0\"", JsonRpcDialect::Strict2_0, 8),
        Err(JsonRpcCodecError::FramingError { .. })
    ));

    let bad_elem = br#"[{"jsonrpc":"2.0","id":1,"method":"ok"}, {"bad":true}]"#;
    assert!(matches!(
        from_json_slice_payload(bad_elem, JsonRpcDialect::Strict2_0, 8),
        Err(JsonRpcCodecError::ProtocolViolation { .. })
    ));
}

#[test]
fn batch_respects_optional_version_dialect_for_all_elements() {
    let raw = br#"[{"id":1,"method":"a"},{"method":"b"}]"#;
    assert!(matches!(
        from_json_slice_payload(raw, JsonRpcDialect::Strict2_0, 8),
        Err(JsonRpcCodecError::ProtocolViolation { .. })
    ));

    let decoded = from_json_slice_payload(raw, JsonRpcDialect::OptionalVersion, 8)
        .expect("optional version batch must decode");
    assert!(matches!(decoded, JsonRpcPayload::Batch(items) if items.len() == 2));
}
