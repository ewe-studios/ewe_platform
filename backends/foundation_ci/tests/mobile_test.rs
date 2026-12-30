//! Integration tests for serialized mobile test planning and device locking.

use foundation_ci::mobile_test::{
    device_lock_path, MobilePlatform, MobileSuite, MobileTestsConfig, PlanRequest, SuiteSelection,
};
use std::{
    fs,
    path::{Path, PathBuf},
};

fn workspace_mobile_config_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../ci/mobile-tests.yaml")
}

#[test]
fn config_parses_and_validates_groups_and_overrides() {
    let config = MobileTestsConfig::from_path(&workspace_mobile_config_path())
        .expect("load workspace ci/mobile-tests.yaml");

    assert_eq!(config.defaults["android"].device, "emulator-5554");
    assert_eq!(config.defaults["android"].profile, "uat");
    assert_eq!(
        config.defaults["ios"].device,
        "3EB9B00E-CB1F-43CE-9112-87F089994590"
    );
    assert_eq!(config.defaults["ios"].profile, "uat");

    assert_eq!(config.groups["tier1"].len(), 14);
    assert_eq!(config.groups["tier2"].len(), 19);
    assert_eq!(config.groups["tier3"].len(), 0);
    assert_eq!(config.groups["all"].len(), 33);

    let temp = tempfile::tempdir().expect("temp dir");
    let plan = config
        .build_plan(&PlanRequest {
            platforms: vec![MobilePlatform::Android, MobilePlatform::Ios],
            group: None,
            components: vec!["alert_dialog".into(), "color_picker".into(), "diff".into()],
            suite: SuiteSelection::All,
            device: None,
            profile: None,
            filter: None,
            lock_dir: temp.path().to_path_buf(),
        })
        .expect("build plan for custom components");

    assert_eq!(plan.len(), 2);

    let android = &plan[0];
    assert_eq!(android.platform, MobilePlatform::Android);
    assert_eq!(android.device, "emulator-5554");
    assert_eq!(android.steps.len(), 6);
    assert_eq!(android.steps[0].suite, MobileSuite::Acceptance);
    assert_eq!(android.steps[0].filter, "alert_dialog_live::android::");
    assert_eq!(android.steps[1].filter, "color_picker_sheet::");
    assert_eq!(android.steps[2].filter, "diff::android::");
    assert_eq!(android.steps[3].suite, MobileSuite::Visuals);
    assert_eq!(android.steps[3].filter, "alert_dialog::android::");
    assert_eq!(android.steps[4].filter, "color_picker::android::");
    assert_eq!(android.steps[5].filter, "diff::android::");

    let ios = &plan[1];
    assert_eq!(ios.platform, MobilePlatform::Ios);
    assert_eq!(ios.device, "3EB9B00E-CB1F-43CE-9112-87F089994590");
    assert_eq!(ios.steps[0].filter, "alert_dialog_live::ios::");
    assert_eq!(ios.steps[1].filter, "color_picker_sheet::");
    assert_eq!(ios.steps[2].filter, "diff::ios::");
    assert_eq!(ios.steps[3].filter, "alert_dialog::ios::");
}

#[test]
fn config_rejects_unknown_group_component_suite_and_platform() {
    let config = MobileTestsConfig::from_path(&workspace_mobile_config_path())
        .expect("load workspace ci/mobile-tests.yaml");
    let temp = tempfile::tempdir().expect("temp dir");

    let err_group = config
        .build_plan(&PlanRequest {
            platforms: vec![MobilePlatform::Android],
            group: Some("tier99".into()),
            components: Vec::new(),
            suite: SuiteSelection::All,
            device: None,
            profile: None,
            filter: None,
            lock_dir: temp.path().to_path_buf(),
        })
        .expect_err("unknown group must fail");
    assert!(err_group.to_string().contains("tier99"));

    let err_component = config
        .build_plan(&PlanRequest {
            platforms: vec![MobilePlatform::Android],
            group: None,
            components: vec!["nonexistent_widget".into()],
            suite: SuiteSelection::All,
            device: None,
            profile: None,
            filter: None,
            lock_dir: temp.path().to_path_buf(),
        })
        .expect_err("unknown component must fail");
    assert!(err_component.to_string().contains("nonexistent_widget"));

    assert!(SuiteSelection::parse("desktop").is_err());
    assert!(MobilePlatform::parse("web").is_err());

    let lock_a = device_lock_path(temp.path(), MobilePlatform::Android, "emulator-5554");
    let lock_b = device_lock_path(temp.path(), MobilePlatform::Android, "emulator-5556");
    let lock_c = device_lock_path(temp.path(), MobilePlatform::Ios, "emulator-5554");
    assert_ne!(lock_a, lock_b);
    assert_ne!(lock_a, lock_c);
}

#[test]
fn invalid_yaml_missing_defaults_is_rejected() {
    let bad = "defaults: {}\nsuites: {}\ngroups: {}\n";
    let err = MobileTestsConfig::from_yaml_str(bad).expect_err("missing platform defaults fails");
    assert!(err.to_string().contains("Missing defaults"));
}

#[cfg(unix)]
fn write_executable(path: &Path, body: &str) {
    use std::os::unix::fs::PermissionsExt;
    fs::write(path, body).expect("write script");
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("chmod script");
}

#[cfg(unix)]
struct FakeCargoFixture {
    _temp: tempfile::TempDir,
    root: PathBuf,
    config_path: PathBuf,
    log_file: PathBuf,
    lock_dir: PathBuf,
    fake_cargo: PathBuf,
}

#[cfg(unix)]
fn setup_fake_cargo_fixture() -> FakeCargoFixture {
    let temp = tempfile::tempdir().expect("temp dir");
    let root = temp.path().to_path_buf();
    let config_path = root.join("mobile-tests.yaml");
    fs::copy(workspace_mobile_config_path(), &config_path).expect("copy config");

    let log_file = root.join("cargo-invocations.log");
    let lock_dir = root.join("locks");
    let fake_cargo = root.join("fake-cargo");
    write_executable(
        &fake_cargo,
        r#"#!/bin/sh
set -eu
echo "ENV=$EWE_ANDROID_SERIAL ARGS=$*" >> "$TEST_CARGO_LOG"
case "$*" in
  *"diff::android::"* )
    if [ -n "${TEST_FAIL_MARKER:-}" ] && [ -f "$TEST_FAIL_MARKER" ]; then
      exit 42
    fi
    ;;
esac
"#,
    );

    FakeCargoFixture {
        _temp: temp,
        root,
        config_path,
        log_file,
        lock_dir,
        fake_cargo,
    }
}

#[cfg(unix)]
#[test]
fn dry_run_and_serialized_execution_match_expected_commands() {
    use std::process::Command;

    let fixture = setup_fake_cargo_fixture();

    let dry = Command::new(env!("CARGO_BIN_EXE_foundation-ci"))
        .current_dir(&fixture.root)
        .env("EWE_MOBILE_TEST_CARGO_BIN", &fixture.fake_cargo)
        .env("EWE_MOBILE_TEST_LOCK_DIR", &fixture.lock_dir)
        .env("TEST_CARGO_LOG", &fixture.log_file)
        .args([
            "mobile-test",
            "--platform",
            "android",
            "--components",
            "alert_dialog,diff",
            "--suite",
            "all",
            "--config",
            fixture.config_path.to_str().expect("utf8 path"),
            "--dry-run",
        ])
        .output()
        .expect("run dry-run");
    assert!(
        dry.status.success(),
        "{}",
        String::from_utf8_lossy(&dry.stderr)
    );
    let dry_stdout = String::from_utf8_lossy(&dry.stdout);
    assert!(dry_stdout.contains("alert_dialog_live::android::"));
    assert!(dry_stdout.contains("alert_dialog::android::"));
    assert!(dry_stdout.contains("diff::android::"));
    assert!(!fixture.log_file.exists(), "dry-run must not execute cargo");

    let run_ok = Command::new(env!("CARGO_BIN_EXE_foundation-ci"))
        .current_dir(&fixture.root)
        .env("EWE_MOBILE_TEST_CARGO_BIN", &fixture.fake_cargo)
        .env("EWE_MOBILE_TEST_LOCK_DIR", &fixture.lock_dir)
        .env("TEST_CARGO_LOG", &fixture.log_file)
        .args([
            "task",
            "run",
            "ci:mobile-test",
            "--platform",
            "android",
            "--components",
            "alert_dialog,diff",
            "--suite",
            "all",
            "--device",
            "emulator-5558",
            "--config",
            fixture.config_path.to_str().expect("utf8 path"),
        ])
        .output()
        .expect("run ci:mobile-test");
    assert!(
        run_ok.status.success(),
        "{}",
        String::from_utf8_lossy(&run_ok.stderr)
    );

    let logged = fs::read_to_string(&fixture.log_file).expect("read cargo log");
    let lines: Vec<&str> = logged.lines().collect();
    assert_eq!(lines.len(), 4);
    assert_eq!(
        lines[0],
        "ENV=emulator-5558 ARGS=test --offline --locked --profile uat -p component_explorer --features server,android-acceptance --test acceptance -- alert_dialog_live::android:: --test-threads=1"
    );
    assert_eq!(
        lines[1],
        "ENV=emulator-5558 ARGS=test --offline --locked --profile uat -p component_explorer --features server,android-acceptance --test acceptance -- diff::android:: --test-threads=1"
    );
    assert_eq!(
        lines[2],
        "ENV=emulator-5558 ARGS=test --offline --locked --profile uat -p component_explorer --features server,android-visuals --test visuals -- alert_dialog::android:: --test-threads=1"
    );
    assert_eq!(
        lines[3],
        "ENV=emulator-5558 ARGS=test --offline --locked --profile uat -p component_explorer --features server,android-visuals --test visuals -- diff::android:: --test-threads=1"
    );

    let stdout_ok = String::from_utf8_lossy(&run_ok.stdout);
    assert!(stdout_ok.contains("Total: 4 passed, 0 failed"));
}

#[cfg(unix)]
#[test]
fn fail_fast_stops_while_default_prints_full_summary_table() {
    use std::process::Command;

    let fixture = setup_fake_cargo_fixture();
    let fail_marker = fixture.root.join("fail-diff");
    fs::write(&fail_marker, "").expect("write marker");

    let run_fail = Command::new(env!("CARGO_BIN_EXE_foundation-ci"))
        .current_dir(&fixture.root)
        .env("EWE_MOBILE_TEST_CARGO_BIN", &fixture.fake_cargo)
        .env("EWE_MOBILE_TEST_LOCK_DIR", &fixture.lock_dir)
        .env("TEST_CARGO_LOG", &fixture.log_file)
        .env("TEST_FAIL_MARKER", &fail_marker)
        .args([
            "mobile-test",
            "--platform",
            "android",
            "--components",
            "diff,editor",
            "--suite",
            "acceptance",
            "--config",
            fixture.config_path.to_str().expect("utf8 path"),
        ])
        .output()
        .expect("run failing non-fail-fast");
    assert!(!run_fail.status.success());
    let fail_stdout = String::from_utf8_lossy(&run_fail.stdout);
    assert!(fail_stdout.contains("diff"));
    assert!(fail_stdout.contains("FAIL"));
    assert!(fail_stdout.contains("editor"));
    assert!(fail_stdout.contains("PASS"));
    assert!(fail_stdout.contains("Total: 1 passed, 1 failed"));

    fs::remove_file(&fixture.log_file).expect("clear log");
    let run_fast = Command::new(env!("CARGO_BIN_EXE_foundation-ci"))
        .current_dir(&fixture.root)
        .env("EWE_MOBILE_TEST_CARGO_BIN", &fixture.fake_cargo)
        .env("EWE_MOBILE_TEST_LOCK_DIR", &fixture.lock_dir)
        .env("TEST_CARGO_LOG", &fixture.log_file)
        .env("TEST_FAIL_MARKER", &fail_marker)
        .args([
            "mobile-test",
            "--platform",
            "android",
            "--components",
            "diff,editor",
            "--suite",
            "acceptance",
            "--fail-fast",
            "--config",
            fixture.config_path.to_str().expect("utf8 path"),
        ])
        .output()
        .expect("run fail-fast");
    assert!(!run_fast.status.success());
    let fast_lines: Vec<String> = fs::read_to_string(&fixture.log_file)
        .expect("read log")
        .lines()
        .map(str::to_owned)
        .collect();
    assert_eq!(fast_lines.len(), 1);
    assert!(fast_lines[0].contains("diff::android::"));
}

#[cfg(unix)]
#[test]
fn same_device_runs_serialize_without_overlapping_execution() {
    use std::process::Command;

    let temp = tempfile::tempdir().expect("temp dir");
    let root = temp.path();
    let config_path = root.join("mobile-tests.yaml");
    fs::copy(workspace_mobile_config_path(), &config_path).expect("copy config");

    let trace_file = root.join("trace.log");
    let lock_dir = root.join("locks");
    let fake_cargo = root.join("fake-cargo");
    write_executable(
        &fake_cargo,
        r#"#!/bin/sh
set -eu
echo "ENTER $TEST_RUN_ID" >> "$TEST_TRACE_FILE"
sleep 0.2
echo "LEAVE $TEST_RUN_ID" >> "$TEST_TRACE_FILE"
"#,
    );

    let spawn = |run_id: &str| {
        Command::new(env!("CARGO_BIN_EXE_foundation-ci"))
            .current_dir(root)
            .env("EWE_MOBILE_TEST_CARGO_BIN", &fake_cargo)
            .env("EWE_MOBILE_TEST_LOCK_DIR", &lock_dir)
            .env("TEST_TRACE_FILE", &trace_file)
            .env("TEST_RUN_ID", run_id)
            .args([
                "mobile-test",
                "--platform",
                "android",
                "--device",
                "emulator-5554",
                "--components",
                "diff",
                "--suite",
                "acceptance",
                "--config",
                config_path.to_str().expect("utf8 path"),
            ])
            .spawn()
            .expect("spawn child")
    };

    let child_a = spawn("run-a");
    let child_b = spawn("run-b");
    let out_a = child_a.wait_with_output().expect("wait child A");
    let out_b = child_b.wait_with_output().expect("wait child B");

    assert!(
        out_a.status.success(),
        "{}",
        String::from_utf8_lossy(&out_a.stderr)
    );
    assert!(
        out_b.status.success(),
        "{}",
        String::from_utf8_lossy(&out_b.stderr)
    );

    let trace = fs::read_to_string(&trace_file).expect("read trace file");
    let events: Vec<&str> = trace.lines().collect();
    assert_eq!(events.len(), 4, "trace:\n{trace}");

    let first_id = events[0].strip_prefix("ENTER ").expect("first line ENTER");
    assert_eq!(
        events[1],
        format!("LEAVE {first_id}"),
        "overlap detected:\n{trace}"
    );
    let second_id = events[2].strip_prefix("ENTER ").expect("third line ENTER");
    assert_ne!(first_id, second_id);
    assert_eq!(
        events[3],
        format!("LEAVE {second_id}"),
        "overlap detected:\n{trace}"
    );
}

#[cfg(unix)]
#[test]
fn different_device_runs_acquire_separate_locks_in_parallel() {
    use std::process::Command;

    let temp = tempfile::tempdir().expect("temp dir");
    let root = temp.path();
    let config_path = root.join("mobile-tests.yaml");
    fs::copy(workspace_mobile_config_path(), &config_path).expect("copy config");

    let lock_dir = root.join("locks");
    let barrier_dir = root.join("barrier");
    fs::create_dir_all(&barrier_dir).expect("create barrier dir");

    let fake_cargo = root.join("fake-cargo");
    write_executable(
        &fake_cargo,
        r#"#!/bin/sh
set -eu
touch "$TEST_BARRIER_DIR/ready-$EWE_ANDROID_SERIAL"
i=0
while [ "$i" -lt 80 ]; do
  if [ -f "$TEST_BARRIER_DIR/ready-emulator-5554" ] && [ -f "$TEST_BARRIER_DIR/ready-emulator-5556" ]; then
    exit 0
  fi
  sleep 0.05
  i=$((i + 1))
done
echo "Timed out waiting for parallel device execution" >&2
exit 99
"#,
    );

    let spawn = |device: &str| {
        Command::new(env!("CARGO_BIN_EXE_foundation-ci"))
            .current_dir(root)
            .env("EWE_MOBILE_TEST_CARGO_BIN", &fake_cargo)
            .env("EWE_MOBILE_TEST_LOCK_DIR", &lock_dir)
            .env("TEST_BARRIER_DIR", &barrier_dir)
            .args([
                "mobile-test",
                "--platform",
                "android",
                "--device",
                device,
                "--components",
                "diff",
                "--suite",
                "acceptance",
                "--config",
                config_path.to_str().expect("utf8 path"),
            ])
            .spawn()
            .expect("spawn child")
    };

    let child_a = spawn("emulator-5554");
    let child_b = spawn("emulator-5556");
    let out_a = child_a.wait_with_output().expect("wait child A");
    let out_b = child_b.wait_with_output().expect("wait child B");

    assert!(
        out_a.status.success(),
        "{}",
        String::from_utf8_lossy(&out_a.stderr)
    );
    assert!(
        out_b.status.success(),
        "{}",
        String::from_utf8_lossy(&out_b.stderr)
    );
}
