# Run a native FieldNotes starter

Make both FieldNotes projects before you choose a device. [FieldNotes generator commands](../../../../bin/ewe_ui/doc/getting-started/index.md#choose-a-mobile-host).
Install the build tools for your platform. [Android and iOS build tools](../../../../bin/ewe_ui/docs/operations/building.md).
Run the application on an Android emulator or an iOS simulator.

Both generated projects need the versions in their Cargo files.
The registry build needs `foundation_resources` version `0.2.0`, which is pending release. [Issue 1440](https://github.com/ewe-studios/ewe_platform/issues/1440)
While that version is pending, try the documented checkout paths.
[Server-backed Android](#use-checkout-resources-on-android) · [On-device Android](#build-the-on-device-android-starter-from-a-checkout) · [Server-backed iOS](#use-checkout-resources-on-ios) · [On-device iOS](#build-the-on-device-ios-starter-from-a-checkout)
The [native Todo hosts](#follow-a-full-example) also exercise both host choices from the repository checkout.

## Server-backed screen

### Configure the application service

The generated screen exchanges messages with its server through Hypertext Transfer Protocol (HTTP).
1. The host sends its raw hello frame with `POST /action` to negotiate capabilities.
2. The server sends a capabilities frame with a four-byte little-endian length prefix.
3. After the host accepts the reply, it sends `GET /open-count` with `Accept: application/vnd.ewe.frame`.
   The `X-Ewe-Hello` header carries the original hello in the address-safe Base64 alphabet without padding.
4. The server returns one raw view frame. The host displays the count and the **Refresh** button.

For your application, mount a view handler and an action registry in your server.
The view handler returns a message that describes the whole screen. The action route answers settings requests and returns updates.
Use the [view and action route guide](../../../foundation_ui_http/doc/usage/index.md).
Set the initial route and action names in the generated host to match your service.
Edit `android/app/src/main/kotlin/ewe/starter/MainActivity.kt` or `ios/App/App.swift`.

### Try the Todo service

Use Todo to try the starter with a service that already provides the first view and refresh action. [Todo service](../../../../examples/ui_todo/README.md#run-the-example)
From the repository root, prepare the browser files before you build the server.
Start it with `--store` and a new database path. Use the address for your target.

| Target | Service address on the computer | Default address in the starter |
| --- | --- | --- |
| Android emulator | `127.0.0.1:8180` | `http://10.0.2.2:8180/` |
| iOS simulator | `127.0.0.1:8080` | `http://127.0.0.1:8080` |

### Run and check the screen

Open `FieldNotesRemote`. List devices and run the project on the platform you select.

```sh
ewe_ui devices list --target android
ewe_ui run --target android --device DEVICE_ID
ewe_ui devices list --target ios
ewe_ui run --target ios --device SIMULATOR_ID
```

Take the device identifier from the first column of the list.
The first screen loads from `/open-count` and shows `0`.
From the Todo browser page, add one entry. Tap **Refresh** on the native screen.
The host sends `server:refresh_count` in a raw action frame with `POST /action` and the same hello header.
The server counts the open entries and returns a full view with the same four-byte length prefix.
The host replaces the screen. The count now shows `1`.

### Use checkout resources on Android

In `FieldNotesRemote/application/Cargo.toml`, add this table. Substitute the absolute path to the checkout that built your `ewe_ui`.

```toml
[patch.crates-io]
foundation_resources = { path = "/path/to/ewe_platform/backends/foundation_resources" }
```

Run these commands from `FieldNotesRemote`. Use the emulator serial that `adb devices` lists.

```sh
EWE_RESOURCE_CARGO_PROFILE=uat CARGO_PROFILE_UAT_INHERITS=dev \
  ewe_ui build --target android
adb -s EMULATOR_SERIAL install -r android/app/build/outputs/apk/debug/app-debug.apk
adb -s EMULATOR_SERIAL shell am start -S -n com.example.fieldnotes.remote/.MainActivity
```

The build uses the checkout resource crate. The build profile settings select the same resource build as the repository.
Start Todo on port 8180 and follow the [count check](#run-and-check-the-screen).

### Use checkout resources on iOS

Add the [resource patch](#use-checkout-resources-on-android) to `FieldNotesRemote/application/Cargo.toml`.
The generated Xcode project uses the published EweUI Swift package at version `0.1.2`.
From `FieldNotesRemote`, build the simulator app and list the booted simulators.

```sh
EWE_RESOURCE_CARGO_PROFILE=uat CARGO_PROFILE_UAT_INHERITS=dev \
  ewe_ui build --target ios
xcrun simctl list devices booted
```

When a public package download stalls, use the same Swift release source and its verified framework archive from a local cache.
Use Xcode to replace the remote EweUI package reference with that local package.
Keep the EweUI library product on the app target.
The Swift package uses the extracted framework at `.build-inputs/EweCoreFFI.xcframework`.
Check the archive against the checksum in the release's `Package.swift` before you extract it.
[Swift 0.1.2 release](https://github.com/ewe-studios/ewe_platform/releases/tag/native-ui-v0.1.2)

If the first build prepared the resources, you can reuse them.
In `FieldNotesRemote/ios`, run Xcode with those prepared inputs.

```sh
inputs="$PWD/build/resource-inputs/debug/uat"
export EWE_PREPARED_RESOURCE_DIRECTORY="$(cat "$inputs/payload-path")"
export EWE_PREPARED_LAUNCH_DIRECTORY="$inputs/launch"
xcodebuild -project FieldNotesRemote.xcodeproj -scheme FieldNotesRemote \
  -configuration Debug -destination 'generic/platform=iOS Simulator' \
  -derivedDataPath "$PWD/build-verified" -clonedSourcePackagesDirPath "$PWD/build/SourcePackages" \
  EWE_UI_NATIVE_PREPARED=YES 'ARCHS=$(NATIVE_ARCH_ACTUAL)' build
```

Use `build-verified` for the manual build or `build` for the standard build.
From `FieldNotesRemote/ios`, install the app and launch it with the service address.
Replace `SIMULATOR_ID` with the identifier of the booted simulator.

```sh
xcrun simctl install SIMULATOR_ID build-verified/Build/Products/Debug-iphonesimulator/FieldNotesRemote.app
SIMCTL_CHILD_EWE_SERVER=http://127.0.0.1:8080 \
  xcrun simctl launch SIMULATOR_ID com.example.fieldnotes.remote
```

Use the address where Todo listens and follow the [count check](#run-and-check-the-screen).

### Set another endpoint

On iOS, set `EWE_SERVER` in the Xcode scheme environment and run from that scheme.
The generated debug settings permit plain HTTP to `127.0.0.1`. Use secure HTTP for other addresses.

On Android, `ewe_ui run` launches with the default address. Run it first to install the app.
For another address, use the Android Debug Bridge (ADB) and pass the address in the `server` launch argument.

```sh
adb devices
adb -s SERIAL shell am start -S -n com.example.fieldnotes.remote/.MainActivity \
  --es server 'https://notes.example.com/'
```

Replace `SERIAL` with the emulator serial and the example address with your service.
The generated network settings permit plain HTTP at `10.0.2.2`. Use secure HTTP at other addresses.
See the [Android host template](../../../../backends/foundation_ui_project/templates/android-app/server/app/src/main/kotlin/ewe/starter/MainActivity.kt)
and [iOS host template](../../../../backends/foundation_ui_project/templates/ios-app/server/App/App.swift).

## On-device screen

Open `FieldNotesLocal`. Use the same device list and run commands for your platform.
If you build directly in Xcode or Gradle, prepare the Rust library and binding files first.
Use the [native preparation commands](../../../../bin/ewe_ui/docs/operations/building.md#build-generated-targets).

Open the local screen. Tap **Increment** and check that the count changes from `0` to `1`.
The Rust entry is `native-core/src/lib.rs`. The native host calls its compiled library.
The local counter can run with the server stopped.

### Build the on-device Android starter from a checkout

Add the [resource patch](#use-checkout-resources-on-android) to both `FieldNotesLocal/application/Cargo.toml` and `FieldNotesLocal/native-core/Cargo.toml`.
In `native-core/Cargo.toml`, replace these five dependencies with paths from the same checkout.
Keep the other dependency entries.

```toml
foundation_errstacks = { path = "/path/to/ewe_platform/backends/foundation_errstacks" }
foundation_ui_wire = { path = "/path/to/ewe_platform/backends/foundation_ui_wire" }
foundation_context = { path = "/path/to/ewe_platform/backends/foundation_context" }
foundation_ui_native = { path = "/path/to/ewe_platform/backends/foundation_ui_native" }
foundation_ui_runtime = { path = "/path/to/ewe_platform/backends/foundation_ui_runtime" }
```

Use a single checkout so the core and runtime use the same context and frame types.
Open the generated `FieldNotesLocal/android` directory. Use the full path to the `ewe_ui` executable.

```sh
EWE_UI_BIN=/path/to/ewe_ui EWE_RESOURCE_CARGO_PROFILE=uat CARGO_PROFILE_UAT_INHERITS=dev \
  ./gradlew :app:assembleDebug
adb -s EMULATOR_SERIAL install -r app/build/outputs/apk/debug/app-debug.apk
adb -s EMULATOR_SERIAL shell am start -S -n com.example.fieldnotes.local/.MainActivity
```

Gradle prepares the local Rust library and resources. The installed screen shows `0`. **Increment** changes it to `1`.

### Build the on-device iOS starter from a checkout

Use the same [checkout dependency changes as Android](#build-the-on-device-android-starter-from-a-checkout) in the two Cargo manifests.
If you need the Swift package cache, use the [same published package and verified archive](#use-checkout-resources-on-ios).
Set the local package reference in `FieldNotesLocal.xcodeproj`.

The checkout's development settings can select Cranelift, a compiler backend.
Cranelift cannot build the simulator library on this host. Select the LLVM backend for this build. [Issue 1458](https://github.com/ewe-studios/ewe_platform/issues/1458)
Use the [checkout Rust toolchain](../../../../rust-toolchain.toml) in your shell.
From `FieldNotesLocal`, run the build and simulator commands.
Omit the compiler backend setting if your shell already uses LLVM.
You can set `CARGO_NET_OFFLINE=true` after Cargo has all dependencies in its cache.

```sh
CARGO_PROFILE_DEV_CODEGEN_BACKEND=llvm EWE_RESOURCE_CARGO_PROFILE=uat \
  CARGO_PROFILE_UAT_INHERITS=dev ewe_ui build --target ios
xcrun simctl list devices booted
xcrun simctl install SIMULATOR_ID ios/build/Build/Products/Debug-iphonesimulator/FieldNotesLocal.app
xcrun simctl launch SIMULATOR_ID com.example.fieldnotes.local
```

Use a booted simulator identifier. The build puts the Rust library and Swift bindings in `ios/generated`.
The installed screen starts at `0`. Tap **Increment** and check that it shows `1`.

## Change an on-device Todo screen

Use this exercise in the Ewe checkout while the FieldNotes release is pending.
The Android and iOS Todo hosts call `create_local_todo_core` and pass `initial_todo_frame` to the renderer.
The Rust bridge registers actions and creates the device's local store.
The initial frame calls `host:initialize_todos` for the receiving view. Later taps run actions through that same core.
[Rust bridge](../../../../examples/ui_todo/src/mobile.rs) · [Android host](../../../../examples/ui_todo/android/todo_on_device/app/src/main/kotlin/ewe/todo/local/MainActivity.kt) · [iOS host](../../../../examples/ui_todo/ios/todo_on_device/App/App.swift)

In [the shared Todo view](../../../../examples/ui_todo/src/shared/mod.rs), replace `open_count_label` with this function.

```rust
pub(crate) fn open_count_label(count: usize) -> String {
    let unit = if count == 1 { "note" } else { "notes" };
    format!("{count} open {unit}")
}
```

The local action supplies the current count. The view puts the text in the element named `open-count`.
The core sends that part of the view to the host in a render frame.
Keep the element name so later actions can update the same footer.

### Run the on-device change on Android

Follow the [Android build steps](../../../../examples/ui_todo/android/README.md#build) from the repository root.
They stage the changed Rust library, assemble the application, and install it on your emulator.
Start the on-device app with `adb shell am start -n ewe.todo.local/.MainActivity`.

### Run the on-device change on iOS

From the repository root, run `native-task task run native:todo:prepare-ios`.
Open `examples/ui_todo/ios/todo_on_device/TodoOnDevice.xcodeproj` in Xcode.
Select an iPhone simulator and run the `TodoOnDevice` scheme.

### Check the result

Open the on-device app with the server stopped. The empty list shows **0 open notes**.
Tap **Add**, enter a title, then tap **Add** in the sheet. The footer changes to **1 open note**.
The host renders the frame from the Rust core. The record stays in the local store for this app session.

## Follow a full example

- Android [server host](../../../../examples/ui_todo/android/todo_server/README.md) and [on-device host](../../../../examples/ui_todo/android/todo_on_device/README.md).
- iOS [server host](../../../../examples/ui_todo/ios/todo_server/README.md) and [on-device host](../../../../examples/ui_todo/ios/todo_on_device/README.md).
- [Native starter template](../../README.md#create-a-core-for-one-screen) for a screen that registers its own Rust actions.

[Native core manual](../index.md)
