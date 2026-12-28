# Android native library integration with dadb

A Rust application or test selects one Android device and uses it throughout a session.
Our Android library supplies one host-side Kotlin implementation of device operations, based on dadb.
Rust chooses how to run that implementation when it opens the session.
This specification records the agreed design before feature planning.

## Terms

| Term | Meaning |
| --- | --- |
| Host | The development computer that runs Rust and Kotlin. |
| Device | The selected Android phone or emulator. |
| Device handle | The Rust object that identifies the selected device and supplies its operations. |
| Android Debug Bridge (ADB) | The Android protocol that carries requests to the device. |
| Java Virtual Machine (JVM) | The runtime that executes Kotlin on the host. |
| Java Native Interface (JNI) | The interface that lets native Rust code call code inside the JVM. |
| Reap | Wait for an owned child process to exit and collect its exit status. |

## What the application author does

1. Choose a host mode and identify the intended device.
2. Open a session and obtain its device handle.
3. Use the handle to install the application, launch it, run shell commands, or transfer files.
4. Give the same handle to the Rust screen driver.
5. Ask the driver to read visible text or tap a named control.
6. Close the session when finished. Dropping the final owning handle also cleans up its helper.

For example, a phone is connected while Hello runs on an emulator.
The test selects the emulator once. It installs Hello, reads its greeting, and copies a screenshot through that handle.
If the emulator disconnects, the operation reports the failure. A retry still targets the selected emulator.

## Who owns each part

- The Android library supplies a reusable Kotlin component that runs on the development computer. [Android libraries](../../mobile/android/)
- Rust exposes async device operations. The screen driver uses those operations to inspect controls and send input. [Rust screen driver](../../backends/foundation_ui_native/src/tasks/device/android.rs)
- Kotlin selects the device service, opens a stream, performs the operation, and reports the result to Rust.
- The application on the device renders its views and handles user events through its existing native bindings.
- The test fixture owns any emulator it starts. Selecting an existing device gives the session no ownership of that emulator.

Both Rust host modes use the same Kotlin operations and device selection.

```mermaid
flowchart LR
    A[Rust application or Screen] --> H[Selected device handle]
    H -->|Embedded mode| J[JNI in the Rust process]
    H -->|Helper mode| P[One persistent Kotlin process]
    J --> K[Common Kotlin device code]
    P --> K
    K -->|Direct connection where available| D[Selected Android device]
    K --> S[Host ADB server]
    S -->|Selected serial| D
```

## How Rust runs Kotlin

| Mode | Startup and calls | Lifetime |
| --- | --- | --- |
| Embedded | Rust starts or uses a JVM in its own process. It calls the Kotlin device code through JNI. | Repeated operations use the same runtime. A device handle owns its session resources. |
| Persistent helper | Rust starts one Kotlin child process for the session. Requests and results cross the process boundary. | Repeated operations reuse that child. The final owning handle terminates and reaps it. |

Rust selects the mode once. Both modes avoid starting an ADB command-line client for each operation.
The choice of Kotlin host mode and the choice of device connection are independent.
A reachable emulator can accept a direct connection. A host ADB server can route requests to a phone by serial number.
Device identity stays fixed even when an operation opens a new stream.

## Operations and failure behavior

| Operation | Result visible to Rust |
| --- | --- |
| Run a shell command | Read standard output and standard error separately. Receive the remote exit status. A nonzero status identifies a command failure. |
| Upload or download a file | Stream binary data between source and destination. Report success only after the transfer completes. |
| Install and launch an application | Use the selected device for package installation and launch. Report failures to the caller. |
| Read or operate the screen | The screen driver uses the selected handle to read the Android screen description and send input. |
| Disconnect during an operation | Return a connection error to the waiting caller. Keep the selected device identity on subsequent calls. |
| Drop the final helper owner | Rust `Drop` terminates and reaps its helper, including during a blocked request. The waiting caller receives an error. |

Helper cleanup applies only to the child that Rust owns. The emulator and shared ADB server have separate owners.
Explicit session close can report cleanup errors. The automatic cleanup path also runs when the caller omits explicit close.

## Comparison before choosing a default

Run the same Kotlin operation through both Rust hosts on the same emulator.
Read the visible greeting, upload and download a binary file, and compare the bytes.
Interrupt an active request while another device remains available. Check that neither host selects that device.
Drop the final Rust helper handle during a blocked call. Check that the child exits and the waiting call returns.
See [verification status](progress.md) for observed results and remaining checks.

## Settled decisions

- `HostMode::Helper` is the default host mode (`HostMode::default()` and `DeviceConfig::with_selection`).
- Both `HostMode::Helper` and `HostMode::Embedded` remain fully supported. Final owner `Drop` cleans up session resources in both modes.
- Gradle builds the standalone Java archive (JAR) fat package from `mobile/android/device-host` (`:device-host:standaloneJar`).
- Both `Helper` (`java`) and `Embedded` (`libjvm`) resolve the runtime in this order: explicit configuration override, `JAVA_HOME`, `PATH`, and operating system standard Java Development Kit (JDK) locations. Missing runtimes return a typed startup error.
- The host adapter uses published Dadb 2.0.0 and Okio 3.18.1 inside `mobile/android/device-host`.
