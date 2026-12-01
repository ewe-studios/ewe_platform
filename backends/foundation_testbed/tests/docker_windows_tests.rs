//! Windows coverage for the Docker test-environment QEMU helpers.
#![cfg(feature = "docker-tests")]
#![cfg(windows)]

use foundation_testbed::docker::{qemu_unavailable, TestEnvError};

/// On Windows the QEMU Monitor helpers return a typed error, not a panic.
#[test]
fn qemu_helpers_report_a_typed_error_on_windows() {
    let error = qemu_unavailable("ewe_windows", "key_press(enter)");
    match error {
        TestEnvError::ExecFailed {
            container,
            command,
            stderr,
        } => {
            assert_eq!(container, "ewe_windows");
            assert_eq!(command, "key_press(enter)");
            assert!(stderr.contains("Unix socket"));
        }
        other => panic!("expected ExecFailed, got {other:?}"),
    }
}
