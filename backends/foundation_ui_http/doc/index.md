# `foundation_ui_http` manual

[Crate readme](../README.md)

Use this crate to serve a Foundation view over the Hypertext Transfer Protocol (HTTP).
Return a page that an ordinary browser can display or a frame that a Foundation client can read.

- [Getting started](getting-started/index.md) starts a server and sends a request for its first page.
- [Usage](usage/index.md) covers direct response writing and action routes.
- [Internals](internals/index.md) shows how to extend a route.

Run the server on a native target. A browser can open a connection to that server.
Enable `live-stream` to send changes after the first response. [Cargo features](../Cargo.toml)

Use the application operations guide to build and run a complete application. [Application operations](../../../bin/ewe_ui/docs/README.md)
