//! Integration tests for the `foundation_connectrpc::jsonrpc` re-export.

use foundation_connectrpc::jsonrpc::{
    FrameEncoder, IncrementalFrameDecoder, JsonRpcCodecError, JsonRpcDialect, JsonRpcError,
    JsonRpcFramingMode, JsonRpcId, JsonRpcMessage, JsonRpcNotification, JsonRpcRequest,
    JsonRpcResponse, JSONRPC_VERSION,
};
use serde_json::json;

#[test]
fn connectrpc_jsonrpc_reexport_roundtrips_ndjson_and_content_length() {
    assert_eq!(JSONRPC_VERSION, "2.0");

    let req = JsonRpcMessage::Request(JsonRpcRequest::new(
        JsonRpcId::Number(1),
        "tasks/send",
        Some(json!({ "id": "task-1" })),
    ));
    let ok_resp = JsonRpcMessage::Response(JsonRpcResponse::ok(
        JsonRpcId::Number(1),
        json!({ "status": "completed" }),
    ));
    let err_resp = JsonRpcMessage::Response(JsonRpcResponse::err(
        JsonRpcId::String(String::from("err-1")),
        JsonRpcError::new(-32602, "Invalid params").with_data(json!({ "field": "id" })),
    ));

    let mut ndjson_wire = FrameEncoder::encode(JsonRpcFramingMode::Ndjson, &req, 4096)
        .expect("encode NDJSON request");
    ndjson_wire.extend_from_slice(
        &FrameEncoder::encode(JsonRpcFramingMode::Ndjson, &ok_resp, 4096)
            .expect("encode NDJSON response"),
    );

    let mut ndjson_decoder = IncrementalFrameDecoder::new(JsonRpcFramingMode::Ndjson, 4096);
    let mut ndjson_msgs = Vec::new();
    for chunk in ndjson_wire.chunks(13) {
        ndjson_msgs.extend(ndjson_decoder.push_bytes(chunk).expect("decode NDJSON"));
    }
    assert_eq!(ndjson_msgs, vec![req, ok_resp]);
    assert_eq!(ndjson_decoder.buffered_len(), 0);

    let cl_wire = FrameEncoder::encode(JsonRpcFramingMode::ContentLength, &err_resp, 4096)
        .expect("encode Content-Length response");
    let mut cl_decoder = IncrementalFrameDecoder::new(JsonRpcFramingMode::ContentLength, 4096);
    let mut cl_msgs = Vec::new();
    for chunk in cl_wire.chunks(9) {
        cl_msgs.extend(cl_decoder.push_bytes(chunk).expect("decode Content-Length"));
    }
    assert_eq!(cl_msgs, vec![err_resp]);
    assert_eq!(cl_decoder.buffered_len(), 0);
}

#[test]
fn connectrpc_jsonrpc_reexport_supports_optional_version_dialect() {
    let raw = br#"{"method":"stream/event","params":{"ok":true}}"#;
    assert!(matches!(
        JsonRpcMessage::from_json_slice(raw),
        Err(JsonRpcCodecError::ProtocolViolation { .. })
    ));

    let decoded =
        JsonRpcMessage::from_json_slice_with_dialect(raw, JsonRpcDialect::OptionalVersion)
            .expect("decode optional version notification");
    assert_eq!(
        decoded,
        JsonRpcMessage::Notification(JsonRpcNotification::new(
            "stream/event",
            Some(json!({ "ok": true })),
        ))
    );
}
