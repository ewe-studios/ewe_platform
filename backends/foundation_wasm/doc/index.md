# WebAssembly guest host boundary

A WebAssembly (Wasm) guest is a compiled module. Its host runs it and supplies its interfaces. Choose the host before you choose the crate feature.

## Targets and features

`web` provides browser and JavaScript (JS) imports for supported web targets. `wasi` binds the WebAssembly System Interface (WASI) Preview 1. `wasip2` adds Preview 2 interfaces. See the [target matrix](../docs/wasm-target-matrix.md).

## Topics

- [Getting started](getting-started/index.md) runs a small example.
- [Usage](usage/index.md) describes public interfaces and host responsibilities.
- [Internals](internals/index.md) follows the implementation and identifies checks for changes.

[Crate readme](../README.md) · [Shared build storage](../../../docs/build-storage.md)
