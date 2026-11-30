use std::{env, path::Path, process::Command};

pub(super) fn run_in_workspace(test: &str) -> bool {
    let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    if env::var_os("EWE_DIAGNOSTIC_WORKSPACE").is_some()
        || !repository.join("ci/packages.toml").is_file()
    {
        return false;
    }
    let status = Command::new(env!("CARGO"))
        .args(["run", "--locked", "--profile", "uat", "--manifest-path"])
        .arg(repository.join("scripts/diagnostic-fixtures/Cargo.toml"))
        .env(
            "CARGO_TARGET_DIR",
            Path::new(env!("CARGO_TARGET_TMPDIR")).parent().unwrap(),
        )
        .args([
            "--",
            env!("CARGO_MANIFEST_DIR"),
            env!("CARGO_TARGET_TMPDIR"),
            test,
        ])
        .arg(env::current_exe().expect("locate the diagnostic test binary"))
        .status()
        .expect("run the diagnostic fixture workspace");
    assert!(status.success(), "diagnostic workspace fails with {status}");
    true
}
