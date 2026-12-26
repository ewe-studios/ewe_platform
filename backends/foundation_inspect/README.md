# Foundation Inspect

Foundation Inspect reads interface facts and checks them against design rules.
It keeps the original snapshot so another evaluator can reproduce the findings.

The [runtime design check specification](../../specifications/runtime-design-checks.md) describes the rule catalog and host contracts.
The executable [skipped-heading suite](tests/acceptance/skipped_heading.rs) shares examples across native Rust, Chromium, and WebAssembly (Wasm).
The [em-dash suite](tests/acceptance/em_dash_overuse.rs) shares examples across native Rust and Wasm.

## Capture in a browser

Import `BrowserFacts` from `@ewe-studios/foundation-inspect`.
Pass the live document to the collector. Request the headings when a check needs the document outline.
The collector returns the document identity, each heading's identity, its level and text, and the nearest footer identity.

```js
import { BrowserFacts, CheckRunner, SkippedHeadingCheck } from "@ewe-studios/foundation-inspect";

const facts = new BrowserFacts(document);
const snapshot = facts.capture({ target: "accounts", facts: ["headings"] });
const runner = new CheckRunner([new SkippedHeadingCheck()]);
const result = runner.run("skipped-heading", snapshot);
```

The direct evaluator reads captured values. It works with Wasm disabled.
After a page edit, use the same collector to read a new snapshot.
Retain the first snapshot when a reviewer needs to replay its findings.
Request `body-copy` to collect the text and separator count for the em-dash rule.
Pass this snapshot to the Rust core or the explicit Wasm adapter for evaluation.
Set `body.listItems`, `body.termElements`, or `body.termDepth` in the collector options to change the scan limits.
The defaults are 2,000 list items, 32 elements per term search, and three element levels.
A stopped scan keeps its partial count and lists the limits in `body_copy.separator_limits`.
The em-dash rule returns `unknown` for this snapshot.

An app page that already loads `bundle.tools.js` can use `globalThis.FoundationUiInspection`.
This object exposes the collector, runner, and direct evaluator classes.
The production `bundle.js` loads the application runtime without inspection.

Use the live browser suite to check named text and bounds after an edit.
The suite keeps a browser viewport capture and checks that the document and element identities remain stable.

```sh
cargo test --profile uat -p foundation_browser --features browser-tests --test live_browser
```

## Capture a native window

Enable the `inspection` feature of the platform crate.
The GPUI desktop adapter reads named accessibility elements and captures the selected window.
The mobile adapter reads Android accessibility or iOS XCTest reports with their captures.
Use `WindowFacts` to read the window identity, coordinate space, element facts, and image scope.
Call `rule_snapshot` when a rule needs the available observations.
The native text reports have no complete heading levels or prose structure.

The [native window suite](../foundation_ui_native/tests/inspection_spec/window.rs) runs the desktop observer against a live Hello window.
It reads the mobile reports and images from a separate device run.
Build the app and server with the `desktop-hello` and `hello-server` features.
Set `FOUNDATION_INSPECT_GPUI_APP` to the app executable and `FOUNDATION_INSPECT_HELLO_SERVER` to the server executable.
Use a desktop session with permission to read accessibility and capture windows.

```sh
cargo build --profile uat -p foundation_ui_native --features desktop-hello,hello-server \
  --bin foundation-desktop-hello --bin hello-demo-server
cargo test --profile uat -p foundation_ui_native --features window-inspection-tests \
  --test inspection_spec -- --test-threads=1
```

Run one platform by passing its scenario module name to the test executable.
For mobile tests, use fresh evidence under `.artefacts/android-inspection/kotlin` and `.artefacts/ios-inspection`.
Each directory contains `before.json`, `after.json`, `before.png`, and `after.png`.
Android image evidence covers the full display. XCTest image evidence covers the selected window.

## Replay in Rust or Wasm

Native Rust callers pass the decoded `Snapshot` and `RuleSettings` to `shared::evaluate`.
Compile the same core for a browser with the `wasm` feature.

```sh
cargo build -p foundation_inspect --target wasm32-unknown-unknown --features wasm
```

Load the compiled module with the Foundation `WasmLoader`.
Import `WasmCheckCore` from `@ewe-studios/foundation-inspect/wasm` and pass the loader's runtime to its constructor.
Give this core to `CheckRunner` as the optional second argument.

```sh
cargo test --profile uat -p foundation_browser --features browser-tests --test inspect_acceptance
cargo run --profile uat -p foundation_testbed --no-default-features --features wasm --bin wasm-testbed -- browser backends/foundation_inspect/tests/wasm_guest --headless
```

Use `FOUNDATION_INSPECT_WASM` to select the compiled core for the ignored heading benchmark.
The report includes capture, serialization, browser transfer, and evaluation times.
Find the report in `.artefacts/inspect/heading-benchmark.json`.

```sh
FOUNDATION_INSPECT_WASM=/path/to/foundation_inspect.wasm \
  cargo test --profile uat -p foundation_browser --features browser-tests \
  --test benchmark -- --ignored --nocapture
```
