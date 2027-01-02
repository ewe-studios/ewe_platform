use std::{
    path::Path,
    process::{Command, Output},
};

fn execute(program: &str, args: &[&str]) -> Output {
    Command::new(program)
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .args(args)
        .output()
        .expect("start platform executable")
}

#[test]
fn both_executables_share_sorted_task_listing() {
    let names = [
        env!("CARGO_BIN_EXE_ewe_platform"),
        env!("CARGO_BIN_EXE_ewe_platform"),
    ];
    let first = execute(names[0], &["task", "ls"]);
    let second = execute(names[1], &["task", "ls"]);
    assert!(
        first.status.success(),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    assert!(
        second.status.success(),
        "{}",
        String::from_utf8_lossy(&second.stderr)
    );
    assert_eq!(first.stdout, second.stdout);
    let listing = String::from_utf8(first.stdout).unwrap();
    let tasks = listing
        .lines()
        .filter_map(|line| line.split_whitespace().next())
        .collect::<Vec<_>>();
    assert!(tasks.windows(2).all(|pair| pair[0] < pair[1]));
    assert!(tasks.contains(&"generate"));
    assert!(tasks.contains(&"codegen:normalize"));
    assert!(tasks.contains(&"native:release:publish"));
    for starter in [
        "native:release:test-ios-starter",
        "native:release:test-android-starter",
    ] {
        assert_eq!(tasks.iter().filter(|&&task| task == starter).count(), 1);
    }
    assert!(tasks.contains(&"ci:plan"));
    assert!(tasks.contains(&"toolchain:check"));
    assert!(tasks.contains(&"wire:generate"));
    assert!(tasks.contains(&"build:install-hook"));
}

#[test]
fn existing_leaves_and_generic_names_share_argument_help() {
    let executable = env!("CARGO_BIN_EXE_ewe_platform");
    for (name, path) in [
        ("generate", &["generate"][..]),
        ("local", &["local"][..]),
        ("tcp-capture", &["tcp_capture"][..]),
        ("gen-model-descriptors", &["gen_model_descriptors"][..]),
        ("codegen:generate", &["gen_api", "generate"][..]),
        ("codegen:analyze", &["gen_api", "analyze"][..]),
        ("codegen:normalize", &["gen_api", "normalize"][..]),
        ("codegen:schema", &["schema"][..]),
        ("wasm-bins:list", &["wasm_bins", "list"][..]),
        ("wasm-bins:generate", &["wasm_bins", "generate"][..]),
        ("wasm-bundle:build", &["wasm-bundle", "build"][..]),
        ("wasm-bundle:runtime", &["wasm-bundle", "runtime"][..]),
        ("wasm-bundle:plan", &["wasm-bundle", "plan"][..]),
    ] {
        let mut direct_args = path.to_vec();
        direct_args.push("--help");
        let direct = execute(executable, &direct_args);
        let generic = execute(executable, &["task", "run", name, "--help"]);
        assert!(
            direct.status.success(),
            "{name}: {}",
            String::from_utf8_lossy(&direct.stderr)
        );
        assert!(
            generic.status.success(),
            "{name}: {}",
            String::from_utf8_lossy(&generic.stderr)
        );
        let direct_help = String::from_utf8(direct.stdout).unwrap();
        let generic_help = String::from_utf8(generic.stdout).unwrap();
        let direct_usage = format!("Usage: ewe_platform {}", path.join(" "));
        let generic_usage = format!("Usage: ewe_platform task run {name}");
        assert!(direct_help.contains(&direct_usage), "{name}: {direct_help}");
        assert!(
            generic_help.contains(&generic_usage),
            "{name}: {generic_help}"
        );
        assert_eq!(
            direct_help.replace(&direct_usage, "Usage: command"),
            generic_help.replace(&generic_usage, "Usage: command"),
            "{name}",
        );
    }
}

#[test]
fn both_executables_run_the_exported_browser_bundle_task() {
    let dir = tempfile::tempdir().unwrap();
    for (entry, source) in [
        ("runtime-entry.js", "globalThis.ready = true;"),
        (
            "tools-entry.js",
            "import './runtime-entry.js'; import './foundation-ui-stats.js';",
        ),
        (
            "foundation-ui-stats.js",
            "globalThis.inspectionReady = true;",
        ),
    ] {
        std::fs::write(dir.path().join(entry), source).unwrap();
    }
    for (exe, args) in [
        (
            env!("CARGO_BIN_EXE_ewe_platform"),
            &["wasm-bundle", "runtime"][..],
        ),
        (
            env!("CARGO_BIN_EXE_ewe_platform"),
            &["task", "run", "wasm-bundle:runtime", "--check"][..],
        ),
    ] {
        let result = Command::new(exe)
            .args(args)
            .arg("--runtime-dir")
            .arg(dir.path())
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
    }
    let application = std::fs::read_to_string(dir.path().join("bundle.js")).unwrap();
    let tools = std::fs::read_to_string(dir.path().join("bundle.tools.js")).unwrap();
    assert!(application.contains("globalThis.ready"));
    assert!(!application.contains("globalThis.inspectionReady"));
    assert!(tools.contains("globalThis.ready"));
    assert!(tools.contains("globalThis.inspectionReady"));
}

#[test]
fn repository_todo_aliases_keep_their_command_help() {
    for (task, argument) in [
        ("native:build-android", "--with-todo"),
        ("native:bindings:sync-android", "--check"),
        ("native:todo:prepare-ios", "--sync-bridge"),
        ("native:todo:prepare-ios", "[OUTPUT]"),
        ("native:todo:test-ios", "[DEVICE]"),
        ("native:todo:test-android", "--maven <MAVEN>"),
    ] {
        let help = execute(
            env!("CARGO_BIN_EXE_ewe_platform"),
            &["task", "run", task, "--help"],
        );
        assert!(help.status.success(), "{task}: {help:?}");
        let text = String::from_utf8(help.stdout).unwrap();
        assert!(text.contains(argument), "{task}: {text}");
    }
}

#[cfg(unix)]
#[test]
fn repository_todo_aliases_forward_arguments_to_the_application() {
    use std::{env, fs, os::unix::fs::PermissionsExt};
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    fs::create_dir(root.join("release")).unwrap();
    fs::write(root.join("release/native-ui.toml"), "").unwrap();
    fs::write(root.join("Cargo.toml"), "").unwrap();
    let fake = root.join("cargo");
    fs::write(
        &fake,
        "#!/bin/sh\nprintf '%s\\n' \"$PWD\" \"$@\" > \"$EWE_TEST_CARGO_ARGS\"\n",
    )
    .unwrap();
    fs::set_permissions(&fake, fs::Permissions::from_mode(0o755)).unwrap();
    let path = env::join_paths(
        std::iter::once(root.clone())
            .chain(env::split_paths(&env::var_os("PATH").unwrap_or_default())),
    )
    .unwrap();
    let capture = root.join("cargo arguments");
    let manifest =
        root.join("backends/foundation_ui_native/examples/ui_todo/tools/tasks/Cargo.toml");
    for (task, project_task, arguments) in [
        (
            "native:build-android",
            "todo:build-android",
            &["--with-todo"][..],
        ),
        (
            "native:bindings:sync-android",
            "todo:sync-android",
            &["--check"][..],
        ),
        (
            "native:todo:prepare-ios",
            "todo:prepare-ios",
            &["--sync-bridge", "output directory"][..],
        ),
        (
            "native:todo:test-ios",
            "todo:test-ios",
            &["simulator id"][..],
        ),
        (
            "native:todo:test-android",
            "todo:test-android",
            &["--maven", "local maven"][..],
        ),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_ewe_platform"))
            .current_dir(&root)
            .env("PATH", &path)
            .env("EWE_TEST_CARGO_ARGS", &capture)
            .args(["task", "run", task])
            .args(arguments)
            .output()
            .unwrap();
        assert!(output.status.success(), "{task}: {output:?}");
        let call = fs::read_to_string(&capture).unwrap();
        let mut expected = vec![
            root.to_str().unwrap(),
            "run",
            "--locked",
            "--quiet",
            "--profile",
            "uat",
            "--manifest-path",
            manifest.to_str().unwrap(),
            "--",
            "task",
            "run",
            project_task,
        ];
        expected.extend_from_slice(arguments);
        assert_eq!(call.lines().collect::<Vec<_>>(), expected, "{task}");
    }
}
