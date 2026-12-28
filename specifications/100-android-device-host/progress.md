# Verification status

The research worker ran both Rust hosts against the same Kotlin device code on an Apple Silicon Mac.
Both hosts selected emulator-5562, read the visible greeting, and transferred 131,072 bytes in each direction.
The downloaded bytes matched the uploaded bytes.
Both hosts reported connection loss during an active shell request. Subsequent attempts retained the original selection.
The helper test dropped the Rust owner during a blocked call. Rust terminated and reaped the child, and the waiting caller returned.

The owner approves the [implementation plan](plan.md) and settles both open design decisions:

- `HostMode::Helper` is the default host mode (`HostMode::default()` and `DeviceConfig::with_selection`). Both `HostMode::Helper` and `HostMode::Embedded` remain supported and clean up on `Drop`.
- Gradle builds the standalone fat Java archive (JAR) from `mobile/android/device-host`.
- Both `Helper` (`java`) and `Embedded` (`libjvm`) follow this discovery order: explicit configuration override, `JAVA_HOME`, `PATH`, and operating system standard Java Development Kit (JDK) paths. Missing runtimes return `DeviceError::Startup`.

## Implementation

The Gradle build creates `device-host-0.1.2-standalone.jar` and the interactive test application.
The host archive uses published Dadb 2.0.0 and Okio 3.18.1.
`RuntimeDiscovery` implements the runtime and JAR lookup rules in `backends/foundation_ui_native/src/android_device_host/discovery.rs`.
`embedded::Runtime::close` closes both the Kotlin adapter and its `URLClassLoader` even if adapter close reports an error.

## Added Rust test coverage

The integration suite in `backends/foundation_ui_native/tests/android_device_host/mod.rs` now includes these tests:

- `default_host_mode_is_helper`: verifies `HostMode::default()` and `DeviceConfig::with_selection` default to `HostMode::Helper`.
- `runtime_discovery_follows_explicit_java_home_path_and_standard_order`: verifies explicit override, `JAVA_HOME`, `PATH`, standard JDK paths, no fallback from missing explicit overrides, and typed startup errors for both `java` and `libjvm`.
- `jar_discovery_follows_explicit_env_and_workspace_order`: verifies explicit JAR override, `EWE_DEVICE_JAR`, workspace build output, and typed startup errors.
- `a_missing_embedded_jvm_returns_a_startup_error`: verifies `HostMode::Embedded` returns `DeviceError::Startup` when the explicit JVM library is missing.
- `an_invalid_device_configuration_returns_invalid_config`: verifies empty serial, zero timeout, small frame limit, and zero queue capacity return `DeviceError::InvalidConfig`.
- `an_invalid_or_unreachable_device_returns_error_and_reaps_helper`: verifies rejected serial (`DeviceError::Remote`) and unreachable device (`DeviceError::Connection`).
- `direct_device_selection_verifies_identity_and_runs_operations`: verifies `DeviceSelection::Direct` transport fields, identity rejection, shell streams, and file transfer.
- `a_malformed_frame_returns_malformed_reply`: verifies zero-length frames, oversized frames, unknown status codes, invalid UTF-8 errors, and invalid shell packets return `DeviceError::MalformedReply`.
- `an_unexpected_helper_exit_reports_startup_or_io_failure`: verifies unexpected exit during open and during an active shell.
- `a_slow_helper_startup_returns_startup_timeout_and_reaps_helper`: verifies `DeviceError::StartupTimeout` and prompt helper cleanup.
- `dropping_last_owner_reaps_mock_helper_during_a_blocked_request`: verifies cross-platform clone ownership and final owner reaping with no `#[cfg(unix)]` test guard.
- `delayed_sink_streams_exact_bytes_across_bounded_frames`: verifies bounded frames (`frame_limit = 256`), delayed shell consumption, bounded file transfers, and host file preservation on failure.
- `discovered_runtimes_clean_up_on_drop_in_both_host_modes` (`#[ignore]`): verifies real `java`, `libjvm`, and standalone JAR discovery plus final-owner `Drop` cleanup in both `Helper` and `Embedded` modes against a local Transmission Control Protocol (TCP) server.
- `dropping_last_owner_cleans_up_embedded_session_during_a_blocked_request` (`#[ignore]`): verifies `HostMode::Embedded` final-owner `Drop` cleanup against a live emulator.
- `direct_selection_verifies_serial_and_runs_in_both_modes` (`#[ignore]`): verifies `DeviceSelection::Direct` against a live emulator in both host modes.
- `delayed_sink_transfers_exact_file_bytes_across_many_frames_on_device` (`#[ignore]`): verifies multi-frame file transfer over a throttled relay against a live emulator.

## Platform verification results

### macOS (Apple Silicon local Mac)

- `cargo test --locked -p foundation_ui_native --features android-device-host --test android_device_host`: 13 passed, 0 failed, 7 ignored.
- `cargo test --locked -p foundation_ui_native --features android-device-host --test android_device_host discovered_runtimes_clean_up_on_drop_in_both_host_modes -- --include-ignored`: 1 passed, 0 failed (`java` and `libjvm.dylib` discovered via `RuntimeDiscovery::system()` with `device-host-0.1.2-standalone.jar`).
- `cargo clippy --locked -p foundation_ui_native --features android-device-host --lib --test android_device_host -- -D warnings`: passed with 0 warnings.
- `cargo clippy --locked -p foundation_ui_native --features android-device-host,tasks --lib --test android_device_host -- -D warnings`: passed with 0 warnings.
- Gradle `:device-host:standaloneJar`: built `mobile/android/device-host/build/libs/device-host-0.1.2-standalone.jar`.

### Linux (`x86_64` Kiri container `ewestudios/ewe-platform-ci:latest`)

- Dark Tower was unreachable (`ssh dark-tower` failed DNS resolution), so Linux checks ran in the Kiri Linux container per project rules.
- `cargo test --locked --offline --target x86_64-unknown-linux-gnu -p foundation_ui_native --features android-device-host --test android_device_host`: 13 passed, 0 failed, 7 ignored.
- `cargo test --locked --offline --target x86_64-unknown-linux-gnu -p foundation_ui_native --features android-device-host --test android_device_host discovered_runtimes_clean_up_on_drop_in_both_host_modes -- --include-ignored`: 1 passed, 0 failed (`java` and `libjvm.so` discovered through the `mise` shim via `RuntimeDiscovery::system()` with `device-host-0.1.2-standalone.jar`).
- `cargo clippy --locked --offline --target x86_64-unknown-linux-gnu -p foundation_ui_native --features android-device-host --lib --test android_device_host -- -D warnings`: passed with 0 warnings.

### Windows

- Windows verification is explicitly deferred by owner decision for later.

## Remaining hardware and platform checks

- Run the hardware-backed `#[ignore]` suite (`direct_selection_verifies_serial_and_runs_in_both_modes`, `delayed_sink_transfers_exact_file_bytes_across_many_frames_on_device`, `dropping_last_owner_cleans_up_embedded_session_during_a_blocked_request`, `both_host_modes_transfer_files_and_activate_the_same_screen_control`) on a physical Android device and an Android emulator with direct ADB port access.
- Run the deferred Windows test and Clippy verification.
