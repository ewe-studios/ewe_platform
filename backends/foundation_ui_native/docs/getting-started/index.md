# Run a first screen

## Choose a host

| Target | First run |
| --- | --- |
| Android | Use the on-device FieldNotes starter below. |
| iOS | Choose the same FieldNotes starter with the iOS target and run it on a simulator. |
| Desktop | Run the checkout's native Hello application. |
| Browser | Generate and run the web counter. |

The on-device starter runs Rust actions on the device. The server-backed Hello example serves its initial view and publishes updates while the page or window remains open. See the [release and checkout distinction](../index.md#release-and-checkout-builds).

## Generate one starter

Install `ewe_ui` and check the tools for your host. [Command setup](../../../../bin/ewe_ui/docs/operations/running.md) · [Build requirements](../../../../bin/ewe_ui/docs/operations/building.md)

For the mobile walkthrough, run this command from a directory without an existing `FieldNotes` project. On a Mac with Xcode, replace `android` with `ios` if you choose the iOS path.

```sh
ewe_ui new --name FieldNotes --target android --app-id com.example.fieldnotes \
  --host on-device --output .
cd FieldNotes
```

The generated `application` directory contains the shared view and actions. The `native-core` directory registers the actions and gives the platform host access to the core.

### Run on Android

Run from the directory that contains `ewe-ui.toml`. Use the identifier from the first column of the device list.

```sh
ewe_ui devices list --target android
ewe_ui run --target android --device DEVICE_ID
```

### Run on iOS

Run this block if you generated the iOS target. Use the simulator identifier from the device list.

```sh
ewe_ui devices list --target ios
ewe_ui run --target ios --device SIMULATOR_ID
```

### Check the result

Open FieldNotes with the service stopped. The counter shows `0`. Tap **Increment** once. The counter changes to `1`.

Follow the Rust action from its registered name to the receiving screen. [Define and register an index view](../usage/index.md#define-and-register-an-index-view)

## Run the desktop Hello application

Install the desktop build tools before you run Hello. [GPUI build requirements](../../../../examples/gpui/README.md#build-requirements)

From the repository root, open the desktop app with the embedded Rust core. Check that the upper greeting reads **hello**.

```sh
cargo run --locked -p foundation_ui_native --features desktop-hello --bin foundation-desktop-hello
```

For the remote desktop path, run the Hello service from a separate terminal.

```sh
cargo run --locked -p foundation_ui_native --features hello-server --bin hello-demo-server \
  -- 127.0.0.1:8180 --interactive
```

The service prints its listening address. Launch the desktop app with `-- --server http://127.0.0.1:8180`. Type `hello from the open stream` and press Enter in the service terminal.

Check that the upper greeting stays **hello** and the lower greeting changes to **hello from the open stream**. [Service entry point](../../tests/acceptance/hello/app/server.rs)

## Run the browser starter

If you chose the browser, follow the FieldNotes web walkthrough in place of the mobile starter. Check that the first click changes the count from `0` to `1`. [Generated web starter](../../../../bin/ewe_ui/doc/getting-started/index.md)

For a negotiated browser index, use Hello as a reference. Its acceptance driver supplies `bundle.tools.js` and the generated theme. When serving the browser with the Hello demo service, put `bundle.js` in its asset directory. [Browser asset setup](../../tests/acceptance/hello/infra/drivers/web.rs)

## Troubleshoot a mobile checkout build

### Use checkout resources on Android

If the generator uses a crate release that lacks the required API, point the generated manifests to one checkout. Use path dependencies for the matching runtime, native core, context, error, and wire crates. Patch `foundation_resources` in the generated manifest if the build reports that its pinned version is unavailable.

### Build the on-device Android starter from a checkout

If a manual build cannot find the native preparation tool, set `EWE_UI_BIN` to the absolute path of the checkout command. Then run `./gradlew :app:assembleDebug` from the generated `android` directory. [Native preparation commands](../../../../bin/ewe_ui/docs/operations/building.md#build-generated-targets)

### Use checkout resources on iOS

Point the generated Xcode project's EweUI package reference at the checkout that contains the Rust library.
Use the Swift build task to prepare the native bindings. [Swift build tasks](../usage/testing.md#build-swift-sources-from-cargo)

### Build the on-device iOS starter from a checkout

Use the LLVM backend for the simulator build if the checkout selects Cranelift. Set `CARGO_PROFILE_DEV_CODEGEN_BACKEND=llvm` for a debug build. [Simulator compiler issue](https://github.com/ewe-studios/ewe_platform/issues/1458)

## Follow a full example

- Android [server host](../../../../examples/ui_todo/android/todo_server/README.md) and [on-device host](../../../../examples/ui_todo/android/todo_on_device/README.md).
- iOS [server host](../../../../examples/ui_todo/ios/todo_server/README.md) and [on-device host](../../../../examples/ui_todo/ios/todo_on_device/README.md).
- Desktop and browser [shared Hello view](../../tests/acceptance/hello/app/application.rs) and [acceptance tests](../../tests/acceptance/hello/hello_tests.rs).
