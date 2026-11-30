# Getting started

[Manual](../index.md)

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
