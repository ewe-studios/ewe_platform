# Checkbox wire verification

The macOS arm64 run passes all 19 vocabulary tests and the focused template lowering test.
All 12 TypeScript fixture tests pass.
Before the lowering change, that test fails because the frame has no Checkbox node.

The source-built project wire drift check passes on macOS arm64.
A separate output from the pinned FlatBuffers compiler matches every changed binding.
The browser bundle also matches a second build. The copied Apple and Android bindings match their sources.
The full version 14 row matches the previously released row. The current vocabulary tests confirm the bounds for version 15.

The changed Rust files pass the format check.
The package format check reports existing import order changes. [Formatting issue #455](https://github.com/ewe-studios/ewe_platform/issues/455)

The native controls and live interaction use separate checks.
See the [check](check.md) and [implementation notes](learnings.md).
