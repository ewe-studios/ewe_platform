# Internals

[Crate manual](../index.md)

## Send work to the device owner

A native device owner runs on its own thread. The browser event loop runs graphics callbacks on the browser.
The host keeps the service in its context. A queue with a size limit holds work for the owner.
The owner opens the device when the first job needs it. It keeps the resources until the service stops.

```mermaid
flowchart LR
    Host --> Service --> Queue --> Owner --> Device
    Owner --> Surface
```

The owner submits commands. It shows the current texture, which is the image that the device stores.

## Extend the crate

| Change | Owner | Contract |
| --- | --- | --- |
| Add a device provider | [Service and provider](../../src/lib.rs) | Implement `DeviceProvider`. Report the same setup error to waiting callers. Keep explicit retry and cleanup. |
| Add a drawing host | [RenderHost and surfaces](../../src/surfaces.rs) | Keep the target until the host removes it. Check the device size limit. Pause drawing at zero size. |
| Add a borrowed resource | [Lease contract](../../src/lease.rs) and [browser bridge](../../src/browser_handoff.rs) | Check the device and resource version. Return each grant once after the queue finishes or the device fails. |
