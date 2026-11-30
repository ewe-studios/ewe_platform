# Usage

[Manual](../index.md)

## Select the host

Check [supported targets](../../docs/wasm-target-matrix.md) before you enable an import.
For a web guest, use the [JavaScript host module](../../runtime/foundation-wasm.js). Initialize one runtime per guest instance.
Run the [guest call](../getting-started/index.md#read-a-returned-number) to pass `21` to the guest and read `42`.
For WASI, use the [host module](../../src/wasi_host.rs) and the matching preview feature.

## Send a message or a stream

A transport envelope holds the message header and payload. The protocol identifier selects the handler that interprets the payload.
Keep bytes borrowed from guest memory inside the handler call. Copy bytes that must survive host acknowledgement.
For a sequence of chunks, use the [stream API](../../src/stream.rs). Keep the stream identifier and sequence with each send.
See the [guest stream operations](../../src/stream.rs) for chunk delivery and completion.

Use the [scheduling guide](../../docs/cooperative-scheduling-and-retry.md) when an operation waits or needs a retry.
A host message can carry a user interface frame. The [wire manual](../../../foundation_ui_wire/doc/index.md) defines that payload.

## Generate binary entries

Use `WasmBinGenerator::new` to discover a crate's Wasm entry points.
Inspect `plan()` before you write files. Use `generate()` to apply the plan.
See the [public generator](../../src/build_tools/mod.rs).
