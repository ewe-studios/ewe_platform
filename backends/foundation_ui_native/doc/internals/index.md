# How the native core works

Unified Foreign Function Interface (UniFFI) generates native language bindings to Rust.
The iOS renderer and Android renderer use the generated public interface.
The native bridge keeps the registered Rust or remote actions for each core.

1. The renderer receives a user event and gives the core its event data.
2. The core dispatches registered local actions or sends remote requests to `HostTransport`.
3. The core checks the incoming frame and rejects unsupported web operations.
4. The renderer applies the immediate return or a later frame from its delivery path.

See the [core](../../src/core.rs), [host types](../../src/host.rs), and [shared runtime](../../../foundation_ui_runtime/doc/internals/index.md).
See the [wire manual](../../../foundation_ui_wire/doc/index.md) for message layouts and frame operations.
The [command helpers](../../src/command.rs) create native rendering commands.
The [resource adapter](../../src/resources.rs) reads through a host-supplied file source.

## Extend the host boundary

- Put action rules in the application registry. Extend the core only when the shared host contract changes.
- Keep the Swift and Kotlin bindings paired with the native library from the same revision.
- Check immediate replies, callback errors, later delivery, and invalid frame handling when a transport changes.
- Check host resource errors and stream handling when a reader changes.

Use the [binding commands](../../README.md#generate-and-check-bindings), [native action tests](../../tests/core_tests.rs), and [resource tests](../../tests/resource_tests.rs).
Use the [operations manuals](../../../../bin/ewe_ui/docs/README.md) for platform build and publishing procedures.

[Native core manual](../index.md)
