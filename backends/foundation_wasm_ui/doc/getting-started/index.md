# Getting started

[Manual](../index.md)

## Use it in an application

Run the [Todo browser application](../../../../examples/ui_todo/README.md#run-the-example). The page loads an initial frame into the element named `page`.
The [Rust export](../../README.md#install-a-browser-action-host) installs Todo's local host actions. Open the add dialog to see the local action update the mounted view.
The application passes its root, actions, and transport to `createApp` before calling `boot`.
[Production browser boot](../../../../examples/ui_todo/web/app.js)

For a new Rust-only widget, use the local signal example below. Use the browser test to verify the frame path separately.

## Mount a counter

Start with the [interactive browser guide](../../docs/getting-started.md) when you create an application.
Use `App::new()`, get the context and instruction receiver with `app.context()`, and build an `html!` tree.
Read the counter signal in a child slot and call `app.stabilize()?` to deliver queued instructions.
See [event bindings](../../docs/reactivity-and-events.md) to connect a button to the setter.

Run the existing compiled counter in the test host from the repository root.

```sh
node --test --test-name-pattern 'default App ships' backends/foundation_wasm_ui/integration/test/live-frames.test.js
```

The test invokes `mount_default_counter` through the guest export.
It checks that the mounted span has the name `default-count`, shows `5`, and receives two `EWF1` frames.
This test uses a document fixture. The interactive guide describes how to load a page in a browser.
[Counter test](../../integration/test/live-frames.test.js)
