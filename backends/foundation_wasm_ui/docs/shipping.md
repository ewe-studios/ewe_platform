# Shipping — features, bundling, testing

## Cargo features

The crate has no runtime-asset feature. The browser JavaScript (JS) files live in [`foundation_wasm_jsruntime`](../../foundation_wasm_jsruntime).

The crate is `#![no_std]` on wasm32. Build tooling (`build_tools`, `cli`, the
`ewe-wasm-bundle` binary) and the `server` module are **target-gated, not
feature-gated**: every native build carries them; wasm32 builds never see them.

## Building a wasm bundle

Annotate entrypoints, then let the build pipeline do discovery → compile →
wrappers → bundles:

```rust
#[wasm_bin]      pub fn app()   { /* App wiring */ }   // main-thread app
#[wasm_worker]   pub fn heavy() { /* … */ }            // web-worker entrypoint
#[wasm_service]  pub fn api()   { /* … */ }            // service-style entrypoint
```

```bash
# This crate's own CLI (built on every native build):
ewe-wasm-bundle plan  --target path/to/your-crate
ewe-wasm-bundle build --target path/to/your-crate --release --output dist
```

The output has the `.wasm`, a JS wrapper per entrypoint (with a
`__EWE_WASM_LOAD__` seam), optional single-file bundles (wasm as base64), and
runtime assets.

A browser build writes `bundle.js`, `bundle.tools.js`, and the separate `foundation-ui-stats.js` module.
The development wrapper imports `bundle.tools.js`. The release wrapper imports `bundle.js`.
Check the repository runtime artifacts with `ewe-wasm-bundle task run wasm-bundle:runtime --check`.

## Serving without a bundler

Depend on `foundation_wasm_jsruntime`. Read a runtime file by name through its
`Embedded` handle. The named constants give compile-time access.

```rust
use foundation_wasm_jsruntime::{EmbeddableDirectory, Embedded};

let frames = Embedded::default()
    .read_utf8_for("foundation-ui-frames.js")
    .expect("embedded runtime");
```

Serve each module at its import path and use a JavaScript media type.

## Check the delivered page

Serve the build files from the same origin as the application page.
Open the page and use a control. Check that the browser loads the guest and updates the mounted view.
Use the [complete item example](./getting-started.md#mode-2-native-server-streams-to-the-browser-fullstack) when the server supplies the rendering operations.

Serve the frame module and its imports together. Use the names in `foundation_wasm_jsruntime::BROWSER_MODULES`.

## Current limits

- **No `Component` lifecycle trait** — "it's all just functions". Composition is
  `Render`/`Slot` + `<Fragment>`; structural reactivity is `<Show>`/`<For>`.
- Pure-form `{slot}` values are evaluated once — values, not bindings.
- The signal runtime is single-threaded by design.
- `<For>`'s reorder path is correct but may over-move (LIS minimal-move pass is
  future work).

Design history and per-feature verification live in
[`specifications/39-foundation-wasm-ui/`](../../../specifications/completed/39-foundation-wasm-ui/)
and [`specifications/42-ui-component/`](../../../specifications/completed/42-ui-component/).

## Read the current browser document

Load the separate `foundation-ui-stats.js` module to measure the current document.
A page that loads either classic runtime bundle can import the module by its served URL.
During development and testing, load `bundle.tools.js` for the application runtime and browser test helpers.
In production, load `bundle.js` or `bundle.min.js`. The package entry and production scripts start without a statistics request.
Load one runtime bundle per page.

```javascript
import { observeElements, waitForTextChange } from "@ewe-studios/foundation-wasm-ui/foundation-ui-stats.js";

const selector = "#result";
const before = observeElements([selector]);
const previous = before.elements[0]?.text ?? "";
const changed = await waitForTextChange(selector, previous, { timeoutMs: 2000 });
if (changed !== null) {
  const after = observeElements([selector]);
  console.log(after.elements[0]?.bounds);
}
```

The measurement returns one entry per selector. A missing element returns
`null`. The bounds use browser viewport pixels. Compare the document and element
identities to detect a navigation or a replacement. The text wait also checks
for a change that arrived before it started. It returns `null` at the deadline.
Neither function writes to the page.
