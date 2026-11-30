# Internals

[Crate manual](../index.md)

A native device owner runs on its own thread. Browser work runs on the browser event loop.
The host keeps the service in its context. A bounded queue passes jobs to the owner.
The owner opens its device on demand and retains the resources until shutdown.

```mermaid
flowchart LR
    Host --> Service --> Queue --> Owner --> Device
    Owner --> Surface
```

The owner submits commands and presents the current surface texture.

| Change | Owner | Contract and check |
| --- | --- | --- |
| Add a device provider | [Service and provider](../../src/lib.rs) | Implement `DeviceProvider`. Preserve shared initialization errors, explicit retry, and shutdown. [Service tests](../../tests/mod.rs) |
| Add a drawing host | [RenderHost and surfaces](../../src/surfaces.rs) | Retain the platform target until detach. Validate adapter extent and suspend on zero size. [Extent tests](../../tests/surfaces.rs) |
| Add a borrowed resource | [Lease contract](../../src/lease.rs) and [browser bridge](../../src/browser_handoff.rs) | Keep device identity and generation checks. Return each accepted grant once after queued work or device loss. [Lease tests](../../tests/leases.rs), [browser harness](../../tests/browser/check.mjs) |

Run the native integration tests before changing queue or surface behavior.
Run the browser fixture on a WebGPU host when changing the browser bridge.

```sh
cargo test --locked --profile uat -p foundation_ui_gpu --test integration
```
