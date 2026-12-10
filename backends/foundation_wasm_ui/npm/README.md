# Ewe browser runtime

Install `@ewe-studios/foundation-wasm-ui` at the version of your Rust `foundation_wasm_ui` crate.

```js
import { WasmLoader, createApp, registerFrameApp } from "@ewe-studios/foundation-wasm-ui";
```

Use the module entry in a browser bundler. Supply your application's WebAssembly module and generated bindings.

For a classic script, copy `bundle.js` to your public directory and load it before your application.
Use `bundle.min.js` for the smaller deployment file. Both install `FoundationUiBootstrap` and `FoundationWasmRuntime` on the browser global object.

## Observe a browser view

Import `observeElements` and `waitForTextChange` from the package.
Both classic bundles expose them on `FoundationUiObservation`.

```js
const before = observeElements(["#status"]);
const status = before.elements[0];
const changed = await waitForTextChange("#status", status?.text ?? "", {
  timeoutMs: 2000,
});
```

A measurement includes text, viewport bounds, and element identity for each selector.
It returns `null` for a selector without an element.
The text wait returns the changed text or `null` at the deadline.
