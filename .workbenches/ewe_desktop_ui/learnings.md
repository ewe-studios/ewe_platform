# Learnings

## Index

| ID | Topic | Unit | Date |
| --- | --- | --- | --- |
| 61 | Recover when an image cannot supply a resource | Story 03 | 2026-12-13 |
| 59 | Separate the snapshot sequence from the display revision | Story 03 | 2026-12-13 |
| 58 | Gallery browser checks need a prepared host and a tagged snapshot | Story 03 | 2026-12-13 |
| 57 | Keep Gallery selection separate from source order | Story 03 | 2026-12-13 |
| 53 | Live mounts can be inside view placement operations | Native integration | 2026-12-12 |
| 50 | Wait for visible text to paint in Sway captures | Story 01 | 2026-12-12 |
| 48 | Cargo supplies the selected GPUI source to the Apple build | GPUI migration | 2026-12-12 |
| 47 | Use one Xcode configuration for the test and its captures | Story 02 | 2026-12-12 |
| 46 | Reuse desktop form controls and observations | Story 02 | 2026-12-12 |
| 45 | Give each greeting fixture its own name | Story 02 | 2026-12-12 |
| 44 | Register desktop checks without mobile report files | Stories 01 and 02 | 2026-12-12 |
| 43 | Cargo selects the greeting hosts by feature | Story 02 | 2026-12-12 |
| 01 | Scenario parity accepted Python in a Rust workbench | Specification checks | 2026-12-08 |
| 02 | Fixed acceptance paths became stale | Specification checks | 2026-12-08 |
| 03 | Story structure and executable evidence need separate checks | Story review | 2026-12-08 |
| 04 | Desktop example evidence has limits | GPUI research | 2026-12-08 |
| 05 | Acceptance driver research precedes implementation | Task 02 | 2026-12-08 |
| 06 | An idle event stream blocked the desktop window | Story 01 | 2026-12-09 |
| 07 | Test routes must share the application's route table | Story 01 | 2026-12-09 |
| 08 | A capture must use the observed macOS window | Story 01 | 2026-12-09 |
| 09 | Prepared responses need a separate route namespace | Story 01 | 2026-12-09 |
| 10 | Browser view requests need explicit media types | Story 01 | 2026-12-09 |
| 11 | Android dedicated streams need capability headers | Story 01 | 2026-12-09 |
| 12 | Swift dedicated streams need capability headers | Story 01 | 2026-12-09 |
| 13 | Full-size Swift views must use their parent size | Story 01 | 2026-12-09 |
| 14 | A test service can use a public fixture | Story 01 | 2026-12-10 |
| 17 | Embedded Hello mounts no remote stream | Story 01 | 2026-12-10 |
| 18 | Windows acceptance needs stage-specific diagnostics | Story 01 | 2026-12-10 |
| 19 | Cancelled tests can leave Xcode on the simulator | Story 01 | 2026-12-10 |
| 20 | A visible greeting needs its native accessibility value | Story 01 | 2026-12-10 |
| 21 | A sparse color sample can reject a painted window | Story 01 | 2026-12-10 |
| 33 | Generated view names affect existing action references | Story 01 | 2026-12-11 |
| 34 | CUDA combinations need the CUDA image | Linux package check | 2026-12-11 |
| 35 | Swift build scripts need a running Valtron pool | Story 01 | 2026-12-11 |
| 37 | Named forms span the shared hosts | Story 02 | 2026-12-12 |
| 38 | The web greeting exposed serializer and edit races | Story 02 | 2026-12-12 |
| 39 | The Linux desktop needs explicit frame, layout, and value support | Story 02 | 2026-12-12 |
| 41 | Recheck accessibility before a macOS window capture | Story 02 | 2026-12-12 |
| 42 | Select desktop window inspection cases | Story 02 | 2026-12-12 |

- [62. Count exported types and view parts separately](#62-count-exported-types-and-view-parts-separately)

## 43. Cargo selects the greeting hosts by feature

Two Cargo targets that share one Rust source give a duplicate target warning.
One target can select all available hosts or the desktop alone.
The desktop feature takes priority when both features are active.
The feature document maps each host module to its four test names.

## 01. Scenario parity accepted Python in a Rust workbench

The old parity check matched words in scenario and test names.
When it found no Rust test declarations, it accepted Python function names from the same document.
The check did not read the workbench stack or run the tests.
The embedded Python draft could pass without producing evidence that the desktop behavior worked.

The revised parity check requires Rust test results for the mapped scenarios.
A separate syntax review reads the declared stack and the actual code in documents and source.
This review also finds Python code with a Rust fence label or a Rust file extension.
The syntax gate detects changes to the scope or reviewed files by comparing content digests.


## 02. Fixed acceptance paths became stale

The previous checks named specific Rust files. Removing the checklist draft left those names without their files.
Feature metadata now identifies the Rust source, Cargo package, and integration test target.
Scenario parity checks the registration and runs the target.
A story without feature documents has no scenario parity result.

## 03. Story structure and executable evidence need separate checks

The story records describe the person's situation and the events in each example.
The feature records describe the same observable results with Gherkin scenarios.
The documentation check verifies links and code fences. A text review verifies where the examples and scenarios appear.

Scenario parity stops at missing acceptance registration for all three features.
The records still need Rust test mappings and results. The demonstrations still need observations from the rendering targets.

## 04. Desktop example evidence has limits

The standalone GPUI counter provides native window and input evidence on macOS.
The cookbook source shows how a root retains screens, how a view owns input, and how a parent receives a selection.
The cookbook launch provides no measured zoom result. These records provide no acceptance results for the Foundation stories.

The owner discussed the evidence and specified stable receiver names and explicit command targets.
The original discussion did not approve the recovered notes. The owner approved the five notes and three stories in a later message.
The approval check matches the owner message in the session archive.

## 05. Acceptance driver research precedes implementation

The team pauses its first acceptance driver draft for research.
The [research task](tasks/02-research-rendering-and-input/task.md) tracks the source trace, existing tests, and raw host observations.
Story 01 uses real rendering hosts for its acceptance tests.

## 06. An idle event stream blocked the desktop window

The desktop read the initial view successfully. It then waited for the next server event in the window thread.
A process sample showed that the asynchronous stream adapter used a blocking queue read.
The test stopped its own child process after the accessibility probe timed out.

The parking adapter now yields until a producer supplies data. It still reports connection progress and errors.
The desktop entry point keeps the Valtron runtime alive for the duration of the window.
The fixture and the ordinary server both push a new greeting into the same window.

## 07. Test routes must share the application's route table

The test server compared the raw request path to its route names.
A stream request includes a query string. The comparison returned a not-found response for that request.

The fixture now registers routes in the running application's route table.
The dispatcher separates the query string from the path and releases its read lock before it calls the handler.
A test registers a new route while another response remains open.


## 08. A capture must use the observed macOS window

The first onscreen window from a process can differ from the window that exposes the named Accessibility element.
The observer matches the Accessibility window to the same process, title when available, and window bounds.
It rejects an ambiguous match and uses the selected window number for the capture.
The desktop test observes the splash, initial content, and pushed change in the selected window.
A two-window test captures each selected window at its own width.


## 09. Prepared responses need a separate route namespace

A prepared response uses the same live route table as the private preparation handler.
The test fixture accepts prepared targets only below `/app/`.
The browser fixture reads its assets from that namespace.
The ordinary server keeps the root asset paths.

The response stores repeated header values separately.
The Hypertext Transfer Protocol (HTTP) writer emits one Set-Cookie field per value.
The reader keeps each cookie intact when an expiry date contains a comma.

The native HTTP test client rejects custom methods before it sends a request.
A server routing test must use a client that can send the selected method.

## 10. Browser view requests need explicit media types

Browser navigation requests the HTML document. A frame loader requests frame bytes from the same address.
Without an explicit media type, the frame loader can receive HTML.
A chunked frame stream uses its own media type.

The browser tests verify request headers and preserve caller-provided values.
Run `node --test backends/foundation_wasm_ui/integration/test/*.test.js` to check the JavaScript runtime.
Run `ewe_ui task run wasm-bundle:runtime --check` to verify both generated browser bundles.

## 11. Android dedicated streams need capability headers

The Android channel factory used a capability header only on shared HTTP stream requests.
The service also needs platform capabilities when it returns frames to a dedicated stream.
The same factory now sends the header on both HTTP paths.

Run `gradle --offline -p mobile/android :ui:compileDebugKotlin` to check the Android user interface module.

## 12. Swift dedicated streams need capability headers

Swift now sets the media type and capability header on shared and dedicated HTTP stream requests.
The factory keeps a capability header supplied by the caller.
Run `swift test --filter ConnectionManagerTests` to build the package and check connection handling.

## 13. Full-size Swift views must use their parent size

The upper Hello greeting was partly covered in both the on-device view and the service view.
Accessibility exposed both labels even when some pixels were covered.
The nested full-height view took the screen container height. Its parent assigned a smaller height.

The Swift renderer now lets a full-size child fill the space its parent supplies.
The container test checks the painted pixels inside two finite parent regions.
The iPhone 17e simulator shows both full cards before and after a service update.
The local observation records both element bounds in one window.
[Renderer issue](https://github.com/ewe-studios/ewe_platform/issues/1748)

## 14. Select how to write the application view

The app can derive typed input and state from a request.
`MediaHtmlRoute` accepts a request-aware renderer and receives its view.
A browser shell wraps the Hypertext Markup Language (HTML) output.
The native frame uses the same original view.

A prepared reply can hide a mismatch between what the host requests and what the route sends.
The Hello fixture now passes the actual request to the media route.
It records the response used by the writer. The host still verifies the visible greeting.
The Android run recorded two initial requests before one subscription. The cause remains open.

## 15. Match generated mobile launchers to their runtime

The generated counter registers one index action and a separate Increment action.
The generated remote launcher defaults to the negotiated root route.
An action-backed service can select its route and action names as launch options.
The generated Rust counter uses the public index and interaction APIs of the candidate runtime.
The generated read-only launchers require candidate mobile packages.
[Mobile SDK release issue](https://github.com/ewe-studios/ewe_platform/issues/1731)

## 16. Distinguish response selection from client observation

The private test server records the selected route and response before delivery.
A gated request stays pending until the test releases it.
The server keeps published updates in a separate history.
The client observation proves that the open view changes after a stream update.
Shutdown releases pending requests and closes streams before clearing the recorded state.


## 14. A test service can use a public fixture

The test host installs its effects before it starts the stub.
The same public stub runs the Hello route and records the selected replies for the tests.
A pending request stays in the history until its route selects a response.
The next stub starts with empty history after shutdown.
The integration tests call the exported crate through the same API as another Rust crate.

## 17. Embedded Hello must not mount a remote stream

The Android launcher opens the shared Hello view inside a local screen.
The shared view always mounted `/live`, so the local channel factory returned `ChannelFailed`.
The view now receives an explicit entry mode. Embedded views omit the subscription.
Server-backed views retain the live greeting subscription and its assertions.
The regression checks both the embedded frame and Android visible text.
The hosted Windows desktop run separately failed to find an observable window or greeting.
Its observer reports only a generic timeout when UI Automation finds no matching element.
The next Windows change must expose whether a window, named element, value, or capture failed.

## 18. Windows acceptance needs stage-specific diagnostics

The first hosted Windows run built both desktop acceptance cases.
The local case timed out with a generic window-discovery message.
The remote case completed fixture preparation, then the observation task stalled.
The observer now records the process session, visible window handles and titles, and named UI Automation elements.
It also reports missing label values, missing bounds, and capture errors.
The current evidence does not prove which stage needs a functional change.
Issue #1819 tracks the next hosted diagnosis and repair.

## 19. Cancelled tests can leave Xcode on the simulator

An interrupted acceptance wrapper leaves an Xcode process on its simulator.
The next Xcode process can install the same test application while the first is active.
During the overlap, the simulator kills one test runner before its test connection.
An isolated retry reuses the signed test application and runner without a Swift rebuild.
It forwards the saved loopback ports to the active fixture.
The retry sees both greetings and checks that the update needs no extra request.
The corrected embedded run reuses the Swift build directory after it compares the Swift sources.
It links the new simulator bridge. XCTest and the Rust acceptance test both pass.
[Simulator reservation issue](https://github.com/ewe-studios/ewe_platform/issues/1814)

## 20. A visible greeting needs its native accessibility value

The X11 and Wayland runs find both greeting identifiers, but their accessibility names contain no greeting text.
The Linux adapter reads the value of a label for its name.
The desktop renderer now sets that value from the text it draws.
The Windows adapter also uses the label value.
Both Linux sessions capture the remote startup artwork before the greeting check fails.
[Desktop label issue](https://github.com/ewe-studios/ewe_platform/issues/1817)

The corrected hosted job passes both cases on X11 and both cases on Wayland.
The capture comparison shows the greeting update below the unchanged upper card.
[Corrected Linux job](https://github.com/ewe-studios/ewe_platform/actions/runs/48469470422/job/148892144250)

## 21. A sparse color sample can reject a painted window

The second Windows observer finds the two visible greeting labels.
The capture check samples fifteen fixed pixels and requires four colors.
The same sample finds only one or two colors in twelve valid hosted captures.
These include macOS, X11, and Wayland startup and greeting images.
The color test can reject an image even when the application paints it.
The replacement grid finds two or more colors in all twelve valid images.
It finds one color in a flat test image.
The hosted Windows check then passes both cases and saves all four images.
[Passing Windows job](https://github.com/ewe-studios/ewe_platform/actions/runs/48476010394/job/148918928870)
[Windows capture issue](https://github.com/ewe-studios/ewe_platform/issues/1819)

## 22. A browser update can arrive before the test waits

The server can update the greeting between publication and the next browser command.
The observation library compares the current text before it waits for a change.
It disconnects its observer after a change or a timeout.
The browser holds element identities with weak references, which allow it to release removed elements.
The driver compares identities without adding attributes or changing page content.
The statistics module remains an explicit package import.
The development bundle adds the test helpers to the application runtime.
The production bundle uses the application runtime by itself.

The shared Cargo target reports an unknown desktop action configuration in two browser builds.
The source helper emits a check for this role. Compare its output with a fresh build.
[Shared build diagnostic](https://github.com/ewe-studios/ewe_platform/issues/1831)

The shared test name contains the names of multiple hosts.
Select the full test names to run only the Chromium cases.

## 23. Reuse Android device observation support

The Hello driver previously resolved and launched the package directly.
The generic screen helper now resolves the standard launcher and sends its main action and launcher category.
It also starts an explicit activity with string intent extras.
One accessibility report supplies named element text, bounds, and visible text.
The screen helper removes its device report after success and failure.
The screenshot helper validates PNG data and writes the capture to a host path.
The Kotlin theme loader reads an asset and delegates parsing to `fromManifest`.
Instrumentation tests confirm valid, missing, and invalid asset behavior.
The first launch test found missing launcher intent flags before device verification.
Issue #1850 records this defect. The same change fixes the flags and will close the issue.
The focused Rust tests, Android theme tests, and both Android Hello cases pass.

## 24. Boot the app before a frame mount connects

The classic runtime schedules custom element registration on a microtask.
A separate app script can install the frame runtime after a mount connects.
Without a frame binding, the mount sends a POST request and receives status 405.
Hello imports its selected bundle from the app boot module.
The module runs app boot before the registration microtask connects the mount.
[Classic runtime mount issue](https://github.com/ewe-studios/ewe_platform/issues/1851)

## 25. A package test can check the entire workspace

The core package test scans workspace manifests for unused error dependencies.
The failure names the native user interface crate.
Remove the unused declaration from its manifest and verify the workspace check directly.

## 26. Todo registers routes with the shared router

The application provides a shared router after the router change.
The Todo registration helper must accept this type.
The Android resource configuration checks the server code used by the native examples workflow.

## 27. Swift package resources keep copied folder names

Swift Package Manager copies the test fixture directory as a folder inside its resource bundle.
The first bundle test failed because the loader searched only the bundle root.
An optional resource subdirectory lets the same loader read root resources and nested test fixtures.
The selected XCTest window remains bound between observations, even when its identifier is empty.
Keep the simulator fixture until the Rust scenario assertions finish so later failures retain the XCTest result bundle.

## 28. Desktop suites use explicit Cargo targets

A name filter can let Cargo exit successfully when no test runs.
An explicit integration test target puts the suite registration in Cargo.
The desktop command uses the same target on each host.
The Linux launcher forwards its arguments without a shell rewrite.
The application fixtures own the screenshot names and assertions.

## 29. The browser driver owns its runtime assets

All three desktop jobs select the dedicated Cargo target.
The target omits the browser driver, but the shared fixture still calls that driver by module name.
The browser fixture now registers its runtime assets through the shared fixture contract.
Android starter fixtures must also accept the report removal after each accessibility observation.

## 30. Android package fixtures need scoped cleanup

`Screen` already handles device launch, accessibility reports, and screenshots.
The Hello driver still owned package installation, uninstallation, and reverse port forwarding.
`InstalledPackage` and `ReverseForward` now preserve those resources across Hello observations.
Their `close` methods use uncancelled cleanup commands. Scoped helpers clean up failed installation and work.
The Android fixture keeps APK builds, theme assets, and greeting assertions.
`EweTheme.fromAsset` already provides the reusable Kotlin theme loader, so the fixture needs no Kotlin move.

## 31. A macOS capture has two window identity checks

After the observer finds the requested elements, ScreenCaptureKit must list the window for that process.
A second Accessibility enumeration must match the selected Accessibility element and window identifier.
The previous error gave the same message for both failures.
Separate errors preserve the checks and help identify which inventory changed.
An observation timeout before capture gives neither result.

## 32. The Hello fixture owns failure cleanup

The Hello scenarios only need the host observation and the server greeting inputs.
The drivers keep endpoints, release timing, frame operations, and request checks private.
The asynchronous fixture harness waits for preparation before it runs the scenario.
It also waits for driver cleanup before it reports a preparation error or scenario panic.
The parity check uses the registered Cargo target source and reads scenario declarations from its direct local includes.
A forced browser capture failure confirms that the fixture waits for the browser worker and stops the service.
The first macOS remote run captures the splash and then times out. Its retry displays both greetings and the update in the original window.

## 33. Generated view names affect existing action references

The `view_defaults` attribute uses the implementing type name in snake case.
Existing action references can depend on a different name.
The Hello and mobile starter declarations use an explicit name to preserve those references.
The attribute rejects a name argument when the implementation also declares `NAME`.

## 34. CUDA combinations need the CUDA image

The feature powerset checks combinations of package features.
The generic Linux image lacks `nvcc`, the CUDA compiler.
Four feature names select CUDA directly or through another feature.
An exclusion for these four names retains the CPU combinations in the same job.
Cargo Hack lists 8,989 commands before the exclusion and 910 after it.
The hosted CUDA 12.9 image checks `testing,cuda,candle-cuda` and `testing,cuda_static`.
The job links the combined CUDA test binaries. Device execution needs a graphics processing unit (GPU).

The CPU job reaches multimedia tokenization and bitmap code after the exclusion.
The pinned llama.cpp headers require the input byte length and return a bitmap with an optional video decoder.
The bitmap wrapper releases both resources for video input because it accepts images and audio.
The CUDA job also builds provider tests. Their llama server helper borrows the test context.

The attention query passes a raw chunk pointer to llama.cpp.
Its caller must supply a valid chunk pointer or null.
The null case selects the default image behavior.

## 35. Swift build scripts need a running Valtron pool

Swift compilation uses the native process service from the task context.
A Cargo build script initializes the Valtron pool with its host context before it runs the task.
The build script watches the Swift sources. Cargo reruns the task when a watched source changes.
A build script can package prebuilt Rust libraries without starting a nested Cargo build.

Xcode adds a suffix to each named attachment in its result bundle.
The exact screenshot names find no files. The name prefix and file extension select each screenshot.
[Simulator screenshot issue](https://github.com/ewe-studios/ewe_platform/issues/1920)

## 36. Credential tests can use the memory provider without Turso

Cargo makes the Turso constructor available only with the Turso feature.
The storage wrapper already accepts a memory provider.
Apply the Turso gate to its three tests so the other credential checks run without default features.
The legacy file loader uses a lazy future to start the read only when its caller polls the future.

## 33. Capture the splash while the view body waits

The initial desktop request expects response headers within five seconds.
Holding the headers until a capture completes can exhaust that time.
The desktop error text mentions the live stream. The reproduced failure occurs before a subscription starts.
Sending the headers can satisfy the initial request while the first view frame waits for release.

## Upstream GPUI package source

The 0.3.0 package archives record commit `531fd5df2f7fb9c6f8406f885c5254dfa5755ba9` in their version control metadata.
The platform package supplies font support and the X11 and Wayland backends.
The macOS package forwards shader selection to `gpui_platform_apple`.
The Apple package selects the shader build path, so the macOS dependency can enable that feature directly.
The Windows backend enables Direct3D 11 by default.
The upstream renderer requires `wgpu` 31. The Foundation renderer uses `wgpu` 30.
The desktop tests use the existing named accessibility elements and window captures.
The macOS server capture keeps the greeting positions and text wrapping from the earlier capture.
The Linux observer suites verify window selection, named text, bounds, capture, and pixel samples in both display sessions.
[Upstream source](https://github.com/zed-industries/gpui/tree/531fd5df2f7fb9c6f8406f885c5254dfa5755ba9)

## Read the initial desktop response outside the foreground executor

The Windows network client uses a blocking body read when the socket has no readiness signal.
The desktop renderer polls that read on the foreground executor after it opens the window.
The observer cannot capture the waiting window until the read returns.
The fixture releases the body only after it captures the splash, so the read reaches its deadline first.
Run the initial frame read on the background executor. Mount the completed frame on the foreground executor.
Both Windows scenarios then pass with the existing deadlines and request order.
[Windows splash issue](https://github.com/ewe-studios/ewe_platform/issues/1936)

## Match native command arguments in task tests

The process command stores each argument as `OsString`.
The fixture used `String` for the argument that triggers a failure.
Rust cannot compare those types directly.
Use `OsString` for the trigger to preserve the native argument representation.
The Android build task creates a temporary child directory inside the path supplied by the context.
The test fixture must create that parent directory before it calls the task.
[Android build fixture issue](https://github.com/ewe-studios/ewe_platform/issues/1949)
[Task integration issue](https://github.com/ewe-studios/ewe_platform/issues/1945)

## Keep both desktop observation entry points

The inspection branch moves the earlier observer into the GPUI crate.
The Hello fixture uses its own process adapter, the Rust Linux observer, and the shared Apple sources.
The merge keeps those paths and the inspection process adapter.

## Resolve Swift package sources from the canonical tree

The Swift package declares its observation targets under `mobile/ios/Sources`.
The Hello fixture used a second source copy from the retired desktop path.
An empty directory in an older checkout can hide the copy failure.
A tracked source export reproduces the failure and verifies the corrected staging path.
[Clean fixture issue](https://github.com/ewe-studios/ewe_platform/issues/1958)

## Separate the target to avoid a build-script deadlock

`gpui_platform_apple` 0.3.0 runs `cargo metadata` in its build script when no sibling `gpui` checkout exists.
The parent Cargo process holds the package-cache lock for the whole build.
The nested metadata waits for the same lock. The build stops.
A separate target directory plus the shared Cargo cache and `CARGO_NET_OFFLINE=true` clears the deadlock.
The build script completes, and the two iOS Hello cases pass.
The shared target still deadlocks. The root cause stays in [issue #1968](https://github.com/ewe-studios/ewe_platform/issues/1968).
The older Apple file system (HFS+) volume can unmount during a build. A stuck `mount_hfs` cannot be killed. Remount or reboot, then verify the volume.

## Remove the nested Cargo command from the Apple platform build script

The earlier workaround (a separate target directory, the shared Cargo cache, and `CARGO_NET_OFFLINE=true`) only hid the deadlock.
The root cause stayed: the `gpui_platform_apple` 0.3.0 build script runs `cargo metadata` when no sibling `gpui` checkout exists.
The parent Cargo process holds the package-cache lock during the build.
The nested command waits for the same lock, so the build stops and other local Cargo commands wait.

Crates.io has no newer stable release.
`gpui` 0.3.0 is the latest stable version.
Version 0.3.0 is the only release of `gpui_platform` and `gpui_platform_apple`.
A version bump cannot remove the nested call.

The fix uses the `ewe-studios/gpui_platform_apple` repository at revision `cac0bd4c02e8dc63d4eb6e603de6c25938a167f5`.
The repository holds the published 0.3.0 crate with one changed file: `build.rs`.
The changed build script starts no Cargo command.
It reads the `gpui` source path from Cargo's environment and the registry layout:
1. `../gpui` for a source checkout.
2. `../gpui-<version>` for the registry source of the crate.
3. `<cargo-home>/registry/src/*/gpui-<version>` for a patched crate, with `CARGO_HOME` and `HOME/.cargo` as roots.

The build script prints a clear error when it cannot find the source.
`serde_json` is no longer a build dependency, because the script does not parse metadata.
The root `[patch.crates-io]` entry applies the repository revision only inside this workspace.
Upstream pull request [zed-industries/gpui#402](https://github.com/zed-industries/gpui/pull/402) proposes the change.

The macOS desktop check completes without a lock wait.
The build log names the patched crate for `gpui_platform_apple`.
A process sample during the build shows no `cargo metadata` child.
Learning 48 records the official replacement for this temporary patch.
[Issue #1968](https://github.com/ewe-studios/ewe_platform/issues/1968)

The build also needs a trusted mise configuration in this environment.
Without `MISE_TRUSTED_CONFIG_PATHS` (or `mise trust`), the `protoc` shim fails for `foundation_connectrpc`.
That failure is separate from issue 1968.

The issue 1968 test build hit the target volume failure.
The volume returned `SIGBUS` and input/output errors, then `/Volumes/Outside` and `/dev/disk4s1` disappeared.
Run the non-GUI tests after the owner reconnects the volume or reboots.

## Test capabilities belong with the platform implementation

The Hello drivers held generic process, browser, device, and server control.
The shared libraries now own that control.
The test files keep only the fixture inputs and the scenario steps.
The remote fixture and the prepared-target cache moved to the shared test infrastructure.
The desktop fixture now uses the canonical Apple observer sources.
The canonical sources keep the Hello capture, identity, and error behavior.
The `ewe_mobile_ios` Cargo package bundles the shared Swift types and macOS window observer.
Android exposes its platform code through Gradle modules.
The desktop input steps depend on the observer change in the concurrent inspection branch.
A separate Cargo home keeps the build lock separate from the shared cache.
The worktree target keeps the build output with the branch.
The external volume is the build bottleneck.

## 37. The Linux inspection takes its clock from the context

The Linux window inspection poll read `Instant::now()` at three points.
The time-source guard rejected the direct reads.
An allowlist entry hid them, but the rule says a host entry builds the context.
The poll now takes a `foundation_context::Ctx`.
It reads `ctx.clock().now()` for the deadline and the poll interval.
It waits with `foundation_context::timer::sleep_until(deadline, ctx)`.
The desktop test host builds the real context with `Ctx::host()`.
It calls `ctx.assert_minimum()` at the boundary.
The real window poll stays a host boundary.
A test can pass a context with a simulated clock to the observer.
The allowlist entry is gone.
The guard reports 17 direct reads in 10 files, 0 violations, and no stale entry.
The observer test and the seven desktop Hello cases pass on X11 and Wayland on Dark Tower.
The macOS observer test did not run. The shared macOS volume stalled on input and output.
The macOS build compiled `foundation_gpui` and `foundation_ui_native` with the change.
The environment then terminated the build before it linked and ran the test.
Peer Cargo processes held the package-cache lock, and large recursive `du` and `rg` scans kept the volume busy.
Do not scan the whole worktree on the shared volume while a Cargo build runs.

## 38. Named forms span the shared hosts

The web, iOS, and Android hosts already routed a submit button to one sibling text field.
The rule required a bottom sheet ancestor.
A named form needs the same rule without the bottom sheet.
A named stack now owns one form scope on each host.
The submit button uses the one enabled sibling field with a submit action.
The web runtime also sends a change event when the keyboard edits a text field.
The desktop view model rejected text fields, submit buttons, overlays, and modals.
It now accepts them and binds their edit, submit, and tap events.
The desktop host keeps the text of each field in the window state.
The desktop view model keeps a named text field when a swap has the same name.
The field keeps its node identity, focus, and text.
The web runtime keeps a named input element in the same case.
The theme maps a border color utility on each host.
The macOS observer clicks a named element, types Unicode text, and samples a left border pixel.
The greeting fixture owns the strings, colors, and the exact greeting format.
The four web cases prove the shared behavior on Chromium.
The desktop window case needs an unlocked macOS session.
The current session is locked, so the observer finds no onscreen window.
The iPhone and Android cases need the `mobile-greeting-acceptance` feature and their real devices.
The Windows and Linux desktop cases need the Dark Tower hosts.
The scenario parity check accepts one scenario with a test for each host.
The parity check requires every mapped host. A filtered run is not evidence.

## 39. The web greeting exposed serializer and edit races

The HTML serializer escaped `&`, `<` and `>` in every text node.
An inline script with `=>` became `=&gt;`.
The browser rejected the module and did not import the runtime bundle.
The serializer now writes `script` and `style` text without escaping.
[Issue #2035](https://github.com/ewe-studios/ewe_platform/issues/2035)
A text field change binding now uses the input event on web.
The native change event on blur raced the submit click.
The action manager returned `Busy` and dropped the submit.
The field reports each keyboard edit on input.
The fixture action route uses the buffered test response.
The streaming action response did not complete in the fixture.
The fixture response carries one length-prefixed frame.
The desktop transport removes the length prefix.
The macOS desktop run needs an unlocked login session.
The current session is locked.
The window observer reports no matching onscreen window.
Run the desktop case after the owner unlocks the session or on the Dark Tower hosts.

## 40. The Linux desktop needs explicit frame, layout, and value support

The greeting desktop action failed with a bad frame identifier.
The fixture action route writes one little-endian length, then the frame.
The frame starts with a root offset and then `EWF1`.
The transport checked `EWF1` at the root offset and kept the length.
The transport now removes the length when it matches the body size.
The desktop view rejected the `SPACING` property.
The view now stores stack spacing and the host applies a flex gap.
The Linux observer mapped only labels and images.
It now maps entries, buttons, text fields, and borders.
A Linux text entry exposes no `Text` or `Value` interface through AccessKit.
The host writes the live field value as the accessible description.
The observer reads that description when the text interface is empty.
The value can trail a render by one update.
The driver repeats the observation until the value matches.
Sway did not deliver a pressed pointer button from a synthetic cursor command.
The observer now invokes the element's accessibility action on Sway.
`wtype` dropped the first character before the virtual keyboard settled.
The observer now waits 400 milliseconds before typing.
Dark Tower needed `xdotool`, `openbox`, `xvfb`, `sway`, `grim`, `wtype`, and the lavapipe Vulkan driver.
The X11 and Wayland runs then passed all four desktop cases.
PowerShell StrictMode rejects a missing optional property.
The Windows observer now tests `PSObject.Properties` before it reads a border.
The Windows guest must run the test in the interactive console session.
An SSH service session has no visible desktop for the window.
UIAutomation focus and Unicode input events did not reach the input handler.
The observer now attaches its thread input, activates the window, and focuses the field.
It types virtual-key events so GPUI builds a keystroke and reports the edit.
The value wait and the border sample then pass on Windows.
The Windows four-case run finished in 8.49 seconds.


## 41. Recheck accessibility before a macOS window capture

The greeting correction case loses its accessibility match before capture in window 18113.
ScreenCaptureKit still lists the selected window. Its process and native window identifier match.
The previous observer stops the case at this point.
The observer now checks the same window again within the existing deadline.
It reads the requested elements again before capture. It sends the input actions only once.
The correction case passes three repeated runs and the complete greeting suite. [Window capture issue](https://github.com/ewe-studios/ewe_platform/issues/1874)

## 42. Select desktop window inspection cases

The first Linux inspection run starts all six platform cases without the desktop application and server paths.
The two desktop cases stop before launch. Four mobile cases stop because their device reports are absent.
Build the matching Hello application and server. Set `FOUNDATION_INSPECT_GPUI_APP` and `FOUNDATION_INSPECT_HELLO_SERVER` to their paths.
Select `window::gpui::` to run the two desktop cases.
Both cases pass on X11, Wayland, and the Windows console.

## 44. Register desktop checks without mobile report files

The full Hello suite needs four hosts. Its desktop job needs two cases and a visible window.
The `hello-desktop-only` feature selects the desktop cases in the same Cargo target.
The desktop inspection job uses this feature with `window-inspection-tests`.
Cargo supplies the Hello application and server paths. An explicit path overrides the Cargo path.
The Linux inspection module adds five window checks when Cargo builds the desktop application.
The full inspection target still accepts the Android and iOS reports.

A standalone Cargo binary resolves a module from its entry file directory.
Put each native entry file beside the shared application modules.
The host tests and the binaries then use the same application sources through normal module declarations.

Cargo needs an explicit `--test` argument for these acceptance targets.
An unfiltered crate test build includes the general integration target and omits the acceptance targets.
Check full names when selecting host tests. The shared Hello method name includes the names of all three hosts.
Use full test names with `--exact` for the two Chromium cases.
Run the desktop acceptance tests in an isolated display session because Greeting sends native input.

## 45. Give each greeting fixture its own name

The fixed name let separate fixtures accept the same field value.
Give each fixture a host context (Ctx) with a fresh source of test values.
Resolve the name alias in the domain-specific language (DSL).
Use that value for keyboard input, the field assertion, and the exact modal assertion.
The alias uses lowercase letters, digits, and hyphens that the macOS key map supports.
[Issue 2107](https://github.com/ewe-studios/ewe_platform/issues/2107)

## 47. Use one Xcode configuration for the test and its captures

The test and attachment export started Xcode tools through separate paths.
The simulator runner now configures both commands and exports captures after the test succeeds.
[Pull request 2086 review](https://github.com/ewe-studios/ewe_platform/pull/2086#discussion_r4897832430)

## 48. Cargo supplies the selected GPUI source to the Apple build

Version 0.3.0 remains the latest stable GPUI release. The Apple build fix is available in Zed's repository.
The GPUI build publishes its source directory in Cargo metadata. The Apple build uses that path to generate the Metal shader header.
Pin both crates to the same upstream revision so Cargo supplies the source of the compiled GPUI package.
[Upstream pull request 431](https://github.com/zed-industries/gpui/pull/431)

## 46. Reuse desktop form controls and observations

The desktop driver builds an action service and supplies a command for its address.
Move that launch sequence into the desktop test library.
The form handle presses the named button or types into the named field.
It sends each input once and checks the resulting text in the same window.
The handle creates the capture directory and attempts a diagnostic capture after an observation failure.
The browser form handle already scopes the controls to the supplied selector.
The browser page uses the supplied clock and timer to wait for the caller's observation.

The first Windows run drops both hyphens from the name.
The observer sends the hyphens as Unicode key packets. The field does not receive those packets.
Use the selected window's active layout to find the correct key and modifiers.
The Greeting tests keep their generated aliases and exact field assertions.
[Issue 2109](https://github.com/ewe-studios/ewe_platform/issues/2109) · [Windows key translation](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-vkkeyscanexw)

## 49. Keep a named iPhone editor mounted during an update

The simulator recording shows the caret after the field receives the tap.
The first character clears the error border. The field then loses keyboard focus.
The named swap replaces the node record. SwiftUI treated the record as a new editor.
Give named editors a render identity made from their name and kind.
The editor keeps keyboard focus while it receives the replacement node data.

The shared `ApplicationForm` handles control readiness, input, and observation.
The Greeting test supplies the control names, border color, and expected observations.
The capture export writes one manifest per result bundle in a separate directory.

[Keyboard focus issue](https://github.com/ewe-studios/ewe_platform/issues/2105) · [Capture export issue](https://github.com/ewe-studios/ewe_platform/issues/2104)

## 52. Keep the Android editor mounted in server mode

The Greeting package contains its fixture library. The server launch asked for the default library name.
Set the Kotlin binding library before both launch paths.

Android rebuilt the editor when the first character caused a named swap.
Keep the Compose key for a named editor when the node record changes.
The key contains the declared name and editor kind.

An Android System UI dialog blocked the first Hello observation.
The same case passed after the dialog closed.

[Library issue](https://github.com/ewe-studios/ewe_platform/issues/2111) · [Editor issue](https://github.com/ewe-studios/ewe_platform/issues/2113) · [Observation diagnostics](https://github.com/ewe-studios/ewe_platform/issues/2112)

## 50. Wait for visible text to paint in Sway captures

The accessibility service reports the named text before Sway presents the first painted frame.
The reference capture has one color and reports red, green, and blue (RGB) values of zero.
The next capture has 478 colors and reports RGB values of 250, 246, and 249 at the same position.
The previous GPUI dependency fails the same check on the same machine.
The observer retries a one-color Sway capture when named text must be visible.
Requests with explicit pixel or border conditions keep those conditions.
Requests without required text can capture a uniform frame.
[Issue 2110](https://github.com/ewe-studios/ewe_platform/issues/2110)

## 53. Live mounts can be inside view placement operations

The previous embedded frame check only inspected top-level operations.
The view can carry a live mount inside a placement.
The native integration check inspects both levels.
The remote frame includes a live mount. The embedded frame has two named text elements and omits the mount.
Both cases use their own fixture and the native crate's test infrastructure.

[Integration tests](../../backends/foundation_ui_native/tests/integration/media_route_tests.rs) · [Coverage issue](https://github.com/ewe-studios/ewe_platform/issues/2114).

## 54. Keep the platform iOS lockfile current

The audit checks all tracked nested lockfiles before it starts the package jobs.
The platform iOS example uses `foundation_platform` from the checkout.
Its lockfile did not include the local JavaScript runtime for WebAssembly.
Cargo adds that package and its dependency entry. The other resolved versions stay the same.

[Lockfile issue](https://github.com/ewe-studios/ewe_platform/issues/2115)

## 55. Install the tools that the Linux desktop observer calls

The X11 input driver calls `xdotool` for clicks and text. The Wayland text driver calls `wtype`.
The hosted Greeting tests report a missing file when a driver starts an absent command.
The window observer uses `/usr/bin/python3` and imports GObject Introspection (GI) and Pillow.
Pillow supplies the Python Imaging Library (PIL) module.

The Access Technology Service Provider Interface (AT-SPI) service and its Python import require different packages.
On Ubuntu 24.04, `gir1.2-atspi-2.0` supplies the AT-SPI definition that `python3-gi` loads.
The observer also imports the image module from `python3-pil`.
Install these packages explicitly on the runner because the package command excludes recommended packages.

[Final pull request 2086 Linux job](https://github.com/ewe-studios/ewe_platform/actions/runs/48988161031/job/150705340257) · [Runner issue](https://github.com/ewe-studios/ewe_platform/issues/2124)

## 56. Give hand-written Swift fixtures their own resource directory

The binding task compares the complete generated Swift fixture directory with the source it stages.
A hand-written file in that directory causes the check to report a difference.
A sync without the check flag replaces the complete generated directory.

The theme tests keep their valid and invalid files in `ThemeFixtures`.
The Swift package copies that directory into the test bundle.
The binding task continues to check the complete generated `Fixtures` directory.

[Native binding sync failure](https://github.com/ewe-studios/ewe_platform/actions/runs/48989854632/job/150681654377) · [Fixture ownership issue](https://github.com/ewe-studios/ewe_platform/issues/2126)

## 57. Keep Gallery selection separate from source order

A Server refresh can move an image within the combined list.
The gallery restores the same image when it is still available.
If the image is gone, the gallery uses the former position when available. Otherwise, it uses the first image.
A refresh replaces the Server group and preserves the Local group.
Check a Server insertion ahead of a selected Local image to see if the large image and thumbnail remain in sync.

The story originally covered browsing from a fixed list. The revised feature also covers source order, recovery, and import.
Keep the design in its feature plan. Use visible outcomes in the story and scenarios.

## 58. Gallery browser checks need a prepared host and a tagged snapshot

A missing Node.js launcher stops the executable specification before the browser opens.
Once the launcher starts, Chromium can open the shell before the Gallery can display its state.
The test records these failures separately. It waits for the named ready state before it measures the Gallery.

The browser requires an entity tag (ETag) on a successful Server snapshot response.
Supply the entity tag with each fixture response. Use a distinct tag when the snapshot changes.

## 59. Separate the snapshot sequence from the display revision

A valid server can send the same entity tag after an intervening snapshot.
An older response with that tag cannot identify which local snapshot the request observed.
Use a local publication sequence in the same database transaction as the Server references and entity tag.
Local imports can move display positions. They leave the snapshot sequence unchanged.

The Turso test supplies two intervening snapshots and then submits a response for the first one.
The database rejects the late response and keeps the current Server references and Local files.
The paged service test also confirms that a refresh loads image bytes only for a bounded range.

## 60. Prepare browser assets before the Gallery test

The browser test needs the Gallery WebAssembly (Wasm) module and the locked Node.js packages.
The test starts a fresh Chromium profile and a loopback Server.
It waits for the complete thumbnail set and checks that the selected image decodes before it reads motion.

The host reads image chunks and gives private file handles to the browser storage adapter.
SQLite runs in a dedicated browser worker with Origin Private File System (OPFS) storage.
The browser check reopens the database and verifies that a failed SQL batch leaves no partial write.

Separate the default Rust service tests from the browser tests.
Prepare the same browser assets in the workflow before the `browser-tests` run.

## 61. Recover when an image cannot supply a resource

The first bounded range can contain only failed Server images.
When no image is ready, the view cannot issue a paging cursor.
Continue with another bounded range until an image is ready or the pending ranges end.
[Issue #2147](https://github.com/ewe-studios/ewe_platform/issues/2147).

A Local file can disappear after the view validates its neighbours.
The host reports the failed resource with the image identity and the asset key it tried to open.
The view service checks that key, reads the file state again, and uses the saved position if the selected file is gone.
The test confirms that a report for an old asset leaves the current image in place.
[Issue #2148](https://github.com/ewe-studios/ewe_platform/issues/2148).

## 62. Count exported types and view parts separately

A plain public declaration in a private Rust file needs a re-export for callers to reach it.
A root export can be a state type, an event, a trait, a helper, or a render part.
An example can use an engine element directly. ImageStory uses the GPUI image primitive.
Compare the root paths, file declarations, and example registry before deciding what behavior to reuse.
Check each host separately. The Kit mobile guide reports limited chat evidence.

[Base inventory](research/gpui-kit-base.md) · [Component inventory](research/gpui-kit-components.md)

## Inspection ownership

The current `foundation_gpui` package supplies window inspection. The native desktop host uses upstream GPUI for rendering.
Platform adapters can share measurements without duplicating browser sessions, test runners or design rules.

## Select Gallery files through Chromium

Chromium reports a file chooser event when the Gallery File menu opens its file input.
The driver subscribes before the click and supplies the file paths to the reported input.
Chromium returns an empty selection for paths with parent components.
Build the fixture directory from the workspace root and reject such paths before opening the chooser.
The browser check reads the contents of two selected files. [Issue #2179](https://github.com/ewe-studios/ewe_platform/issues/2179).

The thumbnail row can clip entries from a single page.
Measure the thumbnail against the row edges before scrolling it into view.
Select it and check the current image and the selected thumbnail together.

The browser frame parity fixture reads the runtime from `foundation_wasm_jsruntime`.
The WebAssembly (Wasm) fixture remains in `foundation_wasm_ui`.
The static handler includes the request path when it looks up a file.
Mount both asset paths from the common parent. [Issue #2180](https://github.com/ewe-studios/ewe_platform/issues/2180).

## Reopen private Gallery state and observe a folder scan

A browser reopen uses the same profile and origin as its earlier visit.
Use a fresh profile for each scenario. Reuse it only during that scenario's reopen steps.
Change the Server snapshot validator before reopening to exercise saved selection against the new order.
The position text confirms an identity moved or a fallback position took effect.

Choose a real directory through Chromium's file input.
Hold one selected image stream to check that navigation works during the scan.
Release its stream and check that the new image follows the existing entries.
Check that the final selection matches the selection made during the scan.

## Shared platform checkout

The Gallery evidence includes local files that Git ignores. Verify their contents before retiring a checkout.

See the [resume record](../resumables/gpui-ui.progress.md) for the checkout and local evidence paths.

## Foundation reuse review

A Rust test can launch a second server or exercise an independent browser renderer. Passing scenarios alone do not establish framework coverage.
Trace the application and observation paths separately. Extend the shared library when it lacks a capability.
See the [required review](checks/05-placement/check.md#foundation-reuse-review).

## Observe the named Gallery update before using its controls

The File button applies a named update that opens its menu.
Wait for the named menu action to become visible before sending the click that opens the file picker.
Wait for the import result to render before measuring the updated thumbnails.

An outgoing slide remains in the document until the next update.
Wait for the destination title before pausing the current pair of animations.
Measure both slide positions relative to the stage. Resume the animations before checking the final view.

The remote browser uses the standard initial frame loader. The local browser creates the same view through its action registry.
Both read private images through device-local resources.

## Publish Gallery refresh results after the image range is ready

The repository publishes the new Server references in one transaction.
An immediate view update could remove the old image before the new image became ready.
Publish the visible group after the refresh loads its bounded image range.
Hold one real image response to check the earlier and later visible groups. [Issue #2186](https://github.com/ewe-studios/ewe_platform/issues/2186).

An automatic retry belongs to the same refresh. Keep the original failure message deadline.
Place the message above the stage so a click reaches its named control.
The browser checks measure the lifetime and confirm that dismissal preserves the selection. [Issue #2187](https://github.com/ewe-studios/ewe_platform/issues/2187).

The browser file input supplies a file copy. A retained handle lets the host read the current file.
The change and deletion tests use live file handles in the browser's private file system.

The browser returns an empty source when a saved Local rendering resource is gone.
Report that result to the Gallery View Service to remove the unavailable item and update the count. [Issue #2190](https://github.com/ewe-studios/ewe_platform/issues/2190).

Use a new output directory when replacing a browser capture runner.
The first Rust run replaced ten legacy files with identical names. Its later runs use a separate directory.

Start browser startup and scenario cases with the same Valtron test entry.
Run synchronous browser operations through the blocking boundary.
The mixed integration run stopped progressing when the startup cases used the plain test entry. [Issue #2191](https://github.com/ewe-studios/ewe_platform/issues/2191).

## Keep browser window tests off the owner's desktop

An isolated Chrome profile separates browser storage. It still opens a window in the active desktop session.
The Gallery driver sends input through the Chrome DevTools Protocol (CDP). The owner reports cursor interference during the visible run.
Stop the test process and its own Chrome children when the owner reports interference. Keep the captured results.
Verify that test input leaves the owner’s pointer and active window unchanged before resuming visible runs.

## Keep browser database files during the Turso change

The standalone Gallery needs isolation policy on the document and both SQLite worker scripts.
The browser driver can confirm document isolation. An HTTP check also confirms the nested worker response and its unchanged bytes.
The owner selects Turso for the browser. The browser package also uses shared memory and a worker for private storage.
The rollout check must open a copy of an earlier database on the same site. Browser storage separates sites by scheme, host, and port.
Keep the private image files and stored file handles with that browser profile.
The Turso 0.8.4 package includes a browser module with its worker and WebAssembly bytes.
The preparation script verifies the package archive and copies that module to the Gallery assets.
The runtime reads named mount attributes. Rust selects the mode and supplies the Server frame route in the document.
The browser image writer validates a staging file before it replaces the ready cache file.

## Check Gallery startup with two tabs on one site

A new browser profile can open the Gallery in either mode. Both modes then use the same private database.
The first tab's Turso worker keeps exclusive access to the database file. The second tab cannot open that file.
Navigating the first tab away releases the file. Reloading the second tab then restores its controls.
The shared browser runtime receives startup errors in render frames. It must apply those frames before it reports readiness.
The shared Turso adapter coordinates access for each operation. It releases the file before the next operation can open it.
Test both launch orders in one profile. Import an image in each tab and verify both images after reopening. [Issue #2205](https://github.com/ewe-studios/ewe_platform/issues/2205).

The short default headless view places thumbnails below the visible area.
The test clicks the thumbnail's center, so the selection fails before the page reopens.
Set the desktop test size. Scroll the thumbnail into view before sending the click. [Issue #2206](https://github.com/ewe-studios/ewe_platform/issues/2206).

The transparent thumbnail button keeps its intrinsic height when the style only sets the inset.
The source badge and image receive clicks outside the button. Set both dimensions to cover the full thumbnail.
Select a different image before each location check. Also check that repeated taps on the current image preserve its identity. [Issue #2211](https://github.com/ewe-studios/ewe_platform/issues/2211).

Assign Local image order in the write statement. Two browser tabs can read the same tail before either one writes.
Return the affected image identities from the statement. The native row count also includes trigger changes. [Issue #2208](https://github.com/ewe-studios/ewe_platform/issues/2208).

The Chrome test driver activates a focused Gallery button with Space. Its Enter event does not activate that button.
This result describes the test driver's key event. [Issue #2213](https://github.com/ewe-studios/ewe_platform/issues/2213).

The standalone asset routes accept GET and return the complete representation for a conditional request.
The default snapshot returns an entity tag (ETag). A matching conditional GET returns `304 Not Modified`.
The routes do not register HEAD. Foundation already has a body-free HEAD path for streamed files.
Chrome reload uses GET. Track HEAD behavior separately from browser cache validation. [Issue #2215](https://github.com/ewe-studios/ewe_platform/issues/2215) · [Issue #2214](https://github.com/ewe-studios/ewe_platform/issues/2214).

The Foundation server stub can stop a held response after its headers. Use its interrupted response to send part of the body.
The stub declares the full length, writes the selected prefix, and closes the connection.
The Gallery regression receives the exact prefix from the real command. The next read reports a missing chunk size. [Issue #2217](https://github.com/ewe-studios/ewe_platform/issues/2217).

## Gallery storage selection, 13 December 2026

The owner requests explicit storage selection. A browser memory store must retain its connection between requests.
A private browser store must release its file handles before another tab opens it.
Check native library combinations before enabling the new provider. See [issue 2221](https://github.com/ewe-studios/ewe_platform/issues/2221).

## Gallery storage and pointer checks, 14 December 2026

- The Gallery import limit exceeds the default database batch limit. Set the limit from the Gallery configuration.
  Keep all references and snapshot metadata in one transaction. See [issue 2222](https://github.com/ewe-studios/ewe_platform/issues/2222).
- A refresh can remove a cached server file before the next frame.
  Treat a missing server file as a cache miss. Keep other storage errors visible.
  See [issue 2224](https://github.com/ewe-studios/ewe_platform/issues/2224).
- Removing a notification by replacing the whole view moves a scrolled thumbnail from 1100 to 1455 pixels.
  Remove the named notification alone when the remaining view stays the same.
  See [issue 2225](https://github.com/ewe-studios/ewe_platform/issues/2225).
- Both delivery modes retain all 1,001 image identifiers and positions after a browser restart with the upstream server offline.
  The last image has position 1000 because the first position is zero.

## Separate Gallery preparation from the host build

The shared producer builds the application and SQLite worker in separate Cargo calls.
The host build reads the checksummed receipt and stages the browser files.
The Wasm build script returns before it tries to stage browser files.

The receipt hashes the workspace manifest and lockfile.
A change to those files requires a new preparation, even if the application source is unchanged.
A successful focused browser run can still miss a failure seen after other startup cases.
Keep both the separate and broader check results.

## Preserve the thumbnail row during arrow navigation

The former selection kept the new main image visible while the selected thumbnail went past the row edge.
A view replacement also constructed a new row without its previous horizontal scroll position.
The browser runtime restores that position for the named row before it applies the selection behavior.
The behavior measures the named thumbnail and scrolls the row by the distance to its clipped edge.
Only a selection transition requests reveal. An unrelated render can preserve a manual scroll position.

The Gallery shows a window of items around the selected image.
For the 18-image fixture, the initial window contains the first 13 items.
Track the live selection by image name when the window changes.
This verifies that the new current image stays in view as earlier or later items leave the window.

## Keep one pending thumbnail identity

The current picture can change during a click. An early completion can replace all the thumbnail buttons.
The previous button and its list position then refer to the wrong picture.
The pending selection keeps only the value that identifies the picture.
It uses the live view, the same action and the named group after the reply.
A virtual group shows only part of a collection. A valid picture can leave that group when the first reply moves the window.
Only an explicit virtual group can send the identity of a picture outside the window.
The Gallery checks the complete collection. A removed picture leaves the current selection intact.

An ordinary browser run can finish a request before a second click.
Holding a request on the Rust server lets the test control this order.
The held check reproduced Busy before the fix even when the Remote Gallery run passed.

Press and release can reach different buttons even when the user keeps the mouse still.
A view update can replace the first button before the browser sends a click.
The action queue cannot recover a click that never reaches it.
Test the two parts of the click separately across the held reply.
Check the new hit target and its enabled state before recovering the choice.

## Gallery test identities on 21 December 2026

The cache supplies each role in `ewe_specs` 0.5.0. Direct alias construction is private.
Clones of the static generator share one sequence. Each Gallery scenario owns a separate cache.
The workspace also needs the inspection tests to inherit the same framework version.
