# Internals

[Crate manual](../index.md)

`serve_view` wraps a request in `ViewRequest`, calls the handler, then writes through its retained `ViewSession`.
The session owns the render scope until serialization finishes. The delivery layer sends headers and streams the body in bounded chunks.

```mermaid
flowchart LR
    Request --> ViewRequest --> Handler --> Response --> ViewSession --> Writer
```

The route keeps the session until the writer completes.

| Change | Owner | Contract and check |
| --- | --- | --- |
| Add a response format | [Response](../../src/response.rs), [delivery](../../src/delivery.rs), and [HTML writer](../../src/html.rs) | Preserve media type and incremental writes. Exercise short writes and writer failures. [Response tests](../../tests/response.rs) |
| Add action authorization | [Action route](../../src/action_route.rs) | Apply the policy before dispatch. Preserve action-name and frame validation. [Action route tests](../../tests/action_route.rs) |
| Add a live route | [Socket](../../src/socket.rs), [events](../../src/events.rs), and [live stream](../../src/live_stream.rs) | Retain the negotiated session and enforce replay and queue limits. Use the existing Todo route integration. [Server routes](../../../../examples/ui_todo/src/server.rs), [browser tests](../../../../examples/ui_todo/tests/todo_browser_tests.rs) |

Run the native integration suite after changing these contracts.
Enable `live-stream` when the change touches the optional adapters.

```sh
cargo test --locked --profile uat -p foundation_ui_http --features live-stream --test integration
```
