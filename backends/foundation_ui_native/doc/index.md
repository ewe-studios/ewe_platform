# Native core manual

The native user interface (UI) core joins a mobile screen to its actions.
The renderer sends events to the core. The core runs a Rust action or sends a request to a server.
A render frame tells the renderer how to change the screen.

| Topic | Use it to |
| --- | --- |
| [Getting started](getting-started/index.md) | Run a native starter with either host. |
| [Direct core use](usage/index.md) | Choose where actions run and how the core sends or receives updates. |
| [Code and extension](internals/index.md) | Trace actions, bindings, and resource reads. |
| [Package readme](../README.md) | Read the Rust examples and find the binding commands. |

## Select native core features

The default build has the native action core.
Enable `app` to send updates from local signals. Enable `storage` for native storage or `tasks` for build commands.
See the [feature declarations](../Cargo.toml) for the dependency selection.
