# `foundation_ui_connectrpc` manual

[Crate readme](../README.md)

Use this crate to send Foundation user interface (UI) actions over Connect.
A remote procedure call (RPC) asks a server to run a named operation.

- [Getting started](getting-started/index.md) starts a server and sends a hello from a generated client.
- [Usage](usage/index.md) shows how to send actions and make data calls.
- [Internals](internals/index.md) shows how the server checks actions and how to add a transport.

Give the adapter a network client from your native host.
Enable `browser` to use Fetch in a WebAssembly (Wasm) build.
The action service runs on native targets. [Public interfaces](../src/lib.rs), [Cargo features](../Cargo.toml)
