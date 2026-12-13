# Server rendering and frame delivery

EWF1 identifies a binary user interface frame. A live channel retains a sequence of frames for connected clients.
Server-sent events (SSE) deliver text events over a Hypertext Transfer Protocol (HTTP) connection.

## Render the first page

A pure `html!` template returns an `Html` value. Call `to_markup()` to obtain its first-page markup.
A mounted WebAssembly application can emit its first frame directly to the browser.
A native application can collect its frames or publish them to a live channel.

## Collect application frames

```rust
use foundation_wasm_ui::{html, App};

let (app, frames) = App::server();
let (ctx, receiver) = app.context();
app.mount(html! { ctx, receiver, <span>"Ready"</span> });
app.stabilize()?;
assert_eq!(&frames.borrow()[0][4..8], b"EWF1");
```

## Publish application frames

```rust
use foundation_wasm_ui::{html, App};
use foundation_wasm_ui::server::{FrameBroadcastSink, LiveChannel};

let channel = LiveChannel::new(1, Default::default(), Default::default());
let app = App::with_protocol(FrameBroadcastSink::new(channel.sender()));
let (ctx, receiver) = app.context();
app.mount(html! { ctx, receiver, <span>"Ready"</span> });
app.stabilize()?;
```

Keep the channel in the server context. A connection subscribes with its last applied sequence.
The server sends retained frames in order before sending new changes.
A frame mount supplies the cursor automatically when it reconnects.

## Choose a response format

Use [the complete Rust application](getting-started.md#mode-2-native-server-streams-to-the-browser-fullstack) to serve an item summary, snapshot, and feed.
Its router creates the item URLs. The browser runtime registers elements only.

| Exchange | Browser setup | Server response |
| --- | --- | --- |
| One plain summary | `mount-data` with `method="GET"` and `api`. | Status 200, `text/html`, and the markup to insert. |
| One item snapshot | `mount-data` with `method="GET"`, `protocol="frame"`, and `api`. | Status 200, `application/vnd.ewe.frame`, and exactly one bare `EWF1` frame. |
| SSE feed | `mount-stream` with `transport="sse"` and `protocol="frame"`. | `text/event-stream`. Each event has one base64-encoded frame in its `data:` field. |
| WebSocket feed | `mount-stream` with `transport="ws"` or `transport="websocket"` and `protocol="frame"`. | An upgraded connection. Send one bare `EWF1` frame per binary WebSocket message. |
| Streaming HTTP feed | `mount-stream` with `transport="chunked"` and `protocol="frame"`. | `application/primal-frame`. Prefix each frame with its four-byte little-endian byte length. |

The frame reader uses the byte length to find boundaries across HTTP chunks. An HTTP chunk can hold part of one frame or several frames.
Use the server's `Response::frame` to send a snapshot.
Use a `StreamHandler` with the `live-stream` feature for SSE. Connect a `LiveChannel` to the same application that publishes updates.

A one-shot fetch checks the HTTP status before it parses the body.
Use `protocol="json"` with ordinary `application/json` to apply a signal-patch object.
Use `text/html` for markup. A protocol attribute overrides the normal media-type rule when its name is supported.

## Open a feed and recover it

Set `data-channel-id` to the stream ID when it is known. Set `data-resume-from` only if the view already has those updates.
The frame mount sends `stream_id` and `resume_from` on reconnect when it has a cursor.
Keep the subscription and snapshot scoped to the same item and caller.
On HTTP 410, an application can request a fresh snapshot and then resume at its recorded position.
Register an application snapshot loader for automatic recovery. See [the recovery API](../runtimes/foundation-ui-frames.js).
Removing the stream element releases the connection. A local frame mount with `transport="local"` opens no connection.

## Follow a production router

Todo mounts `/open-count` and `/live` in its application router. Its browser entry chooses the initial and live routes.
Use your own endpoint names. There is no implicit `/__primal/live` in an application.
[Todo route registration](../../foundation_ui_native/examples/ui_todo/src/server.rs) · [Todo browser entry](../../foundation_ui_native/examples/ui_todo/web/app.js)
