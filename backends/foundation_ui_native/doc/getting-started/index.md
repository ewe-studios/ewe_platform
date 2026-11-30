# Run a native FieldNotes starter

Create `FieldNotesRemote` and `FieldNotesLocal` with the [FieldNotes generator commands](../../../../bin/ewe_ui/doc/getting-started/index.md#choose-a-mobile-host).
Install the [Android or iOS build tools](../../../../bin/ewe_ui/docs/operations/building.md).
Use a simulator or emulator for this walkthrough.

## Server-backed screen

Start the [Todo service](../../../../examples/ui_todo/README.md#run-the-example) with an empty database.
Pass `--store` with a new database path. Use `127.0.0.1:8180` on Android or `127.0.0.1:8080` on iOS.
Prepare the browser assets first, even when the client is native.

On the Android emulator, the generated host uses `http://10.0.2.2:8180/`.
On the iOS simulator, it uses `http://127.0.0.1:8080`. Set `EWE_SERVER` in the Xcode scheme to supply another address.
See the generated Android and iOS readmes for endpoint settings and platform checks.

From `FieldNotesRemote`, list the device and run the project.

```sh
ewe_ui devices list --target android
ewe_ui run --target android --device DEVICE_ID
ewe_ui devices list --target ios
ewe_ui run --target ios --device SIMULATOR_ID
```

Use only the commands for your platform. Replace the identifier with the device list's first column.
The screen loads the open count from `/open-count`. Confirm the initial count is `0`.
From the Todo browser page, add one entry. Tap **Refresh** on the native screen.
The `server:refresh_count` action returns the new count of `1`.

## On-device screen

From `FieldNotesLocal`, repeat the commands above for your device.
The generated native project also uses version pins. See the [release issue](https://github.com/ewe-studios/ewe_platform/issues/1440) if Cargo cannot resolve the resource crate.
For a manual Xcode or Gradle build, stage the Rust library and bindings first.
Use the [native preparation commands](../../../../bin/ewe_ui/docs/operations/building.md#build-generated-targets).

Open the local screen. Tap **Increment** and check that the count changes from `0` to `1`.
The Rust entry is `native-core/src/lib.rs`. The native host calls its compiled library.
The local counter can run with the server stopped.

## Follow a full example

- Android [server host](../../../../examples/ui_todo/android/todo_server/README.md) and [on-device host](../../../../examples/ui_todo/android/todo_on_device/README.md).
- iOS [server host](../../../../examples/ui_todo/ios/todo_server/README.md) and [on-device host](../../../../examples/ui_todo/ios/todo_on_device/README.md).
- [Native starter template](../../README.md#create-a-core-for-one-screen) for a screen that registers its own Rust actions.

[Native core manual](../index.md)
