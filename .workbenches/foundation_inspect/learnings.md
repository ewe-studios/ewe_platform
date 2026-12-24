# Foundation Inspect learnings

## Keep crate boundaries passive and verify case-sensitive Linux paths

- Keep `foundation_inspect` strictly passive: rules, observation snapshots, window facts, static source capture, and pure-Rust image metrics.
- Place `InspectionSession`, `SharedInspectionHandler`, and private transports in `foundation_ui::inspection` so `foundation_inspect` stays free of platform drivers.
- Embed the five browser rule modules from `foundation_inspect::embedded` instead of copying them into `foundation_wasm_jsruntime/runtimes/inspection/`.
- Keep `Snapshot::default()` so adding optional rule-family fields never breaks downstream crates.
- Check all case variants (`DESIGN.json`, `Design.json`, `design.json`) when discovering design sidecar files. macOS hides uppercase-only bugs because its filesystem is case-insensitive, while Kiri Linux catches them immediately.

## Final gap closure, Story 12, and live cross-platform proofs (24 December 2026)

- Keep both `desktop-headless-tests` and `inspection-driver` when merging `origin/master` into `backends/foundation_ui_native/Cargo.toml` (`0cfcdf340`).
- Subscribe to live Chrome DevTools Protocol (CDP) `Runtime.exceptionThrown` and `Log.entryAdded` events for `script-error`, collect `nested-cards`, and call live `probe_hit_test` for `text-occlusion` (`5d978c658`).
- Test `--inspection-driver` activation and private `0o600` Unix domain socket sessions with a standalone `inspect_validation_app` binary and process-spawn tests (`4879cd167`).
- Add a visible GPUI window mode (`--window --inspection-driver --stream-file`) to `inspect_validation_app` (`033e8fb5a`) so interactive state transitions stream Newline-Delimited JavaScript Object Notation (NDJSON) findings live on macOS while keeping headless tests working on Kiri Linux.
- Redact password fields inside Swift (`EweIOSObservations`) and Kotlin (`device-host`) `MobileControlTree` JavaScript Object Notation (JSON) emitters at capture time (`33d83928a`).
- Guard `import XCTest` with `#if os(iOS) && canImport(XCTest)` in `MobileControlTree.swift`. Non-test Apple mobile operating system (iOS) application targets do not link `XCTest`, so an unguarded `import XCTest` breaks in-process app builds.
- In-process mobile observers (`InProcessWindowObserver.swift` using `UIGraphicsImageRenderer` and `InProcessAndroidWindowObserver.kt` using `PixelCopy` and `Choreographer`) capture synchronized control trees and lossless Portable Network Graphics (PNG) frames with zero `MediaProjection` prompts and zero plaintext password leaks (`6c3ef876d`, `8eb28c710`, `3a4cb6893`, `32506efcb`).
- Pair build-time typechecks with live simulator, emulator, headful browser, and desktop runs to prove real frame dimensions, scale factors, and redaction.
- Keep `visible_chrome_preserves_system_pointer_and_focus` gated on an external read-only guard executable (`EWE_MAC_POINTER_GUARD`), a fresh `EWE_MAC_POINTER_PROOF` directory, and an uninterrupted desktop session.
- Keep Windows verification explicitly deferred until a Windows host is active.

## Distinguish loader and image copies

Turso packages a WebAssembly (Wasm) binary as Base64 text inside its browser module.
The raw binary compiles with browser host imports absent. A usable database still needs the packaged host and worker.
Gallery uses Blob URLs for the displayed images. Warm selections of validated Local images send small view frames.
Local import hashes each file before append. Reconciliation then reads the same files again. [Issue #2216](https://github.com/ewe-studios/ewe_platform/issues/2216)
Normal Chrome reloads request the asset bodies with GET. The responses lack validators and a cache policy. [Issue #2214](https://github.com/ewe-studios/ewe_platform/issues/2214)

## Measure startup and image input separately

Largest contentful paint can measure an empty placeholder before the Remote browser database is ready.
Measure startup readiness separately from paint. Require image decode for a populated view.
Normal reloads transfer both large application modules again. The remaining delay spans startup, storage and render.
The action check measures trusted click to a decoded image within the viewport. It also compares whole browser process usage.
Resident memory sums shared mappings across processes. The browser page heap has a separate measurement.
Headless Vivaldi starts its browser endpoint but times out on ordinary page sessions. [Issue #2210](https://github.com/ewe-studios/ewe_platform/issues/2210)

## Scroll and input are separate

A locator can resolve a control whose center lies outside the visible area.
Scroll explicitly before a pointer action. Use the nearest edge on each axis and preserve keyboard focus.
The Chrome fixture verifies focus and click delivery in a clipped container. [Issue #2206](https://github.com/ewe-studios/ewe_platform/issues/2206)

## Gallery browser isolation

- The route can set both browser isolation headers on a successful document. The Gallery uses them for shared memory in its SQLite worker.
- The socket test observes the headers after the writer applies chunked framing.
- Native clients still receive the full view frame selected by the request.
- Set `PRIMAL_TEST_HEADFUL=1` for a visible browser test window.
- Use the installed Chrome application on the Mac. The cached executable can complete the tests without an on-screen window.
- SQLite starts a second worker for private file storage. Give its script response the Cross-Origin-Embedder-Policy header.
- The static route adds the worker header without changing the media type, file length, or body stream.

## Browser input and window activation

- Browser protocol mouse events use page viewport coordinates.
- The current Chrome launch opens a normal window. Target creation can bring that window to the foreground.
- Browser launch and target creation have separate activation controls. Headless preflight confirms the target control in Chrome 158.
- The isolated Linux guest captures frames without using the Mac desktop or its pointer.
- Browser tests create a fresh profile. Teardown removes this profile and its origin storage.
- A migration test can copy an earlier database into the test origin. Open the new engine at that same origin.
- Browser protocol evaluation waits for returned promises. Start a held read without returning its pending promise.
- The visible Mac guard detects pointer movement before target creation. It limits shutdown to the process with the unique test profile.
- The guard detects a movement. It cannot identify what moved the pointer. No page input or window receipt follows the stop.
- A headless preflight proves protocol support. A completed guarded run must prove visible focus and pointer isolation.

## Rule inventory

- The local check index and definition files agree on all 62 rules. The workbench matches their identifiers, surfaces and severities.
- The definitions carry the exact units, threshold comparisons and exemptions. A fixture pair tests the boundary in the applicable unit.
- The skipped-heading rule grants a limited footer transition. A later skip in the same footer can produce a finding.
- The source limits the separator scan. The Ewe evaluator reports a capped scan as unknown when the count is incomplete.
- Preserve source declarations, accessibility facts, renderer measurements, pixels and timed samples in distinct evidence fields.

## Android device evidence

- The Android accessibility report supplies named control text and bounds in screen pixels.
- Read the focused window identity before and after capture to detect a window change.
- A full-width text control keeps its measured bounds when the greeting text changes.
- The display capture includes system content outside the selected application window.
- The accessibility dump can temporarily return no root node after a tap. A new dump can recover.
- The standalone device host checks the primary-display window before and after capture.
- It transfers the Android accessibility report to a temporary file and reads the file as a stream.
- It replaces the requested screenshot file only after the focus check and remote cleanup succeed.

## iOS window evidence

- The observer keeps the same XCTest window element for all observations after the first selection.
- The report uses the application identifier and the window index at selection time.
- XCTest can expose an empty application identifier. In that case, the report uses the application label.
- The observer checks the retained window reference before it attaches the report and its image.
- The test result exporter adds a suffix to each attachment name. Match the name prefix in the export manifest.
- The first test bundle build spent time writing compiler index records. The test-scoped retry disables indexing.

## Skipped heading

- The source rule uses an ordered heading list and each heading's nearest footer identity.
- The rule remembers a footer entrance for one transition if that entrance did not skip a heading level.
- The browser source drops headings that do not render or have no area.
- The browser source keeps a heading clipped by a scroller and text intended for a screen reader.
- The source replaces half of a truncated Unicode surrogate pair with the replacement character.

These details come from the [heading evaluator](https://github.com/pbakaus/impeccable/blob/main/crates/core/src/browser/quality.rs) and [text helper](https://github.com/pbakaus/impeccable/blob/main/crates/foundation/src/js_ext_b.rs).

## Em-dash overuse

- The reference rule counts the Chinese double dash as one mark.
- The rule counts two hyphens before a non-space character and three between letters or numbers.
- The browser adapter separates prose from table dash marks and qualifying list separators.
- The pure evaluator uses the recorded UTF-16 length and subtracts the recorded separators.

## Builds

- The local developer code generator does not support WebAssembly.
- The testbed clears that override before it invokes Cargo for its guest.
- A fresh JavaScript consumer can import the inspection modules with WebAssembly disabled.
- The specification macro resolves registered drivers from its generated test module.
- Use the crate path for the Chromium driver when the suite and driver have different modules.
- Full Chrome reached its teardown watchdog during a local diagnostic.
- The pinned Chromium shell completed both bundle diagnostics and exited normally.
- A browser fixture with non-ASCII copy needs the declared UTF-8 encoding.
- The Foundation Browser test server supplies the UTF-8 response header.
- A static mount routes requests. The file server resolves the full request path below its root.
- Node waited on compile-cache writes after it installed the runtime archive.
- A test-scoped `NODE_DISABLE_COMPILE_CACHE=1` bypasses those writes.
- The Cargo build hook needs the nested inspection modules in its private staging tree.
- Adding those files restores both canonical script outputs byte for byte. [Issue 1899](https://github.com/ewe-studios/ewe_platform/issues/1899)
- The clean starter test must lock the local archive version and its exact integrity when it tests an unreleased checkout.
- The clean starter needs registry access on its first build to cache the resolved Rust dependencies for the offline rebuilds.
- Browser protocols exchange authored content, application profiles, and observed results. Drivers own document markup, selectors, script paths, and package setup.
- The runtime delivery suite compares rendered text and measured headings in its Then steps. Drivers return both observations.

## Browser runtime profiles

- One application entry can make two scripts. The production script bundles the entry. The tools script bundles a wrapper that imports the entry and the inspection tools.
- The tooling sources come from the compiled crate. The npm runtime archive does not need to carry them.
- Read the selected script name in the host build script. Emit it as `EWE_BROWSER_BUNDLE` for the application and its tests.
- Select the script from the Cargo profile. A release build uses `bundle.js`. Every other profile uses `bundle.tools.js`.
- Keep one preparation receipt for each profile. The receipt holds the page for that profile.
- Record both script names and the tool source bytes in the configuration digest. A changed tool forces a new receipt.
- Accept `.` as the asset directory. Then the page and the scripts share the application mount.
- An unused environment variable does not change a build. Remove it. `EWE_RESOURCE_OFFLINE_OUTPUT` had no reader.
- The check script `browser_module_path.py` only enforces the shared target when `/Volumes/Outside/cargo-target` exists.
- A detached `/Volumes/Outside` also removes the Cargo home from `.envrc`. Stop Cargo work until the owner reconnects the volume.
- The pinned formatter found an import-order drift in `examples/ui_todo/src/shared/countdown.rs` on master. Apply the formatter order in the same change that touches `ui_todo`.

## Heading benchmark

Chromium 157.0.8103.51 runs on an Apple M5 with 10 logical processors in this check.
The check gives both evaluators the same captured snapshot and uses the optimized WebAssembly core.
Each sample set contains 30 warm evaluations.

| Headings | Direct median and 95th percentile | WebAssembly median and 95th percentile | Browser transfer |
| --- | --- | --- | --- |
| 30 | Below timer resolution, 0.10 ms | Below timer resolution, 0.10 ms | 2.48 ms |
| 3,000 | 0.20 ms, 0.30 ms | 1.40 ms, 1.60 ms | 15.24 ms |

The result matches across both evaluators. The direct rule adds 1,149 compressed bytes as an independent module.
The direct startup takes 18.1 milliseconds. The WebAssembly startup takes 16.3 milliseconds.
The direct rule serves tools that cannot load WebAssembly and improves warm response on the larger fixture.

## Native rule inputs

- Visible text and bounds do not supply semantic heading levels.
- Native window reports preserve the window identity in rule evidence.
- A native window without prose structure cannot supply separator counts for the em-dash rule.

## Mobile report boundaries

- Android measures named elements in the selected window and captures the full display.
- XCTest supplies a capture of the retained iOS window and reports bounds in points.
- The Rust decoder reads capture dimensions from the Portable Network Graphics (PNG) header.

## Desktop observer transfer

- The inspection branch takes seven source files from renderer revision `90a9a1453`.
- The copy preserves the Linux observer sources. The GPUI crate also receives the native observer launcher.
- A cold launch can exceed the general observer deadline. The desktop fixture uses the existing Hello deadline.

## Dark Tower desktop sessions

- Sway checks the host graphics driver even when its test session uses software rendering.
- The test wrapper passes `--unsupported-gpu` to the isolated headless Sway process on this host.
- The Wayland observer uses the system Python GObject bindings. Install them and the accessibility bindings in the test container.
- Refresh regular file times after extracting an older source archive into a warm Windows build.
- The earlier file times permitted Cargo to reuse a macro artifact that lacked `index_view`.
- After the refresh, the macro compiles from the same source bytes and the two desktop executables build.
- The Windows application and observer must run in the same interactive console session.

- The Windows guest has no `git` executable, so Cargo cannot fetch the `gpui_platform_apple` patch.
- Seed the guest Cargo git database and checkout for revision `cac0bd4` from the Dark Tower Cargo home.
- PowerShell `$ErrorActionPreference = "Stop"` ends a script when Cargo writes progress to standard error.
- The Windows build runner uses `Continue` and checks `$LASTEXITCODE`.
- Register an interactive scheduled task with `$env:COMPUTERNAME\$env:USERNAME` and `Interactive` logon.
- The Wayland observer can capture a blank first frame before the application paints.
- The observer now retries a capture while the image has a single color.

## Chromium capture

- The named element collector retains the element identity through a text edit.
- The Chrome DevTools Protocol (CDP) image shows the browser viewport.
- Use the viewport scope for this image. Native window and display captures use their own scope.

## Partial list evidence

- A short list scan can lower the separator count and cause a false em-dash finding.
- The nested label search can stop at an element count or depth limit. Each limit has its own reason.
- A matching label makes the search complete for that item. Empty work at an exact limit leaves the count complete.
- Keep the measured count and limit reasons in the snapshot. The evaluator uses the reasons to return unknown.
- Version one snapshots without limit reasons stay readable. A replay cannot recover limits that the original collector did not record.

## Runtime profile test paths

- The browser runtime moves to the Foundation WebAssembly JavaScript Runtime crate in pull request 2079.
- The prior directory makes both profile cases fail before Chromium opens. The independent package case can still pass.
- Regenerate the tools bundle from both changes when a second branch modifies a runtime source file.

## Standalone lock validation

- A root workspace dependency change can affect multiple standalone locks. The Plan check stops at the first stale file.
- Run full locked metadata for each manifest to find all stale locks. Firecracker needs its prepared path dependencies first.
- Regenerate with the master manifests to get the shared correction. The template branch has additional compiler dependencies.

## Shared platform checkout

The shared rule library keeps its own workbench. A separate checkout is unnecessary for inspection evidence.

See the [resume record](../resumables/gpui-ui.progress.md) for the checkout and local evidence paths.
