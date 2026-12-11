//! Build a generated browser project through its Cargo resource hook.
use foundation_tasks::{ProcessCommand, TaskContext, TaskResult};
use std::path::Path;

/// Build the selected Cargo manifest and stage the finished web assets.
///
/// # Errors
/// Returns the failure from Cargo or the packaging hook.
pub async fn build(
    ctx: &TaskContext,
    manifest: &Path,
    destination: &Path,
    release: bool,
    offline: bool,
) -> TaskResult {
    ctx.exec(command(manifest, destination, release, offline))
        .await
}

/// Build a generated application's sibling `dist` directory.
/// Offline builds permit recoverable replacement of this generated directory.
///
/// # Errors
/// Returns the failure from Cargo or the packaging hook.
pub async fn build_generated(
    ctx: &TaskContext,
    manifest: &Path,
    release: bool,
    offline: bool,
) -> TaskResult {
    let destination = manifest.with_file_name("dist");
    let mut build = command(manifest, &destination, release, offline);
    if offline {
        build = build.env("EWE_RESOURCE_OFFLINE_OUTPUT", "1");
    }
    ctx.exec(build).await
}

fn command(manifest: &Path, destination: &Path, release: bool, offline: bool) -> ProcessCommand {
    let mut command = ProcessCommand::new("cargo")
        .args(["build", "--lib", "--manifest-path"])
        .arg(manifest)
        .env("EWE_RESOURCE_TARGET", "web")
        .env("EWE_RESOURCE_DEST", destination)
        .env_remove("EWE_RESOURCE_OFFLINE_OUTPUT");
    if release {
        command = command.arg("--release");
    }
    if offline {
        command = command.arg("--offline").env("EWE_UI_OFFLINE", "1");
    }
    command
}
