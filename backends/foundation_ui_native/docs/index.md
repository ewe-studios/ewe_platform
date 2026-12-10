# Native user interface manual

Use one Rust view for Android, iOS, desktop, and the browser. On-device hosts call the registered action through the native core. A service uses the same action to serve a browser document or a native render frame.

| Step | Guide |
| --- | --- |
| Choose a host, build a starter, and check its first action | [Getting started](getting-started/index.md) |
| Define the first view, negotiate a remote response, and send a named update | [Build and connect a view](usage/index.md) |
| Test remote views against a local service | [Test a remote view](usage/testing.md) |
| Check package features and the example commands | [Crate readme](../README.md) |

The browser displays the initial Hypertext Transfer Protocol (HTTP) document before the runtime attaches. Native hosts apply the initial frame to the receiving view. All four hosts can apply a server stream update to a named element in the open view.

```mermaid
flowchart LR
    UI["Shared Rust index action"] --> Local["Core on device"]
    UI --> HTTP["HTTP index route"]
    Local --> Native["Native screen"]
    HTTP --> Native
    HTTP --> Browser["Browser document"]
    Stream["Server stream"] --> Native
    Stream --> Browser
```

A local core and a service use the same initial view action. The service can send updates after startup.

## Select native core features

The default Cargo features include the native action core. Enable `desktop` to use the native desktop host. Enable `tasks` for native build commands or `storage` for native storage. Enable `app` to send updates from local signals with `CoreSink`. See the [feature declarations](../Cargo.toml).

## Release and checkout builds

Use Swift or Kotlin bindings from the same revision as the Rust library. Published mobile packages at version `0.1.2` support the earlier action-backed Todo host.

The negotiated mobile index in this checkout uses new read-only host APIs. The generator still pins the published packages to `0.1.2`. For the new path, build and use the native packages from the same checkout. [Release tracking issue](https://github.com/ewe-studios/ewe_platform/issues/1731)
