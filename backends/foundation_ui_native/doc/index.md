# Native core manual

The native user interface (UI) core receives events from a native renderer.
It runs Rust actions on the device or forwards requests to a server.
The core returns render frames, which are messages that describe view updates.

| Topic | Use it to |
| --- | --- |
| [Getting started](getting-started/index.md) | Run a native starter with either host. |
| [Direct core use](usage/index.md) | Select a core, transport, and frame listener. |
| [Code and extension](internals/index.md) | Trace actions, bindings, and resource reads. |
| [Package readme](../README.md) | Find the Rust and Swift examples and binding commands. |

The default build includes the native action core.
Use `app` for the local signal sink, `storage` for native storage, or `tasks` for operations in Rust.
See the [feature declarations](../Cargo.toml) for the dependency selection.
