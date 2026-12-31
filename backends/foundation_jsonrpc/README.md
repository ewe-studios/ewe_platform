# `foundation_jsonrpc`

This crate provides pure-Rust JavaScript Object Notation Remote Procedure Call (JSON-RPC) 2.0 types, dialect decoding, and incremental stream framing.
It has no runtime or transport dependencies.
It compiles on both native targets and WebAssembly (`wasm32-unknown-unknown`).
Callers pass every frame size limit explicitly to avoid hidden constants.

## Glossary

| Short form | Full term | Meaning |
| --- | --- | --- |
| A2A | Agent2Agent | Protocol for remote agent discovery and task execution. |
| ACP | Agent Client Protocol | Protocol for local coding harness communication over standard input and output. |
| API | Application Programming Interface | Public types and functions exported by a crate. |
| JSON | JavaScript Object Notation | Structured text format for data exchange. |
| JSON-RPC | JavaScript Object Notation Remote Procedure Call | Lightweight request, response, and notification protocol encoded as JSON. |
| NDJSON | Newline-Delimited JSON | Framing format with one compact JSON object on each line. |
| RPC | Remote Procedure Call | Protocol that invokes a named procedure across a process or network boundary. |
| stdio | Standard Input and Output | Process byte streams used for local subprocess communication. |
| UTF-8 | Unicode Transformation Format 8-bit | Variable-width byte encoding for Unicode text. |
| `wasm32` | WebAssembly 32-bit target | Portable sandboxed compilation target for browsers and edge workers. |

## Framing and Dialect Architecture

`FrameEncoder` serializes `JsonRpcMessage` values into bounded byte frames.
`IncrementalFrameDecoder` accepts arbitrary byte chunks and rejects oversized frames before full buffering.
It decodes complete messages under the selected `JsonRpcDialect`.

```mermaid
flowchart LR
    Msg["JsonRpcMessage (Request / Response / Notification)"] --> Enc["FrameEncoder::encode(framing, message, max_frame_bytes)"]
    Enc --> NdjsonOut["Ndjson (JSON line + newline)"]
    Enc --> ClOut["ContentLength (Content-Length header + body)"]
    NdjsonOut --> Wire["Byte Stream (stdio, socket, or wasm32 buffer)"]
    ClOut --> Wire
    Wire --> Dec["IncrementalFrameDecoder::push_bytes(chunk)"]
    Dec --> Strict["JsonRpcDialect::Strict2_0 (requires jsonrpc 2.0)"]
    Dec --> Opt["JsonRpcDialect::OptionalVersion (defaults missing jsonrpc to 2.0)"]
    Strict --> Out["Vec<JsonRpcMessage> or JsonRpcCodecError"]
    Opt --> Out
```

_Encoding and incremental decoding flow across `Ndjson` and `ContentLength` framing and both JSON-RPC dialects._

## Public Application Programming Interface (API) Summary

| Export | Kind | Purpose |
| --- | --- | --- |
| `JSONRPC_VERSION` | `const &str` | Canonical protocol version token (`"2.0"`). |
| `JsonRpcId` | `enum` | Correlation identifier: `Number(i64)` or `String(String)`. |
| `JsonRpcRequest` | `struct` | Outgoing or incoming request with `jsonrpc`, `id`, `method`, and optional `params`. Construct with `JsonRpcRequest::new`. |
| `JsonRpcNotification` | `struct` | One-way notification without `id`. Construct with `JsonRpcNotification::new`. |
| `JsonRpcResponse` | `struct` | Response matching an earlier `id` with `result` or `error`. Construct with `JsonRpcResponse::ok` or `JsonRpcResponse::err`. |
| `JsonRpcError` | `struct` | Structured error with numeric `code`, `message`, and optional `data`. Construct with `JsonRpcError::new` and `with_data`. |
| `JsonRpcMessage` | `enum` | Unified envelope (`Request`, `Response`, `Notification`) with `to_json_bytes`, `from_json_slice`, and `from_json_slice_with_dialect`. |
| `JsonRpcDialect` | `enum` | Version validation mode: `Strict2_0` (default) or `OptionalVersion`. Explicit non-`"2.0"` versions fail in both modes. |
| `JsonRpcFramingMode` | `enum` | Stream framing mode: `Ndjson` (default, `\n` or `\r\n`) or `ContentLength` (`Content-Length: <n>\r\n\r\n`). |
| `JsonRpcCodecError` | `enum` | Typed codec error: `FrameTooLarge { actual, limit }`, `FramingError { message }`, or `ProtocolViolation { message }`. |
| `FrameEncoder` | `struct` | Stateless encoder with `FrameEncoder::encode(framing, message, max_frame_bytes)`. |
| `IncrementalFrameDecoder` | `struct` | Stateful chunk decoder with `new`, `new_with_dialect`, `push_bytes`, and `buffered_len`. |

## Usage Examples

### Encode and Decode `ContentLength` Frames

```rust
use foundation_jsonrpc::{
    FrameEncoder, IncrementalFrameDecoder, JsonRpcFramingMode, JsonRpcId, JsonRpcMessage,
    JsonRpcRequest,
};
use serde_json::json;

let max_frame_bytes = 64 * 1024;
let request = JsonRpcMessage::Request(JsonRpcRequest::new(
    JsonRpcId::Number(1),
    "session/prompt",
    Some(json!({ "text": "Hello" })),
));

let wire = FrameEncoder::encode(JsonRpcFramingMode::ContentLength, &request, max_frame_bytes)?;

let mut decoder = IncrementalFrameDecoder::new(JsonRpcFramingMode::ContentLength, max_frame_bytes);
let mid = wire.len() / 2;
assert!(decoder.push_bytes(&wire[..mid])?.is_empty());

let decoded = decoder.push_bytes(&wire[mid..])?;
assert_eq!(decoded, vec![request]);
assert_eq!(decoder.buffered_len(), 0);
```

### Decode Lenient `Ndjson` Frames with `OptionalVersion`

```rust
use foundation_jsonrpc::{
    IncrementalFrameDecoder, JsonRpcDialect, JsonRpcFramingMode, JsonRpcMessage, JSONRPC_VERSION,
};

let mut decoder = IncrementalFrameDecoder::new_with_dialect(
    JsonRpcFramingMode::Ndjson,
    64 * 1024,
    JsonRpcDialect::OptionalVersion,
);

let messages = decoder.push_bytes(b"{\"method\":\"turn/started\",\"params\":{}}\n")?;
match &messages[0] {
    JsonRpcMessage::Notification(note) => {
        assert_eq!(note.jsonrpc, JSONRPC_VERSION);
        assert_eq!(note.method, "turn/started");
    }
    _ => panic!("expected notification"),
}
```

## Platform Integration

Two workspace crates depend on `foundation_jsonrpc` directly:

- **`foundation_ai`**:
  - `foundation_ai::backends::acp::jsonrpc` re-exports all core message types and delegates `stdio` framing to `FrameEncoder` and `IncrementalFrameDecoder`.
  - Standard ACP harnesses use `JsonRpcDialect::Strict2_0`. OpenAI Codex App-Server uses `JsonRpcDialect::OptionalVersion`.
  - `foundation_ai::backends::a2a::types` uses `JSONRPC_VERSION` and aliases `A2aJsonRpcError` to `foundation_jsonrpc::JsonRpcError`.
- **`foundation_connectrpc`**:
  - Re-exports this crate at `foundation_connectrpc::jsonrpc` for shared RPC protocol support.

## Testing and Verification

Run the native test suite and verify WebAssembly compilation from the repository root:

```sh
cargo test -p foundation_jsonrpc
cargo check -p foundation_jsonrpc --target wasm32-unknown-unknown
```
