# Foundation Inspect progress

The [approved specification](../../specifications/runtime-design-checks.md) defines the inspection contracts.

## Active foundation_inspect session (24 December 2026)

- The active `letsagent` session runs on branch `foundation_inspect` in `.worktrees/foundation_inspect` from `master` commit `3b6d3b123`.
- Active Cargo storage for this checkout uses `/Volumes/MacSSD/worktrees/foundation_inspect/cache`.
- On 22 December 2026, the owner approves the [shared driver plan](stories/01-capture-the-running-interface/plans/shared-driver.md).
- Approved scope covers macOS, Linux through Kiri containers, Web, and mobile.
- The plan defers Windows implementation and verification because no Windows host is active.
- Verified commits complete all 12 stories (Stories 01 through 12) through `32506efcb`:
  - Stories 02 through 11 (29 features and 29 `plans/data-models/` documents) are approved and committed (`402e3f8c2`).
  - [Issue 2164](https://github.com/ewe-studios/ewe_platform/issues/2164) fixes Apple mobile operating system (iOS) Hello report export (`d59f0ba17`).
  - Shared driver contracts, `SharedInspectionHandler`, private transports, Web adapter, GPUI adapter with the `--inspection-driver` Command-Line Interface (CLI) switch, iOS and Android adapters, and the live validation application harness land (`5dda1ea2f`, `2afa17a4d`, `5b745c204`, `ac502022d`, `4a6bb860c`, `271480574`).
  - JavaScript (JS) deduplication lands (`1a12cfe54`).
  - Story 03 Content Security Policy (CSP)-safe `SnapshotDom`, live probe, overlay, offscreen session, and variant loop land (`1a863ad01`, `ae8bbe999`).
  - Story 02 static Hypertext Markup Language (HTML) and Scalable Vector Graphics (SVG) source capture lands with Story 04 text rules (4), Story 05 typography rules (15), and Story 06 geometry rules (13) (`19f8fc818`, `334a8182b`, `20a840c40`).
  - Story 11 platform behavior and region mapping lands (`e5e9d2140`). All 7 tests pass.
  - Story 10 browser screenshot modes land in `foundation_browser` (`fec99ecd6`). All 37 unit tests and 4 live headless Chromium screenshot tests pass.
  - Story 07 lands 17 paint and contrast rules with `Snapshot::default()` (`c1213d7a1`).
  - The `SnapshotDom` to `Snapshot` bridge lands in `foundation_ui::inspection::web` (`d5855dd6f`). All 7 of 7 live headless Chromium tests pass.
  - Stories 08 and 09 land 7 motion and event rules, `DESIGN.md` and sidecar discovery, and 4 design-system token rules (`7b78d18a8`). All 62 of 62 catalog rules are implemented in Rust, and all 115 of 115 `foundation_inspect` tests pass.
  - Story 10 pure-Rust image engine, visual metrics, `comp-diff`, hero/source-pixels checks, and font lettering fingerprinting land in `foundation_inspect` (`0c6bff56a`, 124 of 124 `foundation_inspect` tests pass).
  - Pull Request #2960 opens against `master` (`foundation_inspect` -> `master`, closes `#2164`).
  - Story 07–09 paint, motion/events, and design-token extraction land in `WebInspectionBackend` (`139b1063d`, `0f9523217`, 9/9 live headless Chromium tests passing including `broken-image`).
  - Strict four-layer `spec-by-example` acceptance suites land across Stories 01 through 11: `inspection_driver_spec` (24 Valtron `ewe_specs` scenarios in `foundation_ui_native`, `9af039cfc`), `platform_behavior_spec` (20 scenarios in `foundation_ui`, `c4a2eaeb5`), `catalog_rules_spec` (16 `ewe_specs` scenarios in `foundation_inspect`, `45805ba12`), and `browser_extraction_spec` (14 contract + live Chromium scenarios in `foundation_browser`, `6cb4a2c3c`).
  - Fixed case-sensitive Linux `design.json` sidecar discovery in `discovery.rs` caught by Kiri Linux.
  - The branch merges `origin/master` cleanly (`0cfcdf340`) and keeps both `desktop-headless-tests` and `inspection-driver` in `backends/foundation_ui_native/Cargo.toml`. Pull Request (PR) `#2960` is `MERGEABLE`.
  - Commit `33d83928a` closes the mobile emitter gap. Swift (`EweIOSObservations`) and Kotlin (`device-host`) `MobileControlTree` JavaScript Object Notation (JSON) emitters add password redaction and `inspect-control-tree` CLI.
  - Commit `5d978c658` closes the live web collector gap. `foundation_browser` and `foundation_ui::inspection::web` add live Chrome DevTools Protocol (CDP) `Runtime.exceptionThrown`, `Log.entryAdded` (`script-error`), `nested-cards`, and `probe_hit_test` (`text-occlusion`). All 11 of 11 `web_inspection` tests pass with live headless Chromium.
  - Commit `4879cd167` closes the standalone binary validation gap. `inspect_validation_app` and `validation_binary` process-spawn tests verify all four `--inspection-driver` states and private `0o600` Unix domain socket sessions on macOS and Kiri Linux.
  - Story 12 (`3dda84a2f`, `6c3ef876d`, `8eb28c710`) implements and verifies in-process mobile observation and frame streaming. Rust contracts (`backends/foundation_mobile/src/capture.rs`) and the 4-layer `spec-by-example` suite (`in_process_capture_spec`) pass 12 of 12 tests on macOS and Kiri Linux. In-process Swift (`InProcessWindowObserver.swift`), in-process Kotlin (`InProcessAndroidWindowObserver.kt`), and direct `dadb` `streamScreencapPng` land.
  - `MobileControlTree.swift` guards `import XCTest` with `#if os(iOS) && canImport(XCTest)`. All three Swift typechecks pass: non-test iOS Simulator application target, `XCTest` iOS Simulator target, and macOS host.
  - Visible cross-platform validation apps and live runs land (`033e8fb5a`, `3a4cb6893`, `32506efcb`):
    - Desktop GPUI (`inspect_validation_app --window --inspection-driver --stream-file`) runs live on macOS. It writes 6 interactive state transitions and `foundation_inspect` findings to `/tmp/ewe-inspect-stream.ndjson`. `validation_binary` passes 2 of 2 feature-off and 2 of 2 feature-on tests on macOS and Kiri Linux.
    - Web HTML (`examples/inspect_validation/web/index.html` and `validation_app`) runs visibly in headful Chromium (`PRIMAL_TEST_HEADFUL=1`, 1 of 1 in 1.69 seconds) and headless (6 of 6). It proves live Document Object Model (DOM) snapshots, inline Portable Network Graphics (PNG), broken image, nested cards, text occlusion, lossless PNG `comp-diff` Structural Similarity Index Measure (SSIM), and Newline-Delimited JavaScript Object Notation (NDJSON) streaming.
    - Live iOS Simulator (`iPhone 18 Pro`, iOS 27.0) runs `io.ewe.inspect.LiveApp` compiled with worktree `MobileControlTree.swift` and `InProcessWindowObserver.swift`. `captureSynchronizedFrame` captures 36 nodes, 4 focus-order nodes, a redacted password (0 plaintext leaks), and a 1206 by 2622 pixel (`@3x`, 175,594 bytes) lossless PNG via `UIGraphicsImageRenderer`.
    - Live Android Emulator (`ewe_inspect_avd`, Application Programming Interface (API) 35 ARM64, `emulator-5554`) passes both paths. Out-of-process `device-host-0.1.2-standalone.jar inspect-control-tree` captures 67 nodes, 12 focus-order nodes, `scale_factor: 2.625`, and a 1080 by 2400 pixel lossless PNG (144 kilobytes (KB)). In-process Android Package (APK) `io.ewe.inspect.live/.MainActivity` compiled with `InProcessAndroidWindowObserver.kt` captures 16 nodes, 5 focus-order nodes, a redacted password (0 plaintext leaks), a 1080 by 2400 pixel lossless PNG via `PixelCopy` (113,992 bytes), and a `Choreographer` 3-frame burst (3 captured, 0 dropped, 0 `MediaProjection` prompts).
  - Full verification passes 397 of 397 tests on Kiri Linux (`x86_64-unknown-linux-gnu`), 53 of 53 Rust tests on macOS, plus `wasm-bundle:runtime --check`.
- Closed issues confirmed on `master`:
  - `#1878`: `Cargo.toml` pins the desktop rendering library GPUI to version `0.3.0`.
  - `#1879`, `#1885`, `#2155`, `#2158`, `#2165`, `#2205`, and `#2206` are closed.
- Remaining physical-host boundaries for this workstream:
  - Windows remains deferred because no Windows host is active.
  - `visible_chrome_preserves_system_pointer_and_focus` in `backends/foundation_browser/tests/mac_pointer.rs` requires an external read-only guard executable (`EWE_MAC_POINTER_GUARD`) and a fresh `EWE_MAC_POINTER_PROOF` directory. It also requires an uninterrupted macOS desktop session with no physical mouse or focus movement.

## Gallery browser validation on pull request 2178

- All eight shared browser tests pass in headless Chrome on macOS. The run takes 37.83 seconds.
- The tests cover typed document state, private storage, timers, deferred reads, and browser profile reuse.
- The focused headless check confirms the directory picker returns the prepared private directory.
- The check rejects a missing directory and restores the original picker after one call.
- The profile test closes and restarts Chrome. It rejects a concurrent launch and removes the profile after its last handle drops.
- The Kiri Linux guest verifies visible Chrome on an isolated X Virtual Framebuffer (Xvfb) display.
- Seven of eight cases pass in Kiri. The last case waits on its held read during test setup.
- The corrected read test passes in the eight-case macOS run. The Kiri viewer and dedicated display have stopped.
- The Gallery route passes 20 Hypertext Transfer Protocol (HTTP) integration tests on macOS.
- The worker isolation route passes 13 static-file tests. It preserves the media type, length, and body bytes.

### Delivered revisions and local review

- `8916f9510` moves desktop inspection into Foundation UI. `591ebd949` moves the shared native test fixtures.
- `d4759d4f3` adds typed browser controls and test profiles. `db491db06` adds the directory picker fixture.
- `fa8b80ded` adds the browser Turso adapter. Its direct contract passes in headless macOS Chrome and on the isolated Kiri display.
- The direct contract verifies an earlier Gallery database, typed rows, errors, rollback and browser restart.
- Gallery integration remains in the worktree. The Rust host replies at the [local-only manual Gallery address](http://127.0.0.1:54682/?mode=local).
- Both manual delivery pages return status 200 and both isolation headers.
- In a fresh headless Chrome profile, open Local first and Remote in a second tab at the same origin.
- Local opens the File menu. Remote reports an exclusive database file access error and cannot open File.
- Closing the first document and reloading Remote restores its File menu. A fresh Remote-only profile also works.
- The reproduction uses default Chrome permissions and opens no native picker dialog.
- The log is `.gallery-acceptance.local/two-tab-default-origin-recovery.log`. [Issue #2205](https://github.com/ewe-studios/ewe_platform/issues/2205) tracks the fix.
- The [shared driver plan](stories/01-capture-the-running-interface/plans/shared-driver.md) awaits review.

### Explicit locator scroll

- Three locator tests pass on macOS. The new Chrome case uses headless mode.
- The case scrolls a clipped checkbox on both axes, preserves editor focus and clicks the checkbox.
- It also verifies the missing target error. The test log is `.gallery-acceptance.local/headless-locator-scroll.log`.
- Strict Clippy passes for the browser smoke target.
- Use `PRIMAL_TEST_HEADFUL=0 cargo test --locked -p foundation_browser --features browser-tests --test smoke locator_ -- --test-threads=1`.
- Gallery acceptance needs explicit scroll before clicking thumbnails. [Issue #2206](https://github.com/ewe-studios/ewe_platform/issues/2206)

### Gallery browser performance

- The opt-in Gallery test uses Chrome DevTools Protocol (CDP) and a fresh headless profile for each delivery mode.
- It records largest contentful paint, readiness, image decode, processor time and process resident memory.
- The Local empty placeholder is `span#empty-message`. The populated paint candidate is `img#current-photo`.
- The true reload run records three empty and three populated reloads per mode. It also restarts the browser with saved images.
- Local warm empty paint takes 412 to 542 milliseconds. Local warm populated decode takes 912 to 1290 milliseconds.
- The action run measures 20 thumbnail and 20 Previous clicks per mode and port.
- Thumbnail median time ranges from 81 to 98 milliseconds. The 95th percentile ranges from 98 to 131 milliseconds.
- The registered test calls Foundation to read decoded images and navigation timing. It sends trusted input through the Rust browser driver.
- Local logs are under `.gallery-acceptance.local/manual-gallery-perf/`. [Asset startup issue #2214](https://github.com/ewe-studios/ewe_platform/issues/2214)

```sh
export CARGO_HOME=/Volumes/MacSSD/worktrees/foundation_inspect/cache
export PRIMAL_TEST_CHROMIUM_BIN="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
export GALLERY_PERF_PORTS=54682,64085
export GALLERY_PERF_OUTPUT="$PWD/.gallery-acceptance.local/manual-gallery-perf"
mkdir -p "$GALLERY_PERF_OUTPUT"
PRIMAL_TEST_HEADFUL=0 cargo test --locked --profile uat -p ui_gallery --features browser-tests --test gallery_performance -- --ignored --nocapture --test-threads=1
```

### WebAssembly startup and image copies

- The final-order Gallery WebAssembly (Wasm) module uses 7,439,061 bytes. Both manual addresses serve revision `713de7662b57`.
- The Turso package uses 15,994,351 bytes. Its Base64 literal decodes to the 11,611,277-byte upstream Wasm binary.
- Four cold raw samples give median compile times of 13.65 milliseconds for Gallery and 18.30 milliseconds for Turso.
- The actual Gallery stream combines transfer, compile and link. The synchronous Gallery initializer runs in 11 to 15 milliseconds.
- A packaged Turso import takes 386 milliseconds in the reproduced sample. Opening persistent storage takes 76 milliseconds.
- A normal Chrome reload uses GET with status 200. The Wasm and Turso responses lack validators and cache policy.
- The reload transfers both full module bodies. [Asset startup #2214](https://github.com/ewe-studios/ewe_platform/issues/2214)
- Warm Local-image thumbnail navigation copies 384 input bytes and 12,528 output bytes in both delivery modes.
- The three-image import copies 1,566,848 image bytes into Gallery Wasm. Reload copies 783,424 image bytes once for validation.
- At 2,457,600 bytes the worker medians are 1.072 milliseconds for clone, 0.072 for transfer and 0.067 for shared memory.
- Those worker times include the message receipt and two byte reads. They exclude allocation and worker initialization.
- Both opt-in checks pass on macOS. Strict Clippy passes for the test target.
- The private evidence directory is `.gallery-acceptance.local/wasm-measurements/`.
- It contains `reproduce.md`, the scoped production probe, module hashes, sample durations and the separate copy results.

```sh
export CARGO_HOME=/Volumes/MacSSD/worktrees/foundation_inspect/cache
export PRIMAL_TEST_CHROMIUM_BIN="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
export FOUNDATION_WASM_DIAGNOSTICS_DIR="$PWD/.gallery-acceptance.local/wasm-measurements"
export FOUNDATION_WASM_DIAGNOSTICS_BINARIES=gallery-final.wasm,turso-embedded.wasm
export FOUNDATION_WASM_DIAGNOSTICS_PAYLOADS=158648,258064,366712,2457600,7439061,11611277
export FOUNDATION_WASM_DIAGNOSTICS_SAMPLES=4
cargo test --locked -p foundation_browser --features browser-tests --test wasm_diagnostics -- --ignored --nocapture --test-threads=1
```

### Visible Mac pointer proof

- Headless preflight confirms that the installed Chrome supports opening a window without requesting focus.
- Three earlier attempts stop during launch checks or driver setup. They send no page input.
- The final attempt detects physical pointer movement before target creation. The guard stops only its test profile process.
- The run produces no visible-window receipt, page input receipt or captures. The guard reports no focus change before the stop.
- The headless test log is `.gallery-acceptance.local/headless-navigation.log`.
- The final technical test log is `.gallery-acceptance.local/mac-pointer-guarded-demo.log`.
- The final guard log is `.gallery-acceptance.local/mac-pointer-proof-20261213-211359/guard.log`.

The navigation check uses the installed Mac Chrome application.

```sh
export CARGO_HOME=/Volumes/MacSSD/worktrees/foundation_inspect/cache
export PRIMAL_TEST_CHROMIUM_BIN="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
PRIMAL_TEST_HEADFUL=0 cargo test --locked -p foundation_browser --features browser-tests --test navigation -- --test-threads=1
```

The guarded run uses the local-only fixture `backends/foundation_browser/tests/mac_pointer.rs` and a 45-second guard deadline.
Its protocol command timeout is three seconds.
`cargo test --locked -p foundation_browser --features browser-tests --test mac_pointer visible_chrome_preserves_system_pointer_and_focus -- --nocapture` exits with status 101.

## Current validation on master

- The [coverage matrix](coverage.md) matches all 62 pinned source identifiers, surfaces, and severities.
- Two rules have executable evidence. The other 60 need observation adapters, evaluators, and acceptance suites.
- The browser collector keeps partial separator counts and identifies each limit that stops collection.
- The Rust rule reports unknown for a partial count. The Chromium tests increase each limit and replay the earlier observation.
- The Rust acceptance driver serves the runtime from its current source directory. Both application profiles pass.
- The browser and Rust suite passes 25 acceptance cases, one live named-element case, and two window contract cases.
- The runtime generator verifies the JavaScript tools bundle and its two updated inspection modules.
- Both WebAssembly (Wasm) guest suites pass all nine shared rule examples in Chromium.
- Three mobile image sampling and color checks pass in a native Rust build.
- The macOS desktop inspection target builds. The live application takes foreground focus when it starts.
- The browser polling code uses bounded duration subtraction. Its smoke test and three runtime helper tests pass.
- Strict Clippy passes for Foundation Browser and Foundation Inspect. Cargo reports two existing manifest warnings.
- Follow the [release conditions](RELEASE.md) before claiming support on another host.

Track partial separator evidence in [issue 1885](https://github.com/ewe-studios/ewe_platform/issues/1885).
Track the runtime acceptance path in [issue 2158](https://github.com/ewe-studios/ewe_platform/issues/2158).
Track the browser timeout lint in [issue 2165](https://github.com/ewe-studios/ewe_platform/issues/2165).

### Open checks

- Run the desktop cases in a test display session. The macOS build check provides no live observations.
- Obtain fresh Android and iOS device reports and captures. The historic report directories are absent here.
- The assigned inspection worker, `inspection_owner`, owns the iOS report export repair.
  The current Hello export keeps the images but omits the reports required for replay. [Issue 2164](https://github.com/ewe-studios/ewe_platform/issues/2164)
- Manage the shared build storage separately. The status check reports 359,636 megabytes against its 80 gigabyte limit.

### Nested Cargo lock gate

- The exact Plan commands reproduce the AgentRPC WebAssembly lock error after preparing the pinned Firecracker source.
- Regeneration updates ten standalone locks from their manifests on master.
- Each updated lock matches the corresponding files in pull requests 2157 and 2143. The dependency versions stay the same.
- The full Plan lockfile check passes all 42 standalone manifests.
- The local evidence directory records the first failure, each regenerated lock, and the full check result. [Issue 2155](https://github.com/ewe-studios/ewe_platform/issues/2155)

### Bundle integration

The switch change in [pull request 2151](https://github.com/ewe-studios/ewe_platform/pull/2151) also updates the generated tools bundle.
When both changes enter one checkout, combine their source changes and run the runtime generator again.
Run the profile checks against the regenerated bundle.

## Android device evidence

- The device host fixture exposes named controls for the greeting and refresh button.
- The Android emulator reports `hello` and then `hello after refresh` in the same focused window.
- Both reports preserve the measured greeting bounds. Both full-display captures use 1080 by 2400 pixels.
- The local evidence directory `.artefacts/android-inspection/` holds the reports, screenshots, and raw accessibility data.
- The standalone Kotlin device host emits the named window report and an optional display screenshot.
- The live Kotlin check confirms the greeting update, missing-name omission, and capture without a screenshot.
- The check also confirms that focus and report limit errors leave no screenshot or remote scratch files.

## Implemented and checked locally

- Four shared skipped-heading examples pass through the direct JavaScript evaluator.
- A fresh npm consumer imports the package and reproduces the reports with WebAssembly disabled.
- The application bundle, its compact form, and the legacy observation module keep their exact bytes.
- The generated tools bundle includes the new inspection classes.
- The source-current runtime generator verifies both scripts and the inspection module projection.
- The installed WebAssembly UI archive passes all seven Chromium profiles.
- Chromium 157.0.8103.51 boots the example with each runtime script separately.
- Each browser start requests only its selected script. The tools script also measures the heading.
- The shell reads headings and body copy, observes a heading edit, and replays the original finding without WebAssembly.
- Native Rust passes all eight shared rule examples.
- The corrected acceptance target passes all 21 native and Chromium scenarios.
- The Chromium benchmark passes with matching direct JavaScript and optimized WebAssembly findings.
- The browser testbed passes both compiled guest suites. The suites run all eight shared examples.
- The optimized WebAssembly core reproduces all eight recorded reports through its public adapter.

## Acceptance coverage

- The skipped-heading suite registers native Rust, browser JavaScript, and compiled guest drivers.
- The em-dash suite registers native Rust and compiled guest drivers.
- Separate browser suites cover heading collection, body copy, live edits, evaluator fallback, and package delivery.
- The other 60 catalog checks and their platform evidence suites remain pending.
- Scenario steps now describe authored content and observed findings. Both compiled guest suites pass. Native and direct JavaScript verification is pending.
- The pilot is open for review against the renderer branch. [Draft pull request 1910](https://github.com/ewe-studios/ewe_platform/pull/1910)

## Next catalog unit

- Read the authored outline through the Foundation HTML parser.
- Give source capture its own acceptance suite with source offsets and authored footer identity.
- Use the existing heading scenarios for evaluation across the supported engines.

## Browser runtime profiles (issue 1879)

- The browser packager writes `bundle.js` and `bundle.tools.js` from one application entry.
- The tools bundle imports the application entry and the shared inspection tools.
- The page template accepts `{{ewe_bundle}}`. The packager replaces it with the script for the profile.
- A development or test build selects `bundle.tools.js`. A release build selects `bundle.js`.
- The build hook now requires both scripts in the preparation receipt. It also records the tool sources in the configuration digest.
- The clean starter check builds the development profile, then the release profile. It checks the requested script list and the inspection classes.
- The `{{ewe_bundle}}` marker also works with the application mount as the asset directory (`.`).
- This change removes an unused environment variable (`EWE_RESOURCE_OFFLINE_OUTPUT`). No code read it.
- The formatter found one import-order drift in `examples/ui_todo/src/shared/countdown.rs`. This change applies the formatter order.
- The local checks did not run. The host detached `/Volumes/Outside` during the first test build. That volume held the assigned target and the Cargo home. The run paused before compile.
- Next checks: run the commands in the "Remaining verification" section on a host with both volumes.

## Remaining verification

- `cargo test -p foundation_resources --features browser-package,server`.
- `cargo test -p foundation_wasm_ui --features tasks,build-hook`.
- `cargo test -p foundation_inspect --features browser-tests`.
- `python3 backends/foundation_resources/tests/browser_module_path.py --chrome "$CHROME"`.
- `python3 bin/ewe_ui/tests/web.py <ewe_ui> "$CHROME" --archive <runtime.tgz> --workspace .`.
- Prepare `backends/foundation_ui_native/examples/ui_todo/Cargo.toml`. Then run the `browser_resources` and `todo_browser_tests` targets.
- Run `cargo fmt --check` and clippy for the touched crates.
- Run the Linux (X11 and Wayland) and Windows commands in the task report.

## Related work

- The application packager stages both scripts and selects one in the generated page. The clean starter test is verified: both standalone starters built from the final native candidate. Swift passed 11 package tests, and Android completed all 36 build tasks with an empty Gradle cache. [Issue 1879](https://github.com/ewe-studios/ewe_platform/issues/1879)
- The Cargo build hook copies nested inspection modules. Both Cargo build-hook tests pass. [Issue 1899](https://github.com/ewe-studios/ewe_platform/issues/1899)
- Body copy capture needs to report partial separator evidence when an observation limit applies. [Issue 1885](https://github.com/ewe-studios/ewe_platform/issues/1885)
- This pilot owns host inspection. The renderer branch tracks the GPUI dependency migration. [Issue 1878](https://github.com/ewe-studios/ewe_platform/issues/1878)
- The specification tracks the remaining catalog checks and platform observations. [Runtime design checks](../../specifications/runtime-design-checks.md)

## Native window contract

- The shared contract records named text, bounds, the selected window, and the image scope.
- The contract distinguishes missing elements, missing bounds, and unavailable heading levels.
- Both contract tests pass with a native Rust build and the shared dependency cache.
- Native window evidence without an outline returns an unknown skipped-heading result.

## Rust mobile adapter

- The mobile adapter reads the typed window report and capture metadata from each device observer.
- The Android Gradle repeat provides two live reports from the same window and two 1080 by 2400 pixel images.
- The Rust adapter reads both Android reports and confirms the text change, bounds, and full-display scope.

## Desktop observer

- The GPUI crate owns the desktop observer. The native fixture keeps its existing public import.
- Both desktop window cases pass in a live macOS session.
- Each case reads named text and bounds twice from the selected window and retains both captures.

## Chromium window evidence

- The browser specification reads named text and bounds before and after an edit in the same document.
- Chromium keeps the document and element identities and the measured 240 by 48 pixel element bounds.
- The driver captures the 800 by 600 pixel viewport with WebAssembly disabled.

## Live inspection verification

- Both desktop cases open the real Hello app and read its window before and after a server-driven edit.
- Both Android cases pass with the live Kotlin observer reports.
- The iPhone 17e passes the XCTest case with the prepared Hello app and the current observer.
- The shared greeting changes from `hello from the server` to `hello from the live stream`.
- The local greeting stays `hello`. Both reports use the same selected window.
- The local evidence directory `.artefacts/ios-inspection/` holds two named text reports and two selected-window images.
- Both Rust iOS cases pass with the exported reports. All six native window cases pass.
- The [verification record](verification.md) maps the cases to evidence and lists the remaining checks.

## Dark Tower desktop inspection

- The Linux X11, Wayland, and Windows sessions each pass both native inspection cases on GPUI 0.3.0.
- The code under test is revision `7cedf5b7c` on the `fix/inspection-gpui-030` branch.
- The tests keep the selected window identity and measure the greeting before and after the edit.
- Each session retains two selected-window capture pairs under `.artefacts/inspect/tower-gpui030/`.
- X11 captures measure 570 by 600 pixels. Wayland captures measure 1278 by 958 pixels. Windows captures measure 586 by 639 pixels.
- The Linux observer now waits for the first painted frame before it accepts a capture.
- The locked build uses upstream `gpui` 0.3.0. The verification record contains the lock digest and the commands.

## Shared platform checkout

Use the platform checkout for inspection work. The 25 local verification files remain under `.inspection-verification.local/`.

See the [resume record](../resumables/gpui-ui.progress.md) for the checkout and local evidence paths.
