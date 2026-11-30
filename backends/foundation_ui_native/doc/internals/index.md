# How the native core works

Unified Foreign Function Interface (UniFFI) generates the Swift and Kotlin code that calls Rust.
The native renderer uses that code to call the core. Each core keeps the actions that its screen can call.

1. When a user operates a control, the renderer gives the event to the core.
2. The core runs a registered action or gives the request to `HostTransport`.
3. The core checks the reply and rejects operations that require a browser.
4. The renderer applies the reply. It also applies frames that the host receives later.

See the [core](../../src/core.rs), [host types](../../src/host.rs), and [shared runtime](../../../foundation_ui_runtime/doc/internals/index.md).
See the [wire manual](../../../foundation_ui_wire/doc/index.md) for message layouts and frame operations.
The [command helpers](../../src/command.rs) create native rendering commands.
The [resource adapter](../../src/resources.rs) reads through a host-supplied file source.

## Extend the host boundary

- Add actions to the application's action registry. Update the core when the mobile hosts need a new shared operation.
- Use bindings and a native library from the same source revision.
- When you change a transport, check replies, later frames, invalid frames, and errors from the host function.
- When you change a file reader, check the chunks and errors the caller receives.

Regenerate the bindings after changing the Rust interface. [Binding commands](../../README.md#generate-and-check-bindings)
Rebuild the on-device application and check its first frame and a later update. [On-device walkthrough](../getting-started/index.md#change-an-on-device-todo-screen)
Use the [operations manuals](../../../../bin/ewe_ui/docs/README.md) for platform build and publishing procedures.

[Native core manual](../index.md)
