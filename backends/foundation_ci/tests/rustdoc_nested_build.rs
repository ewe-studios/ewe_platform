//! A doc-test that starts a Cargo build must not deadlock the wrapper
//! (issue #1463).
//!
//! WHY: `cargo test --doc` points `RUSTDOC` at the `foundation-ci` wrapper.
//! The wrapper holds the target's build inputs while `rustdoc --test` runs. A
//! doc-test that starts `cargo build` in the same target waits for a lock its
//! own ancestor holds, so the doc-test, the nested build and the wrapper wait
//! for each other until the job timeout.
//!
//! WHAT: build a tiny crate whose doc-test starts a nested Cargo build of a
//! sibling crate. The sibling's build script blocks, so the nested Cargo
//! process stays alive for the wrapper to see.
//!
//! HOW: the wrapper watches its rustdoc child. When a nested Cargo process
//! appears, it stops the run and answers a typed error at once, well before
//! the package timeout. A regression hangs until the test watchdog fails it.

#![cfg(unix)]

use std::io::Read;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// The most time the fixed wrapper may take. A regression deadlocks.
const WATCHDOG: Duration = Duration::from_secs(20);

/// The real rustdoc for the pinned toolchain.
fn real_rustdoc() -> PathBuf {
    let output = Command::new("rustup")
        .args(["which", "rustdoc"])
        .output()
        .expect("rustup runs");
    assert!(output.status.success(), "rustup which rustdoc failed");
    let path = String::from_utf8(output.stdout).expect("UTF-8 path");
    PathBuf::from(path.trim())
}

#[test]
fn a_doc_test_that_starts_cargo_ends_with_a_typed_error() {
    let root = tempfile::tempdir().expect("temp dir");
    let manifest_dir = root.path().join("manifest");
    std::fs::create_dir_all(manifest_dir.join("src")).expect("source dir");
    std::fs::write(
        manifest_dir.join("Cargo.toml"),
        r#"[package]
name = "nested_build_fixture"
version = "0.1.0"
edition = "2021"

[lib]
path = "src/lib.rs"
"#,
    )
    .expect("manifest");
    // The doc-test starts a Cargo build of the sibling crate.
    std::fs::write(
        manifest_dir.join("src/lib.rs"),
        r#"/// Runs a nested Cargo build while the doc-test runs.
///
/// ```
/// let manifest = std::env::var("FIXTURE_BLOCKING_MANIFEST")
///     .expect("the blocking crate manifest");
/// let status = std::process::Command::new(env!("CARGO"))
///     .args(["build", "--offline", "--quiet", "--manifest-path", &manifest])
///     .status()
///     .expect("the nested cargo build starts");
/// assert!(status.success());
/// ```
pub fn answered() -> u32 {
    42
}
"#,
    )
    .expect("library");

    // A second crate whose build script blocks, so the nested Cargo process
    // stays alive long enough for the wrapper to detect it.
    let blocking = root.path().join("blocking");
    std::fs::create_dir_all(blocking.join("src")).expect("blocking source dir");
    std::fs::write(
        blocking.join("Cargo.toml"),
        r#"[package]
name = "nested_build_blocking"
version = "0.1.0"
edition = "2021"

[lib]
path = "src/lib.rs"
"#,
    )
    .expect("blocking manifest");
    std::fs::write(
        blocking.join("build.rs"),
        "fn main() {\n    std::thread::sleep(std::time::Duration::from_secs(60));\n}\n",
    )
    .expect("blocking build script");
    std::fs::write(blocking.join("src/lib.rs"), "pub fn blocking() {}\n").expect("blocking lib");

    let target = root.path().join("target");
    // Build the fixture first, so the watchdog covers only the doctest run.
    let built = Command::new(env!("CARGO"))
        .current_dir(&manifest_dir)
        .env("CARGO_TARGET_DIR", &target)
        .args(["build", "--offline", "--quiet"])
        .status()
        .expect("the fixture build starts");
    assert!(built.success(), "the fixture must build");

    let mut child = Command::new(env!("CARGO"))
        .current_dir(&manifest_dir)
        .env("CARGO_TARGET_DIR", &target)
        .env("FIXTURE_BLOCKING_MANIFEST", blocking.join("Cargo.toml"))
        .env("RUSTDOC", env!("CARGO_BIN_EXE_foundation-ci"))
        .env("EWE_RUSTDOC_REAL", real_rustdoc())
        // A long lock wait proves the fixed wrapper does not use it.
        .env("EWE_RUSTDOC_LOCK_TIMEOUT_SECS", "60")
        .args(["test", "--doc", "--offline", "--quiet"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        // Own process group, so the red run can stop the whole deadlock.
        .process_group(0)
        .spawn()
        .expect("cargo test --doc starts");

    let start = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().expect("child status") {
            break status;
        }
        if start.elapsed() >= WATCHDOG {
            let _ = Command::new("kill")
                .args(["-KILL", &format!("-{}", child.id())])
                .status();
            let _ = child.kill();
            panic!("the doc-test deadlocked for {WATCHDOG:?}");
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    let elapsed = start.elapsed();

    let mut stderr = String::new();
    child
        .stderr
        .take()
        .expect("captured stderr")
        .read_to_string(&mut stderr)
        .expect("read stderr");

    assert!(!status.success(), "the nested build must stop the run");
    assert!(
        stderr.contains("nested Cargo build"),
        "the wrapper must name the conflict; stderr was:\n{stderr}"
    );
    assert!(
        elapsed < WATCHDOG,
        "the wrapper must end before the watchdog, took {elapsed:?}"
    );
}

// Keep the harmless query alive across a process-table poll.
#[test]
fn a_workspace_location_query_does_not_trip_the_guard() {
    use std::os::unix::fs::PermissionsExt as _;

    let root = tempfile::tempdir().expect("temp dir");
    let source = root.path().join("query.rs");
    std::fs::write(
        &source,
        r#"fn main() {
    assert_eq!(std::env::args().nth(1).as_deref(), Some("locate-project"));
    std::thread::sleep(std::time::Duration::from_millis(400));
}"#,
    )
    .expect("workspace query fixture");
    let cargo = root.path().join("cargo");
    let built = Command::new("rustc")
        .arg(&source)
        .arg("-o")
        .arg(&cargo)
        .status()
        .expect("build the workspace query program");
    assert!(built.success(), "the workspace query fixture builds");

    let rustdoc = root.path().join("rustdoc.sh");
    std::fs::write(
        &rustdoc,
        "#!/bin/sh\n\"$FIXTURE_CARGO\" locate-project --workspace\n",
    )
    .expect("workspace query driver");
    std::fs::set_permissions(&rustdoc, std::fs::Permissions::from_mode(0o700))
        .expect("make the driver executable");
    let output = Command::new(env!("CARGO_BIN_EXE_foundation-ci"))
        .arg("--test")
        .env("EWE_RUSTDOC_REAL", &rustdoc)
        .env("EWE_RUSTDOC_WATCH_POLL_MS", "10")
        .env("FIXTURE_CARGO", cargo)
        .output()
        .expect("run the guarded query");
    assert!(
        output.status.success(),
        "the workspace query needs no build lock: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn a_cargo_process_that_exits_during_the_poll_does_not_stop_rustdoc() {
    use std::os::unix::fs::PermissionsExt as _;

    let root = tempfile::tempdir().expect("test directory");
    let rustdoc = root.path().join("rustdoc.sh");
    let ps = root.path().join("ps");
    let poll_seen = root.path().join("poll-seen");
    std::fs::write(
        &rustdoc,
        r#"#!/bin/sh
set -eu
printf '%s\n' "$$" > "$FIXTURE_CHILD"
attempt=0
while ! test -f "$FIXTURE_POLLED"; do
    attempt=$((attempt + 1))
    test "$attempt" -lt 200
    sleep 0.01
done
sleep 0.1
"#,
    )
    .expect("write the rustdoc script");
    std::fs::write(
        &ps,
        r#"#!/bin/sh
set -eu
if test "$1" = -axo && test -s "$FIXTURE_CHILD"; then
    printf '2147483647 %s cargo\n' "$(cat "$FIXTURE_CHILD")"
    touch "$FIXTURE_POLLED"
    exit 0
fi
exit 1
"#,
    )
    .expect("write the process poll script");
    for file in [&rustdoc, &ps] {
        std::fs::set_permissions(file, std::fs::Permissions::from_mode(0o700))
            .expect("allow the test script to run");
    }
    let current_path = std::env::var_os("PATH").expect("the test has a search path");
    let path = std::env::join_paths(
        std::iter::once(root.path().to_path_buf()).chain(std::env::split_paths(&current_path)),
    )
    .expect("create the test search path");
    let output = Command::new(env!("CARGO_BIN_EXE_foundation-ci"))
        .arg("--test")
        .env("PATH", path)
        .env("EWE_RUSTDOC_REAL", rustdoc)
        .env("EWE_RUSTDOC_WATCH_POLL_MS", "10")
        .env("FIXTURE_CHILD", root.path().join("child"))
        .env("FIXTURE_POLLED", &poll_seen)
        .output()
        .expect("run rustdoc under the process guard");
    assert!(
        poll_seen.is_file(),
        "the guard observed the expired process"
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
