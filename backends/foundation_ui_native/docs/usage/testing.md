# Test a remote view

## Observe an Android application

Use `foundation_ui_native::tasks::device::android::Screen` for device launch, accessibility observation, and screenshots.
Pass the selected device command and application package when you create the screen.
Use `launch_launcher` for the normal entry point or `launch_component` for an explicit activity.
Both launch methods accept string intent extras.

Call `observe_named` with the accessibility report path and application element names.
The result contains the focused window identifier, named text and bounds, and visible text.
The screen removes the temporary report after success and failure.
Call `screenshot_to` with a host path to save a display capture as a PNG file.
Use `StagedFixture::stage` to write the application sources below a temporary directory.
Use `build_apk` with the fixture root, package suffix, and output path to run Gradle.
Use `ApplicationSession::open` to install the package and open an optional loopback mapping.
The session keeps the package and mapping together across observations.
Use `launch_launcher` or `launch_component` on the session to start the application.
The session removes the package and mapping in `close`, including failed launches.
Use `complete` to run the final work and always close the session.
Use `install_package` and `uninstall_package` for direct package control.
Use `InstalledPackage::open` and `close` when a package spans several observations.
Use `with_installed_package` when the package should be removed after the work, including failed installation.
Use `ReverseForward` when a server-backed app needs a host port mapping across several observations.
Call `close` to remove that mapping. Use `with_reverse` for a mapping limited to one operation.
The test keeps the application sources, package name, activity, theme, and expected text.

The Android Hello acceptance driver uses the normal launcher for embedded content.
It uses the explicit activity and a `server` extra for server-backed content.
Both paths use the same selected device and generic screen support.

`EweTheme.fromAsset` reads a theme from an Android asset path.
It delegates to `fromManifest` and reports missing files or invalid JSON to its caller.

Use `ApplicationSession::tap_named` to tap a named control at its center.
Use `ApplicationSession::wait_for_capture` to read the named controls and a screenshot.
Supply a measurement function and a timeout. The function returns a value when the observation meets the condition.
Use `build_apk_with` to pass the Android library location to a Gradle fixture.

## Build Swift sources from Cargo

Enable the `tasks` feature on a Cargo build dependency on `foundation_ui_native`.
In `build.rs`, supply your project directory, Swift source paths, module name, and output path to `tasks::swift::SwiftBuild`.
Set the target triple and Apple software development kit (SDK) when you cross-compile for an Apple target.
Initialize the Valtron pool with the host context.
Run the task with a host `TaskContext` that contains `TaskEnv` and `NativeBuildEnv`.
Add a Cargo change directive for each source and configuration file that the compiler uses.

Use `tasks::swift::RustSwiftFramework` when the Swift project also needs a Rust library.
Pass the static archive, dynamic library, UniFFI generator, and configuration from your build.
Use a generator built with `bindgen-cli` so it uses the explicit component roots without calling Cargo.
If the project uses nightly Cargo, it can declare the libraries as artifact dependencies.
The build script can then generate bindings and package the library after Cargo finishes those dependencies.
Use a dedicated output directory. The task replaces it with the generated Swift sources and XCFramework.

Use `tasks::fixture::FixtureBuild` to prepare Rust-backed iOS or Android fixtures.
Pass the Cargo package manifests, an output directory, and the platforms to prepare.
The task reads package identities from Cargo and module settings from the packages' `uniffi.toml` files.
Use `--binding-dependency` for each additional package that supplies types to the generated bindings.
The command prints the generated artifact directories as JavaScript Object Notation (JSON).
Use `native-task task run native:fixture:prepare --help` for the command options.

Use `tasks::fixture::prepare_target` from a test to prepare one platform with a process cache.
Pass the fixture manifest, the generator manifest, the output root, the iOS profile, and the iOS deployment version.
The function returns the cached path for the same target and output root.

Run the iOS Hello cases from the checkout on macOS with Xcode and the simulator runtime installed.

```sh
export DEVELOPER_DIR=/Applications/Xcode.app/Contents/Developer
export EWE_IOS_DESTINATION="platform=iOS Simulator,id=<simulator-id>"
cargo test --locked --profile uat -p foundation_ui_native --features desktop-test,hello-server \
  --test hello_spec -- --test-threads=1 ios:: ios_example::
```

The first applicable Hello case prepares its platform after Cargo builds the test executable.
Later cases in the same process reuse the generated files.
The iOS library depends on `foundation_ui_native`. Its build script locates the workspace for fixture preparation.
Set `EWE_HELLO_IOS_ARTIFACTS` to use a directory with a prepared Swift binding and framework.

## Observe an iOS application

Use `foundation_ui_native::tasks::device::ios::Simulator` with an injected task context and an Xcode destination.
Build a command with `test_command`, including the project, scheme, test name, derived data path, and result bundle path.
Use `run` for a complete test or `supervise` while the test reports observations.
The task runner stops the simulator test when its observation work fails or is cancelled.
Keep the result bundle path inside the test fixture so failure cleanup preserves the complete result.

Use `EweTheme(resource:bundle:subdirectory:)` to load a named JavaScript Object Notation (JSON) theme from an application bundle.
It throws when the resource is missing and returns JSON decoding errors to the caller.
Use `ApplicationWindow.waitForText` to bind named text and bounds to one application window.
Use `ApplicationWindow.attach` to save those values with a screenshot of that same window.
Use a simulator display screenshot only when the test needs the full display, and label it as a display capture.

Use `ApplicationForm` with a simulator application and named text field and submit button.
Supply a result label and a border color when the test needs those observations.
Use `waitUntilReady`, `pressSubmit`, or `enter` to drive the form.
Use `observe` for its current state and `waitFor` to poll for a condition.

Use `stage_application` to copy the shared Swift package and the prepared simulator framework.
Pass the workspace, artifact directory, fixture root, core source name, and framework name.
Use `stage_project` to write the project, scheme, application, and test files below the fixture root.
Use `export_attachment` with the result bundle and an attachment filter.
The test keeps the application project files, identifiers, and expected text.

Both Apple observers use `EweObservationSupport` for shared request types and validation.
The `ewe_mobile_ios` Cargo package exposes the canonical Swift sources to Rust.
It lets standalone Cargo consumers build the macOS observer without an `ewe_platform` checkout.
Publish `ewe_mobile_ios`, then `foundation_ui`, then `foundation_ui_native`.

Use `foundation_ui_native::infrastructure::testing::ServerStub` as the remote service for an acceptance test.
Enable the `test-infrastructure` feature on your development dependency. Set the path to your local platform checkout.

```toml
[dev-dependencies]
foundation_ui_native = { path = "../ewe_platform/backends/foundation_ui_native", features = ["test-infrastructure"] }
```

1. Install the test host effects in a context. Pass that context to `ServerStub::start`.
   The stub opens an available loopback port. Supply a stream identifier and path when the scenario needs updates.
2. Use `register_view` to serve a response based on the incoming request.
   Render with the normal application or fixture view. Use the framework response writer.
   Use `register_asset` for static files. Use `prepare` to install a response under `/app/` after startup.
3. Give the stub's `endpoint()` to the ordinary application launcher.
   Keep application observations and scenario assertions in the acceptance test.
4. Wait for a subscription before publishing a change. Use the framework writers to prepare the update messages.
5. Use `exchanges()` to inspect requests and their selected responses in arrival order.
   Use `drain_selected()` to remove selected exchanges while retaining pending requests.
   Use `publications()` to inspect the messages and positions submitted to the stream.
6. Await `shutdown()` after the scenario. It closes the stream and clears the routes and history.

The exchange history records selected replies. Check the client observation to confirm delivery.
A response held behind a gate remains pending until the test releases it.

Use `infrastructure::testing::RemoteFixture` for the same server flow with a host application.
Pass the application index to `configure` with the stream identifier and live route.
Use `open` for the initial observation and `publish_and_observe` for the update.
The fixture checks the traffic, runs the application cleanup, and stops the server.
Use `shutdown` after a failed scenario.

Run the stub checks from the platform checkout with only its test feature enabled.

```sh
cargo test --locked -p foundation_ui_native --features test-infrastructure --test integration server::server_stub::
```

[Hello acceptance tests](../../tests/acceptance/hello/hello_tests.rs) · [Stub integration tests](../../tests/integration/server/server_stub.rs)


## Observe a desktop application

Use `foundation_ui_native::infrastructure::testing::desktop::DesktopApplication` with the same development feature.
Pass a process command to `launch`. The fixture launcher uses `foundation_ui::gpui::inspection::WindowInspector`.
See the [desktop inspection guide](../../../foundation_ui/docs/gpui-inspection.md) for direct use.
Await `observe` with a window request. Select elements by their accessibility identifiers and roles.
The result returns the native window identifier, measured text, and bounds when the host supplies them.

Use `DesktopApplication::launch_with_actions` to start a local action service before the desktop process.
Supply the action registry and a command builder that receives the service address.
Keep the returned service alive until the application exits.

Use `DesktopForm` for a server-backed form with a named text field and button.
Await `open`, `press`, or `enter` to measure the same window before and after input.
`enter` clicks the field, types the value once, and waits for the exact text.
Set `DesktopFormOptions::captures` to retain successful captures and a capture after a failure.

Use `WindowInspector` directly when a test needs the smaller capability methods.
It finds or selects a window, reads named text, measures bounds, captures a PNG, samples a pixel, and presses or types input.
The arguments are element selectors, timeouts, capture paths, and values.
The inspector owns the application process and a temporary capture directory.

Pass the returned window identifier to the next request. Supply the previous text to wait for a change.
A request can require named elements to be absent and compare stated colors with pixels in the window.
Supply a capture path to save a Portable Network Graphics (PNG) image of the selected window.
Keep the expected colors and text in the scenario.
Await `shutdown` to stop and reap the process.

The macOS observer needs the Swift compiler and Accessibility access.
Grant Screen Recording access for captures.
Linux needs the accessibility bus and the capture tools for its display session.
Windows uses PowerShell and User Interface (UI) Automation.

Run the desktop Hello examples in a visible session:

```sh
cargo test -p foundation_ui_native --features hello-desktop-only \
  --test hello_spec -- --test-threads=1
```

Each case checks its captures. Set `EWE_DESKTOP_HELLO_SCREENSHOT` to keep the embedded capture
at a new file path. Set `EWE_HELLO_SERVER_CAPTURES` to keep the server captures in an existing directory.
