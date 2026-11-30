//! Tests for the doc-test rustdoc wrapper.
use foundation_ci::rustdoc_lock::{
    lock_inputs, looks_like_rustdoc, resolve_real_rustdoc, unit_dirs,
};
use std::{
    ffi::OsString,
    fs::{self, OpenOptions},
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::Duration,
};

fn args(items: &[&str]) -> Vec<OsString> {
    items.iter().map(OsString::from).collect()
}

#[test]
fn unit_dirs_accepts_extern_and_dependency_search_paths() {
    let units = unit_dirs(&args(&[
        "--test",
        "--extern",
        "foundation_core=/t/uat/build/foundation_core/abc123/out/libfoundation_core-abc123.rlib",
        "-Ldependency=/t/uat/build/serde/def456/out",
        "-L",
        "native=/t/uat/build/ring/aaa/out",
        "-Ldependency=/t/not-a-build/x/y/out",
        "--extern=serde=/t/uat/build/serde/def456/out/libserde-def456.rlib",
    ]));
    assert_eq!(
        units,
        vec![
            PathBuf::from("/t/uat/build/foundation_core/abc123"),
            PathBuf::from("/t/uat/build/serde/def456"),
        ]
    );
}

#[test]
fn only_a_rustdoc_invocation_enters_wrapper_mode() {
    assert!(looks_like_rustdoc(&args(&[
        "--edition=2021",
        "--crate-name",
        "crate"
    ])));
    assert!(looks_like_rustdoc(&args(&["--test", "src/lib.rs"])));
    assert!(looks_like_rustdoc(&args(&["-vV"])));
    assert!(!looks_like_rustdoc(&args(&["run", "foundation_ci"])));
    assert!(!looks_like_rustdoc(&args(&["ci:run", "foundation_ci"])));
    assert!(!looks_like_rustdoc(&args(&["--version"])));
}

#[test]
fn a_nested_run_does_not_wrap_the_wrapper() {
    let wrapper = PathBuf::from("/tool/foundation-ci");
    // An outer runner already resolved the real rustdoc: keep it.
    assert_eq!(
        resolve_real_rustdoc(
            Some(OsString::from("/toolchain/rustdoc")),
            Some(OsString::from("/tool/foundation-ci")),
            &wrapper
        ),
        Some(OsString::from("/toolchain/rustdoc"))
    );
    // `RUSTDOC` points at the wrapper itself: never run it again.
    assert_eq!(
        resolve_real_rustdoc(None, Some(OsString::from("/tool/foundation-ci")), &wrapper),
        None
    );
    // A caller override that is not this binary still wins.
    assert_eq!(
        resolve_real_rustdoc(None, Some(OsString::from("/custom/rustdoc")), &wrapper),
        Some(OsString::from("/custom/rustdoc"))
    );
}

#[test]
fn unit_dirs_ignores_a_command_without_dependencies() {
    assert_eq!(
        unit_dirs(&args(&["--test", "--crate-name", "example"])),
        Vec::<PathBuf>::new()
    );
}

#[test]
fn a_second_lock_holder_waits_for_the_first() {
    let root = tempfile::tempdir().expect("temp dir");
    let build_dir = root.path().join("uat");
    let unit = build_dir.join("build").join("crate").join("hash");
    fs::create_dir_all(unit.join("out")).expect("unit out dir");

    let first =
        lock_inputs(std::slice::from_ref(&unit), Duration::from_secs(5)).expect("first lock");
    assert_eq!(first.len(), 2, "one unit lock and one build-directory lock");

    // A concurrent build must not take the unit lock.
    let second_unit = unit.clone();
    let started = Arc::new(AtomicBool::new(false));
    let signal = Arc::clone(&started);
    let handle = std::thread::spawn(move || {
        signal.store(true, Ordering::SeqCst);
        lock_inputs(
            std::slice::from_ref(&second_unit),
            Duration::from_millis(150),
        )
    });
    while !started.load(Ordering::SeqCst) {
        std::thread::yield_now();
    }
    let second = handle.join().expect("thread");
    assert!(
        second.is_err(),
        "a second holder must not take a unit lock while the first holds it"
    );

    // `cargo clean` takes the build-directory lock exclusively and must wait.
    let build_lock = OpenOptions::new()
        .read(true)
        .write(true)
        .open(build_dir.join(".cargo-build-lock"))
        .expect("build lock file");
    assert!(
        build_lock.try_lock().is_err(),
        "the shared build-directory lock must keep cargo clean out"
    );

    drop(first);
    let third =
        lock_inputs(std::slice::from_ref(&unit), Duration::from_secs(5)).expect("third lock");
    assert_eq!(third.len(), 2);
}
