# Ewe browser runtime

Install `@ewe-studios/foundation-wasm-ui` at the version of your Rust `foundation_wasm_ui` crate.

```js
import { WasmLoader, createApp, registerFrameApp } from "@ewe-studios/foundation-wasm-ui";
```

Use the module entry in a browser bundler. Supply your application's WebAssembly module and generated bindings.

For a classic script, copy `bundle.js` to your public directory and load it before your application.
Use `bundle.min.js` for the smaller deployment file. Both install `FoundationUiBootstrap` and `FoundationWasmRuntime` on the browser global object.

## Observe a browser view

Use `bundle.tools.js` during development and testing. It runs the same application runtime and installs the observation and test helpers.
Use `bundle.js` or `bundle.min.js` in production. Load one runtime bundle per page.

Import the observation functions from the separate `foundation-ui-stats.js` export when you only need the statistics module.
When you serve a classic bundle, copy the statistics module from `ui/runtimes` and import its served URL.
The package entry and production bundles load independently of the statistics module.

```js
import { observeElements, waitForTextChange } from "@ewe-studios/foundation-wasm-ui/foundation-ui-stats.js";

const before = observeElements(["#status"]);
const status = before.elements[0];
const changed = await waitForTextChange("#status", status?.text ?? "", {
  timeoutMs: 2000,
});
```

A measurement includes text, viewport bounds, and element identity for each selector.
It returns `null` for a selector without an element.
The text wait returns the changed text or `null` at the deadline.
