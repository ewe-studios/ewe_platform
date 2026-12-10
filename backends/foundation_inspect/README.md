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

An app page that already loads `bundle.tools.js` can use `globalThis.FoundationUiInspection`.
This object exposes the collector, runner, and direct evaluator classes.
The production `bundle.js` loads the application runtime without inspection.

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
cargo test --profile uat -p foundation_inspect --features browser-tests --test acceptance
cargo run --profile uat -p foundation_testbed --no-default-features --features wasm --bin wasm-testbed -- browser backends/foundation_inspect/tests/wasm_guest --headless
```

Use `FOUNDATION_INSPECT_WASM` to select the compiled core for the ignored heading benchmark.
The report includes capture, serialization, browser transfer, and evaluation times.
Find the report in `.artefacts/inspect/heading-benchmark.json`.

```sh
FOUNDATION_INSPECT_WASM=/path/to/foundation_inspect.wasm \
  cargo test --profile uat -p foundation_inspect --features browser-tests \
  --test benchmark -- --ignored --nocapture
```
