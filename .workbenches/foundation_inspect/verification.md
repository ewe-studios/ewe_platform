# Runtime inspection pilot verification

The pilot covers browser inspection and the named window evidence that each native observer supplies.
A live observation records a running application state. Replay runs rules against a saved observation.
The [approved specification](../../specifications/runtime-design-checks.md) defines both operations.

## Live checks

| Capability | Executable case | Tested surface and result | Evidence and change |
| --- | --- | --- | --- |
| Ordered headings and footer identity | `browser_heading_collection` | Chromium reports the live document order and footer identity. It preserves the agreed clipping behavior. | `.artefacts/inspect/live-current-acceptance.log` and the pilot rule commit `a34fe4db4`. |
| Body copy and separator counts | `browser_body_copy::chromium::reads_prose_and_qualifies_list_separators` | Chromium reports the measured prose and eligible separators. | `.artefacts/inspect/live-current-acceptance.log` and `a34fe4db4`. |
| Fresh findings after a heading edit | `browser_live_edit::chromium::observes_a_heading_edit_and_replays_the_previous_snapshot` | Chromium clears the live finding after the edit. Replay preserves the first finding. The direct path requests no WebAssembly (Wasm). | `.artefacts/inspect/live-current-acceptance.log` and `a34fe4db4`. |
| Named browser text, bounds, and image | `named_elements::chromium::observes_named_text_bounds_and_capture_after_a_live_edit` | Chromium keeps the element identity and 240 by 48 pixel bounds through the edit. The image covers the 800 by 600 pixel viewport. | `.artefacts/inspect/live-browser-direct.log` and `.artefacts/inspect/chromium-named-elements.png`. |
| Package delivery and evaluator fallback | `delivery::chromium::installed_package_imports_independently`, `delivery`, and `browser_evaluator_fallback` | Chromium starts both application profiles. Production omits inspection tooling. The JavaScript package works without Wasm. Missing evaluators return unknown and keep the snapshot. | `.artefacts/inspect/cdp-acceptance-and-benchmark.log` and `9940e2b0a`. |
| Named desktop text, bounds, and image | `window::gpui` | Both scenarios pass on macOS, Linux X11, Linux Wayland, and Windows. The observer keeps the same window while the greeting changes. | `.artefacts/inspect/live-native-final-direct.log`, `.artefacts/inspect/gpui-live-edit/`, and `.artefacts/inspect/tower-2060dec8/`. |
| Named Android text, bounds, and image | `window::android` | The Android emulator keeps the selected window and bounds when its greeting changes. The image covers the full display. The Rust tests read the device reports. The packaged Gradle observer repeats the same measurements. | `.artefacts/inspect/android-packaged-rust-report.log`, `.artefacts/android-inspection/kotlin/`, Kotlin commit `b4fbee2515`, and Rust decoder commit `39bd82ec3`. |
| Named iOS text, bounds, and image | iPhone 17e XCTest and `window::ios` | Both Rust cases and the live XCTest pass. The shared greeting changes in `FrameHost:0`. Both images cover the selected 1170 by 2532 pixel window. | `.artefacts/ios-inspection/`, `.artefacts/inspect/live-ios-rust-direct.log`, and Swift commit `80c96e5f`. |

The [browser suites](../../backends/foundation_inspect/tests/acceptance/mod.rs) drive Chromium through Chrome DevTools Protocol (CDP).
The [native suite](../../backends/foundation_ui_native/tests/inspection_spec/window.rs) drives the desktop directly and checks saved reports from the mobile tools.
The local protocol-only refactor also passes all 21 cases. Its module layout remains outside these commits.

## Dark Tower inspection build

The Linux and Windows checks use source commit `2060dec803c74d7cfe7fe63403a313fcbe56f6f7` from pull request 1910.
The locked build uses `gpui-pre` and its platform packages at version 0.3.16.
The registry archives match the Cargo lock checksums. The archives supply no source revision metadata.
The Cargo lock Secure Hash Algorithm (SHA-256) digest is `a030c3b0b50c1b74fe529403e6478d187a12d2d472f6495462d5a2b68b854eec`.

Build both Hello binaries and the `inspection_spec` target with `desktop-test,hello-server,window-inspection-tests`.
Set `FOUNDATION_INSPECT_GPUI_APP` and `FOUNDATION_INSPECT_HELLO_SERVER` to those binaries.
Run the linked test target with the filter `window::gpui::` in each display session.

| Display session | Result | Selected window capture size |
| --- | --- | --- |
| X11 with Openbox | Two cases pass. | 570 by 600 pixels |
| Wayland with Sway | Two cases pass. | 1278 by 958 pixels |
| Windows interactive console | Two cases pass. | 586 by 639 pixels |

Each session retains two before and after capture pairs. The images in each pair have the same dimensions.
The run logs and image hashes are in `.artefacts/inspect/tower-2060dec8/`.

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
