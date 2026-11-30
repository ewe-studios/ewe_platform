# `foundation_ui_gpu` manual

[Crate readme](../README.md)

This manual covers the graphics processing unit (GPU) service that a Foundation host owns.

- [Getting started](getting-started/index.md) checks a surface and runs a compute job.
- [Usage](usage/index.md) draws on a named surface and borrows a browser device.
- [Internals](internals/index.md) defines the extension points and their tests.

Cargo selects Metal on Apple targets, Vulkan on Android and Linux, and DirectX 12 or Vulkan on Windows.
WebAssembly (Wasm) uses browser WebGPU support. An available device must meet the requested features and limits.
[Cargo target choices](../Cargo.toml), [graphics settings](../src/lib.rs)
