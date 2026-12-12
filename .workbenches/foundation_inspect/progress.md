# Foundation Inspect progress

The [approved specification](../../specifications/runtime-design-checks.md) defines the inspection contracts.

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
- Prepare `examples/ui_todo/Cargo.toml`. Then run the `browser_resources` and `todo_browser_tests` targets.
- Run `cargo fmt --check` and clippy for the touched crates.
- Run the Linux (X11 and Wayland) and Windows commands in the task report.

## Related work

- The application packager stages both scripts and selects one in the generated page. [Issue 1879](https://github.com/ewe-studios/ewe_platform/issues/1879)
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

- The Linux X11, Wayland, and Windows sessions each pass both native inspection cases from commit `2060dec80`.
- The tests keep the selected window identity and measure the greeting before and after the edit.
- Each session retains two selected-window capture pairs under `.artefacts/inspect/tower-2060dec8/`.
- The locked build uses `gpui-pre` 0.3.16. The verification record contains the lock digest.

## Select the browser runtime profile

Issue #1879 is implemented in the packager and the browser inspection drivers.
Development and tests load `bundle.tools.js`. Release loads `bundle.js`.
The Windows guest passes the package, build-tool, and default inspection suites.
Linux X11 and Wayland pass the package, build-tool, and browser inspection suites.
macOS passes the web starter in both profiles, the browser inspection suite, and strict clippy.
The known gaps are [#2033](https://github.com/ewe-studios/ewe_platform/issues/2033) and [#2034](https://github.com/ewe-studios/ewe_platform/issues/2034).
