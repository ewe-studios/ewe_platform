# Internals

[Manual](../index.md)

## Follow the guest boundary

```mermaid
flowchart LR
    Guest[Guest export] --> Envelope[Transport envelope]
    Envelope --> Import[Host import]
    Import --> Handler[Protocol handler]
    Handler --> Ack[Guest memory acknowledgement]
```

An import is a function the host supplies to the guest. The host routes the envelope to a handler. It acknowledges the guest memory slot after the handler returns.

- [Protocol contract](../../src/protocol.rs) owns message framing.
- [Memory allocation](../../src/mem.rs) owns guest slots and their lifetime.
- [Host runtime](../../src/host_runtime.rs) owns the scheduling boundary. [Per-host scheduling](../../docs/per-host-scheduling.md)
- [Entry generator](../../src/build_tools/mod.rs) owns binary source and manifest changes.

## Add an operation

Choose the host and document its import gate first. Add matching guest and host implementations.
Define who owns each buffer and when an acknowledgement releases it.
Keep retries and scheduling on the host contract. Check error behavior and success.
Run the [real fixture](../../integration/test/e2e-real-module.test.js) for a web import.
Use the [capability tests](../../tests/capability_tests.rs) or [stream tests](../../tests/stream_tests.rs) for their respective interfaces.
Use the [generator checks](../../tests/build_tools_validator_tests.rs) when you change entry discovery.
