# Internals

[Crate manual](../index.md)

The transport reads the wire request before it calls the generated exchange.
The server checks the hello and action frames with the dispatcher's limits.
A hello must produce a capabilities reply. A later action can produce an empty reply.

```mermaid
flowchart LR
    Client --> Transport --> GeneratedExchange --> ActionService --> Dispatcher
```

The generated exchange carries the complete Foundation frame.

| Change | Owner | Contract and check |
| --- | --- | --- |
| Change the action envelope | [Action schema](../../proto/actions.proto) and [generator build script](../../build.rs) | Keep generated messages and the transport in agreement. Preserve the original hello and the optional action reply. [Exchange tests](../../tests/exchange.rs) |
| Add a host transport | [Platform transport](../../../foundation_connectrpc/src/shared/transport/platform.rs) | Use one exchange handle per request. Read one bounded chunk at a time. Close each handle once after cancellation or completion. [Exchange tests](../../tests/exchange.rs) |
| Extend the browser adapter | [Rust adapter](../../src/browser.rs) and [Fetch bridge](../../src/fetch.js) | Keep each network session on the browser event loop. Release the exchange when the caller cancels. [Browser scenario](../../../../examples/ui_todo/tests/todo_browser_tests.rs) |

Run native integration checks after editing the envelope. Add a WebAssembly target check if the change touches Fetch.

```sh
cargo test --locked --profile uat -p foundation_ui_connectrpc --test exchange
cargo check --locked --profile uat -p foundation_ui_connectrpc --features browser --target wasm32-unknown-unknown
```
