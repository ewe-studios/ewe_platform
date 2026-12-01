# Application resource manual

Use this crate when an application needs to open files by stable names.
The build copies the files for each selected platform. When the application opens a file, it reads the bytes in chunks.

| Topic | Use it to |
| --- | --- |
| [Getting started](getting-started/index.md) | Declare and stage one file. |
| [Direct use](usage/index.md) | Select build features, customize output, and stream a file. |
| [Package readme](../README.md) | Find the complete build manifest and host-specific settings. |

## Choose the build and read features

The default `runtime` feature lets a host supply a resource reader.
Add `build` to copy the files for a package. Enable additional features for browser files, mobile launch files, or server delivery.
See the [manifest](../Cargo.toml) for the feature selection.
