# Internals

[Crate manual](../index.md)

## Send an action frame

The transport reads the encoded request before it calls the generated client.
The server checks the hello and action frames against the limits of the dispatcher. The dispatcher selects an action handler.
The hello must get a reply that reports the supported controls. A later action can get an empty reply.

```mermaid
flowchart LR
    Client --> Transport --> GeneratedExchange --> ActionService --> Dispatcher
```

The generated exchange carries the complete Foundation frame.

## Extend the crate

| Change | Owner | Contract |
| --- | --- | --- |
| Change the action envelope | [Action schema](../../proto/actions.proto) and [generator build script](../../build.rs) | Keep generated messages and the transport in agreement. Preserve the original hello and the optional action reply. |
| Add a host transport | [Platform transport](../../../foundation_connectrpc/src/shared/transport/platform.rs) | Use one exchange handle per request. Read one bounded chunk at a time. Close each handle once after cancellation or completion. |
| Extend the browser adapter | [Rust adapter](../../src/browser.rs) and [Fetch bridge](../../src/fetch.js) | Run network callbacks on the browser event loop. Release the exchange when the caller cancels. |
