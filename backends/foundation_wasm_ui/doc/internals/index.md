# Internals

[Manual](../index.md)

## Follow the instruction flow

```mermaid
flowchart LR
    Tree[Template and signal scope] --> Receiver[Instruction receiver]
    Receiver --> Writer[Frame protocol]
    Writer --> Host[Browser runtime]
    Host --> Renderer[Mounted view]
```

A flush sends the queued instructions in one frame. The browser renderer applies the operations for its view.

Read [application setup](../../src/app.rs) and the [receiver](../../src/runtime.rs) to follow mount and flush.
[Mount scopes](../../src/mounted_scopes.rs) own scope registrations. Disposal removes the mounted subscriptions.
Use the [browser host](../../runtimes/foundation-wasm-ui.js) for frame application and browser action dispatch.
The [package hook](../../src/build_hook.rs) owns build integration. The [internals guide](../../docs/internals.md) gives more detail.

## Extend a renderer operation

Identify the shared or web form in the [wire contract](../../../foundation_ui_wire/doc/internals/index.md).
Update the Rust producer and browser consumer together. Preserve operation order and reject invalid targets.
Add a Rust [frame protocol check](../../tests/frame_protocol_tests.rs) and a [browser frame application case](../../integration/test/frames-apply.test.js).
Use a [live frame case](../../integration/test/live-frames.test.js) when the change affects mount, delivery, or disposal.
