# Runtime inspection pilot verification

The pilot covers browser inspection and the named window evidence that each native observer supplies.
A live observation records a running application state. Replay runs rules against a saved observation.
The [approved specification](../../specifications/runtime-design-checks.md) defines both operations.

## macOS and Kiri Linux verification (24 December 2026)

This run verifies the `foundation_inspect` branch through commit `0c6bff56a` on both macOS and Kiri Linux (`x86_64-unknown-linux-gnu`) using image `ewestudios/ewe-platform-ci:latest`.

### macOS results

| Crate or suite | Passing tests | Scope |
| --- | --- | --- |
| `foundation_inspect` | 124 | Source capture, all 62 catalog rules (`all_62_catalog_rules_are_registered_in_evaluate`), Story 10 `image_engine` (9), acceptance, and window contract tests. |
| `foundation_ui` | 23 unit/integration + 7 live Chromium `web_inspection` | Shared driver contracts, `SharedInspectionHandler`, `SnapshotDom` to `Snapshot` bridge, Story 11 platform behavior, and live browser web inspection. |
| `foundation_browser` | 37 unit/integration + 4 live Chromium `screenshots` + live Chromium `accessibility`, `snapshot_dom`, and `overlay_scan` | Browser transport, Story 10 screenshot modes, Content Security Policy (CSP)-safe Document Object Model (DOM) snapshots, and overlay scanning. |
| `foundation_mobile` | 7 | Mobile control-tree reports, sensitive-field redaction, and device inspection helpers. |
| `foundation_ui_native` | 5 live Chromium `validation_app` + 6 `ios_simulator_tests` + 6 `inspection_activation` | Live validation application harness, Apple mobile operating system (iOS) simulator tests, and GPUI inspection activation. |
| `foundation_wasm_jsruntime` | 4 | Embedded inspection tool modules and bundle verification. |

### Kiri Linux results (`ewestudios/ewe-platform-ci:latest` at `0c6bff56a`)

All 198 of 198 tests and `foundation_ui --no-default-features` pass on `x86_64-unknown-linux-gnu` with exit code `0`.

| Crate | Passing tests |
| --- | --- |
| `foundation_inspect` | 124 |
| `foundation_browser` | 37 |
| `foundation_ui` (`inspection-driver` + `--no-default-features` check) | 23 |
| `foundation_mobile` (`inspection`) | 7 |
| `foundation_wasm_jsruntime` | 4 |
| `foundation_ui_native` (`inspection_activation`) | 3 |

## Current baseline (22 December 2026)

- The active checkout starts from `master` commit `3b6d3b123`.
- `#1878` is closed on `master` with the desktop rendering library GPUI 0.3.0 pinned in `Cargo.toml`.
- `#1879`, `#1885`, `#2155`, `#2158`, `#2165`, `#2205`, and `#2206` are closed on `master`.
- [Issue 2164](https://github.com/ewe-studios/ewe_platform/issues/2164) remains open for Apple mobile operating system (iOS) Hello report export.
- Active desktop verification targets macOS and Linux through Kiri containers.
- This plan defers Windows verification because no Windows host is active.

## Current master validation

The inspection source matches merged master commit `89f1b1a30` before this correction.
The local suite runs on macOS with Chromium 157.0.8103.51 and the assigned Cargo storage.

| Check | Result |
| --- | --- |
| Catalog and workbench links | All 62 identifiers match their pinned definitions, surfaces, and severities. The relative links resolve. |
| List and nested search limits | Three new Chromium cases fail on the previous implementation and pass after the fix. Each replays the first result after a complete capture. |
| Runtime delivery | Both profile cases fail on the old asset path. Both pass with the current path and generated tools bundle. Production requests one application script. The development collector reports its limit. |
| Foundation Inspect suite | 25 acceptance cases, one live browser window case, and two native window contract cases pass. The benchmark requires a separate optimized build. |
| Compiled rule replay | Two WebAssembly (Wasm) guest suites pass all nine shared examples in Chromium. |
| macOS desktop target | The inspection target builds. The live cases require an isolated display session because the application takes foreground focus. |
| Strict browser and inspection lint | Both crates pass strict Clippy. The browser observation smoke test and three runtime helper tests pass. |
| Mobile image processing | Three Rust checks pass for image sampling and color classification. Fresh device reports are unavailable. |
| Runtime assets | The runtime generation check passes. The production script and its compressed copy keep their bytes. |

The pull request 2123 planning job stops at the agent remote procedure call guest lock file.
The desktop and package jobs that depend on the plan do not run.
The native packaging workflow passes Android examples and skips the live device job.
Pull request 2150 contributes a Gallery workflow patch. Its follow-up jobs have no completed inspection results.
The local browser capture and available logs are under `.inspection-verification.local/`.
The iOS Hello export needs its two typed reports before it can feed the replay cases. [Issue 2164](https://github.com/ewe-studios/ewe_platform/issues/2164)

## Live checks

| Capability | Executable case | Tested surface and result | Evidence and change |
| --- | --- | --- | --- |
| Ordered headings and footer identity | `browser_heading_collection` | Chromium reports the live document order and footer identity. It preserves the agreed clipping behavior. | `.artefacts/inspect/live-current-acceptance.log` and the pilot rule commit `a34fe4db4`. |
| Body copy and separator counts | `browser_body_copy::chromium::reads_prose_and_qualifies_list_separators` | Chromium reports the measured prose and eligible separators. | `.artefacts/inspect/live-current-acceptance.log` and `a34fe4db4`. |
| Fresh findings after a heading edit | `browser_live_edit::chromium::observes_a_heading_edit_and_replays_the_previous_snapshot` | Chromium clears the live finding after the edit. Replay preserves the first finding. The direct path requests no WebAssembly (Wasm). | `.artefacts/inspect/live-current-acceptance.log` and `a34fe4db4`. |
| Named browser text, bounds, and image | `named_elements::chromium::observes_named_text_bounds_and_capture_after_a_live_edit` | Chromium keeps the element identity and 240 by 48 pixel bounds through the edit. The image covers the 800 by 600 pixel viewport. | `.artefacts/inspect/live-browser-direct.log` and `.artefacts/inspect/chromium-named-elements.png`. |
| Package delivery and evaluator fallback | `delivery::chromium::installed_package_imports_independently`, `delivery`, and `browser_evaluator_fallback` | Chromium starts both application profiles. Production omits inspection tooling. The JavaScript package works without Wasm. Missing evaluators return unknown and keep the snapshot. | `.artefacts/inspect/cdp-acceptance-and-benchmark.log` and `9940e2b0a`. |
| Named desktop text, bounds, and image | `window::gpui` | Both scenarios pass on macOS, Linux X11, Linux Wayland, and Windows. The observer keeps the same window while the greeting changes. The Linux and Windows checks use GPUI 0.3.0. | `.artefacts/inspect/live-native-final-direct.log`, `.artefacts/inspect/gpui-live-edit/`, and `.artefacts/inspect/tower-gpui030/`. |
| Named Android text, bounds, and image | `window::android` | The Android emulator keeps the selected window and bounds when its greeting changes. The image covers the full display. The Rust tests read the device reports. The packaged Gradle observer repeats the same measurements. | `.artefacts/inspect/android-packaged-rust-report.log`, `.artefacts/android-inspection/kotlin/`, Kotlin commit `b4fbee2515`, and Rust decoder commit `39bd82ec3`. |
| Named iOS text, bounds, and image | iPhone 17e XCTest and `window::ios` | Both Rust cases and the live XCTest pass. The shared greeting changes in `FrameHost:0`. Both images cover the selected 1170 by 2532 pixel window. | `.artefacts/ios-inspection/`, `.artefacts/inspect/live-ios-rust-direct.log`, and Swift commit `80c96e5f`. |

The [browser suites](../../backends/foundation_inspect/tests/acceptance/mod.rs) drive Chromium through Chrome DevTools Protocol (CDP).
The [native suite](../../backends/foundation_ui_native/tests/inspection_spec/window.rs) drives the desktop directly and checks saved reports from the mobile tools.
The local protocol-only refactor also passes all 21 cases. Its module layout remains outside these commits.

## Dark Tower inspection build

The Linux and Windows checks use the `fix/inspection-gpui-030` branch from `origin/master`.
The code under test is revision `7cedf5b7c`. This record is the next commit on the same branch.
The workspace uses upstream `gpui`, `gpui_platform`, and `gpui_platform_apple` at version 0.3.0.
The registry archives match the Cargo lock checksums.
The `gpui_platform_apple` patch uses the repository revision `cac0bd4c02e8dc63d4eb6e603de6c25938a167f5`.
The Linux and Windows builds do not compile that Apple-only package.
The Cargo lock Secure Hash Algorithm (SHA-256) digest is `1d39a577f23612eace27c1b27350d480c9a77b888df4587b36d916796e4f26ea`.

Build both Hello binaries and the `inspection_spec` target with `desktop-test,hello-server,window-inspection-tests`.

```bash
cargo build -p foundation_ui_native --features desktop-test,hello-server,window-inspection-tests --bin foundation-desktop-hello --bin hello-demo-server
cargo test -p foundation_ui_native --features desktop-test,hello-server,window-inspection-tests --test inspection_spec --no-run
```

Set `FOUNDATION_INSPECT_GPUI_APP` and `FOUNDATION_INSPECT_HELLO_SERVER` to those binaries.
Run the linked test target with the filter `window::gpui::` in each display session.
Use one test thread so the two cases do not open windows at the same time.

```bash
FOUNDATION_INSPECT_GPUI_APP=$PWD/target/debug/foundation-desktop-hello \
FOUNDATION_INSPECT_HELLO_SERVER=$PWD/target/debug/hello-demo-server \
bash ci/run-desktop-linux.sh x11 cargo test -p foundation_ui_native --features desktop-test,hello-server,window-inspection-tests --test inspection_spec -- window::gpui:: --nocapture --test-threads=1
```

The Wayland command uses `wayland` in place of `x11`.
The Windows build uses the `uat` profile, the `+nightly-2026-09-20` toolchain, and the `--locked` option.
The Windows run uses the interactive console session.

| Display session | Result | Selected window capture size |
| --- | --- | --- |
| X11 with Openbox | Two cases pass, zero fail, and four filter out. | 570 by 600 pixels |
| Wayland with Sway | Two cases pass, zero fail, and four filter out. | 1278 by 958 pixels |
| Windows interactive console | Two cases pass, zero fail, and four filter out. | 586 by 639 pixels |

Each session retains two before and after capture pairs. The images in each pair have the same dimensions.
The Linux observer waits for the first painted frame before it accepts a capture.
The run logs, image sizes, and image hashes are in `.artefacts/inspect/tower-gpui030/`.

## Recorded inputs

- The native contract tests distinguish an unavailable element, unavailable bounds, and unavailable heading levels.
- The native Rust and direct JavaScript evaluators return unknown for native windows without semantic heading levels.
- The Chromium comparison runs identical heading inputs through direct JavaScript and Rust compiled to Wasm. Both fixture sizes match.
- The shared em-dash examples run in native Rust and Wasm. The browser case measures the input separately.

See core commit `0a9fd9d79`, acceptance commit `70519d0bb`, and `.artefacts/inspect/live-wasm-parity.log`.
The standard Cargo check passes for Foundation Inspect, GPUI inspection, and Foundation Mobile inspection.

## Pilot criteria

- Browser capture, edit, and evaluator delivery meet their examples on Chromium.
- Named native text, bounds, and image capture meet their examples on macOS, the Android emulator, and the iPhone 17e simulator.

## Open verification

- Semantic heading levels and prose structure remain unavailable from these native observers.
- The other 60 catalog rules, their examples, and their surface adapters remain outside this pilot.
- The standard test and lint reruns stopped while they waited for shared locks. The direct scenarios use the repository compiler and shared build artifacts.
- The upstream GPUI dependency change has its own tracking issue. [Issue 1878](https://github.com/ewe-studios/ewe_platform/issues/1878)
