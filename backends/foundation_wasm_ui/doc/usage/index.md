# Usage

[Manual](../index.md)

## Scope state to the view

Use `App::scope()` for state that belongs to one mounted part of an application.
Use `Runtime::builder()` when a host needs to choose a protocol or memory allocator.
Use the default `App` frame protocol for normal browser rendering. Check [the application API](../../src/app.rs) and [runtime builder](../../src/runtime.rs).

A signal stores a value. An event binding connects a browser event to an action. The template uses both to produce rendering instructions.
Use `id` for stable element names. For a shared action update, use the [runtime named-update walkthrough](../../../foundation_ui_runtime/doc/getting-started/index.md).
Flush through `App::stabilize()` and handle the returned error.
Run the [local counter](../getting-started/index.md#mount-a-local-counter) to see a signal update the text in the browser.
For remote updates, use the [live frame scenarios](../../docs/scenarios/apps-and-frame-operations.md).
The mount handles incoming frames, checks the sequence, and applies operations in order.

## Package the browser runtime

Use the [shipping guide](../../docs/shipping.md) to select embedded assets or a package.
If a Rust host consumes prepared browser files, follow the [browser preparation procedure](../../../../bin/ewe_ui/docs/operations/building.md).
