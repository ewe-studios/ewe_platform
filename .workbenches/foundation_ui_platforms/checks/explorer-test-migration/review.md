# Explorer test inventory review

This review compares the three migration inventories with source registrations. It does not report test execution.

## Registration totals

| Area | Registered source count | What the count means |
| --- | ---: | --- |
| Explorer acceptance Rust modules | 28 test attributes before macro expansion | The Android macro expands to 14 Local and Server cases plus one registration-table test. |
| Android language tests | 15 generated tests | Seven named cases run in each mode, plus one check against `language::CASES`. All device cases are ignored by default. |
| Apple mobile UI tests | 10 XCTest methods | Two batch language methods, two keyboard methods, two VoiceOver methods and four held/unfocused reply methods. The seven language cases run inside each batch method. |
| Browser acceptance | 3 Rust test functions | Tests cover language, catalog, and grouped workflow paths. Cases are loops or helper calls, not separate test-runner cases. |
| Desktop acceptance | One custom, non-harness target | `desktop_acceptance` has `harness = false` and `test = false`; its `main` runs the scenario sequence. It is not a set of independently discovered Rust tests. |
| Desktop headless | 217 test functions | 32 registered module files contain test attributes; `sample_outcomes.rs` supplies helpers and registers none. The inventory correctly reports 217. |
| Explorer integration | 46 test functions | 19 files contain test attributes, including 13 signed-session tests. |
| Foundation web/component | 53 component tests, 3 behavior-matrix tests | These are emitted markup and behavior contracts, not live desktop, browser, or device interactions. |
| Foundation shared tests | 42 test functions | The 16 files under `tests/shared/` register host-independent state, component and layout checks. |
| Foundation desktop inspection | 6 tests | The target has 6 functions across its root and two modules, gated by `gpui-inspection`. |

Counts come from `#[test]` and `#[valtron_test]` attributes in the registered Rust source, plus XCTest methods and the Android macro. They do not imply that a target ran or passed.

## Findings

### P1: Host coverage remains concentrated on Story 01

The acceptance inventory accurately identifies Apple, Android, browser and native desktop registrations for the language story. The Apple target does not register the other numbered component outcomes. Its seven language outcomes are batched into two methods, one per delivery mode, so the test runner cannot isolate each named language case.

The Android macro creates individually named tests for seven cases in both modes. Browser acceptance uses three Rust test functions for grouped workflows. Desktop acceptance runs through a custom executable. Record these differences wherever the plan requires one discoverable scenario per host and mode. Do not count the frame-based `integration` test as native Apple interaction: it loops over `NativePlatform::Ios` and `Android`, but uses `NativeCore` and `RefStore`, without simulator input or accessibility observation.

### P1: No acceptance registrations exist for most components on Apple, Android, or browser

The desktop headless suite has 217 simulated desktop tests, and the shared control target contains seven specifications with desktop Local and Server registrations. These records do not establish native device or browser component interaction. Foundation web component tests verify markup and behavior wiring; they do not run the Explorer in a browser. The acceptance inventory itself covers only the language workflow on Apple and Android and a limited set of browser workflows.

Keep the host gaps explicit in coverage reporting. Before claiming cross-host component coverage, add per-outcome registrations and drivers for each applicable host, or record a reason that a host cannot run that case.

### P2: Several headless tests combine user outcomes with renderer evidence

The headless inventory marks combined assertions with both **A** and **I**, including avatar resizing, checkbox accessibility attributes, chart summaries and layout, date-picker accessibility, and many review suites. This is useful for inventory, but the test functions still combine user-visible outcomes with renderer or accessibility-tree observations. A failure can therefore mix behavior and host evidence in one result. Keep the asserted observations separately listed, and split functions where independent outcomes need independent failure reports.

### P2: Desktop headless and integration coverage intentionally overlap

The same outcomes appear in live acceptance and frame integration: Switch settings, form validation, collection selection, dialog behavior, image recovery, tabs and language changes. The inventories generally explain which observations belong at each layer. Preserve that distinction: visible state and interaction belong to acceptance; action identity, frame updates, stale-action rejection and protocol behavior belong to integration. Do not retire either check based on matching story numbers alone.

### P3: Component stories do not map one-to-one to test functions

The headless inventory maps tests to multiple stories, while `settings_forms.rs` alone contains 44 test functions. The shared control specifications also cover multiple cases within one story. This is valid when scenarios remain independently registered. Review the case boundaries and failure isolation before treating each test function as one user outcome; a function can contain loops over modes, sizes or inputs.

## Links and registration checks

All local reference definitions in `acceptance.md` and `integration.md` resolve to existing files. All local links in `headless.md` resolve. Cargo registers the acceptance, integration, desktop acceptance, desktop headless and controls specification targets. CI lists the dedicated desktop acceptance, controls specification and desktop headless targets with their feature sets. Foundation Cargo registers the shared, behavior matrix, component and desktop inspection targets.

The source map is structural evidence only. No build, test run, simulator run or browser run was performed for this review.
