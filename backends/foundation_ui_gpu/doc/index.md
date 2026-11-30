# `foundation_ui_gpu` manual

[Crate readme](../README.md)

This manual covers the graphics processing unit (GPU) service that a Foundation host owns.

- [Getting started](getting-started/index.md) submits a compute job and prints its result.
- [Usage](usage/index.md) draws on a named surface and borrows a browser device.
- [Internals](internals/index.md) defines the extension points.

Cargo enables Metal on Apple systems and Vulkan on Android and Linux. It enables DirectX 12 and Vulkan on Windows.
The WebAssembly (Wasm) build uses the browser graphics interface, WebGPU.
The graphics device must support the features and limits that you request.
[Cargo target choices](../Cargo.toml), [graphics settings](../src/lib.rs)
