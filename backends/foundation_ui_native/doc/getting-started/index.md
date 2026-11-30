# Run a native FieldNotes starter

Create `FieldNotesRemote` and `FieldNotesLocal` with the [FieldNotes generator commands](../../../../bin/ewe_ui/doc/getting-started/index.md#choose-a-mobile-host).
Install the [Android or iOS build tools](../../../../bin/ewe_ui/docs/operations/building.md).
Use a simulator or emulator for this walkthrough.

Both generated host choices need the crate versions in their manifests.
The public registry build currently stops at the `foundation_resources` version `0.2.0`. [Issue 1440](https://github.com/ewe-studios/ewe_platform/issues/1440)
While that version is pending, use the [native Todo hosts](#follow-a-full-example) from the repository checkout to exercise the same host choices.

## Server-backed screen

### Configure the application service

The generated screen uses Hypertext Transfer Protocol (HTTP).
It posts a capability request and action events to `/action`. It loads the initial view from `GET /open-count`.
The action registry exposes `refresh_count`. The initial view binds its **Refresh** control to `server:refresh_count`.

For your application, mount a view handler and an action registry in your server.
The handler returns a full view frame. The action registry answers capability requests and returns action frames.
Use the [view and action route guide](../../../foundation_ui_http/doc/usage/index.md).
Set the initial route and action names in the generated host to match your service.
Edit `android/app/src/main/kotlin/ewe/starter/MainActivity.kt` or `ios/App/App.swift`.

### Use the Todo service as a fixture

The [Todo service](../../../../examples/ui_todo/README.md#run-the-example) supplies the expected initial view and refresh action.
Prepare its browser files from the repository root before building the server.
Start it with `--store` and a new database path. Use the address for your target.

| Target | Service address on the computer | Default address in the starter |
| --- | --- | --- |
| Android emulator | `127.0.0.1:8180` | `http://10.0.2.2:8180/` |
| iOS simulator | `127.0.0.1:8080` | `http://127.0.0.1:8080` |

### Run and check the screen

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

### Set another endpoint

On iOS, set `EWE_SERVER` in the Xcode scheme environment and run from that scheme.
The generated debug settings permit plain HTTP to `127.0.0.1`. Use secure HTTP for other addresses.

On Android, the default launch from `ewe_ui run` does not take a service address.
After the command installs the app, use the Android Debug Bridge (ADB) to launch it with the `server` string extra.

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

From `FieldNotesLocal`, repeat the commands above for your device.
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
