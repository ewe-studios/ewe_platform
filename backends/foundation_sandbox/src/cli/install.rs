//! Arguments for the native sandbox installer.

use clap::{Args, ValueEnum};

use crate::cli::sandbox::ConnectArgs;

/// The driver to install on this host.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum InstallDriver {
    /// Firecracker on Linux.
    Firecracker,
    /// Libkrun on Apple silicon or Linux.
    #[value(alias = "libkrun")]
    Krun,
}

/// Install and check the tools on the execution host.
#[derive(Debug, Args)]
pub struct InstallArgs {
    /// The local driver. The default depends on the host.
    #[arg(long, value_enum, conflicts_with = "connect")]
    pub driver: Option<InstallDriver>,
    /// Check the installed tools and the execution host.
    #[arg(long)]
    pub check: bool,
    /// Include build tools for the x86-64 Firecracker example.
    #[arg(long, conflicts_with = "connect")]
    pub demo: bool,
    /// Connect to a sandbox service and check its host.
    #[command(flatten)]
    pub remote: ConnectArgs,
}

/// Register the installation task and expose it as `install`.
///
/// # Errors
/// Returns a task registration error if the name or the command path is invalid.
pub fn task_set() -> Result<foundation_tasks::TaskSet, foundation_tasks::TaskError> {
    let mut tasks = foundation_tasks::TaskSet::new("foundation_sandbox").with_namespace("sandbox");
    tasks.add(
        "install",
        "Install or check the tools for this host",
        install,
    )?;
    tasks.expose("install", &["install"])?;
    Ok(tasks)
}

/// Run the installation operation with typed arguments.
///
/// # Errors
/// Returns the installation or cancellation error from the host task.
pub async fn install(
    task: foundation_tasks::TaskContext,
    args: InstallArgs,
) -> foundation_tasks::TaskResult {
    use foundation_tasks::TaskError;

    if task.cancellation().is_cancelled() {
        return Err(TaskError::Cancelled);
    }
    let result = crate::native::install::run(&task, args).await;
    if task.cancellation().is_cancelled() {
        return Err(TaskError::Cancelled);
    }
    result.map_err(TaskError::operation)
}
