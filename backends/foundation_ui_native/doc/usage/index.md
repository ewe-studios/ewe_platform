# Use the native core directly

## Create a local core

Use `NativeCore::builder(platform, ctx, registry).build()` with the default Cargo features.
Supply a host context and an `ActionRegistry` that contains the screen's Rust actions.
Install the state signer and render information in the context before you create the core.
Use this same context policy to render the screen and dispatch its actions.

Follow the [Rust registration example](../../README.md#run-local-rust-actions) to register a `host:feedback` action.
Run it from the native renderer with an event from the screen. The reply carries a haptic command.
The host decides how to perform the command on its platform.
Use [named updates](../../../foundation_ui_runtime/doc/usage/index.md) for application elements.

## Create a remote core

Call `NativeCore::remote` with the platform, action names, and a `HostTransport`.
The [Swift example](../../README.md#start-the-core) shows the capability exchange and action call.
Use the generated Kotlin counterpart on Android. Pass the event that the renderer supplies.
The transport sends one frame and returns an optional immediate reply.
A socket can deliver a later frame through a separate path.

A mixed Rust core can use `with_host_transport` or await `with_service` before it builds.
For a named service, the provider supplies the sender once. The core keeps that sender.
See [transport and event types](../../src/host.rs).

## Receive an update or a resource

Attach a `FrameListener` before Rust calls `push_ops` to send a later update.
Check [native core tests](../../tests/core_tests.rs) for replies, listener delivery, and invalid frame examples.
The `app` feature supplies `CoreSink` for signal-driven sends.
Read packaged files through [the host resource adapter](../../src/resources.rs) and the [resource manual](../../../foundation_resources/doc/usage/index.md).

[Native core manual](../index.md)
