# Learnings

## Index

| ID | Topic | Unit | Date |
| --- | --- | --- | --- |
| L1 | `foundation_http` handlers own protocol sinks | setup | 2027-01-01 |
| L2 | `foundation_macros` route and service expansion rules | setup | 2027-01-01 |
| L3 | `foundation_netio` multipart and SSE baseline | setup | 2027-01-01 |

An agent reads the index first. It reads only the rows that the current unit needs.

## L1

`foundation_http` handlers own raw streams and protocol upgrades (`Serve`, `H2Serve`, `H3Serve`, `CfServe`, `WebServe`) → async middleware must wrap `on_request`, `on_response_head` (`BodyTransform`), and `on_response_complete` rather than buffering a response struct.

Verified in `backends/foundation_http/src/native/serve.rs`, `h2_connection.rs`, and `h3_server.rs`.

## L2

`#[foundation_http::get]` replaces a function with a same-named unit struct and `#[foundation_connectrpc::service]` targets traits without per-method structs → `mcp = { ... }` inside HTTP route macros and `#[mcp_tool(...)]` scanned by `#[service]` avoid Rust macro-ordering and trait-method emission limits.

Verified in `backends/foundation_macros/src/http_route.rs` and `backends/foundation_macros/src/connectrpc_service.rs`.

## L3

`foundation_netio` already implements `ReconnectingEventSourceTask` (`Last-Event-ID`) and `body_reader.rs` decoders, while `MultipartBody` lives in `foundation_deployment` → promote `MultipartBody` into `foundation_netio` and add only the streaming server parser and thin `SimpleResponse` convenience methods.

Verified in `backends/foundation_netio/src/event_source/native/reconnecting_task.rs`, `body_reader.rs`, and `backends/foundation_deployment/src/providers/common/multipart.rs`.
