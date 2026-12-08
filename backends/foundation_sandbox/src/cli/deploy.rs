//! The command adapter for deploying a sandbox control plane.

use std::path::{Path, PathBuf};

use clap::{Args, Subcommand};
use foundation_deployment_cloudflare::deploy::ContainerImage;
use foundation_deployment_docker::client::DockerClient;
use foundation_netio::HttpClientBuilder;
use foundation_tasks::{OutputStream, TaskContext, TaskEnv, TaskError, TaskResult, TaskSet};

use crate::native::deploy::{cloudflare_with_docker, CloudflareAccount, CloudflareDeployment};
use crate::shared::{host::SandboxHost, limits::SandboxLimits, Secret, CLOUDFLARE_SANDBOX_IMAGE};

/// Select a hosting platform for the sandbox control plane.
#[derive(Debug, Args)]
pub struct DeployArgs {
    #[command(subcommand)]
    target: DeployTarget,
}

#[derive(Debug, Subcommand)]
enum DeployTarget {
    /// Publish a Worker and a container from prepared artifacts.
    Cloudflare {
        /// Worker and container application name.
        #[arg(long, default_value = "ewe-sandbox")]
        name: String,
        /// JavaScript entry of the prebuilt Worker module bundle.
        #[arg(long)]
        worker_main: PathBuf,
        /// Local Linux amd64 guest image in Docker Engine.
        #[arg(long)]
        guest_image: String,
        /// File that holds the sandbox bearer token.
        #[arg(long)]
        token_file: PathBuf,
    },
}

/// Register the deployment task for command hosts.
///
/// # Errors
/// Returns an error if the task registration is invalid.
pub fn task_set() -> Result<TaskSet, TaskError> {
    let mut tasks = TaskSet::new("foundation_sandbox").with_namespace("sandbox");
    tasks.add("deploy", "Deploy a sandbox control plane", deploy)?;
    tasks.expose("deploy", &["deploy"])?;
    Ok(tasks)
}

/// Convert the command arguments to the public deployment request.
///
/// # Errors
/// Returns an input, task, deployment, or verification failure.
pub async fn deploy(task: TaskContext, args: DeployArgs) -> TaskResult {
    if task.cancellation().is_cancelled() {
        return Err(TaskError::Cancelled);
    }
    let DeployTarget::Cloudflare {
        name,
        worker_main,
        guest_image,
        token_file,
    } = args.target;
    let account = CloudflareAccount {
        id: required_env("CLOUDFLARE_ACCOUNT_ID")?,
        token: Secret::new(required_env("CLOUDFLARE_API_TOKEN")?),
    };
    let host = SandboxHost::from_ctx(task.context()).map_err(TaskError::operation)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let metadata = std::fs::metadata(&token_file)
            .map_err(|_| input("cannot read the sandbox token file"))?;
        if !metadata.is_file() || metadata.permissions().mode() & 0o077 != 0 {
            return Err(input("use a private sandbox token file with mode 0600"));
        }
    }
    let bytes = host
        .fs
        .read(&token_file, host.config.artifact_limits.max_error_message)
        .map_err(|_| input("cannot read the sandbox token file"))?;
    let sandbox_token = std::str::from_utf8(&bytes)
        .map_err(|_| input("the sandbox token file is not UTF-8"))?
        .lines()
        .next()
        .unwrap_or_default()
        .trim();
    if sandbox_token.is_empty() {
        return Err(input("the sandbox token file is empty"));
    }
    let worker_main = worker_main
        .canonicalize()
        .map_err(|_| input("cannot open the Worker entry module"))?;
    let limits = SandboxLimits::default().for_cloudflare();
    let http = HttpClientBuilder::new()
        .read_timeout(limits.boot_timeout)
        .build();
    let engine = DockerClient::connect_with_defaults()
        .map_err(|_| input("cannot connect to Docker Engine"))?;
    let env = task.require::<TaskEnv>()?;
    let result = cloudflare_with_docker(
        task.context(),
        engine,
        http,
        account,
        CloudflareDeployment {
            name,
            worker_main,
            image: ContainerImage::LocalImage(guest_image),
            sandbox_token: Secret::new(sandbox_token),
        },
        limits,
    )
    .await
    .map_err(TaskError::operation)?;
    let image = result
        .container_tags
        .first()
        .ok_or_else(|| input("the deployment has no guest image"))?;
    let command = format!(
        "agent_sandbox create cloudflare container --image {} --connect {} --token-file {}",
        quote(CLOUDFLARE_SANDBOX_IMAGE),
        quote(&result.worker_url),
        quote_path(&token_file),
    );
    let message = format!(
        "Deployment {}\nAddress {}\nImage {image}\n{command}\n",
        result.id, result.worker_url
    );
    env.output
        .write(OutputStream::Stdout, message.as_bytes())
        .await
        .map_err(TaskError::operation)
}

fn required_env(name: &str) -> Result<String, TaskError> {
    std::env::var(name)
        .ok()
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| input(format!("set {name}")))
}

fn quote_path(path: &Path) -> String {
    quote(&path.to_string_lossy())
}

fn quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\"'\"'"))
}

fn input(message: impl Into<String>) -> TaskError {
    TaskError::operation(std::io::Error::other(message.into()))
}
