# `foundation_ui_http` manual

[Crate readme](../README.md)

This manual covers native Hypertext Transfer Protocol (HTTP) routes for Foundation views.

- [Getting started](getting-started/index.md) runs a route that writes its first view.
- [Usage](usage/index.md) covers direct response writing and action routes.
- [Internals](internals/index.md) shows how to extend a route.

The crate exports its route interfaces on native targets. A browser can call these routes from a separate host.
Enable `live-stream` when a host uses the optional live-stream adapters. [Cargo features](../Cargo.toml)

Use the application operations guide to build and run a complete application. [Application operations](../../../bin/ewe_ui/docs/README.md)
