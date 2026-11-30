# Application resource manual

A resource is a packaged file that an application opens by name.
The build layer stages files for each selected target. The runtime reads a resource as a stream.

| Topic | Use it to |
| --- | --- |
| [Getting started](getting-started/index.md) | Declare and stage one file. |
| [Direct use](usage/index.md) | Select build features, customize output, and stream a file. |
| [Code and extension](internals/index.md) | Find the stager, receipt reader, and host reader. |
| [Package readme](../README.md) | Find the complete build manifest and host-specific settings. |

The default `runtime` feature installs a host reader and opens resources.
Use `build` for file staging. Add `browser-package`, `mobile-launch`, `server`, or `browser-bindings` when needed.
See the [manifest](../Cargo.toml) for the feature selection.
