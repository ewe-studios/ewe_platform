# Progress

Updated 2026-12-13.

## Active unit

[Story 03: Browse an image gallery](stories/03-browse-image-gallery/STORY.md).
The owner approves the revised story, scenarios, documentation, and design.
The scope approval is “Get it done, consider it approved”.
The owner then authorizes the documentation commit and implementation.
The story approval checker matches the scope quote to the owner’s message.

The [feature](stories/03-browse-image-gallery/features/01-show-and-browse-the-gallery.md) records 48 scenarios.
The [plan](stories/03-browse-image-gallery/plans/01-show-and-browse-the-gallery.md) records the design and test approach.
Use `backends/foundation_ui_native/examples/ui_gallery` for the `ui_gallery` package.
The package registers the `gallery_spec` target.
The first macOS run compiles and executes two empty Gallery cases. Both fail because the product launcher is absent.
After the HTTP shell exists, real Chromium opens both modes. Both fail because the empty state stays hidden.
The worktree keeps the raw results in `.gallery-acceptance.local/rust-browser-red.log` and `.gallery-acceptance.local/rust-browser-render-red.log`.

Ten shared Rust scenarios pass in headless Chromium on macOS in both browser modes. The test target passes all 20 cases.
They cover the empty state, layout, both arrow directions, both thumbnail slide directions, repeated selection, and disabled arrows.
Both browser modes render the same named shell from shared Rust state in WebAssembly (Wasm).
The local browser mounts the shell. The remote HTTP response includes the shell.
The tests request real Server snapshots and image files from the loopback fixture service.

Both file-input smoke checks import a private image and show it after the page reopens.
The browser network record contains no request for private image data.
SQLite tests verify a database reopen and a transaction rollback in private browser storage.
Both browser modes remove a missing private image outside the current validation range and keep the selected image.
The motion check captures the Gallery before, during, and after a slide in both modes.
The logs and captures are in `.gallery-acceptance.local/browser/`.

The current Chromium suite passes 32 cases from 16 shared methods on macOS.
The six new methods cover source order, the source boundary, duplicate filenames, source badges, dark badge appearance, and thumbnail scrolling.
They select actual files through the Gallery File menu and Chromium file input.
The cached badge case reopens the gallery and checks that no image request follows the new snapshot request.
The browser driver verifies actual selected file contents and rejects paths with parent components. [Issue #2179](https://github.com/ewe-studios/ewe_platform/issues/2179).
The browser suite log is `.gallery-acceptance.local/gallery-browser-source-final.log`.
All ten Gallery unit cases pass in the same run.
All 19 browser driver smoke cases pass after the frame parity fixture uses the current runtime path.
The browser driver log is `.gallery-acceptance.local/browser-smoke-runtime-final.log`. [Issue #2180](https://github.com/ewe-studios/ewe_platform/issues/2180).

The Gallery browser suite now has 30 shared methods and passes all 60 cases on macOS.
It restores the saved theme and image after Server order changes and keeps each gallery's state separately.
The file checks cover selected files, invalid files, repeated files, ordered batches, and the first image in an empty Gallery.
The folder checks cover both scan limits, excluded entries, and navigation while an actual image stream waits.
The run log is `.gallery-acceptance.local/gallery-browser-folder.log`.
The WebAssembly binding lives under `src/web/`. The shared source fixture lives under `tests/acceptance/gallery/infra/shared/`.
The regenerated binding still imports `/platform.js`.
After the move, all 60 browser cases and ten Gallery unit cases pass.
The full run log is `.gallery-acceptance.local/gallery-browser-module-full.log`.

The remaining 18 scenario methods, desktop and mobile hosts, and Gallery lock record are pending.
Shared native rendering and frame transport still need host evidence.

Prepare the browser host from the assigned worktree on macOS.

```sh
export CARGO_HOME=/Volumes/MacSSD/worktrees/foundation-ui-platforms/cache
bash backends/foundation_ui_native/examples/ui_gallery/web/build.sh
cargo test --offline --locked --profile uat -p ui_gallery --features browser-tests --test gallery_spec -- --test-threads=1
```

The build needs Node.js, npm, the pinned Wasm binding tool, and the Rust `wasm32-unknown-unknown` target.
The test needs headless Chromium. The default package output is `.gallery-acceptance.local/pkg`.
The hosted package registration runs the native tests and checks the WebAssembly build.
The prepared `browser-tests` run adds the Chromium cases.
GitHub requires workflow permission to publish the hosted browser preparation. [Issue #2149](https://github.com/ewe-studios/ewe_platform/issues/2149).
The macOS package runner passes ten native tests in both runs and 20 Chromium cases in the prepared browser run.
The log is `.gallery-acceptance.local/review-package-test.log`.

The test starts a loopback snapshot service and launches `web/serve.mjs` with Node.js.
It passes `--bind 127.0.0.1 --port 0 --wasm-dir <dir> --snapshot-endpoint <url>`.
The launcher prints the listening address. Chromium opens `/?mode=local&gallery=<alias>` or `/?mode=remote&gallery=<alias>`.
Build the browser bindings with the pinned WebAssembly binding tool and install the browser's locked Node.js packages.

### Shared Gallery services

The Gallery Backend Service stores Server references and Local entries in separate source groups.
A checked database transaction applies the Server snapshot and rejects a late response.
The same service opens bounded image ranges and retains the previous ready copy during replacement.
The Gallery View Service persists selection and theme and publishes committed view state to the host.

On macOS, the locked native library check passes.
Ten focused tests pass against the Turso adapter. They cover paging, snapshot replacement, retained images, and view state.
They also cover a late snapshot, an interrupted stream, exhausted image loads, and automatic retry status.
The constructor test checks typed errors for missing host effects.

```sh
cargo check --offline --locked -p ui_gallery --lib
cargo test --offline --locked --profile uat -p ui_gallery --test units
```

The first range test reproduces an empty gallery after the first Server image fails. The fix loads the next bounded range.
The test confirms that the first ready image stops this search. [Issue #2147](https://github.com/ewe-studios/ewe_platform/issues/2147).

The missing Local file test checks the image identity and rendering resource key.
An old report leaves the selection unchanged. A matching report removes the missing image and restores the saved position.
The native test first identifies the missing service entry point. It passes after the host report is implemented.
[Issue #2148](https://github.com/ewe-studios/ewe_platform/issues/2148).

These tests check the service and storage boundaries.
The Gallery host runs supply the evidence for image rendering, control input, and the host file pickers.

### Start the executable specification

1. Register `tests/acceptance/gallery/mod.rs` as the `gallery_spec` test target.
2. Reuse the Hello and Greeting shared host setup. Give each host module its fixture and protocol driver.
3. Keep one shared scenario suite. Give each scenario a fresh service, files, saved gallery state, and host session.
4. Use the fixture context to resolve a unique image or gallery alias for each role. Reuse each alias across steps.
5. Collect named image, thumbnail, control, message, and transition evidence through the real host.
6. Use controlled time and each fixture’s own Server and Local data to check retries, sync, and message dismissal.
7. Register and run each approved scenario before implementing its behavior.
8. Review the executable specification, map the tests, and lock the approved files after their commit.

The Greeting form shows how to use `ContextualAlias` in shared steps.
Its fixture gives each scenario its own context, driver, and cleanup.
Use acceptance results for visible outcomes. Check file metadata, cache bounds, and scheduling rules at their own boundaries.

## Native route integration

The media route and embedded frame tests have an independent fixture under the native crate's integration suite.
The route case checks document and frame negotiation and an unsupported media type.
The embedded case checks both named elements and the absence of live mounts on desktop, iOS, and Android frame targets.
The route case confirms that the frame reader finds a live mount inside the remote view.

On macOS, both focused tests and all 17 integration tests pass with the `test-infrastructure` feature.
All 11 default integration tests pass.

```sh
cargo test --locked -p foundation_ui_native --features test-infrastructure --test integration integration::media_route_tests::
cargo test --locked -p foundation_ui_native --features test-infrastructure --test integration
cargo test --locked -p foundation_ui_native --test integration
```

## Greeting module checks

The `greeting_spec` target starts in `tests/acceptance/greeting/mod.rs`.
Its four host modules use the same scenario methods and step functions.
The desktop jobs enable `greeting-desktop-only`. The complete check enables `greeting-acceptance`.
Each mobile driver uses the fixture preparation in `infra/shared/mobile.rs`.

Dark Tower runs the desktop target on X11, Wayland, and Windows.
Four scenarios pass on each desktop.
The macOS test harness lists all 16 approved cases. Each name matches the feature document.
Chromium passes all four browser cases.
The Linux test harness lists only four desktop cases when both host features are active.
The logs use the prefix `.artefacts/greeting/module-layout-` in the greeting worktree.
The captures are in `.artefacts/greeting/module-captures/`.
The complete workbench document check passes after commit `697a7122e` repairs five browser runtime links.
[Issue 2103](https://github.com/ewe-studios/ewe_platform/issues/2103) tracks the repair until the pull request merges.

### Greeting fixture names

Each fixture creates a host context (Ctx) with a fresh source of test values.
The domain-specific language (DSL) uses one name alias for input, field checks, and the modal text.
Headless Chromium passes the four cases with the production runtime.
The correction, submission, and repeat submission captures show three different names.
Both submissions show the same name in the field and the modal.
The harness lists all 16 cases in the full build and four cases in the desktop build.
The captures and logs are in `.artefacts/hello/extraction/alias-captures/` and `.artefacts/hello/extraction/alias-*.log`.
[Issue 2107](https://github.com/ewe-studios/ewe_platform/issues/2107)

### Desktop form helpers

The desktop Greeting driver uses the shared form handle for input, measurements, and captures.
The handle keeps the observed native window for later actions.
The browser driver uses the shared launcher and capture method.
All four cases pass on X11, Wayland, the Windows console, and headless Chromium.
The Windows rerun preserves both hyphens in the generated name.
All 63 native integration cases pass.
The full Greeting harness lists 16 cases. The desktop-only harness lists four cases.
The checks use logs and captures under `.artefacts/hello/extraction/desktop-review-*`.
[Desktop review](https://github.com/ewe-studios/ewe_platform/pull/2086#discussion_r4897825858)
[Windows input issue](https://github.com/ewe-studios/ewe_platform/issues/2109)

## Hello and greeting test refactoring

The Hello suite uses one Cargo test target, `hello_spec`. Its four host files use standard Rust module declarations.
The `hello-desktop-only` feature selects its two desktop cases. The complete suite registers eight cases.
The desktop job also runs the inspection target. Linux adds five checks for the desktop window.

The browser library measures a named form and checks the requested scripts.
The desktop transport reads one bounded action frame from the response stream.
The Android and iOS fixtures use shared session, input, measurement, and capture helpers.
The Gradle driver supplies the path to the Android library.

### Wayland paint check

The exact pixel case fails three times with the previous GPUI dependency on Dark Tower.
The official dependency also fails before the observer repair.
The first capture is black. The next capture shows the painted interface.
The Rust observer retries a uniform Sway image when the request requires visible text.
The exact positive and negative pixel assertions stay in place.
With the repair, X11 and Wayland each pass two Hello cases, four Greeting cases, and seven inspection cases.
The recovered Windows console passes two Hello cases, four Greeting cases, and two inspection cases with the official dependency.
The test logs and captures use paths that start with `.artefacts/hello/extraction/gpui-upstream-`.
[Issue 2110](https://github.com/ewe-studios/ewe_platform/issues/2110)

### iOS review follow-up

The simulator session waits for the test to finish before it exports the requested captures.
Both Xcode commands use the same native build configuration.
The greeting driver supplies the capture directory and attachment filter.
The Swift greeting test and window observer use the same named screenshot helper.
The Hello and Greeting Swift tests pass type checking against the iOS simulator software development kit (SDK).
The Rust acceptance harnesses compile on macOS. All four simulator integration checks pass.
The simulator checks use a test process. The live mobile cases remain pending.

### Refactor verification

The full Hello harness lists all eight names in the feature document.
The desktop harness lists both Hello cases and all four Greeting cases.
The Hello server case observes the startup image and the update in the same open window.
The combined native integration target passes all 63 cases.

| Session | Hello | Greeting | Window inspection |
| --- | ---: | ---: | ---: |
| Dark Tower Linux X11 | 2 of 2 | 4 of 4 | 7 of 7 |
| Dark Tower Linux Wayland | 2 of 2 | 4 of 4 | 7 of 7 |
| Dark Tower Windows console | 2 of 2 | 4 of 4 | 2 of 2 |
| Local macOS desktop | 2 of 2 | 2 of 4 before the run stops | 2 of 2 |

The five additional Linux cases cover window selection, named text, bounds, capture, and a sampled color.
Headless Chromium passes both Hello cases and all four Greeting cases.
The Android fixture crates pass a Rust check for the 64-bit Arm Android target.
The Swift observation package type-checks against the iOS simulator software development kit (SDK).
The local Greeting run stops when the owner requests a pause on tests that use the keyboard and pointer.
The two unverified macOS cases submit an empty input and submit the entered value.
The complete Hello scenario check still requires both live mobile hosts.

The desktop sessions on Dark Tower use one source archive.
Its Secure Hash Algorithm 256 (SHA-256) digest is `94d363a0ee03adf15d9d99d9d8d5bab9ce44ec661b31f85ab9d1560d20e0185e`.
The logs and captures are in `.artefacts/hello/extraction/worker-tower/`.
The local logs use the prefix `.artefacts/hello/extraction/refactor-worker-`.

## Greeting acceptance

The greeting feature has one Cargo target, `greeting_spec`, in `foundation_ui_native`.
It has one executable Rust specification and one host module for desktop, web, iOS, and Android.
Each host module has a fixture and a protocol driver.
The shared view is named `greeting_form`.
The form has a named `TextInput`, a `SubmitButton`, and a modal `Overlay`.
The service writes the red or neutral border to the named field.
The desktop host renders the field, the button, the overlay, and the modal.
The macOS observer clicks a named element, types keyboard text, and samples a field border.
The web runtime sends a submit gesture from a named form to its one field.
The iOS and Android hosts treat a named stack as a form.
The four web cases pass on Chromium.
The desktop window case runs on X11 and Wayland.
The Linux desktop runs pass four cases on each display server.
The Windows desktop runs pass four cases in the Dark Tower Windows guest.
All four macOS greeting cases pass in an unlocked session.
The iPhone and Android modules need the `mobile-greeting-acceptance` feature and their devices.
The Windows desktop guest uses the prepared source archive and the interactive console session.
The HTML serializer now writes script and style text without escaping.
A text field change binding uses the input event on web.
The fixture action route uses the buffered test response.
The scenario parity check maps each scenario to each host.
The desktop action transport strips the one length prefix that the fixture route writes.
The desktop view applies stack spacing and carries the text field value as its accessible description.
The Linux observer reads the value from the description and invokes an accessibility action on Sway.
The scenario parity check runs every host without a filter.

### macOS desktop evidence

The four greeting cases pass on macOS. Both window inspection cases and both desktop Hello cases also pass.
The correction case passes three additional runs after the observer change.
The observer reads fresh measurements from the same native window when the accessibility match changes before capture.

| Cargo test target | Cases | Log under `.artefacts/greeting/` |
| --- | ---: | --- |
| `desktop_greeting_spec` | 4 | `mac-desktop-fixed.log` |
| `inspection_spec` with `gpui::` | 2 | `mac-inspect-fixed.log` |
| `desktop_hello_spec` | 2 | `mac-hello-fixed.log` |

The greeting captures are in `.artefacts/greeting/captures/mac-desktop/`.
The failure report identifies the affected window and process. [Window capture issue](https://github.com/ewe-studios/ewe_platform/issues/1874)

### Linux and Windows desktop evidence

Dark Tower runs both desktop suites from the source archive for commit `7cb8fc58c`.
The archive digest is `bfa6231f3220ed75cc7aec7141687a06c86df0a5106301274767ed276735f9d0` (Secure Hash Algorithm 256).
Commit `a941da3bc` changes the macOS observer and the workbench records.
The Linux and Windows source stays the same.

| Host | Greeting cases | Window inspection cases | Greeting time | Inspection time |
| --- | ---: | ---: | ---: | ---: |
| Linux X11 | 4 of 4 | 2 of 2 | 5.91 seconds | 1.40 seconds |
| Linux Wayland | 4 of 4 | 2 of 2 | 7.85 seconds | 1.55 seconds |
| Windows Server 2022 | 4 of 4 | 2 of 2 | 9.19 seconds | 1.52 seconds |

The greeting cases use the keyboard and observe the field, border, and greeting.
The two desktop inspection cases use the same selected window before and after a server update.

Run these commands from the Linux source directory.
Set `display` to `x11` or `wayland`.

```bash
features=desktop-test,greeting-desktop-only,window-inspection-tests,hello-server
cargo build --locked --profile uat -p foundation_ui_native --features desktop-test,hello-server \
  --bin hello-demo-server --bin foundation-desktop-hello
export FOUNDATION_INSPECT_GPUI_APP="$PWD/target/uat/foundation-desktop-hello"
export FOUNDATION_INSPECT_HELLO_SERVER="$PWD/target/uat/hello-demo-server"
bash ci/run-desktop-linux.sh "$display" cargo test --locked --profile uat -p foundation_ui_native \
  --features "$features" --test desktop_greeting_spec -- --test-threads=1 --nocapture
bash ci/run-desktop-linux.sh "$display" cargo test --locked --profile uat -p foundation_ui_native \
  --features "$features" --test inspection_spec -- window::gpui:: --test-threads=1 --nocapture
```

The Windows guest uses the image `ewestudios/ewe-platform-ci-windows@sha256:1530b43300538eb400742162ac86bbcb07446f5ef5c2ae9f307af528`.
Cargo builds the same two test targets with the same features.
The Windows console runs the resulting executables with the same test arguments.
Both inspection variables point to the matching Windows executables.

The six logs and corresponding captures are under `.artefacts/greeting/dark-tower-7cb8fc58c/`.
The Linux log names start with `x11-` or `wayland-`.
The Windows logs are `windows/desktop_greeting_spec.log` and `windows/inspection_spec.log`.

The cross-host run still needs results for web, iPhone, Android, and scenario parity.
A stuck Cargo process on the shared package cache stopped the Mac build.
The owner stopped it to free the cache for the operator build.


## Linux package check for foundation_ai

The generic Linux job retains all 910 feature combinations that do not enable CUDA.
The selected `foundation_ai` package also uses the existing CUDA 12.9 image on a standard GitHub runner.
The hosted job lints and links tests with `testing,cuda,candle-cuda`.
It checks all targets with `testing,cuda_static`.
The first hosted run finds the CUDA compiler and reaches Rust compilation on both paths.
The multimedia wrapper now uses the pinned llama.cpp signatures.
Provider tests borrow the context when they start the llama server.
The CPU rerun passes the multimedia signature checks and reaches a Clippy pointer check.
The raw pointer query now requires an unsafe call and documents its null input.
The final CPU and CUDA results are pending.
[CUDA compiler issue](https://github.com/ewe-studios/ewe_platform/issues/1670)
[Multimedia wrapper issue](https://github.com/ewe-studios/ewe_platform/issues/1918)
[Provider test issue](https://github.com/ewe-studios/ewe_platform/issues/1917)
[Multimedia pointer issue](https://github.com/ewe-studios/ewe_platform/issues/1931)

## Reusable Swift build tasks

A Cargo build script compiles standalone Swift sources with `SwiftBuild`.
The external consumer runs the executable from a different working directory.
An unchanged build keeps the executable. A Swift source change rebuilds it and changes its output.
Xcode packages two Swift bindings with an existing Rust archive. The Swift compiler accepts the combined module.
The clean Hello test prepares the simulator framework and Swift sources from Cargo.
The embedded case passes on the iPhone 17e simulator.
The remote XCTest case records both greetings and the live update.
The corrected filters export one image for each capture.
The clean snapshot at `688a17459` passes both iOS Hello cases on the iPhone 17e simulator.
The build takes 8 minutes 7 seconds. The two cases pass in 26 minutes 21 seconds.
The run uses a separate target, the shared Cargo cache, and offline mode.
The separate target clears the shared-target build deadlock.
Evidence: `.artefacts/hello/ios-attachment-proof/run.target-separate/`.
The older Apple file system (HFS+) volume unmounted during the first build. It remounted. Verify the volume after an unclean unmount.
[Simulator screenshot issue](https://github.com/ewe-studios/ewe_platform/issues/1920)
[Build deadlock issue](https://github.com/ewe-studios/ewe_platform/issues/1968)

## Done

- Set up the workbench and its check templates.
- Started [the desktop platform and feature matrix task](tasks/01-map-the-feature-matrix/task.md).
- Located the command and native user interface (UI) crates and began reviewing their manifests.
- The owner selected Zed’s Rust user interface framework (GPUI) for desktop and deferred Tauri.
- Added an independent syntax review for the workbench stack.
- Made the combined specification lock and handoff command require a current passing syntax review.
- Removed the superseded checklist contract and its review receipt.
- Registered acceptance source, package, and target through feature metadata in the verification checks.
- Recorded the story order for shared hello, server-backed greeting, and the server-backed image gallery.
- Added a first-person context, concrete examples, and ordered events grouped by activity to each story.
- Moved Gherkin scenarios into feature records. Each story links to its feature.
- Recovered four GPUI research notes under the three stories. Each feature links to its related notes.

- The owner approved the five research notes and the three stories.
- The eight Story 01 cases pass on macOS, Chromium, Android, and iOS.
- The desktop reads the initial view and listens for server updates. An update changes the lower greeting in the same window.
- The ordinary desktop demo shows the same behavior with the ordinary server.
- The macOS observer matches Accessibility and capture windows. Both migrated desktop cases pass.
- All eight cases pass with the reusable observers. The Swift and Android observer changes are on the feature branch.
- The shared Hypertext Transfer Protocol (HTTP) route table accepts new routes while an earlier response is open.
- The framework exports connection and router handles and sends typed buffered responses.
- The updated HTTP suite passed 256 tests and ignored one doctest. The WebAssembly check also passed.
- The browser sends explicit media types for index frames and mounted content. The JavaScript suite passed 189 tests and skipped one.
- The browser runtime bundle check passed. The negotiated index still needs a full host acceptance run.
- The Android user interface module compiles with capability headers on dedicated HTTP streams.
- The Swift user interface module builds with dedicated stream headers. Three connection manager tests pass on macOS.
- The iPhone 17e simulator paints both Hello cards in full. The lower greeting updates in the same remote app.

## Next

Story 01 is done. Its eight cases pass on macOS, Chromium, Android, and iOS.

Story 02 is in progress. The per-host matrix is:

| Host | Cases | Status |
| --- | --- | --- |
| macOS desktop | four | Pending the local run. |
| Web (Chromium) | four | Pending the local run. |
| iOS (iPhone 17e) | four | Pending the local run. |
| Android (Ewe_Review_Pixel) | four | Pending the local run. |
| Linux X11 | four | Passed at commit `af1b31251`. |
| Linux Wayland | four | Passed at commit `af1b31251`. |
| Windows | four | Passed at commit `af1b31251`. |

Story 03 (browse image gallery) awaits the owner's decisions.

## Blockers

Story 03 needs the owner's decisions on the gallery rules and the acceptance drivers.
The macOS, web, iOS, and Android runs need the local package-cache build to finish.

## Last check report

The initial metadata and documentation checks ran successfully. Independent verification of the matrix is pending.

The syntax gate rejects a missing report, missing findings, and changes to source content or scope.
It rejects review findings for Python in an executable specification, Rust code fence, and Rust source file.
The combined lock and handoff command fails when the syntax report is missing.
Story 01 has acceptance results for all eight registered tests.
The default HTTP suite passed 253 tests. The multi and QUIC suite passed 256 tests. Each ignored one doctest.
The WebAssembly build checks and 16 writer and routing tests passed.
Both configured HTTP Clippy runs passed.
All 22 Valtron stream adapter tests passed.

The documentation check passed for 36 files with zero problems.
A text review found the examples and ordered events in the stories and Gherkin in their feature records.
The story prose and Gherkin contain no references to markup, the desktop toolkit, or technical routes.
Scenario parity returned status 1 for each story because the feature lacks acceptance source, package, and target registration.
A Rust test fixture passed with a matching registration.
The same check rejected a wrong target, partial registration, missing source, and zero tests.

The documentation check passed for 28 files with zero problems after the research recovery.
The approval check matches the owner message for all five notes and three stories.

### Mobile starter draft

The Android launcher opens the embedded greeting on the visible emulator.
The remote Android application receives a greeting update through its open stream.
The Swift compiler accepts the iOS launcher and generated bindings. The simulator acceptance run remains pending.
The native HTTP suite passes 256 tests. It skips one documentation test.
The embedded browser case passes. The remote browser case fails when the test client sends a custom method.

### Shared index route

The owner approves one index action for the browser and native hosts.
Implementation starts in the runtime, the rendered route, and the application starters.
Verification must use the same route for a browser document and a native frame.

The owner approves media selection for request-aware rendered routes.
`MediaHtmlRoute` selects the response and uses the framework body writer.
The Hello application supplies its browser document shell.
The workbench documentation check passes for 36 files.
The HTTP test placement check and targeted Rust formatting pass.
The first strict Clippy check compiles the route and finds five test style issues.
The fixes are in place. The HTTP integration suite passes all 16 tests.
The typed album test checks two request identifiers and their selected state.
It checks plain HTML, a browser document, a native frame, and an empty response for an unsupported type.
The strict Clippy retry waits for the shared build lock.

The runtime integration tests pass five checks. Strict runtime Clippy passes.
The earlier negotiated Hello build passes both browser cases and the iOS and desktop stream cases.
The Android stream case displays the update in the same window. Its request check finds two initial requests.
The shared fixture now selects the representation from the real request and checks the response media type.
A separate test requests both representations and an unsupported type on the same route.
The current fixture passes both Chromium cases and both cases on the iPhone 17e simulator.
The iPhone stream case records one index request and one stream request. The same window shows the update.
The ordinary Hello service returns both representations and status 406 on the same index path.
The ordinary service delivers a new greeting to the open stream.
The desktop run cannot observe its windows while the macOS session is locked.
Later Android reruns record one index request and one stream request.
The earlier duplicate request cause remains open.
[Prior duplicate request issue](https://github.com/ewe-studios/ewe_platform/issues/1755)

### Generate a mobile index starter

The generator produces separate on-device and server-backed projects.
The generated Rust counter builds with local workspace dependency patches.
The first frame shows 0. The bound Increment action shows 1 with iOS and Android capabilities.
Both remote launchers default to the negotiated root route. The Todo sample keeps its route and action options.
Verification runs the Rust interaction with the candidate runtime. Mobile package release is tracked separately.

### Record private test server exchanges

Commit `f6129b737` records selected responses and pending gated requests.
The earlier private preparation test passes. The history and reset tests wait for the shared build lock.
The earlier Chromium client opens the prepared index and receives a live update.
The current request-aware route now passes its separate HTTP integration suite.

### Integrate the main branch

The shared build helper continues to emit the browser, mobile, server, and host roles.
It also emits the desktop role for enabled hosts on Linux, macOS, and Windows.
The real runtime build script passes nine role cases. The existing resolver tests pass all six cases.
The simulator and HTTP results above use the feature build from before this merge.

The merged lock lists two versions of `spin`. One package refers to `spin` without a version.
Locked Cargo runs stop before compilation.
The offline workspace resolver qualifies that dependency as `spin 0.9.9`.
The resolver keeps every package version. [Lock issue](https://github.com/ewe-studios/ewe_platform/issues/1760)

The Plan job also checks standalone lockfiles.
Twenty-two of those locks lack the new NetIO dependency on `http`.
The refresh uses the existing workspace version. It updates the older HTTP version in the Android Tauri example.
[Standalone lock issue](https://github.com/ewe-studios/ewe_platform/issues/1764)

The standalone agent simulation manifest uses the same local authentication dependency as the main workspace.
Cargo reads its manifest and confirms version 0.0.2 with default features disabled.
The existing lock already records that package. [Manifest issue](https://github.com/ewe-studios/ewe_platform/issues/1769)


### Share the native server stub

The Hello fixture and its route tests use the public `ServerStub` API.
The `test-infrastructure` feature exposes the stub on native targets.
The fixture uses the normal route and response writer.

Both stub integration tests pass. They cover live preparation, overlapping responses, and shutdown.
The negotiated Hello route test passes for a browser document, a native frame, and an unsupported media type.
A separate Rust crate passes its test with only `test-infrastructure` enabled on the development dependency.
The test checks asset preparation, the selected response, and shutdown.
[Remote view testing guide](../../backends/foundation_ui_native/docs/usage/testing.md)

### Embedded Android Hello

Issue #1818 tracks the embedded Hello screen mounting a server-only live stream.
The shared view now selects its subscription from the entry mode.
Embedded Android and desktop views omit the remote mount. Server-backed views keep it.
The acceptance test checks the embedded frame has no live mount.
The Android driver also checks that the visible launcher has no `ChannelFailed` message.
Static formatting, whitespace, and device checks pass. The device results follow below.

### Windows Hello observer

Issue #1819 tracks the Windows desktop observer failure from run 48461142909.
The observer now reports window enumeration, process session, UI Automation elements, and capture errors separately.
The hosted run exposed the failure but did not identify its cause.
The capture repair passes both Windows desktop cases. The hosted evidence follows below.

### Run Hello with the public server stub

The local acceptance build uses the migration in `0f954f5ed`.
The build predates the unused import removal in `298e79da9` and the cross-platform desktop driver.
Both registered scenarios pass on macOS, Chromium, the iPhone 17e simulator, and the Pixel emulator.
Each remote case records one `GET /` and one `GET /live`.
Each remote case observes the changed lower greeting in the same window.

The ordinary macOS example shows the embedded greeting and the remote update.
The remote desktop test captures the startup artwork before the two greetings.
The first cold local observation times out. The exact local case passes on retry.
[Cold observation issue](https://github.com/ewe-studios/ewe_platform/issues/1806)

The first remote iOS attempt stops after the initial greeting.
A retry starts while an earlier Xcode child still uses the simulator.
An isolated retry reuses the signed test build and forwards its saved ports to the active local fixture.
Both XCTest and the Rust acceptance test pass on that retry.
[Simulator reservation issue](https://github.com/ewe-studios/ewe_platform/issues/1814)

Android launcher discovery starts the application with its package and launcher category.
The application displays both embedded greetings and a channel error.
The remote Android test shows both server greetings and passes the exact request count.
Commit `2fc74e604` removes the embedded stream mount. The corrected device results follow below.
[Android embedded stream issue](https://github.com/ewe-studios/ewe_platform/issues/1818)

Local logs and captures are in `.artefacts/hello/resume-PMhjXG`.
The iOS retry keeps its result bundle and captures in `ios-compiled-retry` under that directory.

### Run the desktop cases on hosted runners

On `8e341687f`, macOS passes both registered cases and uploads four images.
Both Linux sessions run both cases and fail both. X11 and Wayland each capture the startup artwork.
The Linux observer finds the label identifiers. The Linux accessibility adapter supplies empty label text.
Windows runs both cases and fails both. The observer reports no matching window on the local case.
[First hosted run](https://github.com/ewe-studios/ewe_platform/actions/runs/48461142909)

Commit `7b8781886` exposes the displayed text through the native accessibility value.
Commit `f7ec3f4c2` adds Windows diagnostics for the window, accessibility, and capture stages.
The next check uses both changes.
[Corrected hosted run](https://github.com/ewe-studios/ewe_platform/actions/runs/48469553663)

The pull request check on `f7ec3f4c2` passes two X11 cases and two Wayland cases.
The job saves eight Portable Network Graphics (PNG) images.
The update changes pixels in the lower part of each window.
[Corrected Linux job](https://github.com/ewe-studios/ewe_platform/actions/runs/48469470422/job/148892144250)
[Linux captures](https://github.com/ewe-studios/ewe_platform/actions/runs/48469470422/artifacts/16366027088)

The corrected full Linux job also passes two cases per display session with zero ignored.
[Full Linux job](https://github.com/ewe-studios/ewe_platform/actions/runs/48469553663/job/148900913215)
[Full Linux captures](https://github.com/ewe-studios/ewe_platform/actions/runs/48469553663/artifacts/16365239904)

The corrected full macOS job passes two cases with zero ignored.
The local macOS run also passes both cases and records one `GET /` and one `GET /live`.
The corrected Chromium run passes both cases and records the same request count.
[Full macOS job](https://github.com/ewe-studios/ewe_platform/actions/runs/48469553663/job/148900913269)
[Full macOS captures](https://github.com/ewe-studios/ewe_platform/actions/runs/48469553663/artifacts/16366877256)

The corrected Windows shard runs both desktop cases. Both fail and neither is ignored.
The local observer finds both visible greetings in one window.
The capture check rejects the image. The remote failure produces no image.
[Second Windows job](https://github.com/ewe-studios/ewe_platform/actions/runs/48469553663/job/148900913209)
[Second Windows log artifact](https://github.com/ewe-studios/ewe_platform/actions/runs/48469553663/artifacts/16367213622)

The capture fix samples a 19-by-19 grid in a 24-bit red, green, and blue (RGB) bitmap.
The new grid accepts all twelve valid captures and rejects a flat test image.
The combined hosted run also logs the remote observer output.
[Windows capture validation](https://github.com/ewe-studios/ewe_platform/actions/runs/48476010394)

The hosted Windows job on `82fe7bc3` passes both cases with zero ignored in 8.50 seconds.
It records one `GET /` and one `GET /live` and saves four window images.
The two greeting images measure 586 by 639 pixels. The update changes 2,923 pixels below the upper card.
The same run also passes both macOS cases and both cases in each Linux display session.
[Windows job](https://github.com/ewe-studios/ewe_platform/actions/runs/48476010394/job/148918928870)
[Windows captures](https://github.com/ewe-studios/ewe_platform/actions/runs/48476010394/artifacts/16370553486)



### Verify the corrected embedded Android launcher

The registered embedded Android case passes with commit `2fc74e604`.
Android also starts the app from the package and launcher category with no server address.
The screen shows two `hello` cards and no channel error.
The capture is `android-corrected/captures/ordinary-android-launcher.png` under the local evidence directory.

The registered server-backed Android case also passes on the corrected build.
The same window shows the lower greeting update and keeps the upper greeting.
The fixture records one `GET /` and one `GET /live`.
The corrected Android run saves four images in the same capture directory.
The remote images are 1080 by 2400 pixels. The update changes 19,037 pixels in the lower half.

### Verify the corrected embedded iOS launcher

The corrected embedded iOS case passes on the iPhone 17e simulator.
The Rust acceptance test and XCTest each report one passed case and zero failures.
The run checks the `f7ec3f4c2` harness and its freshly linked simulator bridge.
The selected window shows two full `hello` cards.
The result bundle and capture are in `cross-ios` under the local evidence directory.
The earlier iOS server-backed result uses the public server stub migration in `0f954f5ed`.

The aggregate hosted run fails the strict native build script check and the broad macOS Todo build.
[Native build script issue](https://github.com/ewe-studios/ewe_platform/issues/1833)
[Todo build issue](https://github.com/ewe-studios/ewe_platform/issues/1718)

The native build script passes strict Clippy with and without desktop launch.
The desktop run stages the exact splash image in the launch bundle.
The next hosted package run must confirm the full native lint check.
The desktop resource builder passes strict Clippy and stages both the default and override inputs.
[Desktop resource issue](https://github.com/ewe-studios/ewe_platform/issues/1852)

The response header formatter passes strict Clippy.
Response tests confirm separate cookie lines and comma-separated values in other repeated fields.
[Response header issue](https://github.com/ewe-studios/ewe_platform/issues/1857)

### Share browser observations

The browser runtime exports text, viewport bounds, and identity measurements from its JavaScript package.
The Rust browser driver calls the same functions. Hello supplies the selectors and checks both greetings.
The generated bundle check passes for both classic scripts.
A fresh installation of the packed npm archive passes on Chromium through all three package entries.
The package checks verify a missing element, an early update, a later update, a timeout, and observer cleanup.
The local evidence is in `.artefacts/hello/web-observation`.
Both exact Chromium Hello cases pass with zero ignored.
The server case verifies one index request and one stream request.
The three browser captures measure 756 by 469 pixels.
Pixels change within a 202-by-34 rectangle below the upper greeting.
The browser build tools pass all twelve tests, including the Cargo build hook.

### Select the browser runtime by environment

The production browser entry uses `bundle.js`.
Development and acceptance use `bundle.tools.js` for the same runtime and test helpers.
Both scripts come from the same application entry and each page loads one runtime script.
The package also exports `foundation-ui-stats.js` for an explicit import.
The updated browser evidence is in `.artefacts/hello/web-stats`.
Thirteen build-tool tests pass, including artifact selection for development and release.
The official npm archive passes seven Chromium checks.
The tests cover production startup, explicit module import, and startup with the tools bundle alone.
The ordinary Hello service renders its greeting in Chromium with only `/bundle.js` as JavaScript.
Both acceptance cases pass with the tools bundle. The local case also passes with the production bundle.
Each case checks its single runtime request. The production case checks that neither tooling global appears.
The development and production local captures match. The update changes pixels below the upper greeting.

### Extract Android screen support

The Android screen helper resolves and launches the package's normal activity.
It also launches explicit activities with string intent extras.
Named observations return element text, bounds, and visible text from one accessibility report.
The helper removes that report after successful and failed observations.
Screenshot capture writes a validated PNG file to the host.
The Kotlin theme loader reads an Android asset and uses the existing manifest parser.
The Rust screen tests pass three cases. The Android theme tests pass two cases.
Both registered Android Hello cases pass on emulator-5564.
The embedded launcher shows two `hello` cards without a channel error.
The server case shows the update in the same window and records `GET /` and `GET /live`.
The three Android screenshots are in `.artefacts/hello/android-extraction`.
Commit `4d87c47ed` pushes the Android changes.

### Repair the native dependency check

The workspace error dependency check fails when the native crate declares an unused dependency.
The native manifest and lockfile remove this dependency.
The workspace check fails before the change and passes after it.
[Native dependency issue](https://github.com/ewe-studios/ewe_platform/issues/1853)

### Verify Android starter report cleanup

The native tasks integration binary passes both Android starter tests.
The fixture checks the dump, read, and removal order for all three screen observations.
[Android starter fixture issue](https://github.com/ewe-studios/ewe_platform/issues/1869)

### Repair Todo server registration

The Todo registration helper accepts the shared router provided by the application.
The Android resource configuration compiles the Todo library with its default server feature.
The locked Cargo check exits successfully.
The hosted Android examples pass at `2a360e1ad`.
[Android examples job](https://github.com/ewe-studios/ewe_platform/actions/runs/48527216406/job/149085010845)
[Todo route issue](https://github.com/ewe-studios/ewe_platform/issues/1718)

### Extract iOS theme and simulator support

The iOS theme loader reads a named JavaScript Object Notation (JSON) resource from a bundle.
The XCTest observer attaches named text and screenshots from its selected application window.
The reusable simulator task runs and supervises Xcode tests with a result bundle path.
The Hello driver keeps each fixture until its scenario assertions finish.
Two Swift resource tests and two Rust lifecycle tests pass.
The source-current iPhone 17e cases await verification.

### Select desktop acceptance by package

The package runner selects a Cargo test target from its package settings.
The display launcher runs that command in X11 and Wayland sessions.
The Windows and macOS tests use their existing package shards.
The Rust fixtures check the visible window, application state, and captures.
The package runner integration test passes one case.
Live Linux display probes pass in both sessions. A failed child command returns its exit code.
The workflow and shell syntax checks pass.
The hosted desktop suites await verification through this route.

### Checkpoint the current branch

The checkpoint includes the shared native host helpers and their Hello tests.
The desktop process lifecycle test passes. The Swift observer type and Python probe syntax checks pass.
The source-current desktop cases and the external desktop consumer await verification.
The HTTP response lint repair and the Todo route fix have separate commits with verification.
The application generator test and the shared Rust documentation runner checks await verification.
[Hosted registry issue](https://github.com/ewe-studios/ewe_platform/issues/1863)
[Rust documentation runner issue](https://github.com/ewe-studios/ewe_platform/issues/1864)

### Check the Linux epoll wake value

The Linux feature combination check rejects the legacy expression for the maximum unsigned 64-bit integer.
The associated constant produces the same native byte sequence and passes a focused Clippy check.
The hosted Linux package passes strict Clippy and tests across its feature combinations.
[Passing Linux package job](https://github.com/ewe-studios/ewe_platform/actions/runs/48588997162/job/149309088056)
[Linux epoll lint issue](https://github.com/ewe-studios/ewe_platform/issues/1886)

### Check the continuous integration failure report

The continuous integration package passes strict Clippy for all targets on macOS.
A focused executable checks package order, report details, and the returned error text.
The hosted Linux package passes strict Clippy and its tests.
Both feature runs pass the regression that starts Rust documentation after removing the runner file.
[Passing Linux package job](https://github.com/ewe-studios/ewe_platform/actions/runs/48588997162/job/149309091443)
[Linux documentation runner issue](https://github.com/ewe-studios/ewe_platform/issues/1864)

### Check host asset registration

The dedicated desktop target omits the browser driver.
The shared scenario registers assets through the host interface.
A focused executable checks the empty desktop registration and the browser override.
The dedicated target compiles on the corrected revision.
Both registered cases pass on X11 and on Sway Wayland. Each session runs two cases with no skips.
This revision uses the Python Linux observer from the checkpoint.
The aggregate acceptance target still awaits the local build.
[Passing desktop job](https://github.com/ewe-studios/ewe_platform/actions/runs/48599873637/job/149354053491)
[Failing desktop job](https://github.com/ewe-studios/ewe_platform/actions/runs/48588997162/job/149309083077)
[Desktop fixture issue](https://github.com/ewe-studios/ewe_platform/issues/1867)

### Verify the desktop checkpoint

The feature-only desktop consumer passes its process lifecycle test.
The application generator passes the test that checks all selections and shared native inputs.
The continuous integration package passes the Cargo check for all targets.
The checkpoint Sandbox workflow passes. The Cloudflare job passes its stream cap and both end-to-end test steps.
[Sandbox workflow](https://github.com/ewe-studios/ewe_platform/actions/runs/48540127641/job/149129923714)
[Application generator issue](https://github.com/ewe-studios/ewe_platform/issues/1856)

The checkpoint workflow selects the desktop test on Linux, macOS, and Windows.
The obsolete browser module reference stops compilation in all three jobs.
The macOS and Windows package runs also reject Android report cleanup in two starter test fixtures.
The Linux package run stops at twelve strict lints in the desktop host, fixture, and simulator interfaces.
The revised starter fixture passes both exact cases locally. The corrected desktop tests await execution.
[Checkpoint workflow](https://github.com/ewe-studios/ewe_platform/actions/runs/48540346965)
[Desktop fixture issue](https://github.com/ewe-studios/ewe_platform/issues/1867)
[Android starter fixture issue](https://github.com/ewe-studios/ewe_platform/issues/1869)
[Native package lint issue](https://github.com/ewe-studios/ewe_platform/issues/1870)

### Check the shared macOS observer on a live window

The standalone Swift Package Manager observer selects a window from the existing GPUI demo.
The capture checks reject that window before the observer writes a screenshot.
A separate launch reports two offscreen Window Server windows and no Accessibility windows.
The main display is asleep. A temporary display assertion wakes it and confirms the console is locked.
The local desktop cases need an unlocked console.
With the console unlocked, the standalone observer captures the greeting in window 12299.
It also captures both greetings before and after a server update in window 12312.
The upper greeting stays identical. The lower greeting and top window controls change pixels.
The captures use the existing native demo binaries and the shared Swift observer.
The three native compiler commands link both Apple libraries and start the observer.
An unlocked run also reproduces the capture guard rejection in window 12371.
A gated server run captures the startup artwork in window 12393 with both identity checks enabled.
After release, the same window does not expose both required greetings within 45 seconds.
The timeout occurs before the observer requests a second screenshot.
The macOS observer reports the two capture checks separately with the selected process and window.
Both error descriptions pass their checks. The rebuilt observer captures the greeting in window 12416.
The rebuilt observer captures the server update in window 12427. All 3,293 changed pixels are in the lower greeting.
The dedicated Rust target passes both registered cases on the unlocked Mac.
It retains four 1141 by 1399 pixel images for the local view, startup artwork, and two remote states.
The remote scenario uses the same window and receives the initial view and live update.
The two remote images differ at 3,293 pixels, all in the lower greeting.
The dedicated target emitted during a worktree build with concurrent fixture edits.
The aggregate target waits for a retry after those edits finish.
[macOS capture identity issue](https://github.com/ewe-studios/ewe_platform/issues/1874)
[Desktop startup observation issue](https://github.com/ewe-studios/ewe_platform/issues/1806)

### Move Linux desktop observation into Rust

The optional `foundation_gpui` inspection feature implements the Linux observer.
It matches the selected display window to its accessibility window.
Five capability suites cover window selection, named text, bounds, capture, and pixel matching.
The capability drivers own their observer requests, capture paths, and time limits.
The scenario module passes a focused compiler check with its real specification macros.
The X11 and Sway sessions start with accessibility enabled in the Linux test container.
The Linux inspection crate passes strict Clippy on the Linux target.
The live Hello and observation suites await the current test build.
[Linux window selection issue](https://github.com/ewe-studios/ewe_platform/issues/1865)

Track the upstream GPUI dependency migration as a separate task.
[Upstream GPUI migration](https://github.com/ewe-studios/ewe_platform/issues/1878)

### Verify browser bundle task inputs

The platform fixture supplies the application, tooling, and inspection module inputs.
The browser bundle executable builds and checks both outputs.
The direct runtime command and the registered task check the same fixture inputs.
The application script omits inspection code. The tools script includes the application and inspection code.
The exact test that runs both platform executables awaits a new run.
The local build stopped during the llama.cpp checkout to let desktop verification proceed.
[Platform bundle fixture issue](https://github.com/ewe-studios/ewe_platform/issues/1882)

### Check the browser smoke test lints

The browser package check reports five strict lints in its smoke tests.
The correction keeps the page fixture bytes and both browser greeting scenarios.
The source passes the Rust formatting check. The browser package check remains pending.
[Browser smoke lint issue](https://github.com/ewe-studios/ewe_platform/issues/1887)

### Check the AgentRPC package failures

The strict Linux audit reports three failures in the native fixture, command usage, and feature free test.
The migration fixture keeps its assertions and uses separate setup and wrong-key steps.
The command usage check confirms the diagnostic and exit code 2.
The Cloudflare test uses the existing HTTP transport default.
The hosted package check remains pending.
[AgentRPC package issue](https://github.com/ewe-studios/ewe_platform/issues/1906)

### Extract Android package lifecycle support

The Hello driver builds the APK and keeps its theme and greeting checks.
Reusable task support now owns package install, uninstall, and reverse forwarding.
The embedded case uses scoped package cleanup. The remote case retains package and forwarding sessions.
Public task tests cover work failure, partial install failure, reverse setup failure, and explicit cleanup.
Rust formatting and diff checks pass. Cargo tests and both Android Hello cases await the shared build lock.

### Use the Hello protocol drivers in the scenarios

The local fixture selects the driver. The driver opens and observes the application.
The server scenario supplies the initial greeting and the update. The driver owns service setup, request checks, and shutdown.
The asynchronous fixture prepares each selected host before its scenario.
The fixture waits for remote application and service cleanup after a failed scenario.
The native integration suite checks both named greetings and the absence of a live mount in the embedded frame.
The locked build resolves the published fixture dependency. Both Hello test targets compile.
The aggregate harness lists all eight feature examples. The dedicated desktop target lists both desktop cases on macOS.
Both Chromium cases pass. A forced capture failure stops the server and removes the temporary Chromium profile.
The local macOS case passes. The remote case passes on retry with three captures and two requests.
The local iOS case passes. XCTest reports success for the remote case before the Rust attachment export fails.
The parity check entry point now follows its local included files. Full parity still needs all eight cases to pass.
[Issue 1904](https://github.com/ewe-studios/ewe_platform/issues/1904)

### Supply defaults for view implementations

Hello keeps the registered action name `show_hello`. The mobile starter keeps `show`.
All 89 runtime integration tests pass. They include five platform dispatch tests.
A separate test compiles the Hello application module and checks the registered name and both greetings.
The Hello server binary passes the Cargo check with the `hello-server` feature.
The standard Trybuild suite passes all 16 action diagnostic cases.

### Verify authentication with and without Turso

The legacy key loader uses the same boxed future as the main branch.
Seven focused key source tests pass. They cover deferred file reads and an existing record with a relative key name.
The two Clippy checks for unused asynchronous declarations pass in the focused build.
The default Cargo credential suite passes five tests. Three use Turso.
Two tests pass against the Cargo-built authentication library with no default features.
The standard no-default and strict lint runs continue in the shared Cargo queue.
[Authentication package issue](https://github.com/ewe-studios/ewe_platform/issues/1907)

### Send the held Hello view headers before the splash capture

A delayed initial response reproduces the desktop timeout banner in a real window.
The ordinary desktop app receives an update in the same window after 64 seconds of silence.
The fixture sends headers before the splash capture. It releases the view body after the capture.
The regression check receives the headers before release, then reads the body after release.
A separate desktop probe delays the view body for ten seconds after it sends the headers.
The app displays the initial greetings and the later update in the original window.
The probe records one initial request and one subscription.
The focused build has the shared Cargo lock. The native compiler is still writing to the external target directory.
The final desktop regression and the iOS attachment rerun remain in progress.
The Android case prepares the application with the shared registry and target.
[Issue 1922](https://github.com/ewe-studios/ewe_platform/issues/1922)

## Migrate to the upstream GPUI release

Issue 1878 uses the published `gpui`, `gpui_platform`, and `gpui_platform_apple` packages at version 0.3.0.
The desktop feature enables the platform defaults and selects runtime shaders on macOS through `gpui_platform_apple`.
The matrix task records the migration steps and the Hello design references.
Cargo resolves the upstream packages in the shared lockfile.
The local Cargo tree confirms the upstream 0.3.0 packages.
The lockfile contains no packages from the old distribution.
The macOS desktop suite passes both Hello cases.
The server case checks the startup artwork, the greeting order, and the same window identifier after the update.
It sends one request for the index and one request for the stream.
The macOS run retains four window captures in `.artefacts/gpui-upstream-1878/`.
The Linux X11 and Wayland runs each pass both Hello cases and five window observation cases on Dark Tower.
Both Linux sessions use commit `e4e4939b1` and retain their captures.
The Windows guest runs both Hello cases in its interactive desktop session.
The first server-backed runs stay on the splash until the observer reports a timeout.
Moving the initial network read to the background executor lets the observer release the held body.
Both Windows cases then pass. The server case sends one index request and one stream request.
The Windows run retains four captures. The Linux X11 and Wayland reruns each pass seven tests.
The Dark Tower results and captures are in `.artefacts/hello/tower-gpui-e4e4939b/`.
Both macOS Hello cases also pass with the background read change in commit `01bf1ffa0`.
The server scenario records one `GET /` and one `GET /live`.
The four macOS captures are 1141 by 1399 pixels. They are in `.artefacts/gpui-upstream-1878/01bf1ffa-macos/run.EHEg4l/`.
[Windows splash issue](https://github.com/ewe-studios/ewe_platform/issues/1936)

The hosted job for `e4e4939b1` passes both macOS Hello cases and the Linux X11 and Wayland cases.
Its macOS and Windows task-enabled integrations fail to compile at the command comparison.
The older Windows desktop case also fails while it observes the server splash.
[Hosted desktop checks](https://github.com/ewe-studios/ewe_platform/actions/runs/48700890473)
[GPUI migration](https://github.com/ewe-studios/ewe_platform/issues/1878)

### Match native command arguments in task tests

The device fixture stores the failure trigger as an operating system string.
It compares the trigger with the command arguments without a text conversion.
The first `tasks` run compiles and passes 51 of 53 cases.
Two Android build fixtures need their configured temporary directory before the native task starts.
The fixture creates that directory. Its name still contains a space.
The `android-device-host,tasks` run passes all 53 cases with both fixes.
The `tasks` rerun waits for the shared Cargo build directory.
[Android build fixture issue](https://github.com/ewe-studios/ewe_platform/issues/1949)
[Task integration issue](https://github.com/ewe-studios/ewe_platform/issues/1945)

## Consolidate native window inspection

The renderer branch includes the current master integration and the inspection branch.
The Hello cases retain their desktop adapter. The inspection cases keep their separate entry point.
Cargo resolves both sets of dependencies with upstream GPUI 0.3.0.
The combined source still needs the hosted acceptance run.

## Stage the iOS Hello fixture from the Swift package sources

The old source copy fails in an export that contains only tracked files.
The corrected fixture stages the Swift package and the prepared simulator framework.
Swift Package Manager finds all nine source and test target directories in the staged package.
It reports the expected source files for the four observation targets.
The simulator run with the current source still needs to finish.
[Clean fixture issue](https://github.com/ewe-studios/ewe_platform/issues/1958)

## Previous workaround for the shared Cargo lock deadlock

Issue 1968 blocked a macOS desktop build.
The `gpui_platform_apple` build script ran `cargo metadata` while the parent Cargo process held the package-cache lock.
The nested command waited for the same lock, so the build stopped and other local Cargo commands waited.
Crates.io has no newer stable release that removes the call.

Landed:
- The `ewe-studios/gpui_platform_apple` repository at revision `cac0bd4c02e8dc63d4eb6e603de6c25938a167f5` holds the published 0.3.0 crate with the changed build script. It reads the `gpui` source path from Cargo's environment and the registry layout. It starts no Cargo command.
- The root `Cargo.toml` has the `[patch.crates-io]` entry for that revision.
- `Cargo.lock` records the git package in place of the registry package. `serde_json` leaves the build dependencies.
- `cargo check -p foundation_ui_native --features desktop` passes on macOS in 4 minutes 21 seconds.
- The build log names the patched crate for `gpui_platform_apple`.
- A process sample during the build shows no `cargo metadata` child.
- The patched build script starts no process on the `runtime_shaders` path. Only the non-shader branch starts `xcrun`.
- Upstream pull request [zed-industries/gpui#402](https://github.com/zed-industries/gpui/pull/402) proposes the change.

Pending:
- The macOS non-GUI test run is pending. The shared `/Volumes/Outside` target volume returned I/O errors, then unmounted during the build. The device `/dev/disk4s1` no longer exists.
- The Linux X11, Linux Wayland, and Windows desktop runs on Dark Tower.
- Close issue 1968 after the consolidated pull request merges.

## Use the official GPUI build fix

The workspace pins GPUI and its platform crates to Zed's revision `fea8ce27073b335f000ebc81ffcea82dd0711a47`.
Cargo resolves each of the 18 GPUI packages once from that revision. The packages remain at version 0.3.0.
The Apple build script receives the selected GPUI source path from Cargo. Runtime shader compilation remains enabled.
The locked macOS build links the Hello and Greeting desktop binaries for 64-bit Arm.
The Hello, Greeting, and inspection test harnesses also compile on macOS.
Linux X11 passes two Hello, four Greeting, and seven inspection cases.
Linux Wayland passes the same cases with the separate frame readiness repair.
The Windows binaries link. A host storage error pauses the guest before the console checks finish.
The build log and shader evidence are in `.artefacts/gpui-upstream-431/`.
[Upstream pull request 431](https://github.com/zed-industries/gpui/pull/431)
[Wayland frame readiness issue](https://github.com/ewe-studios/ewe_platform/issues/2110)

## Close the upstream GPUI migration

Issue 1878 is complete and closed.
The workspace pins the upstream `gpui`, `gpui_platform`, and `gpui_platform_apple` packages at 0.3.0.
`Cargo.toml` and `Cargo.lock` contain no `gpui-pre` package.
Commits `e4e4939b1`, `02ec20fa8`, and `01bf1ffa0` record the migration and the acceptance results.
The Hello and observation suites pass on macOS, Windows, Linux X11, and Linux Wayland.
Issues #1936 and #1945 are closed.
Issue 1968 was the last local build blocker.

## Store local builds in each worktree

The central Cargo target is gone. The Outside volume is no longer available.
Each worktree builds into its own `target` directory.
`CARGO_HOME` is `/Volumes/MacMaster/cargo-home`.
`foundation_ci` no longer rejects a target directory that differs from the old shared path.

## Extract the Hello test capabilities

The Hello acceptance drivers now call shared capability libraries.
`foundation_gpui::inspection::WindowInspector` owns desktop launch, window selection, named text, bounds, capture, pixel samples, and input.
`foundation_browser::web` owns browser launch, page readiness, named observation, and capture.
`foundation_ui_native::tasks::device::android` owns Android fixture staging, the Gradle build, the package session, accessibility observation, and screenshots.
`foundation_ui_native::tasks::device::ios` owns simulator staging and attachment export.
The `EweIOSObservations` Swift library owns XCTest observation. `foundation_mobile::inspection` reads the exported text attachment.
`foundation_ui_native::test_infrastructure::RemoteFixture` owns remote application setup, publication, traffic checks, and shutdown.
`foundation_ui_native::tasks::fixture::prepare_target` caches prepared mobile artifacts.
The Hello test files keep the fixture application, identifiers, expected text, timeouts, and scenario steps.
The desktop observer now uses the canonical Swift sources from `ewe_mobile_ios`.

Verification:
- `cargo check -p foundation_gpui --features inspection`: pass.
- Desktop Hello cases: pending.
- Web Hello cases: pending.
- iOS Hello cases: pending.
- Android Hello cases: pending.
- Scenario parity: pending.

Remaining:
- The desktop press and type steps need the observer change from the concurrent inspection branch.
- The Linux inspection capability cases run only on a Linux display session.

## Rename the Apple Rust package

The `ewe_mobile_ios` package bundles the shared Swift types and macOS window observer for the Rust test hosts.
Locked Cargo metadata confirms its package name and both direct consumers.
The package file list contains the Rust entry point and all three Swift source files.
The macOS desktop observer smoke test passes. It builds the bundled observer and reaps the child after an observation failure.

## Inject the context clock into the Linux inspection

The Linux window inspection poll now uses the injected clock and timer.
`foundation_gpui` declares `foundation_context` for the Linux inspection feature.
`foundation_ui_native` builds `Ctx::host()` at the desktop test host entry and calls `assert_minimum`.
The time-source allowlist no longer names `backends/foundation_gpui/src/inspection/linux.rs`.
`foundation-ci check-time-sources --check` reports 17 direct reads in 10 files, 0 violations, and no stale entry.
The Linux observer test passes on X11 and Wayland on Dark Tower.
The desktop Hello suite passes seven cases on X11 and seven on Wayland.
The macOS build compiled the two changed crates. The observer test did not run because the shared macOS volume stalled and the environment terminated the build.

## Share the simulator form observer

`EweIOSObservations.ApplicationForm` observes the named field, button, and optional result.
Named editors keep their SwiftUI identity when a swap changes the field properties.
The Greeting driver exports each result bundle into its own capture directory.

Both Hello cases pass on the iPhone 17e simulator with iOS 27.0 and Xcode 27.2.
All four Greeting cases pass on the same device with capture export enabled.
The Greeting capture directory contains four manifests and four screenshots.
The Swift observation package and both fixture test files pass simulator type checking.
The mobile fixture build uses the shared Cargo registry with a temporary UniFFI compiler wrapper.
The wrapper resolves the registry path for the generator and works around issue 2101.

[Registry path issue](https://github.com/ewe-studios/ewe_platform/issues/2101) · [Swift form review](https://github.com/ewe-studios/ewe_platform/pull/2086#discussion_r4897864162)

## Verify the Android greeting form

The Android fixture uses its packaged Kotlin binding library in both launch modes.
The Compose renderer keeps a named editor mounted across a field update.
Both Hello cases pass on the Android 16 emulator without a host window.
The local Hello case passes on retry after the Android System UI dialog closes.
All four Greeting cases pass on the same emulator.
The run retains captures of the open form, empty submission, entered value, and greeting.

[Library issue](https://github.com/ewe-studios/ewe_platform/issues/2111) · [Editor issue](https://github.com/ewe-studios/ewe_platform/issues/2113)

## Verify the hosted macOS desktop cases

The earlier audit Plan job stopped at the platform iOS example lockfile.
The lockfile now records the local JavaScript runtime dependency that `foundation_platform` uses.
On 12 December 2026, the hosted Plan checks all nested lockfiles with Cargo updates disabled.
It passes at revision `8c08535bbe51eea08cfb8ae233b8a84f41db4800`.

The macOS 26 job for the same revision runs `foundation_ui_native`.
It passes two Hello cases, four Greeting cases, and two window inspection cases.
The Greeting cases cover form opening, empty submission, correction after empty submission, and submission of an entered value.
The job log records each case and its result.

[Hosted macOS job](https://github.com/ewe-studios/ewe_platform/actions/runs/48987780492/job/150677182079) · [Earlier Plan failure](https://github.com/ewe-studios/ewe_platform/actions/runs/48982872775/job/150661817340) · [Lockfile issue](https://github.com/ewe-studios/ewe_platform/issues/2115)

## Supply the hosted Linux desktop tools

The final pull request 2086 audit reproduces the desktop runner failure at revision `b05625f84`.
Both Hello cases pass in each session. Greeting passes one case on X11 and two cases on Wayland.
Window inspection passes five cases in each session.

The Ubuntu 24.04 desktop job now installs `xdotool` for X11 input and `wtype` for Wayland text input.
It also installs the three packages that the system Python observer needs for access to window data and images.
The existing package filter and both display sessions stay in use.
Hosted verification of the corrected job remains pending.

[Final pull request 2086 Linux job](https://github.com/ewe-studios/ewe_platform/actions/runs/48988161031/job/150705340257) · [Runner issue](https://github.com/ewe-studios/ewe_platform/issues/2124)

## Separate the Swift theme test resources

The native release preview reports `invalid-theme.json` as an extra file in the generated fixtures.
The two hand-written theme files now use the `ThemeFixtures` test resource directory.
The binding task still compares the complete generated `Fixtures` directory.

The local binding sync check reports the original difference and passes after the files move.
The local check uses the temporary UniFFI worktree path correction for issue 2101.
Both focused Swift theme tests pass with Xcode.
The tests verify bundle lookup, missing resources, invalid data, and platform class overrides.

[Native binding sync failure](https://github.com/ewe-studios/ewe_platform/actions/runs/48989854632/job/150681654377) · [Fixture ownership issue](https://github.com/ewe-studios/ewe_platform/issues/2126)

## Verify the GPUI Kit control inventory

The owner confirms the local source findings on 13 December 2026.
The pinned Kit source has 81 Base file modules and 86 Component file modules.
The checks cover 45 Base showcase modules and 83 Component Story registrations.
The notes identify reusable behavior, the styled parts, and the limits of the host evidence.
The study leaves the Ewe dependency choice open. No Kit build or host test runs in this study.

[Study index](research/gpui-kit.md) · [Base inventory](research/gpui-kit-base.md) · [Component inventory](research/gpui-kit-components.md)

## Platform inspection plan

The [runtime catalog](../foundation_ui_platforms/runtime-catalog.md) assigns inspection to four platform modules in `foundation_ui`.
Hello and Greeting retain their application checks. The implementation and live host checks remain open.

## Shared platform checkout

The shared checkout contains the Greeting plan and isolated input draft. The draft still needs review.

See the [resume record](../resumables/gpui-ui.progress.md) for the checkout and local evidence paths.

## Foundation reuse review

The [Gallery plan](stories/03-browse-image-gallery/plans/01-show-and-browse-the-gallery.md#required-browser-implementation) records the remaining browser migration.
The earlier results cover the existing browser implementation. Shared runtime and inspection verification remain open.
See the [required review](checks/05-placement/check.md#foundation-reuse-review).

## Gallery through the shared Rust browser host

The Gallery fixture starts the shared Rust test server and a new Chromium profile for each scenario.
The local host mounts the named view in WebAssembly (Wasm). The remote host reads its initial frame from the Rust route.
Both modes apply device-local changes through named actions. The Rust service keeps private file references on the device.
The browser fixture reads image readiness, thumbnail order and motion through the shared browser tools.

The macOS browser run passes all 48 shared scenarios in both modes. The run has 96 passing tests.
The Gallery unit suite passes all 10 tests.
The WebAssembly module builds in the checkout's separate framework output directory.
The existing live demo keeps its original artifacts.
The Rust startup checks cover both runtime bundles, SQLite rollback, private import, missing resources, and slide captures.
The combined Chromium target passes all 108 checks. It includes the 96 scenario runs and 12 startup checks.
The new browser captures are in `.gallery-acceptance.local/framework/browser/`.

The Rust launcher needs document isolation headers for the SQLite worker. [Issue #2185](https://github.com/ewe-studios/ewe_platform/issues/2185).
Desktop and mobile Gallery host registrations remain open.
See the [Gallery plan](stories/03-browse-image-gallery/plans/01-show-and-browse-the-gallery.md#required-browser-implementation).

The browser checks cover the open, scheduled, and requested refresh triggers.
They hold a new image response and verify that the Server group changes together.
They also verify automatic retry, failure message lifetime, and changed or deleted private files.
The parity gate cannot represent both browser registrations for each scenario title. [Issue #2188](https://github.com/ewe-studios/ewe_platform/issues/2188).

The focused macOS desktop renderer test resolves a host-approved image key and rejects an unknown key.
The native frame carries the image key without its file path. [Issue #2181](https://github.com/ewe-studios/ewe_platform/issues/2181).
The desktop renderer still has eight existing strict lint findings. [Issue #2192](https://github.com/ewe-studios/ewe_platform/issues/2192).
The iOS host needs a private image lookup. The Android Gallery needs to supply the existing image loader. [Issue #2189](https://github.com/ewe-studios/ewe_platform/issues/2189).

## Gallery standalone host and visible browser check

The local change adds a `gallery` command that serves the local document and the Server frame through Foundation routes.
Its preparation script verifies the pinned SQLite archive before it extracts the browser files.
The local change removes the Node.js launcher and the duplicate view. These changes await review and delivery.
The first Rust launch reaches Chrome in both modes. Both startup checks report that SQLite cannot open its browser database.
The nested worker response lacks the embedder policy in that run. The updated Foundation file route sends the policy.
A browser rerun of this change remains open.

Chrome 158 on macOS 27.2.1 passes 48 local scenarios, two Server scenarios, and ten technical checks.
The owner reports cursor interference during the visible run. The test stops during the third Server scenario.
Core Graphics records 61 on-screen windows from the test profiles before shutdown.
The Rust tests leave ten captures in `.gallery-acceptance.local/standalone-2185/browser/fixture-visible/`.
The corresponding test and window logs are in `.gallery-acceptance.local/standalone-2185/logs/`.

The preparation check and all ten Gallery unit tests pass.
The standalone command returns both document forms, the Server frame, and the empty snapshot.
Both SQLite worker responses carry the isolation policy. A second request for the same empty snapshot returns `304 Not Modified`.
The Rust relay check passes. It verifies an unchanged snapshot, the exact image bytes, and the response for a missing image.
Both production startup cases and 46 Server scenarios remain open.
Verify that test input leaves the owner’s pointer and active window unchanged before resuming visible runs.

## Browser database decision

The owner approves local Turso browser storage and a shared JavaScript binding. See the [approved plan](stories/03-browse-image-gallery/plans/01-show-and-browse-the-gallery.md#approved-browser-storage-change).
The existing browser database and prepared files stay available for the migration check.
The local change removes Gallery’s bootstrap script, browser effect script, and SQLite worker.
Gallery now declares a mount with Rust. The shared runtime reads the mount to start the WebAssembly application.
Gallery uses Rust browser operations for file selection, image transfers, private image storage, and rendering resources.
The shared Turso adapter keeps the SQL tables and the database name in the same browser origin.
The Rust browser tests use shared controls for the clock, a held file read, and private files.
The macOS command serves the verified Turso bundle and the two Gallery documents with both isolation headers.
The Server frame streams without document isolation headers.
The Gallery WebAssembly build, the package-only lint, ten unit tests, and the Server relay check pass.
All 22 Foundation document and route integration tests pass.
The dependency-wide WebAssembly lint stops in `foundation_wasm`. [Issue #2203](https://github.com/ewe-studios/ewe_platform/issues/2203).
The shared Turso check opens an earlier Gallery database in a fresh Chromium profile on Linux and macOS.
The macOS Gallery acceptance now runs in headless Chrome with fresh profiles. The earlier Kiri Gallery run stops before it opens a browser.

## Standalone Gallery on macOS

The standalone Rust command serves both modes on `127.0.0.1:54682` with a verified Turso package.
Separate fresh profiles open File and import from both picker controls in each mode.
The picker tests supply private file and directory handles to the browser API.
The manual picker logs and captures stay in `.gallery-acceptance.local/turso-gallery/mac-headless/manual-picker-png2/`.
Two tabs on the same site expose a Turso access conflict. The second tab reports a startup error and erroneously reports readiness.
Seventeen startup checks pass with headless Chrome on macOS. They include both modes after an unavailable database stops startup.
Both modes restore the selected private image and theme after reopening. The test now clicks within the configured desktop view.
The shared adapter coordinates database access across tabs. Both launch orders pass in headless Chrome on macOS.
Each tab imports an image. The first tab shows both images after it reopens while the second tab remains open.
The updated artifacts run on the same loopback address. The owner can reload existing tabs to release the earlier browser worker.
The first combined run passes 114 of 115 checks. One Server-first tab case times out during startup without an error message.
The next build displays a loading message, startup error details and a Retry link in both modes. [Issue #2205](https://github.com/ewe-studios/ewe_platform/issues/2205).

The running macOS hosts serve a button that covers the image and source badge in each thumbnail.
The Gallery browser checks exercise the center, four inset corners, four inset edge midpoints and the badge.
A different image is selected before each position check when another image is available.
The focused twelve-case run passes. Both manual addresses also pass direct pixel checks in Local and Server modes. [Issue #2211](https://github.com/ewe-studios/ewe_platform/issues/2211).

The next browser build assigns Local image positions during the same database write that adds the images.
The data store check passes interleaved writes through two stores. It verifies the added counts and steps through all saved positions. [Issue #2208](https://github.com/ewe-studios/ewe_platform/issues/2208).

The final-order WebAssembly module runs on both macOS loopback addresses. Four focused browser checks pass at each address after the update.
All 118 browser checks pass with headless Chrome on macOS. The shared scenarios perform 50 ten-position thumbnail checks.
All eleven Gallery unit checks and 22 Foundation document and route checks pass. Strict package lint passes for native Rust and WebAssembly.
The interrupted response test preserves an error when the Server closes a transfer after sending part of the body. [Issue #2209](https://github.com/ewe-studios/ewe_platform/issues/2209).

The Gallery relay test uses the Foundation server stub to send 13 of 32 declared bytes.
The real Gallery command forwards those 13 bytes. The client reports the missing chunk size before the transfer can succeed.
The shared stub checks cover invalid prefixes, bodyless responses, a complete response, and a held response. [Issue #2217](https://github.com/ewe-studios/ewe_platform/issues/2217).
The four server stub tests and 22 Gallery startup and relay checks pass on macOS.
The follow-up uses equality checks for two empty-value assertions. Strict native integration lint and all six affected tests pass. [Issue #2219](https://github.com/ewe-studios/ewe_platform/issues/2219).

## Gallery storage proposal, 13 December 2026

The [storage plan](stories/03-browse-image-gallery/plans/01-show-and-browse-the-gallery-rusqlite.md) covers memory, native files and private browser storage.
The owner approves implementation. The owner permits a fresh development database. Run the storage and performance checks before updating the local demos. The rapid selection proposal stays separate.

## Gallery database checks, 14 December 2026

The shared store passes six native cases on macOS and Linux. Two headless Chrome checks pass.
The Gallery build puts SQLite in one worker. The client and worker contain no Turso package.
The first two full browser runs each pass 117 of 121 cases. The failing cases differ between runs.
The team checks large imports, missing server cache entries and thumbnail scroll position with controlled tests.

The combined build passes all 125 headless Chrome checks on macOS in 418.36 seconds.
The [notification check](checks/gallery-thumbnail-notification/check.md) verifies that the selected thumbnail stays in place.
Each mode uses three warm reloads, 20 thumbnail center clicks, 20 Previous clicks and 40 alternating thumbnail clicks.
Timing starts before dispatch and ends at the first matching decoded image.

| Measurement | Local | Remote |
| --- | ---: | ---: |
| Warm reload with saved images, in milliseconds | 152–182 | 153–285 |
| Thumbnail clicks at ten points, 95th percentile in milliseconds | 71.79 | 73.16 |
| Previous clicks, 95th percentile in milliseconds | 66.07 | 65.21 |
| Processor use during input, as a share of one core | 31.45% | 32.57% |
| Peak sum of browser resident memory in bytes | 1,319,747,584 | 1,210,646,528 |

The memory sum counts shared pages once for each process that maps them.
The click test waits for each image. It does not verify rapid clicks during pending actions.

## Shared Gallery browser preparation, 14 December 2026

The Gallery uses the [shared browser build](stories/03-browse-image-gallery/plans/01-show-and-browse-the-gallery-build.md).
The prepared application and worker WebAssembly (Wasm) binaries contain 1,826,732 and 1,891,850 bytes.
Only the worker contains the SQLite engine.
The native host serves both documents and all four assets. Each asset's checksum matches the preparation record.
Both documents and the worker use the required cross-origin isolation headers.

The default Gallery tests pass 11 cases when the browser preparation record does not exist.
The focused two-tab check passes both modes. The larger startup run passes 24 of 26 cases.
Both failures wait for the browser readiness marker in the two-tab case. The test owner checks them separately.
The performance run passes both modes and browser restarts with saved images.

| Headless thumbnail switch | Median (milliseconds) | 95th percentile (milliseconds) |
| --- | ---: | ---: |
| Local, 40 samples | 74.10 | 141.52 |
| Remote, 40 samples | 72.95 | 97.53 |

The evidence is in `.gallery-acceptance.local/shared-gallery-build/`.

The build script rejects copied receipts with a stale worker input or a changed worker binary.
It stages resources from the original receipt. These checks use a separate output directory.
A follow-up diagnostic run passes all 26 startup cases.
See `.gallery-acceptance.local/crate-move/fresh-gallery/diagnostics/startup.log`.
Keep the intermittent two-tab failure open while the test owner collects additional runs.

Strict Clippy passes for Gallery with the browser test feature.
A second preparation leaves the valid receipt unchanged.

## Gallery arrow navigation, 14 December 2026

The [arrow plan](stories/03-browse-image-gallery/plans/01-show-and-browse-the-gallery-arrows.md) covers [issue 2227](https://github.com/ewe-studios/ewe_platform/issues/2227).
The four new Rust scenarios use headless Chrome 158.0.8127.108 on macOS.
They cover Local and Remote at 420 by 760 pixels and at 1440 by 960 pixels.
The tests use one executable with the prior and prepared WebAssembly (Wasm) browser files.

| Window | Prior clipped width in both modes | Result with the fix |
| --- | ---: | --- |
| Narrow | 58 pixels on the sixth image | The whole thumbnail fits |
| Wide | 25 pixels on the ninth image | The whole thumbnail fits |

The prior files fail four of four cases. The fix passes all four.
Each case starts with 13 visible items from 18 images.
Repeated Next and Previous clicks cross the item window and return to the first image.
The test compares the decoded main image source with the selected thumbnail after each click.
It checks focus and page position. It checks minimum row movement when the item window stays the same.
Changing the theme keeps the row position.
Both distant-thumbnail checks and both notification expiry checks pass.
The combined full suite follows the rapid selection fix.

Use the shared browser preparation command, then run the locked `gallery_spec` test with the `arrows_reveal_the_selected_thumbnail` filter.
Use `PRIMAL_TEST_HEADFUL=0` and the macOS Chrome executable with a fresh test profile.
The logs are in `.gallery-acceptance.local/gallery-arrow/mac-window-{baseline,fixed}.log`.
The `mac-window-metadata.txt` file records the exact assets and browser version.
Linux package lint passes. Linux browser verification is blocked by [issue 2271](https://github.com/ewe-studios/ewe_platform/issues/2271).

## Rapid thumbnail selection on 14 December 2026

The [rapid selection check](checks/gallery-rapid-selection/check.md) covers [issue 2212](https://github.com/ewe-studios/ewe_platform/issues/2212).
The old Local browser run missed the final image. The old Remote run passed.
A separate Rust test holds the first reply. It reproduced Busy with the old browser runtime.
The new runtime starts the first action immediately and keeps the latest pending thumbnail value for the receiving view.
Ordinary actions keep their Busy protection.
All eight held cases pass in headless Chrome on macOS.

The initial full run passed 128 of 131 checks. The three failures all passed on the same binary in a separate run.
[Issue 2282](https://github.com/ewe-studios/ewe_platform/issues/2282) tracks the failures under high load.
Two performance runs then exposed a separate problem when the view changed between mouse press and release.
Eight additional checks split the press and release across a server reply.
All sixteen cases pass with the corrected runtime.
The Gallery passes twelve unit tests. The embedded runtime passes four checks and the shared media route passes two.
Both Clippy targets pass with warnings as errors.

The final performance run passed 80 rapid and 80 alternating selections.
The 95th percentile from the final click to the visible picture was 73.42 milliseconds in Local mode.
The same measurement was 73.34 milliseconds in Remote mode.
The check records the complete burst, processor use, resident memory and separate empty and populated reloads.

The final serial macOS run passed all 131 Gallery checks in 558.24 seconds. No case was skipped.
The earlier three failures passed again. Both rapid and all four arrow checks passed.
A private profile retained the imported Red image across the old and new server builds.
The manual Gallery on port 54682 now serves the verified build with the same origin and no data reset.
Both modes return the isolation headers. The assets and runtime match the tested files.

## Gallery test identities on 21 December 2026

The [Gallery plan](stories/03-browse-image-gallery/plans/01-show-and-browse-the-gallery.md#gallery-test-identities) uses a fresh alias cache for each scenario.
The workspace resolves one registry release of `ewe_specs` and `ewe_specs_macros` at 0.5.0.
The Gallery uses the platform random source without the optional `get_random_rng` feature.
Locked workspace metadata and Rust formatting pass on macOS.
Two isolated checks use the Gallery steps, protocol and domain types with a test host.
Repeated requests for each role return the same identity.
Sixteen concurrent scenarios produce 80 distinct identities across five roles.
These checks exclude the browser and rendering hosts.
