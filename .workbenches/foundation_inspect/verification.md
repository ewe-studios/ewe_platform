# Runtime inspection pilot verification

The pilot covers browser inspection and the named window evidence that each native observer supplies.
A live observation records a running application state. Replay runs rules against a saved observation.
The [approved specification](../../specifications/runtime-design-checks.md) defines both operations.

## macOS, Kiri Linux, and live cross-platform verification (24 December 2026)

This verification covers all 12 stories (Stories 01 through 12) on Pull Request (PR) `#2960` (`foundation_inspect`, `MERGEABLE`).
The branch merges `origin/master` at `0cfcdf340` and keeps both `desktop-headless-tests` and `inspection-driver` in `backends/foundation_ui_native/Cargo.toml`.
The verified branch state includes Stories 01 through 11 (`33d83928a`, `5d978c658`, `4879cd167`, `3dda84a2f`), Story 12 (`6c3ef876d`, `8eb28c710`), and visible validation runs (`033e8fb5a`, `3a4cb6893`, `32506efcb`).
The Rust test sweep runs on macOS and Kiri Linux (`x86_64-unknown-linux-gnu`, image `ewestudios/ewe-platform-ci:latest`).

### Story 12 in-process mobile capture verification (`6c3ef876d`, `8eb28c710`)

- Rust capture contracts in `backends/foundation_mobile/src/capture.rs` pass all 12 of 12 `in_process_capture_spec` four-layer `spec-by-example` scenarios on macOS and Kiri Linux.
- The in-process Swift observer (`InProcessWindowObserver.swift`), in-process Kotlin observer (`InProcessAndroidWindowObserver.kt`), and direct `dadb` `streamScreencapPng` path compile and pass live device runs.
- `MobileControlTree.swift` guards `import XCTest` with `#if os(iOS) && canImport(XCTest)` so non-test Apple mobile operating system (iOS) application targets compile without `XCTest`.
- All three Swift typechecks pass:
  - iOS Simulator non-test application target (`MobileControlTree.swift` and `InProcessWindowObserver.swift`, without `XCTest` framework search path).
  - iOS Simulator `XCTest` target (`MobileControlTree.swift`, `InProcessWindowObserver.swift`, `ApplicationWindow.swift`, and `EweObservationSupport`).
  - macOS host `swiftc -typecheck` on `MobileControlTree.swift` and `InProcessWindowObserver.swift`.
- `./gradlew :device-host:compileKotlin :device-host:standaloneJar` passes for Kotlin `device-host` `MobileControlTree` JavaScript Object Notation (JSON) emission and the `inspect-control-tree` Command-Line Interface (CLI).

### Visible cross-platform validation apps and live runs (`033e8fb5a`, `3a4cb6893`, `32506efcb`)

| Platform | Target and command | Live verified result |
| --- | --- | --- |
| Desktop GPUI (macOS) | `inspect_validation_app --window --inspection-driver --stream-file` | Runs live on macOS. Captures 6 interactive state transitions and `foundation_inspect` findings to `/tmp/ewe-inspect-stream.ndjson`. |
| Desktop GPUI (macOS and Kiri Linux) | `validation_binary` (feature-off and feature-on) | Passes 2 of 2 feature-off and 2 of 2 feature-on process-spawn tests on macOS and Kiri Linux. |
| Web Hypertext Markup Language (HTML) | `examples/inspect_validation/web/index.html` and `validation_app` | Runs visibly in headful Chromium (`PRIMAL_TEST_HEADFUL=1`, 1 of 1 in 1.69 seconds) and headless (6 of 6). Proves live Document Object Model (DOM) snapshots, inline Portable Network Graphics (PNG), broken image, nested cards, text occlusion, lossless PNG `comp-diff` Structural Similarity Index Measure (SSIM), and Newline-Delimited JavaScript Object Notation (NDJSON) streaming. |
| iOS Simulator (`iPhone 18 Pro`, iOS 27.0) | Live UIKit app `io.ewe.inspect.LiveApp` with `MobileControlTree.swift` and `InProcessWindowObserver.swift` | `captureSynchronizedFrame` captures 36 nodes, 4 focus-order nodes, and a redacted password (0 plaintext leaks). Produces a 1206 by 2622 pixel (`@3x`, 175,594 bytes) lossless PNG through `UIGraphicsImageRenderer`. |
| Android Emulator out-of-process (`ewe_inspect_avd`, Application Programming Interface (API) 35 ARM64, `emulator-5554`) | `device-host-0.1.2-standalone.jar inspect-control-tree` | Captures 67 nodes, 12 focus-order nodes, `scale_factor: 2.625`, and a 1080 by 2400 pixel lossless PNG (144 kilobytes (KB)). |
| Android Emulator in-process (`ewe_inspect_avd`, API 35 ARM64, `emulator-5554`) | Android Package (APK) `io.ewe.inspect.live/.MainActivity` with `InProcessAndroidWindowObserver.kt` | Captures 16 nodes, 5 focus-order nodes, a redacted password (0 plaintext leaks), and a 1080 by 2400 pixel lossless PNG through `PixelCopy` (113,992 bytes). `Choreographer` 3-frame burst captures 3 frames with 0 drops and 0 `MediaProjection` prompts. |

### Kiri Linux results (`x86_64-unknown-linux-gnu`)

All 397 of 397 Linux tests pass with 0 failures (385 baseline suite tests plus 12 Story 12 `in_process_capture_spec` tests).

| Target command | Passing tests | Scope |
| --- | --- | --- |
| `foundation_inspect` | 140 | Source capture, all 62 catalog rules, Story 10 `image_engine`, `catalog_rules_spec`, acceptance, and window contract. |
| `foundation_browser` | 44 | Browser transport, Chrome DevTools Protocol (CDP) accessibility, Content Security Policy (CSP)-safe `SnapshotDom`, overlay, and extraction contracts. |
| `foundation_mobile --features inspection` | 19 | Mobile control-tree reports, password redaction, device inspection helpers (7), and Story 12 `in_process_capture_spec` (12). |
| `foundation_ui --no-default-features` | 22 | Default-free crate compilation and core user interface tests. |
| `foundation_ui --features inspection-driver` | 65 | Shared driver contracts, `SharedInspectionHandler`, private transports, mobile adapters, and Story 11 `platform_behavior_spec`. |
| `foundation_ui --features web-inspection -- --skip live_chromium` | 72 | Web inspection driver and rule-bridge unit tests without live Chromium. |
| `foundation_ui_native --test validation_binary` | 2 | Process-spawn tests for `inspect_validation_app` with `inspection-driver` disabled. |
| `foundation_ui_native --features inspection-driver --test inspection_activation --test inspection_driver_spec --test validation_binary` | 29 | `--inspection-driver` activation, Valtron `ewe_specs` suite, and private `0o600` Unix domain socket tests. |
| `foundation_wasm_jsruntime` | 4 | Embedded browser inspection modules. |

### macOS results (`PRIMAL_TEST_HEADFUL=0` and live headful checks)

All 53 of 53 macOS Rust tests pass with 0 failures (40 baseline tests, 12 Story 12 `in_process_capture_spec` tests, and 1 additional `validation_app` test).
The runtime bundle check `cargo run --locked -p foundation_wasm_ui --features tasks --bin ewe-wasm-bundle -- task run wasm-bundle:runtime --check` also passes.

| Target suite | Passing tests | Scope |
| --- | --- | --- |
| `foundation_browser` (`browser_extraction_spec` + `accessibility`) | 19 | Live headless Chromium extraction and CDP accessibility checks. |
| `foundation_browser` (`mac_pointer` `supervised_protocol_preflight_in_headless_chrome`, `EWE_MAC_POINTER_PREFLIGHT=1`) | 1 | Headless Chrome protocol preflight for focus-preserving window creation. |
| `foundation_mobile --features inspection` (`in_process_capture_spec`) | 12 | Story 12 four-layer `spec-by-example` suite for in-process mobile capture and frame streaming. |
| `foundation_ui` (`web_inspection`) | 11 | Live headless Chromium `web_inspection` including `script-error`, `nested-cards`, and `probe_hit_test` (`text-occlusion`). |
| `foundation_ui_native` (`validation_app`) | 6 | Live headless Chromium validation application suite (6 of 6) plus visible headful run (`PRIMAL_TEST_HEADFUL=1`, 1 of 1 in 1.69 seconds). |
| `foundation_ui_native` (`validation_binary`, feature-off 2 + feature-on 2) | 4 | Standalone `inspect_validation_app` process-spawn tests across all four `--inspection-driver` states and `0o600` Unix domain socket sessions. |

### Explicit physical-host boundaries

- Windows verification remains deferred because no Windows host is active.
- `visible_chrome_preserves_system_pointer_and_focus` in `backends/foundation_browser/tests/mac_pointer.rs` requires an external read-only guard executable (`EWE_MAC_POINTER_GUARD`) and a fresh `EWE_MAC_POINTER_PROOF` directory. It also requires an uninterrupted macOS desktop session with no physical pointer or focus movement.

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
