# Story 01 test plan

The owner approves implementation and places the executable specification in `backends/foundation_ui_native/tests/acceptance/hello/`.
The native crate owns the test, fixtures, step language, and protocol drivers.

One application author defines a Foundation view once. Opening that application shows `hello` on desktop, web, iOS, and Android.
The [approved feature](features/01-display-shared-text.md) supplies two scenarios and four cases.

The owner adds Android to the shared-view outline and groups the four protocol drivers with the specification.

## Executable specification

The Cargo target `hello_spec` starts in `hello/mod.rs`.
The host files are `desktop.rs`, `web.rs`, `ios.rs`, and `android.rs`.
Each host registers its local and server cases. A file condition selects the host.
Use the `hello-desktop-only` feature for a desktop job.
The separate inspection target checks the window measurements.

The following Rust excerpts show the proposed domain-specific language (DSL).
Each scenario creates a local `HelloDsl` that borrows the fixture's protocol driver.
The fixture supplies the shared application for the Given step.
The outline selects its protocol driver through the fixture registration.
The DSL opens the application and holds its observation for the Then step.

The Valtron test entry owns the pool while each scenario runs. The browser uses this pool.
A browser that runs without a host pool starts its own pool.
Host driver calls that wait use async functions. Synchronous host tools run on blocking workers.
[Browser pool](../../../../backends/foundation_browser/src/runtime.rs#L23) · [Pool guard](../../../../backends/foundation_core/src/valtron/executors/multi/mod.rs#L482) · [Valtron test entry](../../../../backends/foundation_macros/src/valtron_entry.rs#L552)

```rust
#[scenario]
#[valtron::test]
pub async fn open_the_shared_view_in_a_real_desktop_window(&mut self) {
    let mut dsl = HelloDsl::new(self.fixture.protocol_driver());
    dsl.when_i_open_it().await;
    dsl.then_i_see_in_the_window("hello");
}

#[scenario]
#[valtron::test]
pub async fn open_the_same_view_on_web_ios_and_android(&mut self) {
    let mut dsl = HelloDsl::new(self.fixture.protocol_driver());
    dsl.when_i_open_it().await;
    dsl.then_i_see_in_the_view("hello");
}
```

Register the first scenario with the desktop fixture.
Register the same outline with the web, iOS, and Android fixtures.
Keep the body independent of the driver type. Give each scenario its own specification block and generated registration macro.
The fixture registrations use the `ewe_specs` asynchronous fixture form.

```rust
desktop_hello_tests!(desktop, DesktopHelloFixture);
shared_hello_tests!(web, BrowserHelloFixture);
shared_hello_tests!(ios, IosHelloFixture);
shared_hello_tests!(android, AndroidHelloFixture);
```

Cargo must list `desktop::open_the_shared_view_in_a_real_desktop_window`, `web::open_the_same_view_on_web_ios_and_android`, `ios::open_the_same_view_on_web_ios_and_android`, and `android::open_the_same_view_on_web_ios_and_android`.
The parity check must accept the shared method name and require all three full names for the outline.

## Fixture and driver responsibilities

- The consumer fixture defines one Rust view with the framework's text element. Each host opens that same definition through the application's registered action.
- Each fixture starts from the same application definition for the Given step. Check its source and entry point across the four builds. For a separate origin check, change only the shared text in an isolated fixture copy. Rebuild all four hosts. Each must display the changed text. Run the approved scenarios against the original fixture.
- The When step opens the application through the selected protocol driver and retains the observation of that opening.
- The Then step checks the visible text in the receiving view or window. The DSL owns the expected text.
- The driver opens the host, waits for its first rendered view, and reads its output. It must report absent or incorrect text.

## Implementation context and acceptance evidence

The owner approves direct action registration for types that implement `RenderPlatform`.
The application registers the view instance with the existing action registry.
The framework selects the method for the receiving platform.
Each async method receives the original context and typed interaction and returns `ActionResult`.
The default mobile and desktop methods call `web` with both arguments.
The Hello view sends its text to its receiver through `full_view`.
The desktop renderer belongs in `foundation_ui_native`.
The Hello fixture can use the default shared presentation on all four platforms. [Existing action](../../../../backends/foundation_ui_project/templates/mobile-rust/src/lib.rs#L18) · [Full-view placement](../../../../backends/foundation_ui_runtime/src/view/render.rs#L214)

| Case | Required observation |
| --- | --- |
| Desktop | Open the consumer in a real GPUI window. Read the displayed text from the window and capture its rendered content. GPUI is Zed's Rust user interface framework. |
| Web | Open the consumer with `foundation_browser`. Use a locator to check that the text is visible and reads exactly `hello`. |
| iOS | Launch the consumer on the simulator. Use the existing Apple application test interface to read the visible text. |
| Android | Launch the Compose consumer on an emulator or device. Read the visible text from its rendered screen. |

Check the Foundation text operation at the framework boundary as supporting evidence. Preserve the four real host observations as the story result.
An empty window, an inaccessible host, or a view that displays different text cannot pass.
Record the test name, host, and result for each case. Record any host that cannot run.

[Host research](../../tasks/02-research-rendering-and-input/observations.md) · [Browser fixture](../../../../backends/foundation_ui_native/examples/ui_todo/tests/support/browser_server.rs#L15) · [iOS test](../../../../backends/foundation_ui_native/examples/ui_todo/ios/todo_server/UITests/TodoTests.swift#L275)

## Approved desktop crate layout

Move the GPUI renderer into the existing desktop module of `foundation_ui_native`.
Enable the optional registry packages `gpui` and `gpui_platform` through the desktop feature on supported targets.
Enable runtime shader compilation through `gpui_platform_apple` on macOS.
Use workspace dependency versions and keep the existing Rust import names.
Build the desktop fixture from the main workspace. Remove the private companion manifest and lock file.
Verify default and desktop builds, packaging, and the real window acceptance test.
Use the approved [desktop design](design/desktop-plan.md) for visual verification.

### Reusable native observations

Provide importable macOS and iOS test support in the Swift package.
On macOS, select a process and window, find named elements by role, read their text and bounds, and capture that window.
On iOS, wrap the XCTest application and query stable application names.
Extend the Android Screen interface for its selected device with named observations, window identity, and screenshot capture.
Use the same observed window for both greetings before and after a server update.
Keep expected names, colors, messages, and relationships in Hello.
Verify the migrated drivers with running applications and preserve the approved presentation.

### Desktop acceptance coverage

The owner approves these desktop acceptance checks on 2026-12-10.

Run both desktop cases on macOS, Windows, and Linux. On Linux, exercise both X11 and Wayland display sessions.
Use the same Hello executable, server fixture, and scenario assertions on each system.
Select the window observer for the operating system. Keep launch, cleanup, and response release common.

1. Launch the local example. Find its window and read the named greeting.
2. Launch the remote example. Send the response headers before the observer captures the startup artwork.
   Release the view frame after the capture.
3. Record the window identity and both greetings. Publish one update.
4. Verify that only the lower greeting changes in the original window.
5. Check for one index request and one stream request.
6. Save the window captures and record the operating system and display session.

Use the [desktop reference image](design/hello-desktop.png) and [design preview](design/hello-desktop.html) for each system.
Compare the application content within the native window borders.
Record each platform result separately. A build result alone cannot verify a visible window.

### Approved library extraction for all four hosts

The owner approves the full extraction plan on 2026-12-10. Start with web.
Use the existing [desktop](design/hello-desktop.png) and [mobile](design/hello-mobile.png) images for visual checks.

Hello supplies the application views, named targets, example inputs, expected greetings, request counts, and same-window assertions.
Libraries return values from the running application. Keep operating system tools and test commands outside application dependencies.

| Host | Library change | Acceptance driver responsibility |
| --- | --- | --- |
| Web | Provide an optional JavaScript measurement module. Read text and element bounds from the Document Object Model (DOM). Wait for changes and track element identity. | Load the tools bundle in acceptance. Verify the explicit module import separately. Pass the selectors and previous text. Compare both greetings, positions, and document identity. Capture the actual browser window. |
| Android | Extend the existing Rust device test support for package launch, selected-window observation, captured text, and screenshot files. Reuse the Kotlin screen hosts and their resource support. | Supply the application package, action, named elements, and expected text. Check the normal launcher and the absence of the channel error. |
| iOS | Extend Swift XCTest support in `EweIOSObservations` to attach named observations and selected-window screenshots. Move simulator launch, result export, and supervised process cleanup into Rust device test support. | Supply the scheme, test name, greeting identifiers, and mailbox messages. Check the update in the original window. |
| Desktop | Move child-process control and native window observation into Rust test support. Accept the executable, arguments, window identity, element names, roles, and capture path. Package the platform observers with the library. | Select the startup artwork and named greetings. Verify their content, order, and window identity. Release the response after observing the artwork. |

#### Runtime and test ownership

The [platform inspection plan](../../../foundation_ui_platforms/runtime-catalog.md#platform-inspection-in-foundation_ui) assigns reusable observations to each platform module in `foundation_ui`.
Hello keeps the expected values and checks below.

1. Place the web capability in `backends/foundation_wasm_jsruntime/runtimes/foundation-ui-stats.js`. Ship it as a separate file with its own import path.
   Generate both bundles on every build.
   Production loads `bundle.js` with the application runtime alone.
   Development and tests load `bundle.tools.js` with the same application runtime plus the tooling and measurement capabilities.
   Each environment loads one script. Both entries use the same application runtime source.
2. Return browser measurements without changing the application DOM. Observe an update that arrives before the caller starts waiting.
3. Reuse `foundation_browser` for browser lifetime, page access, screenshots, and errors. Keep the production response path through `ServerStub`.
4. Keep Android device commands in Rust. Reuse `LocalEweScreen` and `RemoteEweScreen` for embedded and server-backed presentation.
5. Read Android observations from the selected application. Release temporary device reports on success and failure.
6. Keep iOS presentation in `EweUI.LocalScreen` and `EweUI.ServerScreen`. Keep the app-specific core factory and initial action in Hello.
7. Retain the selected XCTest window for later observations. Label a full simulator screenshot as a display capture.
8. Supervise the simulator test process until it exits. Preserve its result bundle on failure and release the simulator before another test starts.
9. Reuse the macOS Swift observer and the Windows and Linux native observers. Keep Hello names and expected artwork outside their generic operations.

Hello also reads a theme resource before handing it to the existing parser on both mobile platforms.
Add resource loading beside the existing Kotlin and Swift theme parsers.
Accept an Android asset manager and asset path, or an iOS bundle and resource name.
Let Hello choose its resource. Report missing resources and invalid theme data to the caller.
Verify valid, missing, and invalid resources on each platform.

#### Verification and delivery

Deliver one host at a time. Update its library usage guide and migrate its Hello consumer in the same change.
Test an explicit stats import from the installed package. Verify that each production bundle omits the module and makes no request for it.
Run the same application with each bundle as the only script. Verify measurements in development and tests.
Verify that production starts without loading any tooling. Check that every build emits both files.
Check generated bundle consistency.
Exercise a missing element, an early update, and a timeout. Verify observer cleanup and unchanged application content.
Test native process cleanup and failed observations with controlled inputs. Verify that an external consumer can locate the desktop observer resources.
Run the two original Hello cases on Chromium, Android, iOS, and desktop. Retain the real application captures.
Run both desktop cases on macOS, Windows, X11, and Wayland. Verify the same request counts and visible updates.

### Run desktop acceptance through package configuration

The owner approves this change to desktop continuous integration (CI).
Register the desktop Cargo test target and its features in `ci/packages.toml`.
The package planner selects each registered desktop suite with its package.
The Windows and macOS shards run those suites on the native host.
The Linux host runs the same package command in separate X11 and Wayland sessions.
The session launcher accepts a command and reports its exit status.

The Rust tests require a real window and check the expected observations and captures.
The workflow checks the test exit status.
Use the desktop screen and splash assets from the coverage section.

Verify the plan for an affected package and a package with no desktop suite.
Run the registered test target on macOS, Windows, Linux X11, and Linux Wayland.
Check both render scenarios and preserve their evidence in the test results.

### Android application startup

Use the standard Android launcher registration and public Compose hosts.
The embedded application supplies its Rust core and first Hello action to `LocalEweScreen`.
The remote application uses `RemoteEweScreen` to load the initial view and subscribe to its stream.
Verify both paths through their normal entry points on the visible Android emulator.

### Ordinary Android entry point

The owner approves the template entry point and app-specific binding.

Use the Android application template's launcher manifest and thin `MainActivity`.
Package the Hello Rust library and generate Kotlin bindings with the existing UniFFI tools.
The library imports the shared application module and registers its existing `host:show_hello` action.
The activity gives the public `LocalEweScreen` host the bound core factory and the initial action callback.
The callback requests the first frame through the installed core.
Remove the bundled view frame and the throwing frame-only core from the Android app.
Use the existing isolated application package and selected device for acceptance.

When launch supplies a service address, use the read-only `RemoteEweScreen` host.
It must render the first service response and receive a push on the open stream.
This branch does not initialize the embedded core or send an action.
Preserve the current Hello theme and the approved screen layout.
Run both Android cases with visible emulator windows and verify named observations and screenshots.
Check that the ordinary package opens from its launcher entry without a service address.

[Android application template](../../../../backends/foundation_ui_project/templates/android-app/on-device/app/src/main/kotlin/ewe/starter/MainActivity.kt) · [Android packaging template](../../../../backends/foundation_ui_project/templates/android-app/common/app/build.gradle.kts) · [Public Android host](../../../../mobile/android/README.md)

### Ordinary iOS entry point

Use the Todo on-device starter as the reference for Hello.
Give LocalScreen the shared Hello Rust core and the first frame from its registered action.
Remove the prepared view file, manual view registration, and placeholder core from the local application.
Use ServerScreen for the remote application.
Use a reusable Rust build task from `foundation_ui_native::tasks` to prepare the simulator framework and Swift binding.
Accept project paths, source files, target, module names, and output paths from the caller.
Support compiling standalone Swift sources without Rust bindings. Compose binding generation and framework packaging when the project needs them.
Verify the task with a small external Swift project and the Hello simulator fixture. Remove the preparation script after migrating its callers.
Run the task from the selected mobile fixture before it launches the application. Use the existing `cargo test` entry point.
Share one successful preparation per platform in each test process. Concurrent scenarios wait for the same preparation.
Listing tests and running only web or desktop tests must skip mobile preparation. Report preparation errors before application launch.
Provide one public task for mobile test fixtures. Accept iOS and Android package paths and the requested platforms.
Resolve packages from the caller's Cargo manifest and package metadata. Read binding settings from each resolved package.
Accept an output directory from the caller. Avoid assumptions about workspace depth or the location of this repository.
Verify preparation from an external project with a different directory layout and working directory.
Let callers request either platform or both. Return the artifact paths to the caller.
Keep platform build commands and tool selection in the task. Track inputs so fresh runs rebuild stale artifacts.
Check the build dependency graph for cycles. Run the clean test entry point without a manual preparation command.
The Hello fixture stores its simulator framework and Swift binding in `.artefacts/hello/ios-application/`.
Set `EWE_HELLO_IOS_ARTIFACTS` to use a different prepared directory.
Launch both cases on the visible simulator and inspect the greetings through accessibility.

## Share Apple observations and run Linux observations in Rust

Move common Apple observation types, selector validation, and text change comparisons into one shared Swift target.
Keep the shared target and both Apple observation adapters under `mobile/ios/Sources/`.
Keep their validation tests under `mobile/ios/Tests/`. Register the targets in the root `Package.swift`.
Import that target from the macOS observer and the iOS test library. Keep native window access in each platform adapter.
Keep the command entry point with the macOS executable. Verify both consumers through their normal build paths.
Limit the desktop Swift entry point to command input, library calls, and output.
Keep window selection, capture, matching, and validation inside the library targets. Remove redundant desktop forwarding code.

Move the Rust Linux observer from `foundation_gpui` into `foundation_ui/gpui/inspection`.
Verify window selection, element text, bounds, screenshots, and pixel samples on X11 and Sway.
Run the existing local and server Hello scenarios on both displays. Preserve the existing visual expectations and design assets.
Give each observation capability its own acceptance suite. Share its examples across the applicable protocol drivers.

## Reuse Android device control

Keep host device control in Rust. Reuse the existing `Screen` operations for launch, named observations, waits, and screenshots.
Move reusable install, port forwarding, and cleanup operations from the Hello driver into Rust test support.
Keep greeting names, fixtures, and expected outcomes in Hello. Test cleanup after partial setup through the library interface.
Keep Android framework operations that need Kotlin in the Android library. Check the device path with both Hello scenarios.

## Organize native Rust test infrastructure

Use `foundation_ui_native/src/infrastructure/testing/` for fixtures, the server stub, and device host control.
Use `foundation_ui_native/src/infrastructure/verifications/` for native observation adapters and verification helpers that the crate owns.
Move the existing `android_device_host` implementation under `testing/`. Preserve its independent feature and supported host systems.
Update module paths, imports, documentation, package assets, and consumer checks together. Preserve existing public imports with re-exports.
Keep executable test cases in `tests/`. Check remaining helpers by their callers before moving them.

## Keep frame handling inside the local Hello driver

The local open operation returns observed greeting evidence. The scenario and its fixture pass no frame bytes or platform labels.
Keep desktop frame decoding inside the desktop implementation. Verify the shared frame contract separately where needed.
Preserve the visible greeting checks for all four hosts and the desktop window check.

## Keep remote Hello operations behind its protocol driver

Give the shared scenario its driver through the fixture. Keep scenario inputs and expected observations in the domain language.
Let drivers configure the service, open the application, publish a greeting, and return evidence for checks.
Keep service handles, endpoints, wire frames, selectors, platform labels, and splash timing inside the driver implementation.
Keep protocol negotiation, request counts, and startup behavior covered by explicit checks with the appropriate drivers.
Verify both local and remote scenarios on all supported hosts. Verify cleanup after startup or observation failures.

Use the published asynchronous fixture interface for the local and remote cases.
Prepare each selected host before the first scenario step. Report a preparation error before the application opens.
Build and stage the Android application package during fixture preparation.
Prepare the iOS simulator framework and Swift binding during fixture preparation. Stage the service address when the application opens.
Wait for application and service cleanup after a scenario fails. Keep cleanup outside the scenario language.

## Supply defaults for view implementations

Rename `index_view` to `view_defaults`. Apply it to implementations of `RenderPlatform`.
Use the struct name in snake case for the default action name. Use `name = "..."` for an explicit override.
Supply `State = ()` and `Input = String` when omitted. Preserve explicit associated items and existing action registration.
Check the default registered name and the override through the registry. Preserve names that callers already use.
