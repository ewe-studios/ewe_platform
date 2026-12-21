//! Verify the application contract through the installed command surface.
use std::{
    path::Path,
    process::{Command, Output},
};
fn cli(root: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ewe_ui"))
        .current_dir(root)
        .args(args)
        .output()
        .unwrap()
}
fn assert_ios_launch_files(root: &Path) {
    let project = root.join("ios/FieldNotes.xcodeproj/project.pbxproj");
    let project = std::fs::read_to_string(project).unwrap();
    assert!(project.contains("EweLaunch/Launch.xcassets"));
    assert!(project.contains("com.apple.product-type.bundle.ui-testing"));
    assert!(project.contains("SUPPORTED_PLATFORMS = iphonesimulator;"));
    assert!(project.contains(r#"TEST_TARGET_NAME = "FieldNotes";"#));
    let scheme = std::fs::read_to_string(
        root.join("ios/FieldNotes.xcodeproj/xcshareddata/xcschemes/FieldNotes.xcscheme"),
    )
    .unwrap();
    assert!(scheme.contains(r#"BuildableName="CounterUITests.xctest""#));
    assert!(scheme.contains("EWE_COUNTER_VALUES"));
    assert!(project.contains("INFOPLIST_FILE = App/Info.plist;"));
    let launch = std::fs::read_to_string(root.join("ios/App/Info.plist")).unwrap();
    assert!(launch.contains("<key>UILaunchScreen</key>"));
    assert!(launch.contains("<string>EweSplash</string>"));
}

fn assert_sample_tests(root: &Path, mask: u8, server: bool) {
    let app = root.join("application");
    let manifest = std::fs::read_to_string(app.join("Cargo.toml")).unwrap();
    let guide = std::fs::read_to_string(app.join("TESTING.md")).unwrap();
    for suite in ["units", "integration", "acceptance"] {
        let path = format!("tests/{suite}/mod.rs");
        assert!(app.join(&path).is_file());
        assert!(manifest.contains(&format!(r#"path = "{path}""#)));
    }
    let dev = manifest.split_once("[dev-dependencies]").unwrap().1;
    assert_eq!(dev.contains("foundation_browser ="), mask & 1 != 0);
    assert_eq!(dev.contains("foundation_ui_native ="), mask & 6 != 0);
    assert_eq!(dev.contains("foundation_tasks ="), mask & 6 != 0);
    let tests = app.join("tests/acceptance");
    let declarations = std::fs::read_to_string(tests.join("drivers/mod.rs")).unwrap();
    let scenario = std::fs::read_to_string(tests.join("counter.rs")).unwrap();
    assert!(scenario.contains(r#"counts: &["0", "1", "2"]"#));
    for (bit, target) in ["web", "android", "ios"].into_iter().enumerate() {
        let selected = mask & (1 << bit) != 0;
        let path = tests.join(format!("drivers/{target}.rs"));
        assert_eq!(path.is_file(), selected);
        assert_eq!(
            declarations.contains(&format!("pub mod {target};")),
            selected
        );
        assert_eq!(
            scenario.contains(&format!("drivers::{target}::run")),
            selected
        );
        assert_eq!(
            guide.contains(&format!("--exact counter::{target}")),
            selected
        );
        if selected {
            let test = scenario
                .split("#[test]")
                .find(|test| test.contains(&format!("fn {target}()")))
                .expect("Find the selected acceptance test");
            assert_eq!(test.contains("#[ignore"), target != "web");
            assert_eq!(
                guide.contains(&format!("--ignored --exact counter::{target}")),
                target != "web"
            );
            let driver = std::fs::read_to_string(path).unwrap();
            if target == "ios" {
                assert_eq!(driver.contains("app:prepare"), !server);
                assert_eq!(driver.contains("EWE_UI_NATIVE_PREPARED=YES"), !server);
                assert_eq!(guide.contains("EWE_UI_BIN"), !server);
            }
            assert_eq!(
                driver.contains("EWE_COUNTER_SERVER"),
                server && target != "web"
            );
        }
    }
    assert_eq!(
        root.join("ios/CounterUITests.swift").is_file(),
        mask & 4 != 0
    );
}

fn assert_resource_builds(root: &Path, mask: u8) {
    assert_sample_tests(root, mask, false);
    assert!(root.join("application/src/lib.rs").is_file());
    let resources = std::fs::read_to_string(root.join("application/resources.toml")).unwrap();
    let targets: Vec<_> = ["web", "android", "ios"]
        .into_iter()
        .enumerate()
        .filter(|(i, _)| mask & (1 << i) != 0)
        .map(|(_, name)| format!(r#""{name}""#))
        .collect();
    assert_eq!(
        resources.lines().next().unwrap(),
        format!("targets = [{}]", targets.join(", ")),
    );
    assert_eq!(root.join("native-core/Cargo.toml").is_file(), mask & 6 != 0);
    let shared_manifest = std::fs::read_to_string(root.join("application/Cargo.toml")).unwrap();
    let shared_build = std::fs::read_to_string(root.join("application/build.rs")).unwrap();
    assert!(shared_manifest.contains(r#"default = ["package-resources"]"#));
    assert!(shared_build.contains("ResourceBundler::from_manifest"));
    assert!(!shared_build.contains("resources.web()"));
    let shared_resource = shared_manifest
        .lines()
        .find(|line| line.starts_with("foundation_resources = "))
        .unwrap();
    let (resource_source, _) = shared_resource.split_once(", default-features = ").unwrap();
    let version = resource_source
        .strip_prefix(r#"foundation_resources = { version = "="#)
        .unwrap()
        .strip_suffix('"')
        .unwrap();
    let central = foundation_ui_project::RUST_CRATE_VERSIONS;
    assert!(central
        .lines()
        .any(|line| line == format!("foundation_resources = \"{version}\"")));
    if mask & 1 != 0 {
        let web_build = std::fs::read_to_string(root.join("web/build.rs")).unwrap();
        assert!(web_build.contains(".build_browser_from_manifest()"));
        let browser = std::fs::read_to_string(root.join("web/browser.toml")).unwrap();
        assert!(!browser.contains("npm_lock"));
        assert!(!root.join("web/package-lock.json").exists());
        assert!(!root.join("web/package.json").exists());
        let web_manifest = std::fs::read_to_string(root.join("web/Cargo.toml")).unwrap();
        assert!(web_manifest.contains(r#"web = ["dep:app_identity", "dep:wasm-bindgen"]"#));
        assert!(web_manifest.contains(
            r#"app_identity = { path = "../application", default-features = false, optional = true }"#
        ));
        let browser_resource = web_manifest
            .lines()
            .find(|line| line.starts_with("foundation_resources = "))
            .unwrap();
        assert!(browser_resource.starts_with(resource_source));
        assert!(browser_resource.contains(r#"features = ["browser-package"]"#));
    }
    assert!(shared_manifest.contains("features = [\"build\""));
    assert_eq!(shared_manifest.contains("mobile-launch"), mask & 6 != 0);
    assert_eq!(
        shared_build.contains("launch::stage_from_cargo"),
        mask & 6 != 0
    );
    assert_eq!(
        shared_build.contains("var_os(\"CARGO_MANIFEST_DIR\")"),
        mask & 6 != 0
    );
}

#[test]
fn compose_every_selection_and_share_native_inputs() {
    for mask in 1..8 {
        let tmp = tempfile::tempdir().unwrap();
        let mut args = vec!["new", "--name", "FieldNotes"];
        for (i, name) in ["web", "android", "ios"].into_iter().enumerate() {
            if mask & (1 << i) != 0 {
                args.extend(["--target", name]);
            }
        }
        if mask & 6 != 0 {
            args.extend(["--app-id", "dev.example.fieldnotes", "--host", "on-device"]);
        }
        let result = cli(tmp.path(), &args);
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        let root = tmp.path().join("FieldNotes");
        for (i, name) in ["web", "android", "ios"].into_iter().enumerate() {
            assert_eq!(root.join(name).is_dir(), mask & (1 << i) != 0);
        }
        assert_resource_builds(&root, mask);
        if mask & 6 != 0 {
            let theme = std::fs::read_to_string(root.join("public/launch-theme.toml")).unwrap();
            assert!(theme.contains("[background]"));
            assert!(theme.contains("light = \"#F8FAFC\""));
            assert!(theme.contains("dark = \"#101820\""));
            for image in ["public/icon.png", "public/splash.png"] {
                let bytes = std::fs::read(root.join(image)).unwrap();
                assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"));
            }
            let core = std::fs::read_to_string(root.join("native-core/Cargo.toml")).unwrap();
            assert!(core.contains(
                r#"app_identity = { path = "../application", default-features = false }"#
            ));
            let native_source = core
                .lines()
                .find_map(|line| line.strip_prefix("foundation_ui_native = "))
                .unwrap()
                .strip_suffix(" }")
                .unwrap();
            assert!(native_source.starts_with(r#"{ version = "="#));
            assert!(native_source.ends_with('"'));
            let context_version = foundation_ui_project::RUST_CRATE_VERSIONS
                .lines()
                .find_map(|line| line.strip_prefix("foundation_context = \""))
                .and_then(|version| version.strip_suffix('"'))
                .unwrap();
            assert!(core.contains(&format!(
                "foundation_context = {{ version = \"={context_version}\" }}"
            )));
            assert!(!core.contains("git ="));
            assert!(!core.contains("foundation_resources"));
        }
        if mask & 2 != 0 {
            assert!(root.join("android/.gitignore").is_file());
            let manifest =
                std::fs::read_to_string(root.join("android/app/src/main/AndroidManifest.xml"))
                    .unwrap();
            assert!(manifest.contains("@style/EweLaunchTheme"));
            assert!(manifest.contains("@mipmap/ewe_launcher"));
            assert!(
                std::fs::read_to_string(root.join("android/app/build.gradle.kts"))
                    .unwrap()
                    .contains("../../application")
            );
        }
        if mask & 4 != 0 {
            assert_ios_launch_files(&root);
        }
        assert!(!cli(tmp.path(), &args).status.success());
    }
}
#[test]
fn server_mobile_projects_use_the_shared_startup_error() {
    let tmp = tempfile::tempdir().unwrap();
    let result = cli(
        tmp.path(),
        &[
            "new",
            "--name",
            "RemoteNotes",
            "--target",
            "android",
            "--target",
            "ios",
            "--app-id",
            "dev.example.remotenotes",
            "--host",
            "server",
        ],
    );
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let root = tmp.path().join("RemoteNotes");
    assert_sample_tests(&root, 6, true);
    let android = std::fs::read_to_string(
        root.join("android/app/src/main/kotlin/ewe/starter/MainActivity.kt"),
    )
    .unwrap();
    assert!(
        android.find("installSplashScreen()").unwrap() < android.find("super.onCreate").unwrap()
    );
    assert!(android.contains("toHttpUrlOrNull()"));
    assert!(android.contains("EweStartupView("));

    let main_manifest = root.join("android/app/src/main/AndroidManifest.xml");
    assert!(std::fs::read_to_string(main_manifest)
        .unwrap()
        .contains("@xml/ewe_server_network"));
    let config = root.join("android/app/src/main/res/xml/ewe_server_network.xml");
    let config = std::fs::read_to_string(config).unwrap();
    assert!(config.contains("<domain includeSubdomains=\"false\">10.0.2.2</domain>"));
    assert_eq!(config.matches("<domain ").count(), 1);
    let debug_manifest = root.join("android/app/src/debug/AndroidManifest.xml");
    assert!(!std::fs::read_to_string(debug_manifest)
        .unwrap()
        .contains("usesCleartextTraffic"));
    let ios = std::fs::read_to_string(root.join("ios/App/App.swift")).unwrap();
    assert!(ios.contains("EweStartupView("));
    assert!(ios.contains("Use default server"));

    let project = root.join("ios/RemoteNotes.xcodeproj/project.pbxproj");
    assert_eq!(
        std::fs::read_to_string(project)
            .unwrap()
            .matches("INFOPLIST_FILE = App/DebugInfo.plist;")
            .count(),
        1
    );
    assert!(!root.join("native-core").exists());
    for file in ["android/README.md", "ios/README.md"] {
        let readme = std::fs::read_to_string(root.join(file)).unwrap();
        assert!(readme.contains("**RemoteNotes**"));
        assert!(!readme.contains("ui_todo"));
        assert!(!readme.contains("Mathalley"));
        assert!(!readme.contains("git clone"));
    }
}
#[test]
fn reject_invalid_inputs_before_creating_a_destination() {
    let tmp = tempfile::tempdir().unwrap();
    for (args, message) in [
        (vec!["new"], "--name"),
        (vec!["new", "--name", "App"], "--target"),
        (vec!["new", "--name", "App", "--target", "ios"], "--app-id"),
        (
            vec!["new", "--name", "App", "--target", "desktop"],
            "desktop",
        ),
        (
            vec![
                "new", "--name", "App", "--target", "ios", "--app-id", "invalid",
            ],
            "--app-id",
        ),
    ] {
        let result = cli(tmp.path(), &args);
        assert!(!result.status.success());
        assert!(String::from_utf8_lossy(&result.stderr).contains(message));
    }
    assert_eq!(tmp.path().read_dir().unwrap().count(), 0);
}
#[test]
fn concurrent_creators_publish_one_complete_project() {
    let dir = tempfile::tempdir().unwrap();
    let launch = || {
        Command::new(env!("CARGO_BIN_EXE_ewe_ui"))
            .current_dir(dir.path())
            .args(["new", "--name", "Shared", "--target", "web"])
            .spawn()
            .unwrap()
    };
    let (mut a, mut b) = (launch(), launch());
    assert_ne!(a.wait().unwrap().success(), b.wait().unwrap().success());
    assert!(dir.path().join("Shared/web/Cargo.toml").is_file());
    assert_eq!(dir.path().read_dir().unwrap().count(), 1);
}
#[test]
fn human_and_automation_help_use_the_real_command_tree() {
    let dir = tempfile::tempdir().unwrap();
    for args in [
        &["help"][..],
        &["--help"][..],
        &["help", "--llm"][..],
        &["task", "list"][..],
    ] {
        let out = cli(dir.path(), args);
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let text = String::from_utf8(out.stdout).unwrap();
        assert!(!text.contains('\x1b'));
        if args == ["help", "--llm"] {
            for required in [
                "--target",
                "--app-id",
                "wasm-bundle:npm-pack",
                "ewe_ui build --target web --release",
                "ewe_ui run --target ios --device DEVICE_ID",
                "--archive",
                "--integrity",
            ] {
                assert!(text.contains(required));
            }
        }
    }
}

#[test]
fn native_prepare_help_lists_only_native_flags() {
    let directory = tempfile::tempdir().unwrap();
    let prepare = cli(directory.path(), &["task", "run", "app:prepare", "--help"]);
    assert!(prepare.status.success());
    let prepare = String::from_utf8(prepare.stdout).unwrap();
    assert!(
        prepare.contains("[possible values: android, ios]"),
        "{prepare}"
    );
    assert!(prepare.contains("--release"), "{prepare}");
    assert!(!prepare.contains("--offline"), "{prepare}");

    let build = cli(directory.path(), &["task", "run", "app:build", "--help"]);
    assert!(build.status.success());
    let build = String::from_utf8(build.stdout).unwrap();
    assert!(
        build.contains("[possible values: web, android, ios]"),
        "{build}"
    );
    assert!(build.contains("--offline"), "{build}");
}

#[test]
fn project_task_registration_exposes_arguments_and_rejects_shared_names() {
    use std::fs;
    let tmp = tempfile::tempdir().unwrap();
    assert!(
        cli(tmp.path(), &["new", "--name", "Local", "--target", "web"])
            .status
            .success()
    );
    let root = tmp.path().join("Local");
    let task = root.join("tools/tasks");
    fs::create_dir_all(&task).unwrap();
    fs::write(task.join("Cargo.toml"), "").unwrap();
    let manifest = root.join("ewe-ui.toml");
    let mut document = fs::read_to_string(&manifest).unwrap();
    document.push_str(
        r#"
[tasks]
manifest = "tools/tasks/Cargo.toml"
namespace = "sample"
[[tasks.commands]]
name = "inspect"
description = "Inspect application data"
[[tasks.commands.arguments]]
name = "device"
description = "Device to inspect"
required = true
"#,
    );
    fs::write(&manifest, &document).unwrap();
    for args in [
        &["help", "--llm"][..],
        &["task", "run", "sample:inspect", "--help"],
    ] {
        let out = cli(&root, args);
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let text = String::from_utf8(out.stdout).unwrap();
        assert!(text.contains("--device") && text.contains("Device to inspect"));
    }
    assert!(!cli(&root, &["task", "run", "sample:inspect"])
        .status
        .success());
    fs::write(
        manifest,
        document.replace("namespace = \"sample\"", "namespace = \"native\""),
    )
    .unwrap();
    let conflict = cli(&root, &["task", "list"]);
    assert!(!conflict.status.success());
    assert!(String::from_utf8_lossy(&conflict.stderr).contains("conflicts"));
}

#[test]
fn failed_ios_scheme_after_web_render_removes_the_entire_staging_tree() {
    let directory = tempfile::tempdir().unwrap();
    let name = "A".repeat(250);
    let output = cli(
        directory.path(),
        &[
            "new",
            "--name",
            &name,
            "--target",
            "web",
            "--target",
            "ios",
            "--app-id",
            "dev.example.cleanup",
        ],
    );
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("iOS scheme"));
    assert_eq!(directory.path().read_dir().unwrap().count(), 0);
}

#[test]
fn native_preparation_checks_server_project_targets_before_starting_tools() {
    let temporary = tempfile::tempdir().unwrap();
    let created = cli(
        temporary.path(),
        &["new", "--name", "Browser", "--target", "web"],
    );
    assert!(created.status.success());
    let application = temporary.path().join("Browser");
    for (target, message) in [
        ("ios", "does not declare"),
        ("android", "does not declare"),
        ("web", "requires Android or iOS"),
    ] {
        let output = cli(
            &application,
            &["task", "run", "app:prepare", "--target", target],
        );
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains(message));
    }
}

#[test]
fn public_starter_tasks_each_have_one_command() {
    let root = tempfile::tempdir().unwrap();
    let result = cli(root.path(), &["task", "ls"]);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let listing = String::from_utf8(result.stdout).unwrap();
    for name in [
        "native:release:test-ios-starter",
        "native:release:test-android-starter",
    ] {
        assert_eq!(
            listing
                .lines()
                .filter(|line| line.split_whitespace().next() == Some(name))
                .count(),
            1
        );
    }
}

#[cfg(unix)]
#[test]
fn pinned_browser_project_uses_its_existing_cargo_hook() {
    use std::{fs, os::unix::fs::PermissionsExt, process::Command};

    let directory = tempfile::tempdir().unwrap();
    assert!(cli(
        directory.path(),
        &["new", "--name", "PinnedBrowser", "--target", "web"],
    )
    .status
    .success());
    let root = directory.path().join("PinnedBrowser");
    fs::remove_file(root.join("web/browser.toml")).unwrap();
    let tools = root.join("tools");
    fs::create_dir(&tools).unwrap();
    let cargo = tools.join("cargo");
    fs::write(
        &cargo,
        "#!/bin/sh\nprintf '%s\\n' \"$@\" > \"$EWE_TEST_CARGO_ARGS\"\n",
    )
    .unwrap();
    fs::set_permissions(&cargo, fs::Permissions::from_mode(0o755)).unwrap();
    let record = root.join("cargo-args");
    let output = Command::new(env!("CARGO_BIN_EXE_ewe_ui"))
        .args(["build", "--target", "web", "--offline"])
        .current_dir(&root)
        .env("PATH", &tools)
        .env("EWE_TEST_CARGO_ARGS", &record)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let args = fs::read_to_string(record).unwrap();
    assert!(
        args.starts_with("build\n--lib\n--manifest-path\n"),
        "{args}"
    );
    assert!(args.ends_with("web/Cargo.toml\n--offline\n"), "{args}");
}
