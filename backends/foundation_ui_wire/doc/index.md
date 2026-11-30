# User interface frames

A user interface (UI) frame is one complete request or reply. Use this crate to write and verify frames across a transport boundary.

## Targets and features

The default `std` feature includes stream interfaces. Disable it for targets with allocation and no standard library. Enable `reference` for the reference codec and fixtures. See the [manifest](../Cargo.toml).

## Topics

- [Getting started](getting-started/index.md) runs a small example.
- [Usage](usage/index.md) describes public interfaces and host responsibilities.
- [Internals](internals/index.md) follows the implementation and identifies checks for changes.

[Crate readme](../README.md) · [Shared build storage](../../../docs/build-storage.md)
