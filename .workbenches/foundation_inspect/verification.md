# Runtime inspection pilot verification

The pilot covers browser inspection and the named window evidence that each native observer supplies.
A live observation records a running application state. Replay runs rules against a saved observation.
The [approved specification](../../specifications/runtime-design-checks.md) defines both operations.

## macOS and Kiri Linux verification (24 December 2026)

This run verifies PR #2960 (`foundation_inspect` branch) across all six crates on both macOS and Kiri Linux (`x86_64-unknown-linux-gnu`) using image `ewestudios/ewe-platform-ci:latest`.

### macOS results (`PRIMAL_TEST_HEADFUL=0`)

| Crate or suite | Passing tests | Scope |
| --- | --- | --- |
| `foundation_inspect` | 140 | Source capture (8), all 62 catalog rules across text (13), typography (19), geometry (26), paint (20), motion (10), tokens (8), Story 10 `image_engine` (9), `catalog_rules_spec` `ewe_specs` suite (16), acceptance (9), and window contract (2). |
| `foundation_ui` | 43 unit/spec + 9 live Chromium `web_inspection` | Shared driver contracts (8), handler (5), mobile adapters (3), platform behavior (7), Story 11 `platform_behavior_spec` (20), and live headless Chromium `web_inspection` (9, including `broken-image`, `low-contrast`, `bounce-easing`, and design tokens). |
| `foundation_browser` | 44 unit/spec + 32 live Chromium (`browser-tests`) | Browser transport, CDP accessibility (5), CSP-safe `SnapshotDom` (5), overlay/variant loop (4), Story 10 screenshots (4), and `browser_extraction_spec` (14: 7 contract + 7 live Chromium). |
| `foundation_mobile` | 7 | Mobile control-tree reports, sensitive-field redaction, and device inspection helpers. |
| `foundation_ui_native` | 27 driver/spec + 5 live Chromium `validation_app` + 6 `ios_simulator_tests` | Story 02 `inspection_driver_spec` Valtron `ewe_specs` suite (24 across `in_process` and `external_ndjson`), `inspection_activation` (3), live Chromium `validation_app` (5), and iOS simulator export tests (6). |
| `foundation_wasm_jsruntime` & `foundation_wasm_ui` | 4 + `wasm-bundle:runtime --check` | Embedded inspection modules and single-source runtime bundle verification (exit 0). |

### Kiri Linux results (`ewestudios/ewe-platform-ci:latest`, `x86_64-unknown-linux-gnu`)

All 271 of 271 Linux tests and `foundation_ui --no-default-features` pass with exit code `0` after fixing case-sensitive `design.json` sidecar discovery in `discovery.rs`.

| Crate | Passing tests |
| --- | --- |
| `foundation_inspect` | 140 |
| `foundation_browser` | 44 |
| `foundation_ui` (`inspection-driver` + `web_inspection` contract + `--no-default-features` check) | 49 |
| `foundation_ui_native` (`inspection_activation` + `inspection_driver_spec`) | 27 |
| `foundation_mobile` (`inspection`) | 7 |
| `foundation_wasm_jsruntime` | 4 |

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
