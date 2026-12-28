# Deterministic interface observations and design checks

Status: approved architecture. The catalog comes from the [Lets Design check index](https://github.com/ewe-studios/ewe-skills/blob/518c51818fadccf7f29ab5c88b8d6dc85a0cc104/ewe-skills/skills/letsdesign/checks/index.md), adapted from [Impeccable](https://github.com/pbakaus/impeccable), Apache-2.0, copyright Paul Bakaus.

## Decision and terms

Application authors need the same finding from the same measurements and rule settings.
Prefer direct observations from the running browser or device for every check that the host supports.
After an edit reaches the running application, collect fresh observations and rerun the affected checks.
Evaluate each rule against one recorded snapshot so the result can be replayed.

| Term | Meaning |
| --- | --- |
| Observation | A measured property with its unit, source, and target identity. |
| Snapshot | An ordered collection of observations for one captured application state. |
| Rule | A computation over a snapshot and explicit settings. |
| HTML | Hypertext Markup Language, which describes document content. |
| DOM | Document Object Model, the live browser tree. |
| CSS | Cascading Style Sheets, which control browser presentation. |
| Wasm | WebAssembly, the compiled module format. |
| GPUI | Zed's Rust desktop user interface framework. |

## Ownership and flow

`foundation_inspect` owns every rule identifier, definition, threshold, exemption, evaluator, and parity fixture.
It also owns the versioned measurement and finding contracts.
The same component delivers a Rust crate and a JavaScript package.
Rust consumers call the crate directly. JavaScript consumers import the package and can explicitly load the compiled Rust rules through Wasm.
The [component plan](../.workbenches/foundation_ui_platforms/runtime-catalog.md#platform-inspection-in-foundation_ui) assigns inspection adapters to platform modules inside `foundation_ui`.
`foundation_ui_native` selects the required tools. Each platform keeps inspection optional.
`foundation_browser` consumes that contract and drives a browser through the Chrome DevTools Protocol (CDP).
The rule engine compiles without a browser, a display server, or native desktop dependencies.

| Location | Responsibility | Dependency boundary |
| --- | --- | --- |
| `foundation_inspect/src/shared/` | Define versioned facts, rule settings, deterministic evaluation, and findings. | Both native Rust and Wasm use this module. |
| `foundation_inspect/src/wasm/` | Expose the shared core through the existing Foundation Wasm host conventions. | Use `foundation_wasm` where its host and guest interfaces fit. |
| `foundation_inspect/src/wasmbindgen/` | Provide JavaScript bindings if a consumer needs the separate `wasm-bindgen` interface. | Gate the adapter and dependency behind their own feature. |
| `foundation_inspect/js/` | Own the browser fact collector, runner, and selected JavaScript rule classes. Use the same rule definitions and parity fixtures as Rust. | Publish this code as an independent npm package. Its JavaScript entry points work without Wasm. |
| `foundation_ui/gpui/inspection` | Move the current `foundation_gpui` inspector into the GPUI core. Read live window facts. | Keep desktop dependencies optional. |
| `foundation_ui/web/inspection` | Adapt browser measurements for component checks. | Reuse `foundation_browser` and the independent `foundation_testbed` runner. |
| `foundation_ui/ios/inspection` and `foundation_ui/android/inspection` | Adapt each device's measurements to the shared contract. | Reuse common report conversion in `foundation_mobile`. |
| `mobile/ios/` and `mobile/android/` | Own the Swift and Kotlin operations that require native device interfaces. | Return measured values and identify unavailable facts. |
| Runtime consumers | The tooling for `foundation_ui_runtime`, `foundation_wasm_ui`, and other consumers can select inspection package exports. | Each consumer decides which exports to bundle. Production application bundles omit tooling by default. |

### JavaScript package and delivery

Place `package.json` in `backends/foundation_inspect/js/`. Use the existing package scope and the name `@ewe-studios/foundation-inspect`.
Export the collector, direct checks, and runner as JavaScript modules. Keep the Wasm adapter behind an explicit import.
Importing the collector must work independently of any Ewe application runtime. It must leave the page untouched until called.
Use `foundation_inspect/js/` as the single source for browser rules and `BrowserFacts`. Keep runtime observation helpers in `foundation-ui-stats.js`.
Build the package archive and install it in an empty consumer project. Test the public imports in a live browser through CDP.
Check the published files and package version using the existing npm release conventions.

Use the existing Wasm tooling to build and package the core where practical. Keep user interface packaging outside the shared rule engine.
Check that the native and Wasm rule builds have no dependency on the platform crates.
Check each application build with inspection disabled. Enable inspection separately and verify the platform adapter against the shared contract.
If the separate binding adapter becomes necessary, check its build independently.

```mermaid
flowchart LR
    Browser[Live browser] --> Snap[Typed observations]
    Source[File or supplied markup fragment] --> Snap
    Native[Live native window] --> Snap
    Snap --> Wasm[Reference Rust rules in Wasm]
    Snap --> NativeRust[Same Rust rules in a native build]
    Snap --> JS[Selected direct JavaScript checks]
    Wasm --> Findings[Common findings]
    NativeRust --> Findings
    JS --> Findings
```

Each adapter identifies the evidence it can supply. Pure rules inspect those values without opening a browser or launching an application.

- Keep runtime observation helpers in [foundation-ui-stats.js](../backends/foundation_wasm_jsruntime/runtimes/foundation-ui-stats.js). Use `foundation_inspect/js/` as the single source for rules and `BrowserFacts`.
- Register observation and rule modules through the tooling entry. Development and tests load `bundle.tools.js`. Production loads `bundle.js`.
- Keep browser session control, viewport selection, screenshots, and error-event collection in [foundation_browser](../backends/foundation_browser).
- Use `HTMLParser::parse` for file processing or when a caller needs a structured tree from a supplied HTML fragment.
  The [parser](../backends/foundation_html/src/parsers.rs) retains attributes, children, and source offsets. Label these observations as source evidence.
  Read the live DOM directly for browser checks. If a required live measurement is unavailable, record the reason and return `unknown`.
- Implement every reference rule in Rust and compile the core to Wasm. Compile the same source natively for offline checks.
- Use [foundation_wasm](../backends/foundation_wasm/src) for the Wasm boundary. Pass versioned snapshots and settings into the core. Return findings through the same contract.
- Keep the catalog separate from collection. Add a rule by declaring its required observations, settings, evaluation function, and evidence fixtures.

## Browser collection and direct JavaScript checks

JavaScript owns browser fact extraction. The collector works when the page cannot load Wasm.
The browser driver can load the collector through CDP and request observations without downloading or instantiating Wasm.
The driver can stream snapshots to a native Rust process or record them for replay.
This path also serves live inspection when it costs less than loading the core into each page.
Verify it with a real browser, zero Wasm requests, and no Wasm instantiation.
Adapters collect requested facts from the document, rendered layout, paint, hit tests, controlled events, and accessible canvas pixels.
Record inaccessible inputs and their reasons. Install event collectors before triggering the event.
The browser driver may supply privileged observations, such as window screenshots. Mark their origin in the snapshot.

### JavaScript classes and their tests

| Proposed class | Public operation | Responsibility |
| --- | --- | --- |
| `BrowserFacts` | `capture(request)` | Read requested facts from the supplied live document. Return a versioned snapshot with target identities and missing-input reasons. |
| `SkippedHeadingCheck` | `evaluate(snapshot, settings)` | Evaluate one rule from captured values. Declare its rule identifier, required facts, and supported snapshot version. |
| `CheckRunner` | `run(ruleId, snapshot, settings)` | Select a registered evaluator compatible with the snapshot. Use the supplied core adapter when no compatible direct evaluator exists. |

Use one class per direct rule and register instances explicitly. Pass the collector its document and the runner its evaluators and optional core adapter.
Keep collection independent: a caller can request a snapshot without constructing a runner or loading Wasm.
The evaluator accepts plain data. It reads no browser globals, clocks, or random values.
If the caller supplies no compatible evaluator or core adapter, return `unknown` with the rule identifier and reason.
Return the snapshot to the caller for native evaluation or replay. Keep the reason distinct from missing browser facts.

Use [foundation_browser](../backends/foundation_browser/src/browser.rs) for live contract tests over CDP.

1. Open a fixture page containing a level-two heading followed by a level-four heading.
2. Load the tools and use `Page::eval` to invoke the public collector and runner.
3. Assert one skipped-level finding in Rust. Compare its target identity and values with the captured snapshot.
4. Change the second heading to level three on the open page. Capture again and assert the finding clears.
5. Replay the first snapshot through the direct evaluator and the Rust core. Check that both reproduce the initial finding.
6. Omit the direct evaluator and core adapter. Assert `unknown` and confirm the caller still receives the snapshot.

Run the browser-only cases with Wasm disabled. Verify the production bundle separately through the same browser driver.

Use `foundation_testbed` to build the Wasm test module and run it in Chromium through `foundation_browser`.
Use `wasm-testbed browser` for Foundation Wasm tests. Use `wasm-testbed bindgen` for tests of the optional binding adapter.
Run native Rust rules with Cargo. Use identical snapshots and settings for the native, Wasm, and direct JavaScript tests.

Give each check and each observation capability its own acceptance suite. Cover all agreed examples for that behavior in its suite.
Write each acceptance scenario once with `ewe_specs`. Follow the Lets Begin story format used by the Hello acceptance tests.
Each suite defines its protocol. Register a driver for each surface that supports that protocol.
Each scenario owns its steps, examples, and expected findings. A protocol driver connects those steps to one execution surface.
Run the same rule scenario with native Rust, compiled Wasm, and each supported direct JavaScript evaluator.
Give each driver the same snapshot. Assert the expected evidence in the shared scenario, including target identity and finding order.
Keep live capture and page edits in browser scenarios. Their driver uses `foundation_browser` to change and observe the open page.

Start performance trials with skipped heading levels, repeated container text, and overflowing text.
These candidates use ordered headings, text groups, or measured bounds. Their inclusion depends on the results.
Try `skipped-heading` first. Its ordered records include target identity, heading level, text, and nearest footer identity.
Keep the browser adapter's painted and mockup filters. Apply the source footer transition rule in both evaluators.
Compare collection time separately from evaluation time. Give both evaluators identical captured inputs and settings.
Measure cold startup, warm median and 95th percentile, snapshot transfer cost, and additional compressed bundle bytes.
Record the browser version, device, fixture size, and sample count. Include small and large pages.
Prefer direct execution when it serves a documented browser use case and its measured cost supports that choice.
Require matching statuses, target identifiers, raw evidence, and finding order across JavaScript, Wasm, and native Rust.
Include missing inputs, exact threshold values, and multiple findings. Define rounding in the rule contract.
Confirm each browser-only path works with Wasm disabled. Keep tooling outside the production bundle.

## Catalog and required observations

The table groups the 62 source identifiers by their primary inputs. Individual rules may require evidence from more than one group.
Keep the severity, exemptions, thresholds, and attribution from each source definition when implementing its rule.
Read each rule's declared surfaces before dispatch. The table groups inputs and does not extend those declarations.
For example, the catalog assigns `design-system-font-size` to source analysis and `text-occlusion` to a live browser.
The catalog declares no native surfaces. Prove each native adaptation separately before advertising its support.

| Input family | Catalog identifiers |
| --- | --- |
| Text, order, and container identity | `em-dash-overuse`, `marketing-buzzword`, `aphoristic-cadence`, `theater-slop-phrase`, `skipped-heading`, `repeated-container-text` |
| Rendered type, lines, and typography | `overused-font`, `flat-type-hierarchy`, `italic-serif-display`, `oversized-h1`, `extreme-negative-tracking`, `line-length`, `tight-leading`, `heading-rhythm`, `justified-text`, `straggler`, `unbalanced-heading`, `tiny-text`, `undersized-ui-text`, `all-caps-body`, `wide-tracking` |
| Geometry, containment, viewport, and hit tests | `nested-cards`, `monotonous-spacing`, `icon-tile-stack`, `hero-eyebrow-chip`, `kicker-above-heading`, `numbered-section-labels`, `edge-flush-cards`, `text-occlusion`, `first-viewport-column-overflow`, `cramped-padding`, `body-text-viewport-edge`, `text-overflow`, `clipped-overflow-container` |
| Paint, layers, and visible colors | `side-tab`, `border-accent-on-rounded`, `gradient-text`, `ai-color-palette`, `cream-palette`, `shape-assembled-illustration`, `dark-glow`, `radial-halo`, `radial-spotlight-glow`, `gpt-thin-border-wide-shadow`, `repeating-stripes-gradient`, `codex-grid-background`, `organic-clip-path`, `buried-raster`, `hard-offset-shadow`, `gray-on-color`, `low-contrast` |
| Motion, state, load, and observed events | `bounce-easing`, `pulsing-dot`, `blinking-cursor`, `marquee`, `broken-image`, `script-error`, `content-hidden-at-rest` |
| Computed properties and supplied design tokens | `design-system-font`, `design-system-color`, `design-system-radius`, `design-system-font-size` |

## Platform evidence

| Source | Evidence to collect | Limit to record |
| --- | --- | --- |
| Live browser | DOM text, roles, computed CSS, text ranges, clipping ancestors, viewport, hit tests, image load state, errors, and captures. | Record frame and document identity. Report inaccessible frames. Install error collection before navigation. |
| Rust source analysis | Parsed text, headings, authored attributes, and token declarations from supplied files. | Source cannot establish final layout, occlusion, or successful image decoding. |
| Android | Read text, bounds, and visible elements from one selected window report. Capture the same application through the existing device support. | A text node alone cannot establish its font, background, or complete visibility. |
| iOS | Use the retained XCTest window for named text, bounds, and captures. Use authored theme data when the caller supplies it. | Distinguish selected-window evidence from full-display captures. |
| GPUI desktop | Use native window identity, accessibility text and bounds, and actual window captures on each desktop system. | Authored Foundation view data and final window pixels provide separate observations. |

For example, change a visible heading from level four to level three while the page stays open.
Observe the updated heading sequence in that document and verify that the original skipped-level finding clears.
For contrast, record both resolved colors. Return `unknown` when a composited backdrop prevents a reliable measurement.

## Results and repeatability

Use the source contract fields: `check`, `surface`, `target`, `status`, `severity`, `findings`, `inputs`, `evidence`, and `notes`.
Use `pass`, `fail`, `advisory`, `unknown`, or `not-applicable`. Keep advisory findings distinct from blocking defects.
Return `unknown` for missing inputs. Return `not-applicable` when the rule has no meaning on that surface. Record the reason.

Capture the viewport, coordinate system, pixel scale, theme, locale, font readiness, motion settings, and application state used by each measurement.
Use stable target identifiers and sort findings consistently. Preserve raw values before rounding.
Configure sampling limits, deadlines, and thresholds. Report partially collected evidence when limits apply.
Collect only the text, geometry, and image regions required by the selected checks.
For motion, compare samples from a controlled clock or report the sampling interval and limits.

## Verification

1. Compare the catalog identifiers against the source index. Reject duplicate or missing registrations.
2. Give each rule a positive, negative, boundary, and missing-input fixture.
3. Replay identical captured inputs through each supported evaluator. Compare status, severity, target identity, and measured values.
4. Run live browser fixtures for layout, clipping, image loading, and startup errors. Verify tooling adds no observation markers to application content.
5. Check native rules with real window observations. Record the precise evidence when a platform supports only part of a rule.
6. Verify that production starts with zero tooling requests. Verify browser checks through the normal tooling bundle.
