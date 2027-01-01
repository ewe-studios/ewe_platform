//! Integration tests for the `ewe_wasm_bundle` command-line binary.

use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_ewe_wasm_bundle");

#[test]
fn top_level_help_prints_subcommands() {
    let output = Command::new(BIN)
        .arg("--help")
        .output()
        .expect("run ewe_wasm_bundle --help");
    assert!(output.status.success(), "{output:?}");
    let help = String::from_utf8(output.stdout).expect("help output is UTF-8");
    assert!(help.contains("build"), "{help}");
    assert!(help.contains("plan"), "{help}");
}

#[test]
fn runtime_task_checks_both_outputs_without_rewriting_them() {
    let directory = tempfile::tempdir().unwrap();
    let runtime = directory.path().join("runtime");
    let output = directory.path().join("output");
    std::fs::create_dir(&runtime).unwrap();
    std::fs::write(
        runtime.join("runtime-entry.js"),
        "globalThis.booted = true;",
    )
    .unwrap();
    std::fs::write(
        runtime.join("tools-entry.js"),
        "import './runtime-entry.js'; import './foundation-ui-stats.js';",
    )
    .unwrap();
    std::fs::write(
        runtime.join("foundation-ui-stats.js"),
        "globalThis.stats = true;",
    )
    .unwrap();
    let run = |check: bool| {
        let mut command = Command::new(BIN);
        command
            .args(["task", "run", "wasm-bundle:runtime", "--runtime-dir"])
            .arg(&runtime)
            .arg("--output")
            .arg(&output);
        if check {
            command.arg("--check");
        }
        command.output().unwrap()
    };
    assert!(run(false).status.success());
    assert!(run(true).status.success());
    for name in [
        "bundle.js",
        "bundle.tools.js",
        "foundation-ui-stats.js",
        "foundation-ui-runtime.js",
        "foundation-ui-runtime.min.js",
    ] {
        let path = output.join(name);
        let original = std::fs::read(&path).unwrap();
        std::fs::write(&path, b"changed").unwrap();
        let result = run(true);
        assert!(!result.status.success());
        assert!(String::from_utf8_lossy(&result.stderr).contains(name));
        assert_eq!(std::fs::read(&path).unwrap(), b"changed");
        std::fs::write(&path, original).unwrap();
    }
    assert!(run(true).status.success());
}
