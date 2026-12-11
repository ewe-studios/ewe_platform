use std::{env, fs, path::Path, process::Command};

fn run_fixture(crate_root: &Path, target: &Path, test: &str) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_ewe-diagnostic-fixtures"))
        .arg(crate_root)
        .arg(target.join("tmp"))
        .arg(test)
        .arg(env::current_exe().unwrap())
        .output()
        .unwrap();
    assert!(!output.status.success());
    String::from_utf8(output.stderr).unwrap()
}

#[test]
fn a_wrong_test_name_fails() {
    let temp = tempfile::tempdir().unwrap();
    let diagnostic = run_fixture(temp.path(), temp.path(), "failures::missing_test");
    assert!(
        diagnostic.contains("Expected one diagnostic test named"),
        "{diagnostic}"
    );
    assert!(diagnostic.contains("missing_test"), "{diagnostic}");
    assert!(temp.path().read_dir().unwrap().next().is_none());
}

#[test]
fn missing_fixtures_fail_and_remove_the_scratch_directory() {
    let temp = tempfile::tempdir().unwrap();
    let crate_root = temp.path().join("backends/test_crate");
    fs::create_dir_all(&crate_root).unwrap();
    fs::write(
        temp.path().join("Cargo.toml"),
        "[workspace.package]\nedition = \"2021\"\n[workspace.dependencies]\n",
    )
    .unwrap();
    fs::write(temp.path().join("Cargo.lock"), []).unwrap();
    let target = temp.path().join("target");
    let diagnostic = run_fixture(
        &crate_root,
        &target,
        "failures::missing_fixtures_fail_and_remove_the_scratch_directory",
    );
    assert!(diagnostic.contains("Copy diagnostic fixtures from"));
    assert!(target.read_dir().unwrap().next().is_none());
}
