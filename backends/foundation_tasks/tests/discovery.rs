use std::path::PathBuf;
use std::{fs, path::Path, process::Command};

const TASK: &str = "
use clap::Args;
use foundation_tasks::{TaskContext, TaskResult};
#[derive(Args)]
pub(super) struct Arguments {}
/// Print a greeting.
pub(super) async fn task(_: TaskContext, _: Arguments) -> TaskResult { Ok(()) }
";

/// The cargo that starts the child project on the workspace toolchain.
///
/// `env!("CARGO")` is the toolchain binary. When it runs outside rustup it
/// resolves `rustc` from `PATH`, which can be a stable compiler: the workspace
/// `CARGO_PROFILE_*_CODEGEN_BACKEND` then adds `-Z codegen-backend` and the
/// stable compiler rejects it (issue #1399). The rustup proxy selects the same
/// `rust-toolchain.toml` (the child runs in this crate's directory), so it uses
/// the matching nightly and its own `rustc`.
fn child_cargo() -> PathBuf {
    for home in [
        std::env::var_os("CARGO_HOME"),
        std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".cargo").into_os_string()),
    ]
    .into_iter()
    .flatten()
    {
        let proxy = PathBuf::from(home).join("bin/cargo");
        if proxy.is_file() {
            return proxy;
        }
    }
    PathBuf::from(env!("CARGO"))
}

fn cargo(manifest: &Path) -> std::process::Output {
    Command::new(child_cargo())
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        // Let rustup read the repository toolchain for the child build.
        .env_remove("RUSTUP_TOOLCHAIN")
        // A child build is a normal user build. The workspace's dev-only
        // codegen backend knobs belong to this test's own build.
        .env_remove("CARGO_UNSTABLE_CODEGEN_BACKEND")
        .env_remove("CARGO_PROFILE_DEV_CODEGEN_BACKEND")
        .env_remove("CARGO_PROFILE_UAT_CODEGEN_BACKEND")
        .args(["run", "--offline", "--quiet", "--manifest-path"])
        .arg(manifest)
        .args(["--", "task", "ls"])
        .output()
        .expect("start cargo")
}

fn list(manifest: &Path) -> String {
    let result = cargo(manifest);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    String::from_utf8(result.stdout).unwrap()
}

#[test]
fn rebuilds_index_after_add_rename_and_remove() {
    let root = tempfile::tempdir().unwrap();
    let manifest = root.path().join("Cargo.toml");
    let library = format!("{:?}", env!("CARGO_MANIFEST_DIR"));
    fs::write(
        &manifest,
        format!(
            r#"
[package]
name = "discover-tasks"
version = "0.0.0"
edition = "2021"
[dependencies]
clap = {{ version = "4", features = ["derive"] }}
foundation_tasks = {{ path = {library} }}
[build-dependencies]
foundation_tasks = {{ path = {library} }}
"#
        ),
    )
    .unwrap();
    fs::write(
        root.path().join("build.rs"),
        r#"
fn main() {
    foundation_tasks::build::task_dir("discover-tasks", "src/main.rs", "./tasks").unwrap();
}
"#,
    )
    .unwrap();
    let source = root.path().join("src");
    let tasks = source.join("tasks");
    fs::create_dir_all(&tasks).unwrap();
    fs::write(
        source.join("main.rs"),
        r#"
use foundation_tasks::{tasks, TaskRunner, TaskResult};
#[tasks("./tasks", namespace = "demo")]
async fn main(runner: TaskRunner) -> TaskResult {
    runner.run().await
}
"#,
    )
    .unwrap();

    fs::write(tasks.join("begin.rs"), TASK).unwrap();
    assert!(list(&manifest).contains("demo:begin"));
    fs::write(tasks.join("next_task.rs"), TASK).unwrap();
    let added = list(&manifest);
    assert!(added.contains("demo:begin") && added.contains("demo:next-task"));
    fs::rename(tasks.join("next_task.rs"), tasks.join("final_task.rs")).unwrap();
    let renamed = list(&manifest);
    assert!(renamed.contains("demo:final-task") && !renamed.contains("demo:next-task"));
    fs::remove_file(tasks.join("begin.rs")).unwrap();
    let removed = list(&manifest);
    assert!(removed.contains("demo:final-task") && !removed.contains("demo:begin"));
    fs::write(tasks.join("final-task.rs"), TASK).unwrap();
    let collision = cargo(&manifest);
    assert!(!collision.status.success());
    assert!(String::from_utf8_lossy(&collision.stderr).contains("Task final-task occurs"));
}
