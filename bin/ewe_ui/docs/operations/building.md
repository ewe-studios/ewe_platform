# Build an Ewe application

Run application build commands from the directory that contains `ewe-ui.toml`.
Declare the selected target in that file. The command prints the target, profile, and artifact path on success.

| Target | Required tools | Output |
| --- | --- | --- |
| Web | Rust with the `wasm32-unknown-unknown` target and matching wasm-bindgen tools | `web/dist` with the browser files |
| Android | Java Development Kit (JDK), Android Software Development Kit (SDK), and the project Gradle wrapper | Debug Android application package (APK) or signed release Android App Bundle (AAB) |
| iOS | Xcode on macOS with an installed iOS simulator runtime | Debug or Release simulator application under `ios/build/Build/Products` |

Use the repository tool versions for work in this checkout. For an on-device Android host, install the Native Development Kit (NDK), cargo-ndk, and the Rust targets for the configured architectures. For an on-device iOS host, install the Rust targets for the simulator and device libraries.
[Tool versions](../../../../mise.toml) · [Rust toolchain](../../../../rust-toolchain.toml) · [Native library preparation](../../../../backends/foundation_ui_native/src/tasks/project/libraries.rs)

## Build generated targets

```sh
ewe_ui build --target web
ewe_ui build --target web --release
ewe_ui build --target web --offline
ewe_ui build --target android
ewe_ui build --target ios --release
```

The starter uses the browser runtime from Rust. Use `--offline` after Cargo caches the dependencies. The option applies to web builds.

A web build emits `bundle.js` and `bundle.tools.js` from the same application entry.
Development uses `bundle.tools.js`, which also includes the browser inspection tools.
Release pages load `bundle.js` only.

In a generated page, use `{{ewe_bundle}}` for the selected script name.
Use `{{ewe_assets}}` before the script name when the assets use a separate directory.
The iOS release flag selects the Xcode Release configuration for the simulator.
For a signed Android release, set `EWE_ANDROID_KEYSTORE`, `EWE_ANDROID_STORE_PASSWORD`, `EWE_ANDROID_KEY_ALIAS`, and `EWE_ANDROID_KEY_PASSWORD`.
Then run `ewe_ui build --target android --release`.
Use the module declared in the manifest to find the output under `android/<module>/build/outputs`.
The build checks the native library entries in the archive and verifies the release signature with `jarsigner`.
The iOS build checks for the simulator application's `Info.plist`.
[Command implementation](../../src/operations.rs) · [Native build and verification](../../../../backends/foundation_ui_native/src/tasks/project/mod.rs)

Use native preparation before a manual Xcode or Gradle build when you need to stage the on-device libraries and bindings.

```sh
ewe_ui task run app:prepare --target ios
ewe_ui task run app:prepare --target android
```

Add `--release` to stage release inputs. Use the generated tool projects and their declared build configurations.
Native application build aliases `native:build-ios` and `native:build-android` select the target in the current application.
Use the checkout's `native-task` command for framework builds.
[Application task registration](../../src/operations.rs) · [Native release tools](../../../../scripts/ui_native/release/README.md)

## Build and validate the Todo example

Prepare the Todo browser files before you build the server. [Todo preparation steps](../../../../backends/foundation_ui_native/examples/ui_todo/README.md#run-the-example)
Use the same build mode for both steps. If the browser inputs change, prepare the files again.

Build the example server from the repository root.

```sh
cargo build --locked --profile uat -p ui_todo --bin ui_todo
```

Start the server and open its page in a browser. Add a Todo and check that the new row appears.
[Start the Todo service](running.md#run-the-shared-todo-example)

From `backends/foundation_ui_native/examples/ui_todo`, run the preparation commands for your native host. Use each platform's required tools.

```sh
ewe_ui task run todo:prepare-ios
ewe_ui task run todo:sync-android --check
ewe_ui task run todo:build-android --with-todo
```

Use the platform guide to build and install the application.
[Android build and install](../../../../backends/foundation_ui_native/examples/ui_todo/android/README.md#build) · [iOS on-device application](../../../../backends/foundation_ui_native/examples/ui_todo/ios/todo_on_device/README.md) · [Task arguments](../../../../backends/foundation_ui_native/examples/ui_todo/ewe-ui.toml)
