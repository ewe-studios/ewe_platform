//! Integration tests for serialized mobile test planning and device locking.

use foundation_ci::mobile_test::{
    check_lock_owner_liveness, device_lock_path, inspect_lock_file,
    parse_test_executable_from_cargo_json, validate_adb_state_output, validate_simctl_devices_json,
    DeviceLockRecord, LockLiveness, MobilePlatform, MobileRunReport, MobileSuite, MobileTestConfig,
    MobileTestsConfig, PlanRequest, SuiteSelection,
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
        .env("EWE_MOBILE_TEST_SKIP_PREFLIGHT", "1")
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
    assert!(dry_stdout.contains("--no-run"));
    assert!(dry_stdout.contains("alert_dialog_live::android::"));
    assert!(dry_stdout.contains("alert_dialog::android::"));
    assert!(dry_stdout.contains("diff::android::"));
    assert!(!fixture.log_file.exists(), "dry-run must not execute cargo");

    let run_ok = Command::new(env!("CARGO_BIN_EXE_foundation-ci"))
        .current_dir(&fixture.root)
        .env("EWE_MOBILE_TEST_CARGO_BIN", &fixture.fake_cargo)
        .env("EWE_MOBILE_TEST_LOCK_DIR", &fixture.lock_dir)
        .env("EWE_MOBILE_TEST_SKIP_PREFLIGHT", "1")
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
            "--no-prebuild",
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
        .env("EWE_MOBILE_TEST_SKIP_PREFLIGHT", "1")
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
            "--no-prebuild",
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
        .env("EWE_MOBILE_TEST_SKIP_PREFLIGHT", "1")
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
            "--no-prebuild",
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
            .env("EWE_MOBILE_TEST_SKIP_PREFLIGHT", "1")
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
                "--no-prebuild",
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
            .env("EWE_MOBILE_TEST_SKIP_PREFLIGHT", "1")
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
                "--no-prebuild",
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

#[test]
fn runner_config_builders_and_validation_enforce_limits() {
    let cfg = MobileTestConfig::default()
        .with_step_timeout_seconds(120)
        .with_step_retries(2)
        .with_retry_delay_millis(250)
        .with_prebuild(true)
        .with_preflight(true)
        .with_preflight_timeout_seconds(10)
        .with_diagnostic_tail_lines(20)
        .with_diagnostic_line_bytes(256)
        .with_prebuild_line_bytes(4096);
    assert_eq!(cfg.step_timeout_seconds, 120);
    assert_eq!(cfg.step_retries, 2);
    assert_eq!(cfg.retry_delay_millis, 250);
    assert!(cfg.prebuild);
    assert!(cfg.preflight);
    assert_eq!(cfg.preflight_timeout_seconds, 10);
    assert_eq!(cfg.diagnostic_tail_lines, 20);
    assert_eq!(cfg.diagnostic_line_bytes, 256);
    assert_eq!(cfg.prebuild_line_bytes, 4096);

    let zero_timeout = "runner:\n  step_timeout_seconds: 0\ndefaults: {}\nsuites: {}\ngroups: {}\n";
    let err = MobileTestsConfig::from_yaml_str(zero_timeout)
        .expect_err("zero step_timeout_seconds must fail");
    assert!(err.to_string().contains("step_timeout_seconds"));

    let zero_prebuild_line =
        "runner:\n  prebuild_line_bytes: 0\ndefaults: {}\nsuites: {}\ngroups: {}\n";
    let err_line = MobileTestsConfig::from_yaml_str(zero_prebuild_line)
        .expect_err("zero prebuild_line_bytes must fail");
    assert!(err_line.to_string().contains("prebuild_line_bytes"));
}

#[cfg(unix)]
#[test]
fn lock_records_pid_and_lstart_and_detects_stale_or_recycled_pid() {
    use std::process::Command;

    let current = DeviceLockRecord::current_process();
    assert_eq!(current.pid, std::process::id());
    assert!(
        current.lstart.is_some(),
        "current process should resolve lstart on Unix"
    );
    assert_eq!(check_lock_owner_liveness(&current), LockLiveness::Alive);

    let formatted = current.format();
    let parsed = DeviceLockRecord::parse(&formatted).expect("parse lock record");
    assert_eq!(parsed, current);

    let dead = DeviceLockRecord {
        pid: 99_999_999,
        lstart: Some("Mon Jan 01 00:00:00 1990".to_owned()),
    };
    assert_eq!(check_lock_owner_liveness(&dead), LockLiveness::Dead);
    assert!(check_lock_owner_liveness(&dead).is_stale());

    let recycled = DeviceLockRecord {
        pid: std::process::id(),
        lstart: Some("Mon Jan 01 00:00:00 1990".to_owned()),
    };
    assert!(matches!(
        check_lock_owner_liveness(&recycled),
        LockLiveness::RecycledPid { .. }
    ));
    assert!(check_lock_owner_liveness(&recycled).is_stale());

    let fixture = setup_fake_cargo_fixture();
    fs::create_dir_all(&fixture.lock_dir).expect("create lock dir");
    let lock_path = device_lock_path(&fixture.lock_dir, MobilePlatform::Android, "emulator-5554");
    fs::write(&lock_path, recycled.format()).expect("seed recycled lock file");

    let run = Command::new(env!("CARGO_BIN_EXE_foundation-ci"))
        .current_dir(&fixture.root)
        .env("EWE_MOBILE_TEST_CARGO_BIN", &fixture.fake_cargo)
        .env("EWE_MOBILE_TEST_LOCK_DIR", &fixture.lock_dir)
        .env("EWE_MOBILE_TEST_SKIP_PREFLIGHT", "1")
        .env("TEST_CARGO_LOG", &fixture.log_file)
        .args([
            "mobile-test",
            "--platform",
            "android",
            "--components",
            "diff",
            "--suite",
            "acceptance",
            "--no-prebuild",
            "--config",
            fixture.config_path.to_str().expect("utf8 path"),
        ])
        .output()
        .expect("run against recycled lock file");
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );

    let updated = inspect_lock_file(&lock_path)
        .expect("inspect updated lock")
        .expect("lock record present");
    assert_ne!(updated.pid, std::process::id());
    assert!(updated.lstart.is_some());
}

#[cfg(unix)]
#[test]
fn lock_waits_without_unlinking_when_holder_has_file_lock() {
    use std::{
        fs::OpenOptions, io::Write, os::unix::fs::MetadataExt, process::Command, thread,
        time::Duration,
    };

    let fixture = setup_fake_cargo_fixture();
    fs::create_dir_all(&fixture.lock_dir).expect("create lock dir");
    let lock_path = device_lock_path(&fixture.lock_dir, MobilePlatform::Android, "emulator-5554");

    let mut held_lock = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(true)
        .open(&lock_path)
        .expect("open held lock");
    held_lock.try_lock().expect("acquire exclusive file lock");
    held_lock
        .write_all(b"pid=99999999\nlstart=Mon Jan 01 00:00:00 1990\n")
        .expect("write stale metadata while holding lock");
    held_lock.flush().expect("flush held lock");
    let initial_inode = fs::metadata(&lock_path).expect("initial metadata").ino();

    let child = Command::new(env!("CARGO_BIN_EXE_foundation-ci"))
        .current_dir(&fixture.root)
        .env("EWE_MOBILE_TEST_CARGO_BIN", &fixture.fake_cargo)
        .env("EWE_MOBILE_TEST_LOCK_DIR", &fixture.lock_dir)
        .env("EWE_MOBILE_TEST_SKIP_PREFLIGHT", "1")
        .env("TEST_CARGO_LOG", &fixture.log_file)
        .args([
            "mobile-test",
            "--platform",
            "android",
            "--components",
            "diff",
            "--suite",
            "acceptance",
            "--no-prebuild",
            "--config",
            fixture.config_path.to_str().expect("utf8 path"),
        ])
        .spawn()
        .expect("spawn waiting runner");

    thread::sleep(Duration::from_millis(200));
    assert!(
        !fixture.log_file.exists(),
        "waiting runner must not execute while lock is held"
    );
    let during_wait_inode = fs::metadata(&lock_path).expect("wait metadata").ino();
    assert_eq!(
        during_wait_inode, initial_inode,
        "waiting runner must never unlink a locked file"
    );

    drop(held_lock);
    let out = child.wait_with_output().expect("wait for runner");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        fixture.log_file.exists(),
        "runner must execute after unlock"
    );
    let final_inode = fs::metadata(&lock_path).expect("final metadata").ino();
    assert_eq!(final_inode, initial_inode);

    let updated = inspect_lock_file(&lock_path)
        .expect("inspect updated lock")
        .expect("lock record present");
    assert_ne!(updated.pid, 99_999_999);
    assert!(updated.lstart.is_some());
}

#[cfg(unix)]
fn write_prebuild_fake_cargo(path: &Path, fake_bin: &Path) {
    write_executable(
        path,
        &format!(
            r#"#!/bin/sh
set -eu
echo "CARGO ARGS=$*" >> "$TEST_CARGO_LOG"
target_name=""
prev=""
for arg in "$@"; do
  if [ "$prev" = "--test" ]; then
    target_name="$arg"
  fi
  prev="$arg"
done
printf '{{"reason":"compiler-artifact","target":{{"name":"%s","kind":["test"]}},"profile":{{"test":true}},"executable":"{}"}}\n' "$target_name"
"#,
            fake_bin.display()
        ),
    );
}

#[cfg(unix)]
#[test]
fn prebuild_once_runs_compiled_binary_directly_without_repeated_cargo_calls() {
    use std::process::Command;

    let sample_json = concat!(
        "{\"reason\":\"compiler-artifact\",\"target\":{\"name\":\"other\",\"kind\":[\"lib\"]},\"executable\":null}\n",
        "{\"reason\":\"compiler-artifact\",\"target\":{\"name\":\"acceptance\",\"kind\":[\"test\"]},\"profile\":{\"test\":true},\"executable\":\"/tmp/acceptance-abc\"}\n"
    );
    assert_eq!(
        parse_test_executable_from_cargo_json(sample_json, "acceptance"),
        Some(PathBuf::from("/tmp/acceptance-abc"))
    );

    let temp = tempfile::tempdir().expect("temp dir");
    let root = temp.path();
    let config_path = root.join("mobile-tests.yaml");
    fs::copy(workspace_mobile_config_path(), &config_path).expect("copy config");

    let cargo_log = root.join("cargo.log");
    let bin_log = root.join("bin.log");
    let lock_dir = root.join("locks");
    let fake_bin = root.join("fake-test-bin");
    write_executable(
        &fake_bin,
        r#"#!/bin/sh
set -eu
echo "BIN ENV=$EWE_ANDROID_SERIAL ARGS=$*" >> "$TEST_BIN_LOG"
"#,
    );

    let fake_cargo = root.join("fake-cargo");
    write_prebuild_fake_cargo(&fake_cargo, &fake_bin);

    let run = Command::new(env!("CARGO_BIN_EXE_foundation-ci"))
        .current_dir(root)
        .env("EWE_MOBILE_TEST_CARGO_BIN", &fake_cargo)
        .env("EWE_MOBILE_TEST_LOCK_DIR", &lock_dir)
        .env("EWE_MOBILE_TEST_SKIP_PREFLIGHT", "1")
        .env("TEST_CARGO_LOG", &cargo_log)
        .env("TEST_BIN_LOG", &bin_log)
        .args([
            "mobile-test",
            "--platform",
            "android",
            "--components",
            "alert_dialog,diff",
            "--suite",
            "all",
            "--device",
            "emulator-5558",
            "--config",
            config_path.to_str().expect("utf8 path"),
        ])
        .output()
        .expect("run prebuilt mobile tests");
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );

    let cargo_lines: Vec<String> = fs::read_to_string(&cargo_log)
        .expect("read cargo log")
        .lines()
        .map(str::to_owned)
        .collect();
    assert_eq!(
        cargo_lines.len(),
        2,
        "cargo log:\n{}",
        cargo_lines.join("\n")
    );
    assert!(cargo_lines[0].contains("--test acceptance") && cargo_lines[0].contains("--no-run"));
    assert!(cargo_lines[1].contains("--test visuals") && cargo_lines[1].contains("--no-run"));

    let bin_lines: Vec<String> = fs::read_to_string(&bin_log)
        .expect("read bin log")
        .lines()
        .map(str::to_owned)
        .collect();
    assert_eq!(
        bin_lines,
        vec![
            "BIN ENV=emulator-5558 ARGS=alert_dialog_live::android:: --test-threads=1",
            "BIN ENV=emulator-5558 ARGS=diff::android:: --test-threads=1",
            "BIN ENV=emulator-5558 ARGS=alert_dialog::android:: --test-threads=1",
            "BIN ENV=emulator-5558 ARGS=diff::android:: --test-threads=1",
        ]
    );
}

#[cfg(unix)]
#[test]
fn report_json_retries_pass_and_record_flaky_count() {
    use std::process::Command;

    let temp = tempfile::tempdir().expect("temp dir");
    let root = temp.path();
    let config_path = root.join("mobile-tests.yaml");
    fs::copy(workspace_mobile_config_path(), &config_path).expect("copy config");

    let lock_dir = root.join("locks");
    let attempt_file = root.join("attempts.txt");
    let retry_report_path = root.join("reports/retry-report.json");
    let flaky_cargo = root.join("flaky-cargo");
    write_executable(
        &flaky_cargo,
        r#"#!/bin/sh
set -eu
count=0
if [ -f "$TEST_ATTEMPT_FILE" ]; then
  count=$(cat "$TEST_ATTEMPT_FILE")
fi
count=$((count + 1))
echo "$count" > "$TEST_ATTEMPT_FILE"
if [ "$count" -eq 1 ]; then
  echo "transient adb transport hiccup" >&2
  exit 42
fi
echo "passed on retry"
"#,
    );

    let retry_run = Command::new(env!("CARGO_BIN_EXE_foundation-ci"))
        .current_dir(root)
        .env("EWE_MOBILE_TEST_CARGO_BIN", &flaky_cargo)
        .env("EWE_MOBILE_TEST_LOCK_DIR", &lock_dir)
        .env("EWE_MOBILE_TEST_SKIP_PREFLIGHT", "1")
        .env("TEST_ATTEMPT_FILE", &attempt_file)
        .args([
            "mobile-test",
            "--platform",
            "android",
            "--components",
            "diff",
            "--suite",
            "acceptance",
            "--no-prebuild",
            "--retries",
            "1",
            "--report-json",
            retry_report_path.to_str().expect("utf8 path"),
            "--config",
            config_path.to_str().expect("utf8 path"),
        ])
        .output()
        .expect("run retry test");
    assert!(
        retry_run.status.success(),
        "{}",
        String::from_utf8_lossy(&retry_run.stderr)
    );

    let retry_report: MobileRunReport =
        serde_json::from_str(&fs::read_to_string(&retry_report_path).expect("read retry json"))
            .expect("parse retry json");
    assert_eq!(retry_report.total_passed, 1);
    assert_eq!(retry_report.total_failed, 0);
    assert_eq!(retry_report.total_flaky_passed, 1);
    assert_eq!(retry_report.platforms[0].steps[0].attempts, 2);
    assert!(retry_report.platforms[0].steps[0].passed);
}

#[cfg(unix)]
#[test]
fn report_json_timeout_captures_diagnostic_tail() {
    use std::process::Command;

    let temp = tempfile::tempdir().expect("temp dir");
    let root = temp.path();
    let config_path = root.join("mobile-tests.yaml");
    fs::copy(workspace_mobile_config_path(), &config_path).expect("copy config");

    let lock_dir = root.join("locks");
    let timeout_report_path = root.join("reports/timeout-report.json");
    let slow_cargo = root.join("slow-cargo");
    write_executable(
        &slow_cargo,
        r#"#!/bin/sh
echo "starting hung step" >&2
sleep 10
"#,
    );

    let timeout_run = Command::new(env!("CARGO_BIN_EXE_foundation-ci"))
        .current_dir(root)
        .env("EWE_MOBILE_TEST_CARGO_BIN", &slow_cargo)
        .env("EWE_MOBILE_TEST_LOCK_DIR", &lock_dir)
        .env("EWE_MOBILE_TEST_SKIP_PREFLIGHT", "1")
        .args([
            "mobile-test",
            "--platform",
            "android",
            "--components",
            "diff",
            "--suite",
            "acceptance",
            "--no-prebuild",
            "--step-timeout-seconds",
            "2",
            "--report-json",
            timeout_report_path.to_str().expect("utf8 path"),
            "--config",
            config_path.to_str().expect("utf8 path"),
        ])
        .output()
        .expect("run timeout test");
    assert!(!timeout_run.status.success());

    let timeout_report: MobileRunReport =
        serde_json::from_str(&fs::read_to_string(&timeout_report_path).expect("read timeout json"))
            .expect("parse timeout json");
    assert_eq!(timeout_report.total_passed, 0);
    assert_eq!(timeout_report.total_failed, 1);
    let step = &timeout_report.platforms[0].steps[0];
    assert!(step.timed_out);
    assert!(!step.passed);
    assert!(step
        .diagnostic_tail
        .iter()
        .any(|line| line.contains("starting hung step")));
}

#[test]
fn device_preflight_parsers_validate_adb_and_simctl_output() {
    assert!(validate_adb_state_output("emulator-5554", "device\n").is_ok());
    assert!(validate_adb_state_output("emulator-5554", "offline\n").is_err());

    let simctl_json = r#"{
      "devices": {
        "com.apple.CoreSimulator.SimRuntime.iOS-18-0": [
          { "udid": "SIM-BOOTED", "name": "iPhone 16", "state": "Booted" },
          { "udid": "SIM-OFF", "name": "iPhone 16 Pro", "state": "Shutdown" }
        ]
      }
    }"#;
    assert!(validate_simctl_devices_json("SIM-BOOTED", simctl_json).is_ok());
    assert!(validate_simctl_devices_json("booted", simctl_json).is_ok());
    assert!(validate_simctl_devices_json("SIM-OFF", simctl_json).is_err());
    assert!(validate_simctl_devices_json("SIM-MISSING", simctl_json).is_err());
}

#[cfg(unix)]
#[test]
fn device_preflight_fails_fast_for_offline_android_and_shutdown_ios() {
    use std::process::Command;

    let simctl_json = r#"{
      "devices": {
        "com.apple.CoreSimulator.SimRuntime.iOS-18-0": [
          { "udid": "SIM-OFF", "name": "iPhone 16 Pro", "state": "Shutdown" }
        ]
      }
    }"#;

    let fixture = setup_fake_cargo_fixture();
    let bad_adb = fixture.root.join("bad-adb");
    write_executable(&bad_adb, "#!/bin/sh\necho offline\nexit 1\n");

    let fail_android = Command::new(env!("CARGO_BIN_EXE_foundation-ci"))
        .current_dir(&fixture.root)
        .env("EWE_MOBILE_TEST_CARGO_BIN", &fixture.fake_cargo)
        .env("EWE_MOBILE_TEST_ADB_BIN", &bad_adb)
        .env("EWE_MOBILE_TEST_LOCK_DIR", &fixture.lock_dir)
        .env("TEST_CARGO_LOG", &fixture.log_file)
        .args([
            "mobile-test",
            "--platform",
            "android",
            "--components",
            "diff",
            "--suite",
            "acceptance",
            "--no-prebuild",
            "--config",
            fixture.config_path.to_str().expect("utf8 path"),
        ])
        .output()
        .expect("run android preflight fail");
    assert!(!fail_android.status.success());
    assert!(
        !fixture.log_file.exists(),
        "cargo must not run when preflight fails"
    );
    assert!(String::from_utf8_lossy(&fail_android.stderr).contains("preflight"));

    let good_adb = fixture.root.join("good-adb");
    write_executable(&good_adb, "#!/bin/sh\necho device\n");
    let ok_android = Command::new(env!("CARGO_BIN_EXE_foundation-ci"))
        .current_dir(&fixture.root)
        .env("EWE_MOBILE_TEST_CARGO_BIN", &fixture.fake_cargo)
        .env("EWE_MOBILE_TEST_ADB_BIN", &good_adb)
        .env("EWE_MOBILE_TEST_LOCK_DIR", &fixture.lock_dir)
        .env("TEST_CARGO_LOG", &fixture.log_file)
        .args([
            "mobile-test",
            "--platform",
            "android",
            "--components",
            "diff",
            "--suite",
            "acceptance",
            "--no-prebuild",
            "--config",
            fixture.config_path.to_str().expect("utf8 path"),
        ])
        .output()
        .expect("run android preflight ok");
    assert!(
        ok_android.status.success(),
        "{}",
        String::from_utf8_lossy(&ok_android.stderr)
    );

    let bad_xcrun = fixture.root.join("bad-xcrun");
    write_executable(
        &bad_xcrun,
        &format!(
            r"#!/bin/sh
cat <<'EOF'
{simctl_json}
EOF
"
        ),
    );
    let fail_ios = Command::new(env!("CARGO_BIN_EXE_foundation-ci"))
        .current_dir(&fixture.root)
        .env("EWE_MOBILE_TEST_CARGO_BIN", &fixture.fake_cargo)
        .env("EWE_MOBILE_TEST_XCRUN_BIN", &bad_xcrun)
        .env("EWE_MOBILE_TEST_LOCK_DIR", &fixture.lock_dir)
        .env("TEST_CARGO_LOG", &fixture.log_file)
        .args([
            "mobile-test",
            "--platform",
            "ios",
            "--device",
            "SIM-OFF",
            "--components",
            "diff",
            "--suite",
            "acceptance",
            "--no-prebuild",
            "--config",
            fixture.config_path.to_str().expect("utf8 path"),
        ])
        .output()
        .expect("run ios preflight fail");
    assert!(!fail_ios.status.success());
    assert!(String::from_utf8_lossy(&fail_ios.stderr).contains("xcrun simctl boot"));
}
