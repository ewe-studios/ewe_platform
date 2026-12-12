# Browser application runtime

Mount a Rust view to attach it to the browser document. Use this crate to connect local state and apply updates to the mounted view.

## Targets and features

The default feature list is empty. The crate uses the web host for browser guests. `build-hook` provides package build integration. `tasks` enables package tasks. `browser-storage` adds browser storage. The JavaScript (JS) runtime assets are in [`foundation_wasm_jsruntime`](../../foundation_wasm_jsruntime). See the [manifest](../Cargo.toml).

## Topics

- [Getting started](getting-started/index.md) runs a small example.
- [Usage](usage/index.md) describes public interfaces and host responsibilities.

[Crate readme](../README.md) · [Shared build storage](../../../docs/build-storage.md)
