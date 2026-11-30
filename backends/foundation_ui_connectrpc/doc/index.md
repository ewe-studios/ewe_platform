# `foundation_ui_connectrpc` manual

[Crate readme](../README.md)

This manual covers Foundation user interface (UI) actions over Connect remote procedure calls (RPCs).

- [Getting started](getting-started/index.md) negotiates a session using the generated client.
- [Usage](usage/index.md) connects the transport and shows the separate data service.
- [Internals](internals/index.md) describes frame validation and transport extensions.

Native hosts supply a network client. The `browser` feature enables the Fetch adapter on WebAssembly (Wasm).
The action service runs on native targets. [Public interfaces](../src/lib.rs), [Cargo features](../Cargo.toml)
