# Browser application runtime

Use this crate to mount Rust views, attach reactive state, and apply updates in a browser.

## Targets and features

The default feature list is empty. The crate uses the web host for browser guests. `build-hook` provides package build integration. `tasks` enables package tasks. `embedded-js` includes JavaScript (JS) runtime assets. `browser-storage` adds browser storage. See the [manifest](../Cargo.toml).

## Topics

- [Getting started](getting-started/index.md) runs a small example.
- [Usage](usage/index.md) describes public interfaces and host responsibilities.
- [Internals](internals/index.md) follows the implementation and identifies checks for changes.

[Crate readme](../README.md) · [Shared build storage](../../../docs/build-storage.md)
