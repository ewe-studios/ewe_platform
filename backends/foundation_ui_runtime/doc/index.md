# Shared view and action runtime

Use this crate to register typed actions, validate their input, and build a view update for web or mobile.

## Targets and features

Enable `action-server`, `action-browser`, or `action-mobile` for the selected host. A declaration without an explicit origin uses the enabled action feature to choose its origin. Check the [action coverage](../tests/action_macro_tests.rs).

## Topics

- [Getting started](getting-started/index.md) runs a small example.
- [Usage](usage/index.md) describes public interfaces and host responsibilities.
- [Internals](internals/index.md) follows the implementation and identifies checks for changes.

[Crate readme](../README.md) · [Shared build storage](../../../docs/build-storage.md)
