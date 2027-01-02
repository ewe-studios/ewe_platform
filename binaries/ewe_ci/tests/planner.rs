//! Exercise the installed command paths in a small independent workspace.
mod examples;
use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

fn write(root: &Path, name: &str, body: &str) {
    let path = root.join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, body).unwrap();
}
fn command(root: &Path, program: &str, args: &[&str]) -> Output {
    Command::new(program)
        .current_dir(root)
        .args(args)
        .env_remove("CI_PACKAGES")
        .env_remove("CI_BASE_SHA")
        .env_remove("CI_HEAD_SHA")
        .env_remove("GITHUB_ACTIONS")
        .env_remove("GITHUB_BASE_REF")
        .env_remove("GITHUB_STEP_SUMMARY")
        .env("GITHUB_OUTPUT", root.join("output"))
        .output()
        .unwrap()
}
fn fixture() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    write_fixture(dir.path());
    dir
}

fn write_fixture(root: &Path) {
    write(
        root,
        "Cargo.toml",
        "[workspace]\nresolver='2'\nmembers=['core','app']\n",
    );
    write(
        root,
        "core/Cargo.toml",
        "[package]\nname='tiny-core'\nversion='0.1.0'\nedition='2021'\n[features]\nlinux=[]\n",
    );
    write(root, "core/src/lib.rs", "");
    write(
        root,
        "app/Cargo.toml",
        "[package]\nname='tiny-app'\nversion='0.1.0'\nedition='2021'\n[dependencies]\ntiny-core={path='../core'}\n",
    );
    write(root, "app/src/lib.rs", "");
    write(
        root,
        "ci/packages.toml",
        "[defaults]\nlinux-only-features=['linux']\nmacos-shards=1\n[packages.tiny-core]\nruns=['','linux']\n[packages.tiny-app]\nwindows-tests='none'\nwindows-reason='missing test tool'\n",
    );
}

#[test]
fn plan_writes_counts_and_respects_platform_settings() {
    let f = fixture();
    let root = f.path();
    let result = command(
        root,
        env!("CARGO_BIN_EXE_foundation-ci"),
        &["plan", "--packages", "tiny-core,tiny-app"],
    );
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let matrix: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(matrix["include"][0]["package"], "tiny-app");
    let output = fs::read_to_string(root.join("output")).unwrap();
    let keys: std::collections::BTreeMap<_, _> =
        output.lines().map(|l| l.split_once('=').unwrap()).collect();
    assert_eq!(keys["macos-count"], "2");
    assert_eq!(keys["windows-count"], "1");
    let mac: serde_json::Value = serde_json::from_str(keys["macos-matrix"]).unwrap();
    assert_eq!(mac["include"][0]["packages"], "tiny-app tiny-core");
    assert_eq!(mac["include"][0]["weight"], 2);
}

#[test]
fn desktop_phase_runs_explicit_cargo_target_only() {
    let fixture = fixture();
    let root = fixture.path();
    write(
        root,
        "core/Cargo.toml",
        "[package]\nname='tiny-core'\nversion='0.1.0'\nedition='2021'\n\
         [features]\ndisplay=[]\n\
         [[test]]\nname='screen'\npath='tests/screen.rs'\ntest=false\n",
    );
    write(
        root,
        "core/tests/screen.rs",
        "#[test]\nfn required_display_feature() { assert!(cfg!(feature = \"display\")); }",
    );
    write(
        root,
        "core/tests/ordinary.rs",
        "#[test]\nfn ordinary_case() { panic!(\"ordinary test ran in desktop phase\"); }",
    );
    write(
        root,
        "ci/packages.toml",
        "[packages.tiny-core]\ndesktop-tests=[{target='screen',features=['display']}]\n",
    );
    let binary = env!("CARGO_BIN_EXE_foundation-ci");
    let plan = command(root, binary, &["plan", "--packages", "tiny-core,tiny-app"]);
    assert!(plan.status.success(), "{plan:?}");
    let outputs = fs::read_to_string(root.join("output")).unwrap();
    assert!(outputs
        .lines()
        .any(|line| line == "desktop-packages=tiny-core"));

    let run = command(
        root,
        binary,
        &[
            "run",
            "tiny-core",
            "--profile",
            "dev",
            "--step",
            "desktop-test",
        ],
    );
    assert!(run.status.success(), "{run:?}");
    assert!(String::from_utf8_lossy(&run.stdout).contains("required_display_feature ... ok"));
}

#[test]
fn desktop_headless_phase_runs_explicit_cargo_target_in_parallel() {
    let fixture = fixture();
    let root = fixture.path();
    write(
        root,
        "core/Cargo.toml",
        "[package]\nname='tiny-core'\nversion='0.1.0'\nedition='2021'\n\
         [features]\nheadless=[]\n\
         [[test]]\nname='simulated'\npath='tests/simulated.rs'\ntest=false\n",
    );
    write(
        root,
        "core/tests/simulated.rs",
        "#[test]\nfn required_headless_feature() { assert!(cfg!(feature = \"headless\")); }",
    );
    write(
        root,
        "core/tests/ordinary.rs",
        "#[test]\nfn ordinary_case() { panic!(\"ordinary test ran in desktop headless phase\"); }",
    );
    write(
        root,
        "ci/packages.toml",
        "[packages.tiny-core]\ndesktop-headless-tests=[{target='simulated',features=['headless']}]\n",
    );
    let binary = env!("CARGO_BIN_EXE_foundation-ci");
    let plan = command(root, binary, &["plan", "--packages", "tiny-core,tiny-app"]);
    assert!(plan.status.success(), "{plan:?}");
    let outputs = fs::read_to_string(root.join("output")).unwrap();
    assert!(outputs
        .lines()
        .any(|line| line == "desktop-headless-packages=tiny-core"));
    assert!(outputs.lines().any(|line| line == "desktop-packages="));

    let run = command(
        root,
        binary,
        &[
            "run",
            "tiny-core",
            "--profile",
            "dev",
            "--step",
            "desktop-headless-test",
        ],
    );
    assert!(run.status.success(), "{run:?}");
    assert!(String::from_utf8_lossy(&run.stdout).contains("required_headless_feature ... ok"));
}

#[cfg(target_os = "linux")]
#[test]
fn cargo_can_start_rustdoc_after_the_runner_file_is_removed() {
    let fixture = fixture();
    let root = fixture.path();
    let runner = root.join("foundation-ci");
    fs::copy(env!("CARGO_BIN_EXE_foundation-ci"), &runner).unwrap();
    write(
        root,
        "ci/packages.toml",
        "[packages.tiny-core]\nruns=['']\n",
    );
    write(
        root,
        "core/build.rs",
        &format!("fn main() {{ std::fs::remove_file({runner:?}).unwrap(); }}"),
    );
    write(
        root,
        "core/src/lib.rs",
        "/// ```\n/// assert_eq!(tiny_core::answer(), 42);\n/// ```\n\
         pub fn answer() -> u32 { 42 }\n",
    );
    let run = command(
        root,
        runner.to_str().unwrap(),
        &["run", "tiny-core", "--profile", "dev", "--step", "test"],
    );
    assert!(!runner.exists(), "the build removed the running executable");
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert!(String::from_utf8_lossy(&run.stdout).contains("1 passed"));
}

/// A wasm group package sets `test = "off"` because its checks are the recipe
/// build and clippy steps. The shard must still select it, so the macOS job
/// runs those steps (issue #1461). A plain `test = "off"` package stays out.
#[test]
fn plan_selects_a_wasm_group_with_test_off_for_the_build() {
    let f = fixture();
    let root = f.path();
    write(
        root,
        "ci/packages.toml",
        "[defaults]\nmacos-shards=1\n\
         [packages.tiny-core]\n\
         [packages.tiny-app]\n\
         [groups.wasm-group]\nmanifests=['wasm-group/Cargo.toml']\nrecipe='example-applications'\nbuild-members=[]\n\
         [packages.wasm-group]\ntest='off'\nfmt='off'\nclippy='off'\nbuild='enforce'\n\
         windows-tests='none'\nwindows-reason='needs the Windows wasm toolchain'\n\
         [groups.contract]\ndirectory='contract'\nrecipe='manifest-contract'\nbuild-members=[]\n\
         [packages.contract]\ntest='off'\n",
    );
    write(root, "wasm-group/Cargo.toml", "[workspace]");
    fs::create_dir_all(root.join("contract")).unwrap();
    let result = command(
        root,
        env!("CARGO_BIN_EXE_foundation-ci"),
        &[
            "plan",
            "--packages",
            "tiny-core,tiny-app,wasm-group,contract",
        ],
    );
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let output = fs::read_to_string(root.join("output")).unwrap();
    let keys: std::collections::BTreeMap<_, _> =
        output.lines().map(|l| l.split_once('=').unwrap()).collect();
    let mac: serde_json::Value = serde_json::from_str(keys["macos-matrix"]).unwrap();
    let packages = mac["include"][0]["packages"].as_str().unwrap();
    assert!(
        packages.split_whitespace().any(|p| p == "wasm-group"),
        "macOS shard must select the wasm group, got {packages}"
    );
    assert!(
        !packages.split_whitespace().any(|p| p == "contract"),
        "a plain test=off package must stay out, got {packages}"
    );
    assert_eq!(mac["include"][0]["wasm-packages"], "wasm-group");

    let win: serde_json::Value = serde_json::from_str(keys["windows-matrix"]).unwrap();
    assert!(
        win["include"][0]["wasm-packages"]
            .as_str()
            .is_none_or(str::is_empty),
        "a windows-tests opt-out must keep the wasm group out of the Windows matrix"
    );
}
#[test]
fn affected_selects_the_consumer_and_excludes_prose() {
    let f = fixture();
    let root = f.path();
    assert!(command(root, "cargo", &["generate-lockfile"])
        .status
        .success());
    for args in [
        &["init", "-q"][..],
        &["add", "."],
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "commit",
            "-qm",
            "source",
        ],
    ] {
        assert!(command(root, "git", args).status.success());
    }
    write(root, "core/src/lib.rs", "pub fn change() {}\n");
    write(root, "app/README.md", "prose");
    let output = command(
        root,
        env!("CARGO_BIN_EXE_foundation-ci"),
        &["affected", "--base", "HEAD", "--json"],
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let parsed: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        parsed["affected"]["tiny-app"],
        "depends on tiny-core (core/src/lib.rs changed)"
    );
}
#[test]
fn shared_runner_change_selects_all_packages() {
    let f = fixture();
    let root = f.path();
    assert!(command(root, "cargo", &["generate-lockfile"])
        .status
        .success());
    assert!(command(root, "git", &["init", "-q"]).status.success());
    assert!(command(root, "git", &["add", "."]).status.success());
    fixture_commit(root);
    write(
        root,
        "backends/foundation_ci/src/execution/recipes.rs",
        "// changed",
    );
    assert!(command(root, "git", &["add", "."]).status.success());
    let result = command(
        root,
        env!("CARGO_BIN_EXE_foundation-ci"),
        &["affected", "--base", "HEAD", "--json"],
    );
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    let affected = report["affected"].as_object().unwrap();
    assert_eq!(affected.len(), 2);
    assert_eq!(
        affected["tiny-core"],
        "backends/foundation_ci/src/execution/recipes.rs changed"
    );
}

#[test]
fn a_gate_is_selected_from_its_packages_and_paths_but_stays_out_of_the_matrix() {
    let dir = fixture();
    let root = dir.path();
    write(
        root,
        "ci/packages.toml",
        "[gates.conformance]\ndescription='fixture gate'\nrecipe='durable-conformance'\npackages=['tiny-core']\npaths=['integration/']\n[packages.conformance]\ntimeout-minutes=20\n",
    );
    let plan = command(
        root,
        env!("CARGO_BIN_EXE_foundation-ci"),
        &["plan", "--packages", "all"],
    );
    assert!(
        plan.status.success(),
        "{}",
        String::from_utf8_lossy(&plan.stderr)
    );
    let matrix: serde_json::Value = serde_json::from_slice(&plan.stdout).unwrap();
    let names: Vec<_> = matrix["include"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["package"].as_str().unwrap())
        .collect();
    // The gate runs in its own job: it is listed, never a matrix entry.
    assert_eq!(names, ["tiny-app", "tiny-core"]);
    assert!(String::from_utf8_lossy(&plan.stderr).contains("gates: conformance"));

    assert!(command(root, "cargo", &["generate-lockfile"])
        .status
        .success());
    assert!(command(root, "git", &["init", "-q"]).status.success());
    assert!(command(root, "git", &["add", "."]).status.success());
    fixture_commit(root);

    write(root, "integration/api/src/lib.rs", "");
    let affected = || {
        let out = command(
            root,
            env!("CARGO_BIN_EXE_foundation-ci"),
            &["affected", "--base", "HEAD", "--json"],
        );
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        serde_json::from_slice::<serde_json::Value>(&out.stdout).unwrap()
    };
    assert_eq!(
        affected()["affected"]["conformance"],
        "integration/api/src/lib.rs changed"
    );

    write(root, "core/src/lib.rs", "pub fn change() {}\n");
    assert_eq!(
        affected()["affected"]["conformance"],
        "core/src/lib.rs changed"
    );
}

#[test]
fn plan_rejects_an_unexplained_opt_out() {
    let f = fixture();
    let root = f.path();
    write(
        root,
        "ci/packages.toml",
        "[packages.tiny-app]\nmacos-tests='none'\n",
    );
    let output = command(
        root,
        env!("CARGO_BIN_EXE_foundation-ci"),
        &["plan", "--packages", "all"],
    );
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("reason"));
}

#[test]
fn plan_checks_separate_feature_names() {
    let fixture = fixture();
    let root = fixture.path();
    let binary = env!("CARGO_BIN_EXE_foundation-ci");
    let plan = |feature| {
        write(
            root,
            "ci/packages.toml",
            &format!("[packages.tiny-core]\nseparate-features=['{feature}']\n"),
        );
        command(root, binary, &["plan", "--packages", "tiny-core"])
    };

    let output = plan("linux");
    assert!(output.status.success(), "{output:?}");

    let output = plan("typo");
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr)
        .contains("tiny-core: separate-features names undefined feature \"typo\""));
}

#[test]
fn build_groups_follow_configured_paths_and_member_references() {
    let dir = fixture();
    let root = dir.path();
    write(root, "other/examples/Cargo.toml", "[workspace]");
    std::fs::create_dir_all(root.join("core/integration/wasm")).unwrap();
    let policy = "[groups.demo]\nmanifests=['other/examples/Cargo.toml']\nrecipe='example-applications'\nbuild-members=['tiny-app']\n[groups.suites]\ndirectory='core/integration/wasm'\nrecipe='wasm-runtime-tests'\nbuild-members=[]\n[packages.suites]\nwindows-tests='none'\nreason='browser dependency'\n";
    write(root, "ci/packages.toml", policy);
    let result = command(
        root,
        env!("CARGO_BIN_EXE_foundation-ci"),
        &["plan", "--packages", "demo,suites"],
    );
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let matrix: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(matrix["include"].as_array().unwrap().len(), 2);
    let summary = fs::read_to_string(root.join("output")).unwrap();
    assert!(summary.lines().any(|l| l == "windows-count=1"));
    assert!(summary.lines().any(|l| l == "macos-count=2"));
    for args in [
        &["init", "-q"][..],
        &["add", "."],
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "commit",
            "-qm",
            "group inputs",
        ],
    ] {
        assert!(command(root, "git", args).status.success());
    }
    write(root, "core/integration/wasm/change.rs", "");
    let result = command(
        root,
        env!("CARGO_BIN_EXE_foundation-ci"),
        &["affected", "--base", "HEAD", "--json"],
    );
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let affected: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(
        affected["affected"],
        serde_json::json!({"suites":"core/integration/wasm/change.rs changed"})
    );
    for (from, to, expected) in [
        ("tiny-app", "nonexistent", "unknown Cargo member"),
        ("other/examples", "core", "already belongs"),
        ("other/examples", "../", "relative directory"),
        ("example-applications", "unknown-recipe", "unknown variant"),
    ] {
        write(root, "ci/packages.toml", &policy.replace(from, to));
        let result = command(
            root,
            env!("CARGO_BIN_EXE_foundation-ci"),
            &["plan", "--packages", "all"],
        );
        assert!(!result.status.success());
        assert!(
            String::from_utf8_lossy(&result.stderr).contains(expected),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
    }
}

#[test]
fn manifest_consumer_change_selects_the_configured_contract_group() {
    let dir = fixture();
    let root = dir.path();
    assert!(command(root, "cargo", &["generate-lockfile"])
        .status
        .success());
    write(root, "contract/schema.json", "{}");
    let copy = "backends/foundation_installer/tests/fixtures/manifest/sample.json";
    write(root, copy, "{}");
    write(
        root,
        "ci/packages.toml",
        "[groups.schema-checks]\ndirectory='contract'\nrecipe='manifest-contract'\nbuild-members=[]\n",
    );
    for args in [
        &["init", "-q"][..],
        &["add", "."],
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "commit",
            "-qm",
            "schema fixture",
        ],
    ] {
        assert!(command(root, "git", args).status.success());
    }
    write(root, copy, r#"{"version": 2}"#);
    let result = command(
        root,
        env!("CARGO_BIN_EXE_foundation-ci"),
        &["affected", "--base", "HEAD", "--json"],
    );
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let changes: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(
        changes["affected"]["schema-checks"],
        format!("{copy} changed")
    );
}

#[test]
fn shard_execution_continues_and_reports_failures_at_the_end() {
    let dir = fixture();
    let root = dir.path();
    write(root, "ci/packages.toml", "[defaults]\n");
    write(
        root,
        "core/src/lib.rs",
        "#[test] fn failing_example() { panic!(\"fixture failure text\"); }",
    );
    write(root, "app/src/lib.rs", "#[test] fn later_example() {}");
    let output = command(
        root,
        env!("CARGO_BIN_EXE_foundation-ci"),
        &[
            "run-many",
            "tiny-core tiny-app",
            "--step",
            "test",
            "--profile",
            "dev",
        ],
    );
    assert!(!output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stdout.contains("later_example ... ok"), "{stdout}");
    assert!(stdout.contains("2 package(s), 1 failed"), "{stdout}");
    assert!(
        stderr.contains("failing_example") && stderr.contains("fixture failure text"),
        "{stderr}"
    );
}

#[test]
fn package_build_uses_the_callers_checkout_path() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir
        .path()
        .join("workspace path with spaces")
        .join("build script output path")
        .join("third party fixtures")
        .join("child package runs");
    write_fixture(&root);
    write(
        &root,
        "core/build.rs",
        r#"
fn main() {
    let output = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    if cfg!(windows) {
        assert!(!output.to_string_lossy().starts_with(r"\\?\"), "{output:?}");
    }
    std::fs::write(output.join("binding.rs"), "const BOUND: bool = true;").unwrap();
}
"#,
    );
    write(
        &root,
        "core/src/lib.rs",
        r#"#[cfg(test)]
mod binding {
    include!(concat!(env!("OUT_DIR"), "/binding.rs"));
    #[test]
    fn generated_binding() { assert!(std::hint::black_box(BOUND)); }
}"#,
    );

    let target = Path::new(env!("CARGO_TARGET_TMPDIR")).parent().unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_foundation-ci"))
        .current_dir(root.join("core"))
        .env("CARGO_TARGET_DIR", target)
        .args(["run", "tiny-core", "--step", "test", "--profile", "dev"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("binding::generated_binding ... ok"));
    assert!(stdout.contains(&format!("tiny-core: target dir {}\n", target.display())));
}

#[cfg(unix)]
#[test]
fn browser_preparation_matches_the_selected_cargo_profile() {
    use std::os::unix::fs::PermissionsExt;

    let fixture = fixture();
    let root = fixture.path();
    write(
        root,
        "ci/packages.toml",
        "[packages.tiny-core]\nbrowser-preparation=true\n",
    );
    write(
        root,
        "cargo",
        "#!/bin/sh\ncase \"$1\" in\n  run) echo 'prepared browser assets';;\n  test) echo 'ran host tests';;\n  *) exec \"$TEST_CARGO\" \"$@\";;\nesac\n",
    );
    fs::set_permissions(root.join("cargo"), fs::Permissions::from_mode(0o755)).unwrap();
    let current_path = std::env::var_os("PATH").unwrap();
    let path = std::env::join_paths(
        std::iter::once(root.to_path_buf()).chain(std::env::split_paths(&current_path)),
    )
    .unwrap();

    for (profile, compact) in [("uat", false), ("release", true), ("agent", true)] {
        let output = Command::new(env!("CARGO_BIN_EXE_foundation-ci"))
            .current_dir(root)
            .env("PATH", &path)
            .env("TEST_CARGO", env!("CARGO"))
            .env_remove("GITHUB_ACTIONS")
            .args(["run", "tiny-core", "--step", "test", "--profile", profile])
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        let stdout = String::from_utf8(output.stdout).unwrap();
        let preparation: Vec<_> = stdout
            .lines()
            .filter(|line| line.starts_with("$ cargo run"))
            .collect();
        assert_eq!(preparation.len(), 1, "{stdout}");
        assert!(preparation[0].contains("browser-prepare --manifest-path"));
        assert_eq!(preparation[0].ends_with(" --release"), compact, "{stdout}");
        let preparation = stdout
            .find("prepared browser assets")
            .expect("preparation ran");
        let tests = stdout.find("ran host tests").expect("host tests ran");
        assert!(preparation < tests, "{stdout}");
    }
}

#[test]
fn source_guard_checks_production_code_and_its_allowlist() {
    let dir = fixture();
    let root = dir.path();
    let source = "backends/widget/src/lib.rs";
    write(
        root,
        source,
        "fn sample() { let _ = std::time::SystemTime::now(); }",
    );
    let empty = root.join("allowlist");
    fs::write(&empty, "").unwrap();
    let run = || {
        command(
            root,
            env!("CARGO_BIN_EXE_foundation-ci"),
            &[
                "check-time-sources",
                "--root",
                root.to_str().unwrap(),
                "--allowlist",
                empty.to_str().unwrap(),
                "--check",
            ],
        )
    };
    let failed = run();
    assert!(!failed.status.success());
    assert!(String::from_utf8_lossy(&failed.stderr).contains(source));
    fs::write(&empty, format!("{source} # allowed fixture\n")).unwrap();
    assert!(run().status.success());
    write(root, source, "fn sample() {}");
    let unused = run();
    assert!(!unused.status.success());
    assert!(String::from_utf8_lossy(&unused.stderr).contains("unused"));
}

#[test]
fn native_features_exclude_default_and_transitive_aliases() {
    let fixture = fixture();
    let root = fixture.path();
    write(
        root,
        "core/Cargo.toml",
        "[package]\nname='tiny-core'\nversion='0.1.0'\nedition='2021'\n\
         [features]\ndefault=['bundle']\nbundle=['alias']\nalias=['isolated']\n\
         isolated=[]\nextra=[]\nshared=[]\n",
    );
    let binary = env!("CARGO_BIN_EXE_foundation-ci");
    let runs = |policy: &str| {
        write(
            root,
            "ci/packages.toml",
            &format!("[packages.tiny-core]\n{policy}"),
        );
        let result = command(root, binary, &["list"]);
        assert!(result.status.success(), "{result:?}");
        String::from_utf8(result.stdout)
            .unwrap()
            .lines()
            .find(|line| line.starts_with("tiny-core "))
            .unwrap()
            .to_owned()
    };
    for policy in ["", "separate-features=[]"] {
        assert!(runs(policy).contains("runs=['--all-features']"));
    }
    assert!(runs("separate-features=['isolated','extra']").contains(
        "runs=['--no-default-features --features shared', '--no-default-features --features isolated', '--no-default-features --features extra']"
    ));
    assert!(runs("separate-features=['isolated','extra','shared']").contains(
        "runs=['--no-default-features --features isolated', '--no-default-features --features extra', '--no-default-features --features shared']"
    ));
    for features in ["'extra','extra'", "'bundle','isolated'", "'extra shared'"] {
        write(
            root,
            "ci/packages.toml",
            &format!("[packages.tiny-core]\nseparate-features=[{features}]"),
        );
        let output = command(root, binary, &["plan", "--packages", "tiny-core"]);
        assert!(!output.status.success(), "{features}");
    }
}

#[cfg(unix)]
#[test]
fn native_commands_share_the_selected_feature_sets() {
    use std::os::unix::fs::PermissionsExt;
    let fixture = fixture();
    let root = fixture.path();
    write(
        root,
        "core/Cargo.toml",
        "[package]\nname='tiny-core'\nversion='0.1.0'\nedition='2021'\n\
           [features]\nlinux=[]\ndefault=['linux']\nshared=[]\nisolated=[]\n",
    );
    write(
        root,
        "cargo",
        "#!/bin/sh\ncase \"$1\" in\n  test|build|clippy|hack) echo \"capture $*\";;\n  *) exec \"$TEST_CARGO\" \"$@\";;\nesac\n",
    );
    fs::set_permissions(root.join("cargo"), fs::Permissions::from_mode(0o755)).unwrap();
    let path = std::env::join_paths(
        std::iter::once(root.to_owned())
            .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
    )
    .unwrap();
    for step in ["build", "clippy", "test"] {
        if cfg!(target_os = "macos") && step != "test" {
            continue;
        }
        for (policy, expected) in [
            ("", vec!["--all-features"]),
            (
                "separate-features=['isolated']",
                vec![
                    "--no-default-features --features default,linux,shared",
                    "--no-default-features --features isolated",
                ],
            ),
        ] {
            write(
                root,
                "ci/packages.toml",
                &format!("[packages.tiny-core]\n{policy}"),
            );
            let output = Command::new(env!("CARGO_BIN_EXE_foundation-ci"))
                .current_dir(root)
                .env("PATH", &path)
                .env("TEST_CARGO", env!("CARGO"))
                .env_remove("GITHUB_ACTIONS")
                .args(["run", "tiny-core", "--step", step, "--profile", "dev"])
                .output()
                .unwrap();
            assert!(output.status.success(), "{output:?}");
            let stdout = String::from_utf8(output.stdout).unwrap();
            let commands: Vec<_> = stdout
                .lines()
                .filter(|line| line.starts_with("capture "))
                .collect();
            assert_eq!(commands.len(), expected.len(), "{stdout}");
            for (line, flags) in commands.into_iter().zip(expected) {
                assert!(
                    line.starts_with(&format!("capture {step} ")) && line.contains(flags),
                    "{line}"
                );
            }
        }
    }
}

#[test]
fn chromium_uses_the_configured_browser_or_a_complete_cache() {
    let root = tempfile::tempdir().unwrap();
    let cache = root.path().join("browser");
    fs::create_dir(&cache).unwrap();
    let binary = cache.join("chrome");
    let configured = root.path().join("selected");
    fs::write(&binary, "").unwrap();
    fs::write(cache.join("icudtl.dat"), "").unwrap();
    fs::write(&configured, "").unwrap();
    for selected in [Some(&configured), None] {
        let mut command = Command::new(env!("CARGO_BIN_EXE_foundation-ci"));
        command
            .current_dir(root.path())
            .arg("prepare-chromium")
            .env("FOUNDATION_CHROMIUM_DIR", &cache)
            .env_remove("PRIMAL_TEST_CHROMIUM_BIN");
        if let Some(file) = selected {
            command.env("PRIMAL_TEST_CHROMIUM_BIN", file);
        }
        let result = command.output().unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert!(String::from_utf8_lossy(&result.stdout)
            .contains(selected.unwrap_or(&binary).to_str().unwrap()));
    }
}

#[test]
fn expired_package_deadline_reports_the_failing_command() {
    let fixture = fixture();
    write(
        fixture.path(),
        "ci/packages.toml",
        "[defaults]\ntimeout-minutes=0\n",
    );
    let result = command(
        fixture.path(),
        env!("CARGO_BIN_EXE_foundation-ci"),
        &["run", "tiny-app", "--step", "test", "--profile", "dev"],
    );
    assert!(!result.status.success());
    let message = String::from_utf8_lossy(&result.stderr);
    assert!(
        message.contains("tiny-app") && message.contains("timed out after 0 minutes"),
        "{message}"
    );
}

#[test]
fn lockfile_check_handles_spaces_and_reports_drift() {
    let fixture = fixture();
    let root = fixture.path();
    let nested = root.join("outside workspace");
    write(
        &nested,
        "Cargo.toml",
        "[workspace]\n[package]\nname='nested'\nversion='0.1.0'\nedition='2021'\n",
    );
    write(&nested, "src/lib.rs", "");
    assert!(command(&nested, "cargo", &["generate-lockfile"])
        .status
        .success());
    assert!(command(root, "git", &["init", "-q"]).status.success());
    assert!(command(root, "git", &["add", "."]).status.success());
    let check = || {
        command(
            root,
            env!("CARGO_BIN_EXE_foundation-ci"),
            &["check-lockfiles"],
        )
    };
    let pass = check();
    assert!(
        pass.status.success(),
        "{}",
        String::from_utf8_lossy(&pass.stderr)
    );
    assert!(String::from_utf8_lossy(&pass.stdout).contains("outside workspace"));
    let path = nested.join("Cargo.toml");
    fs::write(
        &path,
        fs::read_to_string(&path).unwrap().replace("0.1.0", "0.1.1"),
    )
    .unwrap();
    assert!(!check().status.success());
}

#[test]
fn release_package_cycles_follow_required_normal_and_build_dependencies() {
    let dir = fixture();
    let root = dir.path();
    let base = "[package]\nname='tiny-core'\nversion='0.1.0'\nedition='2021'\n";
    let normal = "[package]\nname='tiny-app'\nversion='0.1.0'\nedition='2021'\n";
    let development = "[dev-dependencies]\ntiny-app={path='../app',version='0.1'}\n";
    let back = "[dependencies]\ntiny-core={path='../core',version='0.1'}\n";
    for (metadata, dev, path, cycle) in [
        ("", development, back, true),
        (
            "",
            development,
            "[build-dependencies]\ntiny-core={path='../core',version='0.1'}",
            true,
        ),
        (
            "",
            "[dev-dependencies]\ntiny-app={path='../app'}",
            back,
            false,
        ),
        ("", "[dev-dependencies]\ntiny-app='0.1'", back, false),
        (
            "",
            development,
            "[dev-dependencies]\ntiny-core={path='../core'}",
            false,
        ),
        (
            "",
            development,
            "[dependencies]\ntiny-core={path='../core',optional=true}",
            false,
        ),
        ("publish=false\n", development, back, false),
        ("", development, "", false),
    ] {
        write(root, "core/Cargo.toml", &format!("{base}{metadata}{dev}"));
        write(root, "app/Cargo.toml", &format!("{normal}{path}"));
        let result = command(
            root,
            env!("CARGO_BIN_EXE_foundation-ci"),
            &["package-workspace", "--check-cycles"],
        );
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_eq!(!result.status.success(), cycle, "{stderr}");
        if cycle {
            assert!(
                stderr.contains("tiny-core -(dev)-> tiny-app -> tiny-core"),
                "{stderr}"
            );
        }
    }
}

#[test]
fn release_cycle_reports_the_complete_indirect_path() {
    let dir = fixture();
    let root = dir.path();
    write(
        root,
        "Cargo.toml",
        "[workspace]\nresolver='2'\nmembers=['core','app','middle']\n",
    );
    write(
        root,
        "core/Cargo.toml",
        "[package]\nname='tiny-core'\nversion='0.1.0'\nedition='2021'\n[dev-dependencies]\ntiny-app={path='../app',version='0.1'}\n",
    );
    write(
        root,
        "app/Cargo.toml",
        "[package]\nname='tiny-app'\nversion='0.1.0'\nedition='2021'\n[build-dependencies]\nmiddle={path='../middle'}\n",
    );
    write(
        root,
        "middle/Cargo.toml",
        "[package]\nname='middle'\nversion='0.1.0'\nedition='2021'\n[dependencies]\ntiny-core={path='../core'}\n",
    );
    write(root, "middle/src/lib.rs", "");
    let result = command(
        root,
        env!("CARGO_BIN_EXE_foundation-ci"),
        &["package-workspace", "--check-cycles"],
    );
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr)
        .contains("tiny-core -(dev)-> tiny-app -> middle -> tiny-core"));
}

#[test]
fn release_archive_builds_outside_the_checkout_and_skips_private_members() {
    let dir = fixture();
    let root = dir.path();
    write(
        root,
        "core/Cargo.toml",
        "[package]\nname='infrastructure_llama_bindings'\nversion='0.0.0-ci-fixture'\nedition='2021'\n",
    );
    write(
        root,
        "core/build.rs",
        "fn main() { assert!(std::env::var_os(\"LLAMA_DIR\").is_none()); }",
    );
    write(
        root,
        "app/Cargo.toml",
        "[package]\nname='tiny-app'\nversion='0.1.0'\nedition='2021'\npublish=false\n",
    );
    let target = Path::new(env!("CARGO_TARGET_TMPDIR")).parent().unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_foundation-ci"))
        .current_dir(root)
        .env("LLAMA_DIR", "workspace-only")
        .env("CARGO_NET_OFFLINE", "true")
        .env("CARGO_TARGET_DIR", target)
        .arg("package-workspace")
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(String::from_utf8_lossy(&result.stdout).contains("packaged 1 publishable crates"));
    assert!(target
        .join("package/infrastructure_llama_bindings-0.0.0-ci-fixture.crate")
        .is_file());
}

fn fixture_commit(dir: &Path) {
    let result = command(
        dir,
        "git",
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "commit",
            "-qm",
            "fixture",
        ],
    );
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}

#[test]
fn pinned_submodule_installs_a_baked_copy_and_preserves_existing_files() {
    let fixture = tempfile::tempdir().unwrap();
    let root = fixture.path().join("checkout space & literal");
    let baked = fixture.path().join("baked space %PATH% !");
    let name = "tools/source";
    let repo = baked.join(name);
    for dir in [&root, &repo] {
        fs::create_dir_all(dir).unwrap();
        assert!(command(dir, "git", &["init", "-q"]).status.success());
    }
    write(&repo, "hello.txt", "baked source");
    assert!(command(&repo, "git", &["add", "."]).status.success());
    fixture_commit(&repo);
    let id = String::from_utf8(command(&repo, "git", &["rev-parse", "HEAD"]).stdout).unwrap();
    let sha = id.trim();
    write(
        &root,
        ".gitmodules",
        &format!(
            "[submodule \"source\"]\npath = {name}\nurl = https://example.invalid/source.git\n"
        ),
    );
    assert!(command(&root, "git", &["add", ".gitmodules"])
        .status
        .success());
    assert!(command(
        &root,
        "git",
        &[
            "update-index",
            "--add",
            "--cacheinfo",
            &format!("160000,{sha},{name}")
        ]
    )
    .status
    .success());
    fixture_commit(&root);
    let lock = baked.join("submodules.lock.json");
    fs::write(
        &lock,
        serde_json::json!({"submodules":[{"path":name,"sha":sha}]}).to_string(),
    )
    .unwrap();
    let visit = |mode: &str| {
        Command::new(env!("CARGO_BIN_EXE_foundation-ci"))
            .current_dir(&root)
            .env("GIT_ALLOW_PROTOCOL", "file")
            .args(["link-submodules", "--lock"])
            .arg(&lock)
            .args(["--mode", mode])
            .output()
            .expect("run the baked submodule fixture")
    };
    write(&root, &format!("{name}/user.txt"), "keep");
    assert!(!visit("symlink").status.success());
    assert_eq!(
        fs::read_to_string(root.join(name).join("user.txt")).unwrap(),
        "keep"
    );
    fs::remove_file(root.join(name).join("user.txt")).unwrap();
    let result = visit("symlink");
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(
        fs::read_to_string(root.join(name).join("hello.txt")).unwrap(),
        "baked source"
    );
    let result = visit("submodule");
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(root.join(name).read_link().is_err());
    assert!(visit("submodule").status.success());
}

#[cfg(target_os = "linux")]
#[test]
fn run_keeps_rustdoc_available_after_replacing_the_runner() {
    use std::os::unix::fs::PermissionsExt as _;

    let fixture = tempfile::tempdir().unwrap();
    let root = fixture.path();
    write(root, "ci/packages.toml", "[defaults]\n");
    write(
        root,
        "Cargo.toml",
        "[package]\nname='replaced-ci-runner-fixture'\nversion='0.1.0'\nedition='2021'\n",
    );
    write(
        root,
        "src/lib.rs",
        "/// ```\n/// assert_eq!(replaced_ci_runner_fixture::answer(), 42);\n/// ```\npub fn answer() -> u8 { 42 }\n",
    );
    let runner = root.join("foundation-ci");
    fs::copy(env!("CARGO_BIN_EXE_foundation-ci"), &runner).unwrap();
    write(
        root,
        "bin/cargo",
        r#"#!/bin/sh
set -eu
if [ "$1" = metadata ]; then
    "$FIXTURE_CARGO" "$@"
    mv "$FIXTURE_RUNNER" "$FIXTURE_RUNNER.old"
    rm "$FIXTURE_RUNNER.old"
    printf 'replaced\n' > "$FIXTURE_RUNNER"
else
    exec "$FIXTURE_CARGO" "$@"
fi
"#,
    );
    fs::set_permissions(root.join("bin/cargo"), fs::Permissions::from_mode(0o700)).unwrap();
    let path = std::env::join_paths(
        std::iter::once(root.join("bin")).chain(
            std::env::var_os("PATH")
                .iter()
                .flat_map(std::env::split_paths),
        ),
    )
    .unwrap();
    let scratch = root.join("runner-scratch");
    fs::create_dir(&scratch).unwrap();
    let output = Command::new(&runner)
        .current_dir(root)
        .env("PATH", path)
        .env("TMPDIR", &scratch)
        .env("FIXTURE_CARGO", env!("CARGO"))
        .env("FIXTURE_RUNNER", &runner)
        .env_remove("RUSTDOC")
        .env_remove("EWE_RUSTDOC_REAL")
        .args([
            "run",
            "replaced-ci-runner-fixture",
            "--step",
            "test",
            "--profile",
            "dev",
        ])
        .output()
        .unwrap();
    assert_eq!(fs::read_to_string(&runner).unwrap(), "replaced\n");
    assert!(fs::read_dir(scratch).unwrap().all(|entry| {
        !entry
            .unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with("foundation-ci-rustdoc-")
    }));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success() && stdout.contains("src/lib.rs - answer"),
        "{stdout}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[cfg(unix)]
#[test]
fn explorer_preparation_runs_once_before_serial_browser_tests() {
    use std::os::unix::fs::PermissionsExt;

    let dir = fixture();
    let root = dir.path();
    write(
        root,
        "ci/packages.toml",
        "[packages.tiny-core]\nexplorer-preparation=true\nruns=['linux']\ntest-args=['--test-threads=1']\n",
    );
    write(
        root,
        "cargo",
        r#"#!/bin/sh
case "$1" in
  build) touch built ;;
  test) test -f prepared || exit 1 ;;
  *) exec "$TEST_CARGO" "$@" ;;
esac
"#,
    );
    fs::set_permissions(root.join("cargo"), fs::Permissions::from_mode(0o755)).unwrap();
    write(
        root,
        "core/tests/acceptance/fixtures/prepare_local_overlap.py",
        r#"import os, sys
from pathlib import Path
assert Path("built").exists()
assert Path(os.environ["EWE_UI_BIN"]).parts[-2:] == ("uat", "ewe_ui")
assert sys.argv[1:] == ["--prepare-all"]
Path("prepared").touch(exist_ok=False)
"#,
    );
    let search = std::env::var_os("PATH").unwrap();
    let path = std::env::join_paths(
        std::iter::once(root.to_path_buf()).chain(std::env::split_paths(&search)),
    )
    .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_foundation-ci"))
        .current_dir(root)
        .env("PATH", path)
        .env("TEST_CARGO", env!("CARGO"))
        .env_remove("GITHUB_ACTIONS")
        .args(["run", "tiny-core", "--step", "test", "--profile", "uat"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(
        stdout.contains("--features linux -- --nocapture") && stdout.contains("--test-threads=1"),
        "{stdout}"
    );
}

#[test]
fn strip_windows_verbatim_prefix_removes_drive_and_unc_prefixes() {
    use foundation_ci::strip_windows_verbatim_prefix;

    assert_eq!(
        strip_windows_verbatim_prefix(Path::new(
            r"\\?\D:\a\ewe_platform\ewe_platform\backends\foundation_ai_agentrpc_dst\Cargo.toml"
        )),
        Path::new(r"D:\a\ewe_platform\ewe_platform\backends\foundation_ai_agentrpc_dst\Cargo.toml")
    );
    assert_eq!(
        strip_windows_verbatim_prefix(Path::new(r"\\?\C:\")),
        Path::new(r"C:\")
    );
    assert_eq!(
        strip_windows_verbatim_prefix(Path::new(r"\\?\UNC\server\share\repo\Cargo.toml")),
        Path::new(r"\\server\share\repo\Cargo.toml")
    );
    assert_eq!(
        strip_windows_verbatim_prefix(Path::new(r"\\?\unc\server\share\repo")),
        Path::new(r"\\server\share\repo")
    );
    assert_eq!(
        strip_windows_verbatim_prefix(Path::new(
            r"\\?\Volume{01234567-89ab-cdef-0123-456789abcdef}\foo"
        )),
        Path::new(r"\\?\Volume{01234567-89ab-cdef-0123-456789abcdef}\foo")
    );
    assert_eq!(
        strip_windows_verbatim_prefix(Path::new(r"D:\a\ewe_platform\Cargo.toml")),
        Path::new(r"D:\a\ewe_platform\Cargo.toml")
    );
    assert_eq!(
        strip_windows_verbatim_prefix(Path::new("/tmp/ewe_platform/Cargo.toml")),
        Path::new("/tmp/ewe_platform/Cargo.toml")
    );
}

#[test]
fn cargo_directory_recipe_passes_non_verbatim_manifest_path() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write_fixture(root);
    write(
        root,
        "nested/Cargo.toml",
        "[workspace]\nresolver='2'\nmembers=['.']\n[package]\nname='tiny-nested'\nversion='0.1.0'\nedition='2021'\n",
    );
    write(
        root,
        "nested/build.rs",
        r#"
fn main() {
    let output = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    if cfg!(windows) {
        assert!(!output.to_string_lossy().starts_with(r"\\?\"), "{output:?}");
    }
    let manifest = std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap());
    if cfg!(windows) {
        assert!(!manifest.to_string_lossy().starts_with(r"\\?\"), "{manifest:?}");
    }
}
"#,
    );
    write(
        root,
        "nested/src/lib.rs",
        "#[test]\nfn nested_passes() {}\n",
    );
    write(
        root,
        "ci/packages.toml",
        "[groups.tiny-nested]\ndirectory='nested'\nrecipe='cargo-directory'\nbuild-members=[]\n[packages.tiny-nested]\nruns=['']\n",
    );

    let target = Path::new(env!("CARGO_TARGET_TMPDIR")).parent().unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_foundation-ci"))
        .current_dir(root)
        .env("CARGO_TARGET_DIR", target)
        .args(["run", "tiny-nested", "--step", "test", "--profile", "dev"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("nested_passes ... ok"), "{stdout}");
    assert!(
        !stdout.contains(r"\\?\"),
        "command line must not include Windows verbatim prefix: {stdout}"
    );
}
