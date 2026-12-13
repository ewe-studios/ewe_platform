# Native user interface core

Build a Rust view once and use it on Android, iOS, desktop, or the browser. The native core runs registered actions and sends render frames to the host. A web service can run the same index action to serve the first browser document or native frame.

- [Run a starter](docs/getting-started/index.md)
- [Define a view and stream a named update](docs/usage/index.md)
- [Choose features and check published package support](docs/index.md)

## Create a core for one screen

Pass the receiving platform, context, and action registry to `NativeCore::builder(platform, ctx, registry).build()`. Call `open_index` through your host's startup entry. [Local core example](docs/usage/index.md#create-a-local-core)

## Run local Rust actions

Register the Rust view and its actions in the same registry. A renderer event carries the name of its action and the state of the control that produced it. [Registration example](docs/usage/index.md#define-and-register-an-index-view)

## Start the core

Use the negotiated index for read-only server startup. Use `NativeCore::remote` with a host transport if the server also runs actions from controls. [Startup and transport](docs/usage/index.md#serve-a-negotiated-index)

## Open a desktop view with GPUI

Enable `desktop` for the native desktop host. GPUI is the Zed user interface framework. Run the desktop host from the main thread and supply the generated theme and bundled splash. [Desktop build requirements](../foundation_ui/examples/gpui/README.md#build-requirements) · [Hello walkthrough](docs/getting-started/index.md#run-the-desktop-hello-application)

## Generate and check bindings

Unified Foreign Function Interface (`UniFFI`) generates Swift and Kotlin code that calls the Rust library. Run these commands from the workspace root.

```sh
native-task task run native:bindings:generate --out target/native-ui/bindings
native-task task run native:bindings:generate --check --out target/native-ui/bindings
```

Find the generated files under `swift/` and `kotlin/`. Use bindings and a library from the same revision. Import Swift types from `EweCore` and Kotlin types from `io.github.ewe_studios.ewe.core`. [Native release tools](../../scripts/ui_native/release/README.md)

## Send and read wire messages

A render frame tells the host how to update the receiving view. For a later update, name the target in the view and preserve that name on replacement. [Named updates](docs/usage/index.md#send-a-named-stream-update) · [Frame format](../foundation_ui_wire/doc/usage/index.md)
