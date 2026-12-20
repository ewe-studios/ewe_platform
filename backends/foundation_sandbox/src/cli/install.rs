//! Arguments for the native sandbox installer.

use std::io::Read as _;

use clap::{Args, ValueEnum};
use foundation_nativeapis::shared::vfs::OpenMode;

use crate::cli::sandbox::ConnectArgs;
use crate::native::install::{InstallDriver as NativeDriver, InstallRequest, LocalInstall};
use crate::shared::{host::SandboxHost, Secret};

/// The driver to install on this host.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum InstallDriver {
    /// Firecracker on Linux.
    Firecracker,
    /// Libkrun on Apple silicon or Linux.
    #[value(alias = "libkrun")]
    Krun,
    /// Docker on a host with a running Docker daemon.
    Docker,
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
    /// Include the AMD64 Ubuntu Firecracker build tools.
    #[arg(long, conflicts_with = "connect")]
    pub build_tools: bool,
    /// Install the guest and kernel from a staged release catalog.
    #[cfg(all(unix, feature = "images"))]
    #[arg(long, conflicts_with_all = ["connect", "check"])]
    pub release_catalog: Option<std::path::PathBuf>,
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
    let request = prepare_request(task.context(), args)
        .await
        .map_err(TaskError::operation)?;
    #[cfg(feature = "deploy-cloudflare-cli")]
    let task = {
        let limits = crate::shared::limits::SandboxLimits::default();
        let ctx = super::task_history::start_local(
            task.context(),
            &limits,
            None,
            crate::shared::task_history::TaskOperation::Install,
        )
        .await?;
        foundation_tasks::TaskContext::new(ctx)
    };
    let result = crate::native::install::run(&task, request)
        .await
        .map_err(TaskError::operation);
    #[cfg(feature = "deploy-cloudflare-cli")]
    let result = super::task_history::complete_result(task.context(), result).await;
    if task.cancellation().is_cancelled() {
        return Err(TaskError::Cancelled);
    }
    result
}

async fn prepare_request(
    ctx: &foundation_context::Ctx,
    args: InstallArgs,
) -> Result<InstallRequest, Box<dyn std::error::Error + Send + Sync>> {
    let endpoint = args
        .remote
        .connect
        .or_else(|| std::env::var("EWE_SANDBOX_CONNECT").ok());
    let Some(label) = endpoint else {
        return Ok(InstallRequest::Local(LocalInstall {
            driver: args.driver.map(|driver| match driver {
                InstallDriver::Firecracker => NativeDriver::Firecracker,
                InstallDriver::Krun => NativeDriver::Krun,
                InstallDriver::Docker => NativeDriver::Docker,
            }),
            check: args.check,
            build_tools: args.build_tools,
            #[cfg(all(unix, feature = "images"))]
            release_catalog: args.release_catalog,
        }));
    };
    if args.driver.is_some() || args.build_tools {
        return Err(std::io::Error::other(
            "omit --driver and --build-tools when you check a remote execution host",
        )
        .into());
    }
    let address = crate::cli::parse_connect(&label).map_err(std::io::Error::other)?;
    let token = if let Some(path) = args.remote.token_file {
        let host = SandboxHost::from_ctx(ctx)?;

        let maximum = host.config.artifact_limits.max_error_message;
        let files = ctx
            .get::<foundation_nativeapis::native::vfs::NativeFs>()
            .ok_or(crate::shared::error::SandboxError::HostNotConfigured)?;
        let file = files.open_path_async(path, OpenMode::Read).await?;
        let bytes = file
            .read_with_async(move |source| {
                let mut bytes = Vec::new();
                source.take(maximum as u64).read_to_end(&mut bytes)?;
                Ok(bytes)
            })
            .await?;
        let first = std::str::from_utf8(&bytes)?
            .lines()
            .next()
            .unwrap_or_default()
            .trim();
        if first.is_empty() {
            return Err(std::io::Error::other("the token file is empty").into());
        }
        Some(Secret::new(first))
    } else {
        std::env::var("EWE_SANDBOX_TOKEN")
            .ok()
            .filter(|value| !value.trim().is_empty())
            .map(|value| Secret::new(value.trim()))
    };
    Ok(InstallRequest::Remote {
        address,
        label,
        token,
    })
}
