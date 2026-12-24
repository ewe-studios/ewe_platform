# Android device host implementation plan

Status: Approved.

[Agreed requirements](requirements.md) · [Verification status](progress.md)

## Terms

| Term | Meaning |
| --- | --- |
| Android Debug Bridge (ADB) | The Android protocol that carries requests to a device. |
| Android application package (APK) | The file that installs one Android application. |
| Java Virtual Machine (JVM) | The host runtime that executes Kotlin. |
| Java Native Interface (JNI) | The interface that lets Rust call code inside a JVM. |
| Java archive (JAR) | The file that contains the host Kotlin code and its resources. |
| Session | An open device handle with one host mode and one fixed device selection. |
| Frame | One bounded message in the Rust and Kotlin protocol. |
| Supervisor | The component that owns, terminates, and reaps a child process. |
| Reap | Wait for a child process to exit and collect its exit status. |

## Outcome

An application opens one selected Android device in either host mode.
It installs an application and gives the same device handle to the Rust screen driver.
The screen driver reads visible text, sends input, and captures an image.
A transport failure returns to the waiting operation and preserves the selected device identity.

## Proposed structure

```mermaid
flowchart LR
    App[Rust application or test] --> Session[Async device session]
    Screen[Rust screen driver] --> Session
    Session --> JNI[Embedded JNI worker]
    Session --> Child[Persistent helper supervisor]
    JNI --> Adapter[Host Kotlin adapter]
    Child --> Adapter
    Adapter --> Dadb[Dadb operations]
    Dadb --> Server[ADB server with explicit serial]
    Dadb --> Direct[Direct device endpoint with identity check]
    Server --> Target[Selected Android device]
    Direct --> Target
```

Both host modes call the same Kotlin device operations.

1. Add one Kotlin JVM module under the Android library. Package its code as a host JAR.
2. Keep it out of the device-side libraries and APK dependencies.
3. Put the Rust session API beside the current Android task and screen code.
4. Add a backend connection to the screen driver. Preserve public caller behavior during migration.
5. Keep command parsing, file transfer, and package operations inside the common Kotlin adapter.
6. Keep emulator ownership in the fixture or its current operator.

The Gradle module `mobile/android/device-host` supplies the standalone fat Java archive (JAR) with published Dadb 2.0.0.
`HostMode::Helper` is the default host mode. Both `HostMode::Helper` and `HostMode::Embedded` remain supported.

### Proposed API and result rules

The Rust handle records its host mode and selected device when it opens.
ADB server selection uses an explicit serial. Direct selection uses an explicit address and an expected device identity.
The adapter verifies that identity on a direct connection before it performs an operation.
Each later operation uses the same selection.
A failed selection never falls back to another device.

| Operation | Boundary |
| --- | --- |
| Open | Accept mode, device selection, and operation limits. Return a handle or a typed startup or selection error. |
| Run shell | Yield standard output and standard error as distinct byte streams. Report the remote exit status. |
| Push and pull | Stream chunks through bounded buffers. Report completion only after the remote operation succeeds. |
| Install and launch | Use the selected device. Pass the package or component separately from options. Return operation failures. |
| Observe, tap, and capture | Reuse the existing Rust screen operations and hierarchy parser with the selected handle. |
| Close | Stop accepting operations. Close session resources. Return a result after cleanup completes. |

A transport error differs from a nonzero remote exit status.
No incomplete file transfer returns success. A download to disk uses a temporary file until successful completion.
A transferable sink reports failure if a partial stream has already reached the caller.
Define the cleanup behavior for interrupted remote uploads before implementation.

### Protocol and execution

Use one operation schema for both host modes.
Each request has an operation identifier. Frames carry bounded control fields or bounded byte chunks.
Keep request, response, and cancellation state separate from stream boundaries.
Configure size limits, read and write timeouts, and queue capacity.
Apply backpressure when the producer reaches a limit.

Run blocking Kotlin and operating system process calls off the async executor.
An embedded worker initializes the JVM lazily and uses a thread-local JNI environment.
It clears or reports Java exceptions and releases local references for each call.
The device handle closes its own device resources. It does not destroy the shared JVM on session close.

One helper process serves one session. It owns no emulator or shared ADB server.
Keep diagnostics on standard error. Drain them without allowing an unbounded diagnostic buffer.
The supervisor owns the process handle. The request worker holds pipes and session state.
Request workers and queued calls do not count as owning device handles.

```mermaid
sequenceDiagram
    participant App as Final Rust owner
    participant Sup as Process supervisor
    participant Proc as Kotlin helper
    participant Call as Waiting request
    Call->>Proc: Start device operation
    App->>Sup: Final owner drops
    Sup->>Proc: Terminate owned child
    Sup->>Sup: Wait and collect exit status
    Proc-->>Call: Pipe closes
    Call-->>Call: Return session closed error
```

Dropping the final owner terminates the helper during a blocked request.

Explicit async close waits for cleanup and can report an error.
The owner requires the final destructor to kill the child and collect its exit status before it returns.
The waiting caller receives a closed session error when the pipe closes.
One dropped clone leaves the session usable while another owning handle remains.

For the initial implementation, propose one active operation per device handle with a bounded queue.
A later command cannot reuse a canceled request's input or output.
An embedded call needs a timeout and a transport close mechanism for blocked input or output.
A helper can also be terminated by its supervisor if it does not return.
The acceptance test records cleanup and caller completion for a blocked request in each mode.

## Work order

1. Add an executable specification at public Rust boundaries in the crate's tests directory.
2. Prove the selected dadb revision and Kotlin runtime build together with pinned dependencies.
3. Implement common Kotlin operations and the helper transport. Verify the final owner drops and reaps the child.
4. Implement the embedded worker against the same Kotlin API. Verify exceptions and data boundaries.
5. Connect the selected device handle to the Rust screen driver and run the application scenario in both modes.
6. Verify package artifacts and runtime discovery on Linux, macOS, and Windows.
7. Update the feature, learnings, and progress records with actual results and unresolved limits.

## Verification

| Check | Expected observation |
| --- | --- |
| Both modes, same device | Install and launch the same Hello APK. Read `hello` and capture a real image. |
| Screen input | Tap a named control on an interactive fixture. Observe one resulting view update. |
| Shell exit status | Read distinct standard output and error. Preserve a remote exit status such as 7. |
| Stream file data | Transfer exact bytes across many frames. Delay the sink and check bounded buffering. |
| Interrupted transfer | Fail the operation and preserve the prior destination on the host. |
| Fixed selection | Cut the selected stream after the device emits readiness. Another device stays available. No call retargets. |
| Helper ownership | Drop one clone and use the remaining handle. Drop the last owner during a blocked call. Confirm caller error and reaping. |
| Embedded cancellation | Close the session during blocked input. Confirm the call returns and a new session can use the same JVM. |
| Error paths | Exercise missing JVM, invalid device, malformed frame, helper exit, and startup timeout. |
| Transport coverage | Run the virtual device through a direct connection and an ADB server. Run a physical device through the server. |
| Host packaging | Run on Linux, macOS, and Windows with the correct JVM library and Kotlin artifact for each host. |

The paired probe supports both call shapes on macOS with one ADB server and one emulator.
It verifies a small binary transfer, a visible label, disconnect during a shell, and reaping a blocked helper.
It does not verify the production stream contract, direct selection, physical hardware, or packaged releases.

## Settled decisions and remaining checks

- Dependency choice: use published Dadb 2.0.0 and Okio 3.18.1 in `mobile/android/device-host`.
- Packaging choice: build the standalone fat JAR from `mobile/android/device-host` (`:device-host:standaloneJar`).
- Default host mode: `HostMode::Helper` is the default (`HostMode::default()` and `DeviceConfig::with_selection`). Both `HostMode::Helper` and `HostMode::Embedded` clean up resources on final owner `Drop`.
- Runtime discovery order: check explicit configuration override first, then `JAVA_HOME`, then `PATH`, then standard operating system JDK locations. Return a typed startup error when missing.
- Identity policy: direct connections always verify `ro.serialno` and never skip identity checks.
- Scope for initial release: one active operation per session and Android application package (APK) installs.
- Remaining verification: physical Android device checks and Windows host verification (deferred).
