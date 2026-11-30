# Internals

[Manual](../index.md)

## Follow generation and framing

```mermaid
flowchart LR
    Schema[Frame schema] --> Bindings[Generated bindings]
    Bindings --> Writer[Writer and feature gate]
    Writer --> Reader[Bounded reader]
    Reader --> Renderer[Receiver or renderer]
```

The schema defines the message fields and types. The sender selects supported operations. The receiver verifies the frame.

Start with [frame tables](../../schema/frame.fbs) and [operation tables](../../schema/ops.fbs).
Read [limits](../../src/limits.rs) and [read functions](../../src/read.rs) for the validation boundary.
Check [fixtures](../../fixtures) and [framing tests](../../tests/framing_tests.rs) for boundaries and order.

## Change a wire type

Edit the owning schema and run the [binding regeneration procedure](../../README.md).
Regenerate all language outputs together. Increase or account for the vocabulary version where the contract changes.
Run the generation drift check and the [fixture compatibility tests](../../tests/fixtures_tests.rs).
Run the [reference tests](../../tests/reference_tests.rs) with `--features reference` when the value schema changes.
Check both [browser](../../../foundation_wasm_ui/doc/internals/index.md) and native consumers for an operation change.
