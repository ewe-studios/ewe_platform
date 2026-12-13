//! Run the example server and coordinate its device checks.
use super::{output::artifact, NativeBuildEnv};
use foundation_tasks::{ProcessCommand, TaskContext, TaskError, TaskResult};
pub(super) use foundation_ui_native::tasks::device::Options;
pub(super) use foundation_ui_native::tasks::device::{cleanup, sleep, text, wait_for};
use std::{
    future::Future,
    path::{Path, PathBuf},
};

pub(super) async fn server<F, Fut>(
    ctx: &TaskContext,
    root: &Path,
    exe: &Path,
    work: F,
) -> TaskResult
where
    F: FnOnce(String) -> Fut,
    Fut: Future<Output = TaskResult>,
{
    let store = tempfile::tempdir().map_err(TaskError::operation)?;
    let cmd = ProcessCommand::new(exe)
        .current_dir(root)
        .arg("127.0.0.1:0")
        .env("EWE_TODO_STORE", store.path().join("todo.sqlite3"));
    foundation_ui_native::tasks::device::loopback_server(ctx, cmd, "Open http://127.0.0.1:", work)
        .await
}

pub(super) async fn host(ctx: &TaskContext, root: &Path) -> Result<PathBuf, TaskError> {
    let devices = &ctx.require::<NativeBuildEnv>()?.devices;
    // Both the server and the data fixture use the same prepared browser files.
    if devices.get("EWE_TODO_BIN").is_none() || devices.get("EWE_TODO_DATA_BIN").is_none() {
        ctx.exec(ProcessCommand::new("cargo").current_dir(root).args([
            "run",
            "--locked",
            "--profile",
            "uat",
            "-p",
            "ewe_ui",
            "--",
            "browser-prepare",
            "--manifest-path",
            "backends/foundation_ui_native/examples/ui_todo/Cargo.toml",
        ]))
        .await?;
    }
    host_binary(ctx, root, "EWE_TODO_BIN", "--bin", "ui_todo").await
}

pub(super) async fn data_server<F, Fut>(ctx: &TaskContext, root: &Path, work: F) -> TaskResult
where
    F: FnOnce(String) -> Fut,
    Fut: Future<Output = TaskResult>,
{
    let fixture = host_binary(
        ctx,
        root,
        "EWE_TODO_DATA_BIN",
        "--example",
        "todo_data_fixture",
    )
    .await?;
    server(ctx, root, &fixture, work).await
}

async fn host_binary(
    ctx: &TaskContext,
    root: &Path,
    override_key: &str,
    kind: &str,
    name: &'static str,
) -> Result<PathBuf, TaskError> {
    if let Some(path) = ctx.require::<NativeBuildEnv>()?.devices.get(override_key) {
        return Ok(root.join(path));
    }
    artifact(
        ctx,
        ProcessCommand::new("cargo").current_dir(root).args([
            "build",
            "--locked",
            "--profile",
            "uat",
            "-p",
            "ui_todo",
            kind,
            name,
            "--message-format=json-render-diagnostics",
        ]),
        name,
        &[],
    )
    .await
}
