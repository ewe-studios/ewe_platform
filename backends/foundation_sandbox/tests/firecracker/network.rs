//! The guest-network helper tests (issue #1433).
//!
//! The helper makes a user namespace and maps the caller's user identifiers
//! into it. These tests drive the order of the calls; they make no namespace.

use std::sync::Mutex;

use foundation_sandbox::native::firecracker_network::{make_namespace_with, NamespaceIdentity};

#[cfg(feature = "cli")]
#[test]
fn the_typed_helper_rejects_a_negative_poll_interval() -> std::io::Result<()> {
    use std::os::unix::net::UnixDatagram;

    use foundation_sandbox::native::firecracker_network::{run_helper, HelperLaunch};

    let (frames, _control_plane) = UnixDatagram::pair()?;
    let launch = HelperLaunch {
        tap: "fc-tap0".to_string(),
        mtu: 1500,
        poll_ms: -1,
        parent: 0,
        program: "firecracker".to_string(),
        program_args: Vec::new(),
    };
    let error = run_helper(&launch, frames).expect_err("a negative wait must fail");
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
    assert!(error.to_string().contains("frame check interval"));
    Ok(())
}

/// The helper reads the host identity before the user namespace exists.
///
/// A new user namespace has no identifier map yet, so `geteuid` then reports
/// the unmapped value 65534. The kernel refuses to map that value, and the
/// helper fails with `EPERM` (issue #1433).
#[test]
fn the_identity_is_read_before_the_namespace_exists() {
    let events = Mutex::new(Vec::new());
    let result = make_namespace_with(
        || {
            events
                .lock()
                .expect("the event list")
                .push("capture".to_string());
            NamespaceIdentity {
                uid: 1000,
                gid: 1001,
            }
        },
        || {
            events
                .lock()
                .expect("the event list")
                .push("unshare".to_string());
            Ok(())
        },
        |path, data| {
            events.lock().expect("the event list").push(format!(
                "write {} {}",
                path.to_string_lossy(),
                String::from_utf8_lossy(data)
            ));
            Ok(())
        },
    );
    assert!(result.is_ok());
    let events = events.into_inner().expect("the event list");
    assert_eq!(
        events.first().map(String::as_str),
        Some("capture"),
        "the host identity is read before the user namespace exists"
    );
    assert_eq!(events.get(1).map(String::as_str), Some("unshare"));
    assert!(
        events
            .iter()
            .any(|line| line == "write /proc/self/uid_map 0 1000 1\n"),
        "the map holds the captured user identifier: {events:?}"
    );
    assert!(
        events
            .iter()
            .any(|line| line == "write /proc/self/gid_map 0 1001 1\n"),
        "the map holds the captured group identifier: {events:?}"
    );
}
