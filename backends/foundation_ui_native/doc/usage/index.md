# Use the native core directly

## Create a local core

Use the default Cargo features. Call `NativeCore::builder(platform, ctx, registry).build()` to make a local core.
The context holds services for the screen. The registry lists the Rust actions the core can call.
Put the signer and the render settings in the context before you create the core.
Keep those settings when you draw the screen and handle its events.

Follow the [Rust registration example](../../README.md#run-local-rust-actions) to register a `host:feedback` action.
Give the action an event from the screen. The reply asks the device to give touch feedback.
The native host performs the operation on its platform.
Use [named updates](../../../foundation_ui_runtime/doc/usage/index.md) for application elements.

## Create a remote core

Give `NativeCore::remote` the platform, the server action names, and a transport that sends requests.
The first exchange lets the server and core agree on settings. [Rust example](../../README.md#start-the-core)
Use the generated Kotlin call on Android. Give the core the event from the renderer.
The transport sends one frame. It can return a reply at once or receive a later message through an open socket.

If the core runs local actions and calls a server, supply the transport before you build it.
Use `with_host_transport` or call `with_service` with `.await`. The core keeps the sender for later actions.
See [transport and event types](../../src/host.rs).

## Receive an update or a resource

Attach a `FrameListener` so the host receives any later frames sent through `push_ops`.
The listener receives the frame after the core writes it. Check the core's return value for a write or transport error. [Core source](../../src/core.rs)
Enable `app` to send changes from local signals with `CoreSink`.
Read packaged files through [the host resource adapter](../../src/resources.rs) and the [resource manual](../../../foundation_resources/doc/usage/index.md).

[Native core manual](../index.md)
