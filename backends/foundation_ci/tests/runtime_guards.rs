use std::{fs, process::Command};

#[test]
fn time_guard_skips_firecracker_and_checks_the_linked_host() {
    let fixture = tempfile::tempdir().unwrap();
    let root = fixture.path();
    let allowlist = root.join("allowlist.txt");
    fs::write(&allowlist, "").unwrap();
    let upstream = root.join("infrastructure/firecracker/src");
    let linked_host = root.join("infrastructure/sandbox_firecracker_host/src");
    let upstream_read = upstream.join("clock.rs");
    let host_read = linked_host.join("clock.rs");
    let source = "fn clock() { let _ = std::time::Instant::now(); }\n";
    fs::create_dir_all(&linked_host).unwrap();

    let check = || {
        Command::new(env!("CARGO_BIN_EXE_foundation-ci"))
            .args(["check-time-sources", "--check", "--root"])
            .arg(root)
            .arg("--allowlist")
            .arg(&allowlist)
            .output()
            .unwrap()
    };
    assert!(check().status.success());

    fs::create_dir_all(&upstream).unwrap();
    fs::write(&upstream_read, source).unwrap();
    let output = check();
    assert!(output.status.success(), "{output:?}");

    fs::write(&host_read, source).unwrap();
    let output = check();
    assert!(!output.status.success(), "{output:?}");
    let diagnostics = String::from_utf8_lossy(&output.stderr);
    assert!(diagnostics.contains("infrastructure/sandbox_firecracker_host/src/clock.rs"));
    assert!(!diagnostics.contains("infrastructure/firecracker/src/clock.rs"));
}
