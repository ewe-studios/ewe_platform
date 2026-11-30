# Design tokens for web and native

A design token is a named style value such as a color or spacing. Use one token set to generate browser and native theme outputs.

## Targets and features

The default build works without the Rust standard library and generates Cascading Style Sheets (CSS). Enable `native-manifest` for a native JavaScript Object Notation (JSON) manifest. See the [manifest](../Cargo.toml).

## Topics

- [Getting started](getting-started/index.md) runs a small example.
- [Usage](usage/index.md) describes public interfaces and host responsibilities.
- [Internals](internals/index.md) follows the implementation and identifies checks for changes.

[Crate readme](../README.md) · [Shared build storage](../../../docs/build-storage.md)
