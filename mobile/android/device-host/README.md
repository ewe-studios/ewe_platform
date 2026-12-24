# Android device host

The device host runs Kotlin on the development computer.
It uses Android Debug Bridge (ADB) to operate the selected Android device.
The Android application does not include this module.

## Build

Use Java 17 or later and the Android workspace's Gradle wrapper.

```sh
cd mobile/android
./gradlew :device-host:standaloneJar :device-host-fixture:assembleDebug
```

The first task creates a standalone Java archive (JAR) in `device-host/build/libs`.
The second task creates the interactive test application's package (APK) under
`device-host/fixture/build/outputs/apk/debug`.

## Use

Open a Rust `DeviceSession` with a `DeviceConfig` and a host context.
The context supplies the timer and identifier generator.
`HostMode::Helper` is the default host mode (`HostMode::default()` and `DeviceConfig::with_selection`).
`HostMode::Embedded` loads the Java Virtual Machine (JVM) in the Rust process.
Both modes resolve `java`, `libjvm`, and the JAR in order: explicit override, `JAVA_HOME`, `PATH`, and standard JDK paths.
The embedded mode can share an existing JVM.
Each embedded session loads its adapter from the supplied or discovered JAR.

Select an ADB server and device serial, or a direct device address and expected device serial property.
A session never searches for another device.
The device operator or test fixture owns the emulator and ADB server.

The shell produces separate standard output, standard error, and exit messages.
The transfer API moves bytes between files without loading the full file in Rust or Kotlin.
The selected device receives uploads at a temporary path before the adapter renames the file.
A failed connection can leave the temporary remote file until the device is available.
A download replaces its local destination only when the transfer completes.

Explicit close disables all handles to the session.
The final owning handle also closes the session. In helper mode it terminates and reaps the child.
An active shell reader does not own the helper process.

## Inspect a focused window

Use the standalone host to read named accessibility nodes from the selected device.
Launch the application first. Keep its window focused on the primary display.
Set `EWE_DEVICE_JAR` to the standalone archive from the build step.

```sh
java -jar "$EWE_DEVICE_JAR" inspect-window \
  1048576 localhost 5037 emulator-5564 15000 ewe.android.host.fixture \
  display.png greeting refresh_greeting
```

Set the report limit in bytes and the socket timeout in milliseconds.
The response is a JavaScript Object Notation (JSON) object with the window identity, text, and bounds in screen pixels.
The report omits missing names. More than one node with a requested name causes an error.
Use a dash in place of `display.png` to skip the full-display Portable Network Graphics (PNG) capture.
The screenshot covers the primary display. The accessibility report describes the selected application.

## Inspect a control tree

Use `inspect-control-tree` to read the full accessibility hierarchy of the focused window.

```sh
java -jar "$EWE_DEVICE_JAR" inspect-control-tree \
  1048576 localhost 5037 emulator-5564 15000 ewe.android.host.fixture \
  display.png
```

The response is a JSON object matching `foundation_mobile::inspection::MobileControlTree`.
Password controls omit their text value and set `sensitive` and `redacted_value` to `true`.

## Verify on a test device

Supply paths to the Java executable, JVM library, standalone JAR, and fixture APK.
Set the serial to an isolated test emulator that an ADB server can reach.
The tests install and remove the application package on that emulator.

```sh
export EWE_DEVICE_JAVA=/path/to/java
export EWE_DEVICE_JVM=/path/to/libjvm
export EWE_DEVICE_JAR=/path/to/device-host-standalone.jar
export EWE_DEVICE_APK=/path/to/device-host-fixture-debug.apk
export EWE_DEVICE_SERIAL=emulator-5562
cargo test --locked -p foundation_ui_native --profile uat \
  --features android-device-host,tasks --test android_device_host \
  -- --include-ignored --test-threads=1
```

Run this command from the repository root.
