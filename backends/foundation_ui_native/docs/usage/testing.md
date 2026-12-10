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
Keep package building, installation, and cleanup in the test driver.

The Android Hello acceptance driver uses the normal launcher for embedded content.
It uses the explicit activity and a `server` extra for server-backed content.
Both paths use the same selected device and generic screen support.

`EweTheme.fromAsset` reads a theme from an Android asset path.
It delegates to `fromManifest` and reports missing files or invalid JSON to its caller.

Use `foundation_ui_native::test_infrastructure::ServerStub` as the remote service for an acceptance test.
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

Run the stub checks from the platform checkout with only its test feature enabled.

```sh
cargo test --locked -p foundation_ui_native --features test-infrastructure --test integration server_stub_tests::
```

[Hello acceptance tests](../../tests/acceptance/hello/hello_tests.rs) · [Stub integration tests](../../tests/server_stub_tests.rs)
