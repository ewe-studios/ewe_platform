# Usage

[Manual](../index.md)

## Write for one client

Build a `MessageT` for each step in order. Select `ClientCaps` for the web or native receiver.
Use `StreamSequencer` to generate the next header and set the request acknowledgement.
Pass a `WriterConfig` to `write_messages`. Inspect the report for removed or replaced operations.
[Writer](../../src/writer/mod.rs) · [Writer round trips](../../tests/writer_roundtrip_tests.rs)

Use the [vocabulary example](../../examples/vocabulary.rs) to inspect the accepted property types and shared or web forms.
Use a portable selector for a shared named placement. Write the selector kind and its text into `TargetSelectorT`.
[Named selector rules](../../src/vocab/target.rs)

## Read and validate

Call `read_frame` with `WireLimits` when you have one complete frame in memory. Keep the bytes alive while you use the typed read methods.
For a byte stream, use the [framing types](../../src/framing.rs) to read length-delimited frames with limits.
Inspect the frame kind before you use the payload. Apply messages in order and keep peer sequence validation in the host.
Use `reference` to check a known fixture through the [reference codec](../../src/reference).
