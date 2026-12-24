# Findings

The production Kotlin module uses the same adapter for the helper and embedded entry points.
Maven Central supplies Dadb 2.0.0. The earlier paired probe used a later source commit.
The published library passes the production helper's standard stream, transfer, and package checks.
See [the Dadb release artifact](https://central.sonatype.com/artifact/dev.mobile/dadb/2.0.0).

The production wire check observes separate output and error streams and a nonzero exit status in both connection modes.
The focused Rust check receives end of file from the helper after the owner's destructor kills and reaps it.
The production Rust integration tests show that the embedded runtime can close a blocked shell and open another session.
The helper test observes the child exit immediately after final owner drop, even with a shell reader active.
Both Rust modes report a failed request when the selected connection ends. Later requests cannot select a different device.

## Runtime discovery and container findings

- On Linux containers using `mise` (such as `ewestudios/ewe-platform-ci:latest`), `java` on `PATH` is a shim binary rather than a symlink into the JDK directory, and `JAVA_HOME` can be unset. Querying `-XshowSettings:properties -version` for `java.home` resolves the real JDK root so `libjvm.so` discovery succeeds without `JAVA_HOME`.
- Gradle `:device-host:standaloneJar` produces `device-host-<version>-standalone.jar`, so workspace JAR discovery scans `mobile/android/device-host/build/libs/*-standalone.jar`.
- `DeviceConfig::frame_limit` bounds both request frames (such as `UPLOAD` paths) and reply frames, so bounded-frame transfer tests must size `frame_limit` above the local path length (for example, 256 bytes).
- On Windows, `Child::kill` calls `TerminateProcess` and `Child::wait` calls `WaitForSingleObject`; dropping `Child` closes the handle and leaves no zombie process state.
- When `startup_timeout` fires under heavy CPU or emulation load before `blocking::unblock` completes `Command::spawn`, the canceled task drops `Runtime::Helper` when `spawn` returns, which kills and reaps the child asynchronously.
