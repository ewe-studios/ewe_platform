//! Integration tests for JavaScript Object Notation Remote Procedure Call (JSON-RPC) 2.0
//! message encoding, dialect decoding, and incremental stream framing.

use foundation_jsonrpc::{
    FrameEncoder, IncrementalFrameDecoder, JsonRpcCodecError, JsonRpcDialect, JsonRpcError,
    JsonRpcFramingMode, JsonRpcId, JsonRpcMessage, JsonRpcNotification, JsonRpcRequest,
    JsonRpcResponse, JSONRPC_VERSION,
};
use serde_json::json;

#[test]
fn request_notification_and_response_roundtrip_json() {
    let req = JsonRpcMessage::Request(JsonRpcRequest::new(
        JsonRpcId::Number(7),
        "session/prompt",
        Some(json!({ "text": "hello" })),
    ));
    let req_bytes = req.to_json_bytes().expect("serialize request");
    assert_eq!(
        JsonRpcMessage::from_json_slice(&req_bytes).expect("parse request"),
        req
    );

    let note = JsonRpcMessage::Notification(JsonRpcNotification::new(
        "session/update",
        Some(json!({ "delta": "world" })),
    ));
    let note_bytes = note.to_json_bytes().expect("serialize notification");
    assert_eq!(
        JsonRpcMessage::from_json_slice(&note_bytes).expect("parse notification"),
        note
    );

    let ok_resp = JsonRpcMessage::Response(JsonRpcResponse::ok(
        JsonRpcId::String(String::from("req-1")),
        json!({ "status": "done" }),
    ));
    let ok_bytes = ok_resp.to_json_bytes().expect("serialize ok response");
    assert_eq!(
        JsonRpcMessage::from_json_slice(&ok_bytes).expect("parse ok response"),
        ok_resp
    );

    let err_payload = JsonRpcError::new(-32601, "Method not found").with_data(json!({ "m": "x" }));
    let err_resp = JsonRpcMessage::Response(JsonRpcResponse::err(
        JsonRpcId::Number(9),
        err_payload.clone(),
    ));
    let err_bytes = err_resp.to_json_bytes().expect("serialize error response");
    assert_eq!(
        JsonRpcMessage::from_json_slice(&err_bytes).expect("parse error response"),
        err_resp
    );

    // Deserializing JsonRpcError without the optional `data` field defaults `data` to None.
    let minimal_error: JsonRpcError =
        serde_json::from_str(r#"{"code":-32000,"message":"boom"}"#).expect("parse minimal error");
    assert_eq!(minimal_error, JsonRpcError::new(-32000, "boom"));
    assert_eq!(err_payload.code, -32601);
}

#[test]
fn strict_dialect_rejects_missing_or_invalid_version_and_malformed_shapes() {
    let omitted_resp = br#"{"id":1,"result":{"ok":true}}"#;
    assert!(matches!(
        JsonRpcMessage::from_json_slice(omitted_resp),
        Err(JsonRpcCodecError::ProtocolViolation { .. })
    ));

    let wrong_version = br#"{"jsonrpc":"1.0","id":1,"method":"ping"}"#;
    assert!(matches!(
        JsonRpcMessage::from_json_slice(wrong_version),
        Err(JsonRpcCodecError::ProtocolViolation { .. })
    ));

    let non_string_version = br#"{"jsonrpc":2,"id":1,"method":"ping"}"#;
    assert!(matches!(
        JsonRpcMessage::from_json_slice(non_string_version),
        Err(JsonRpcCodecError::ProtocolViolation { .. })
    ));

    let non_object = b"[1, 2, 3]";
    assert!(matches!(
        JsonRpcMessage::from_json_slice(non_object),
        Err(JsonRpcCodecError::ProtocolViolation { .. })
    ));

    let unknown_object = br#"{"jsonrpc":"2.0","extra":true}"#;
    assert!(matches!(
        JsonRpcMessage::from_json_slice(unknown_object),
        Err(JsonRpcCodecError::ProtocolViolation { .. })
    ));

    let invalid_json = br#"{"jsonrpc":"2.0""#;
    assert!(matches!(
        JsonRpcMessage::from_json_slice(invalid_json),
        Err(JsonRpcCodecError::FramingError { .. })
    ));
}

#[test]
fn optional_version_dialect_defaults_omitted_version_and_rejects_explicit_mismatch() {
    let raw_req = br#"{"id":42,"method":"thread/start","params":{"model":"demo"}}"#;
    let decoded_req =
        JsonRpcMessage::from_json_slice_with_dialect(raw_req, JsonRpcDialect::OptionalVersion)
            .expect("decode request without jsonrpc");
    assert_eq!(
        decoded_req,
        JsonRpcMessage::Request(JsonRpcRequest {
            jsonrpc: String::from(JSONRPC_VERSION),
            id: JsonRpcId::Number(42),
            method: String::from("thread/start"),
            params: Some(json!({ "model": "demo" })),
        })
    );

    let raw_note = br#"{"method":"item/delta","params":{"text":"hi"}}"#;
    let decoded_note =
        JsonRpcMessage::from_json_slice_with_dialect(raw_note, JsonRpcDialect::OptionalVersion)
            .expect("decode notification without jsonrpc");
    assert_eq!(
        decoded_note,
        JsonRpcMessage::Notification(JsonRpcNotification::new(
            "item/delta",
            Some(json!({ "text": "hi" })),
        ))
    );

    let raw_resp = br#"{"id":"abc","result":{"ready":true}}"#;
    let decoded_resp =
        JsonRpcMessage::from_json_slice_with_dialect(raw_resp, JsonRpcDialect::OptionalVersion)
            .expect("decode response without jsonrpc");
    assert_eq!(
        decoded_resp,
        JsonRpcMessage::Response(JsonRpcResponse::ok(
            JsonRpcId::String(String::from("abc")),
            json!({ "ready": true }),
        ))
    );

    // Explicit wrong versions still fail in OptionalVersion mode.
    assert!(matches!(
        JsonRpcMessage::from_json_slice_with_dialect(
            br#"{"jsonrpc":"1.0","id":1,"result":{}}"#,
            JsonRpcDialect::OptionalVersion,
        ),
        Err(JsonRpcCodecError::ProtocolViolation { .. })
    ));
    assert!(matches!(
        JsonRpcMessage::from_json_slice_with_dialect(
            br#"{"jsonrpc":2.0,"method":"done"}"#,
            JsonRpcDialect::OptionalVersion,
        ),
        Err(JsonRpcCodecError::ProtocolViolation { .. })
    ));
}

#[test]
fn ndjson_framing_handles_crlf_blank_lines_chunking_and_limits() {
    let m1 = JsonRpcMessage::Request(JsonRpcRequest::new(JsonRpcId::Number(1), "init", None));
    let m2 = JsonRpcMessage::Notification(JsonRpcNotification::new("ready", Some(json!({}))));

    let f1 = FrameEncoder::encode(JsonRpcFramingMode::Ndjson, &m1, 1024).expect("encode m1");
    let f2 = FrameEncoder::encode(JsonRpcFramingMode::Ndjson, &m2, 1024).expect("encode m2");
    assert!(f1.ends_with(b"\n"));

    // Reject outgoing frames above the configured limit.
    let too_big = FrameEncoder::encode(JsonRpcFramingMode::Ndjson, &m1, 8).unwrap_err();
    assert!(matches!(
        too_big,
        JsonRpcCodecError::FrameTooLarge { limit: 8, .. }
    ));

    // Combine CRLF, blank lines, and multiple messages in one stream decoded byte by byte.
    let mut wire = Vec::new();
    wire.extend_from_slice(b"   \r\n\n");
    wire.extend_from_slice(&f1[..f1.len() - 1]);
    wire.extend_from_slice(b"\r\n\r\n");
    wire.extend_from_slice(&f2);

    let mut decoder = IncrementalFrameDecoder::new(JsonRpcFramingMode::Ndjson, 1024);
    assert_eq!(
        decoder.push_bytes(b"").expect("empty chunk"),
        Vec::<JsonRpcMessage>::new()
    );

    let mut received = Vec::new();
    for byte in &wire {
        received.extend(decoder.push_bytes(&[*byte]).expect("byte chunk"));
    }
    assert_eq!(received, vec![m1.clone(), m2.clone()]);
    assert_eq!(decoder.buffered_len(), 0);

    // Multi-message single chunk.
    let both = [f1.as_slice(), f2.as_slice()].concat();
    let multi = decoder.push_bytes(&both).expect("multi chunk");
    assert_eq!(multi, vec![m1, m2]);
    assert_eq!(decoder.buffered_len(), 0);

    // Oversized line without newline fails immediately and clears buffer.
    let mut tiny = IncrementalFrameDecoder::new(JsonRpcFramingMode::Ndjson, 12);
    let err = tiny
        .push_bytes(b"{\"jsonrpc\":\"2.0\",\"method\":\"ping\"}")
        .unwrap_err();
    assert!(matches!(
        err,
        JsonRpcCodecError::FrameTooLarge { limit: 12, .. }
    ));
    assert_eq!(tiny.buffered_len(), 0);

    // Oversized line with newline also fails and clears buffer.
    let err = tiny
        .push_bytes(b"{\"jsonrpc\":\"2.0\",\"method\":\"ping\"}\n")
        .unwrap_err();
    assert!(matches!(
        err,
        JsonRpcCodecError::FrameTooLarge { limit: 12, .. }
    ));
    assert_eq!(tiny.buffered_len(), 0);
}

#[test]
fn content_length_framing_handles_headers_chunking_dialect_and_errors() {
    let m1 = JsonRpcMessage::Response(JsonRpcResponse::ok(
        JsonRpcId::String(String::from("id-1")),
        json!({ "ok": true }),
    ));
    let framed =
        FrameEncoder::encode(JsonRpcFramingMode::ContentLength, &m1, 1024).expect("encode");
    assert!(framed.starts_with(b"Content-Length: "));

    // Byte-by-byte decoding recovers the exact message.
    let mut decoder = IncrementalFrameDecoder::new(JsonRpcFramingMode::ContentLength, 1024);
    let mut out = Vec::new();
    for byte in &framed {
        out.extend(decoder.push_bytes(&[*byte]).expect("chunk"));
    }
    assert_eq!(out, vec![m1]);
    assert_eq!(decoder.buffered_len(), 0);

    // Multi-header block with lowercase header name and optional-version dialect.
    let body = br#"{"method":"stream/tick","params":{"n":3}}"#;
    let header = format!(
        "Content-Type: application/vscode-jsonrpc; charset=utf-8\r\ncontent-length: {}\r\n\r\n",
        body.len()
    );
    let wire = [header.as_bytes(), body.as_slice()].concat();

    let mut strict = IncrementalFrameDecoder::new(JsonRpcFramingMode::ContentLength, 1024);
    assert!(matches!(
        strict.push_bytes(&wire),
        Err(JsonRpcCodecError::ProtocolViolation { .. })
    ));

    let mut lenient = IncrementalFrameDecoder::new_with_dialect(
        JsonRpcFramingMode::ContentLength,
        1024,
        JsonRpcDialect::OptionalVersion,
    );
    let split = header.len() + 7;
    assert_eq!(
        lenient.push_bytes(&wire[..split]).expect("part 1"),
        Vec::<JsonRpcMessage>::new()
    );
    let msgs = lenient.push_bytes(&wire[split..]).expect("part 2");
    assert_eq!(
        msgs,
        vec![JsonRpcMessage::Notification(JsonRpcNotification::new(
            "stream/tick",
            Some(json!({ "n": 3 })),
        ))]
    );
    assert_eq!(lenient.buffered_len(), 0);

    // Missing Content-Length header fails with FramingError.
    let mut err_dec = IncrementalFrameDecoder::new(JsonRpcFramingMode::ContentLength, 128);
    assert!(matches!(
        err_dec.push_bytes(b"Content-Type: application/json\r\n\r\n{}"),
        Err(JsonRpcCodecError::FramingError { .. })
    ));

    // Non-numeric Content-Length fails with FramingError.
    assert!(matches!(
        err_dec.push_bytes(b"Content-Length: nope\r\n\r\n"),
        Err(JsonRpcCodecError::FramingError { .. })
    ));

    // Non-UTF-8 header bytes fail with FramingError.
    assert!(matches!(
        err_dec.push_bytes(b"Content-Length: \xff\xfe\r\n\r\n"),
        Err(JsonRpcCodecError::FramingError { .. })
    ));

    // Declared body larger than limit fails before body arrives.
    assert!(matches!(
        err_dec.push_bytes(b"Content-Length: 4096\r\n\r\n"),
        Err(JsonRpcCodecError::FrameTooLarge {
            actual: 4096,
            limit: 128,
        })
    ));
    assert_eq!(err_dec.buffered_len(), 0);
}
