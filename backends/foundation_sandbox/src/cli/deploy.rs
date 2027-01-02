//! The command adapter for deploying sandbox workloads and control planes.

#[path = "deploy_project.rs"]
mod project;

use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use foundation_nativeapis::native::vfs::NativeFs;
use foundation_nativeapis::shared::vfs::{
    AsyncVfsFile as _, AsyncVfsFileSystem as _, OpenMode, VfsFileType,
};

use clap::{Args, Subcommand};
use foundation_deployment_cloudflare::deploy::{
    ContainerImage, DeployError, DeployFuture, SecretSource, SecretStore,
};
use foundation_secrets::manifest::{ResolvedManifestPlan, SecretManifest};
use foundation_tasks::{OutputStream, TaskContext, TaskEnv, TaskError, TaskResult, TaskSet};
use futures::StreamExt as _;

use crate::host_client::HostName;
use crate::native::deploy::{cloudflare_on_native_host, CloudflareAccount, CloudflareDeployment};
use crate::native::workload::{
    DeployFiles, DeployInput, DeployProgress, DeployRequest, WorkerDeployOptions,
};
use crate::shared::ids::SlaveName;
use crate::shared::personal_host::PersonalHostKey;
use crate::shared::task_history::{TaskEvidence, TaskOperation, TaskStep};
use crate::shared::{host::SandboxHost, Secret, CLOUDFLARE_SANDBOX_IMAGE};

/// Deploy a local workload or select a control plane deployment operation.
#[derive(Debug, Args)]
#[command(args_conflicts_with_subcommands = true, subcommand_negates_reqs = true)]
pub struct DeployArgs {
    /// The registered host that runs the workload.
    #[arg(long)]
    host: Option<HostName>,
    /// The name of the deployed sandbox.
    #[arg(long, required = true)]
    name: Option<SlaveName>,
    /// The directory or compressed program archive on this client.
    #[arg(required_unless_present_any = ["rootfs", "preset"], conflicts_with = "rootfs")]
    input: Option<PathBuf>,
    /// Start a named service from the installed release catalog.
    #[arg(long, conflicts_with = "rootfs")]
    preset: Option<String>,
    /// The local ext4 disk of a prebuilt guest.
    #[arg(long, requires = "kernel")]
    rootfs: Option<PathBuf>,
    /// The local Linux kernel to load with the disk.
    #[arg(long, requires = "rootfs")]
    kernel: Option<PathBuf>,
    /// Select direct Firecracker for a prebuilt guest when the host allows it.
    #[arg(long, requires = "rootfs")]
    unjailed: bool,
    /// Override the Sandboxfile for the prebuilt guest.
    #[arg(long, requires = "rootfs")]
    file: Option<PathBuf>,
    /// Total time in seconds for remote transfer and activation.
    #[arg(long, value_parser = clap::value_parser!(u64).range(1..))]
    timeout: Option<u64>,
    /// Declare a Worker secret name to bind from the local environment.
    #[arg(
        long = "secret",
        value_name = "NAME",
        conflicts_with_all = ["rootfs", "preset"]
    )]
    secrets: Vec<String>,
    /// Select the secrets manifest environment for Worker secret discovery.
    #[arg(
        long = "env",
        value_name = "ENV",
        conflicts_with_all = ["rootfs", "preset"]
    )]
    env: Option<String>,
    /// Protect a published Cloudflare Worker workload with Cloudflare Access.
    #[arg(long, conflicts_with_all = ["rootfs", "preset"])]
    with_cf_access: bool,
    /// Allow an exact email address in the workload Cloudflare Access policy.
    #[arg(
        long = "allow-email",
        value_name = "EMAIL",
        requires = "with_cf_access",
        conflicts_with_all = ["rootfs", "preset"]
    )]
    allow_emails: Vec<String>,
    #[command(subcommand)]
    target: Option<DeployTarget>,
}

#[derive(Debug, Subcommand)]
enum DeployTarget {
    /// Remove inactive Worker resources through the registered host.
    Cleanup {
        /// The registered host for this workload.
        #[arg(long)]
        host: HostName,
        /// The name of the workload with incomplete cleanup.
        #[arg(long)]
        name: SlaveName,
        /// Abandon this pending receipt after its provider upload settles.
        #[arg(long)]
        abandon_receipt: Option<crate::shared::ids::SandboxId>,
    },

    /// Read a published workload service through its saved host.
    Fetch {
        /// The registered host for this workload.
        #[arg(long)]
        host: Option<HostName>,
        /// The saved sandbox name.
        #[arg(long)]
        name: SlaveName,
        /// The request path within the published service.
        #[arg(default_value = "/")]
        path: String,
    },

    /// Set up and inspect named project deployments.
    Project {
        #[command(subcommand)]
        command: project::ProjectCommand,
    },

    /// Deploy a native Linux `systemd` service archive to a registered host.
    Systemd(SystemdDeployArgs),

    /// Publish a Worker and a container from prepared artifacts.
    Cloudflare {
        /// Name of the personal control plane.
        #[arg(long, default_value = "ewe-sandbox")]
        name: String,
        /// Exact owner email of the new control plane.
        #[arg(long)]
        email: String,
        /// Override the configured Cloudflare account for this creation.
        #[arg(long)]
        account_id: Option<String>,
        /// JavaScript entry of the prebuilt Worker module bundle.
        #[arg(long)]
        worker_main: PathBuf,
        /// Local Linux amd64 guest image in Docker Engine.
        #[arg(long)]
        guest_image: String,
        /// File that holds the sandbox bearer token.
        #[arg(long)]
        token_file: PathBuf,
        /// Project manifest that declares the prepared container base and executable names.
        #[arg(long)]
        program_runtime: Option<PathBuf>,
    },
}

/// Arguments for deploying a native Linux `systemd` service to a registered host.
#[derive(Debug, Args)]
pub struct SystemdDeployArgs {
    /// The registered host that runs the `systemd` service.
    #[arg(long)]
    pub host: HostName,
    /// The service name used to render `ewe-<name>.service`.
    #[arg(long)]
    pub name: SlaveName,
    /// Local directory or `.tar.gz` archive containing the service files.
    #[arg(long)]
    pub source: PathBuf,
    /// Executable path inside the unpacked archive, or an absolute path on the host.
    #[arg(long)]
    pub exec: String,
    /// Release version directory name under the host install root.
    #[arg(long, default_value = "0.1.0")]
    pub version: String,
    /// Argument passed to the service executable (repeatable).
    #[arg(long = "arg")]
    pub args: Vec<String>,
    /// Non-secret `KEY=VALUE` environment variable for the unit (repeatable).
    #[arg(long = "env")]
    pub env: Vec<String>,
    /// Linux user that runs the service. Defaults to `ewe`.
    #[arg(long)]
    pub user: Option<String>,
    /// Supplementary Linux group for `SupplementaryGroups=` (repeatable).
    #[arg(long = "group")]
    pub groups: Vec<String>,
    /// Working directory for `WorkingDirectory=`.
    #[arg(long)]
    pub working_dir: Option<String>,
    /// `systemd` `KillMode=` value, such as `process` or `control-group`.
    #[arg(long)]
    pub kill_mode: Option<String>,
    /// Create a home directory when `useradd` creates the service user.
    #[arg(long)]
    pub create_home: bool,
    /// Path to a private `0600` file referenced by `EnvironmentFile=`.
    #[arg(long)]
    pub env_file: Option<String>,
    /// `systemd` `Restart=` policy: `no`, `on-success`, `on-failure`, or `always`.
    #[arg(long)]
    pub restart: Option<crate::shared::guest_deploy::SystemdRestartPolicy>,
    /// Total time in seconds for remote transfer and activation.
    #[arg(long, value_parser = clap::value_parser!(u64).range(1..))]
    pub timeout: Option<u64>,
}

async fn read_program_runtime(
    files: &NativeFs,
    path: Option<PathBuf>,
) -> Result<Option<crate::shared::guest_deploy::CloudflareProgramRuntime>, TaskError> {
    let Some(path) = path else {
        return Ok(None);
    };
    let limit = crate::shared::limits::SandboxLimits::default().max_message_bytes;
    let bytes = files
        .read_file_prefix_async(path, (limit as u64).saturating_add(1))
        .await
        .map_err(|_| input("cannot read the program runtime manifest"))?;
    if bytes.len() > limit {
        return Err(input(
            "the program runtime manifest exceeds the message limit",
        ));
    }
    serde_json::from_slice(&bytes)
        .map(Some)
        .map_err(|_| input("cannot decode the program runtime manifest"))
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
    let (name, email, account_id, worker_main, guest_image, token_file, program_runtime) =
        match args.target {
            None => return deploy_workload(task, args).await,
            Some(DeployTarget::Fetch { host, name, path }) => {
                return fetch_workload(task, host.as_ref(), &name, path).await;
            }
            Some(DeployTarget::Cleanup {
                host,
                name,
                abandon_receipt,
            }) => {
                return cleanup_workload(&task, &host, &name, abandon_receipt).await;
            }
            Some(DeployTarget::Cloudflare {
                name,
                email,
                account_id,
                worker_main,
                guest_image,
                token_file,
                program_runtime,
            }) => (
                name,
                email,
                account_id,
                worker_main,
                guest_image,
                token_file,
                program_runtime,
            ),
            Some(DeployTarget::Project { command }) => return deploy_project(task, command).await,
            Some(DeployTarget::Systemd(args)) => return Box::pin(deploy_systemd(task, args)).await,
        };
    let account_id = match account_id {
        Some(id) => id,
        None => required_env("CLOUDFLARE_ACCOUNT_ID")?,
    };
    let identity =
        PersonalHostKey::new(&account_id, &email, &name).map_err(TaskError::operation)?;
    let account = CloudflareAccount {
        id: identity.account().to_owned(),
        token: Secret::new(required_env("CLOUDFLARE_API_TOKEN")?),
    };
    let host = SandboxHost::from_ctx(task.context()).map_err(TaskError::operation)?;
    let files = task.require::<NativeFs>()?;
    let sandbox_token = read_sandbox_token(
        &files,
        &token_file,
        host.config.artifact_limits.max_error_message as u64,
    )
    .await?;
    let worker_main = files
        .canonicalize_path_async(worker_main)
        .await
        .map_err(|_| input("cannot open the Worker entry module"))?;
    let program_runtime = read_program_runtime(&files, program_runtime).await?;
    let env = task.require::<TaskEnv>()?;
    let limits = crate::shared::limits::SandboxLimits::default();
    let ctx =
        super::task_history::start_local(task.context(), &limits, None, TaskOperation::Provision)
            .await?;
    let result = cloudflare_on_native_host(
        &ctx,
        account,
        CloudflareDeployment {
            identity,
            worker_main,
            image: ContainerImage::LocalImage(guest_image),
            sandbox_token,
            program_runtime,
        },
    )
    .await
    .map_err(TaskError::operation);
    super::task_history::finish(&ctx, result.is_ok()).await?;
    let result = result?;
    let image = result
        .container_tags
        .first()
        .ok_or_else(|| input("the deployment has no guest image"))?;
    let command = format!(
        "ewe_sandbox create cloudflare container --image {} --connect {} --token-file {}",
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

async fn deploy_project(task: TaskContext, command: project::ProjectCommand) -> TaskResult {
    let limits = crate::shared::limits::SandboxLimits::default();
    let operation = match command {
        project::ProjectCommand::List { .. }
        | project::ProjectCommand::Show(_)
        | project::ProjectCommand::Address(_) => TaskOperation::List,
        _ => TaskOperation::Register,
    };
    let ctx = super::task_history::start_local(task.context(), &limits, None, operation).await?;
    let result = project::run(TaskContext::new(ctx.clone()), command).await;
    super::task_history::complete_result(&ctx, result).await
}

async fn read_sandbox_token(
    files: &NativeFs,
    path: &Path,
    maximum: u64,
) -> Result<Secret, TaskError> {
    #[cfg(unix)]
    {
        let metadata = files
            .stat_path_async(path.to_path_buf())
            .await
            .map_err(|_| input("cannot read the sandbox token file"))?;
        if metadata.file_type != VfsFileType::Regular || metadata.permissions & 0o077 != 0 {
            return Err(input("use a private sandbox token file with mode 0600"));
        }
    }
    let bytes = files
        .read_file_prefix_async(path.to_path_buf(), maximum)
        .await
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
    Ok(Secret::new(sandbox_token))
}

async fn fetch_workload(
    task: TaskContext,
    host: Option<&HostName>,
    name: &SlaveName,
    path: String,
) -> TaskResult {
    if !path.starts_with('/') || path.starts_with("//") {
        return Err(input("supply a path within the workload service"));
    }
    let limits = crate::shared::limits::SandboxLimits::default();
    let ctx = super::task_history::start(
        task.context(),
        &limits,
        host,
        Some(name),
        TaskOperation::Fetch,
    )
    .await?;
    let result = fetch_tracked(&TaskContext::new(ctx.clone()), host, name, path, &limits).await;
    super::task_history::complete_result(&ctx, result).await
}

async fn fetch_tracked(
    task: &TaskContext,
    host: Option<&HostName>,
    name: &SlaveName,
    path: String,
    limits: &crate::shared::limits::SandboxLimits,
) -> TaskResult {
    let client = crate::cli::hosts::client(task.context(), limits)
        .await
        .map_err(TaskError::operation)?;
    let route = client
        .saved_workload_route(host, name)
        .await
        .map_err(TaskError::operation)?;
    let selected = route
        .saved
        .as_ref()
        .ok_or_else(|| input("the workload has no saved selection"))?;
    crate::native::task_history::record_step(
        task.context(),
        TaskStep::Read,
        Some(if path == "/" {
            TaskEvidence::WorkloadRoot {
                selected: selected.id.clone(),
            }
        } else {
            TaskEvidence::SandboxTarget {
                id: selected.id.clone(),
            }
        }),
    )
    .await
    .map_err(TaskError::operation)?;
    let request = crate::shared::container::PortRequest {
        method: "GET".to_owned(),
        path,
        headers: Vec::new(),
        body: Vec::new(),
    };
    let response = route
        .session
        .provider
        .workload_fetch(selected.id.clone(), request)
        .await
        .map_err(TaskError::operation)?;
    write_workload_response(task, response).await
}

pub(super) async fn write_workload_response(
    task: &TaskContext,
    response: crate::shared::container::PortResponse,
) -> TaskResult {
    if !(200..300).contains(&response.status) {
        return Err(TaskError::operation(std::io::Error::other(format!(
            "the workload service returned HTTP {}",
            response.status
        ))));
    }
    let output = Arc::clone(&task.require::<TaskEnv>()?.output);
    let mut body = response.body;
    while let Some(bytes) = body.next().await {
        let bytes = bytes.map_err(TaskError::operation)?;
        output
            .write(OutputStream::Stdout, &bytes)
            .await
            .map_err(TaskError::operation)?;
    }
    Ok(())
}

async fn cleanup_workload(
    task: &TaskContext,
    host: &HostName,
    name: &SlaveName,
    abandon_receipt: Option<crate::shared::ids::SandboxId>,
) -> TaskResult {
    let limits = crate::shared::limits::SandboxLimits::default();
    let ctx = super::task_history::start(
        task.context(),
        &limits,
        Some(host),
        Some(name),
        TaskOperation::Cleanup,
    )
    .await?;
    crate::native::task_history::record_step(
        &ctx,
        TaskStep::Cleanup,
        abandon_receipt
            .clone()
            .map(|receipt| TaskEvidence::Receipt { receipt }),
    )
    .await
    .map_err(TaskError::operation)?;
    install_worker_deployer(&ctx, &limits);
    let client = crate::cli::hosts::client(&ctx, &limits)
        .await
        .map_err(TaskError::operation)?;
    let pending =
        crate::native::workload::cleanup_worker(&ctx, &client, host, name, abandon_receipt)
            .await
            .map_err(TaskError::operation);
    super::task_history::finish(&ctx, pending.is_ok()).await?;
    let pending = pending?;
    let output = &task.require::<TaskEnv>()?.output;
    for receipt in pending {
        output
            .write(
                OutputStream::Stdout,
                format!("Pending Worker receipt {receipt}\n").as_bytes(),
            )
            .await
            .map_err(TaskError::operation)?;
    }
    Ok(())
}

/// The private storage selected for local workload uploads.
pub struct WorkloadStorage(NativeFs);

/// Open the private workload storage at the host entry point.
///
/// # Errors
/// Returns an error when the configured storage is unavailable.
pub async fn workload_storage(
    ctx: &foundation_context::Ctx,
) -> Result<WorkloadStorage, crate::host_client::NamedHostError> {
    crate::cli::hosts::host_files(ctx)
        .await
        .map(WorkloadStorage)
}

/// Discover a secret-free `secrets.toml` or `secrets.yaml` manifest in the
/// project directory and return its resolved secret variable names.
///
/// Fails closed when both `secrets.toml` and `secrets.yaml` exist, when the
/// manifest exceeds `max_bytes`, when parsing fails, or when the selected
/// environment is missing or ambiguous. Never logs secret values.
///
/// # Errors
/// Returns a [`TaskError`] when manifest discovery, parsing, or environment
/// resolution fails.
#[tracing::instrument(skip(files), fields(project = %files.root().display(), env = env.unwrap_or("<default>")))]
pub async fn discover_manifest_secret_names(
    files: &NativeFs,
    env: Option<&str>,
    max_bytes: usize,
) -> Result<Vec<String>, TaskError> {
    let toml_vpath = "/secrets.toml";
    let yaml_vpath = "/secrets.yaml";
    let has_toml = files
        .exists_async(toml_vpath.to_owned())
        .await
        .is_ok_and(|exists| exists)
        && files
            .stat_async(toml_vpath.to_owned())
            .await
            .is_ok_and(|meta| meta.file_type == VfsFileType::Regular);
    let has_yaml = files
        .exists_async(yaml_vpath.to_owned())
        .await
        .is_ok_and(|exists| exists)
        && files
            .stat_async(yaml_vpath.to_owned())
            .await
            .is_ok_and(|meta| meta.file_type == VfsFileType::Regular);
    if has_toml && has_yaml {
        tracing::warn!("both secrets.toml and secrets.yaml exist in the project directory");
        return Err(input(
            "ambiguous secrets manifest: both secrets.toml and secrets.yaml exist in the project directory",
        ));
    }
    let (filename, vpath, is_toml) = if has_toml {
        ("secrets.toml", toml_vpath, true)
    } else if has_yaml {
        ("secrets.yaml", yaml_vpath, false)
    } else {
        tracing::debug!("no secrets.toml or secrets.yaml manifest found in the project directory");
        return Ok(Vec::new());
    };
    let file = files
        .open_async(vpath.to_owned(), OpenMode::Read)
        .await
        .map_err(|_| input(format!("cannot read {filename}")))?;
    let bytes = file
        .read_at_async(max_bytes.saturating_add(1), 0)
        .await
        .map_err(|_| input(format!("cannot read {filename}")))?;
    if bytes.len() > max_bytes {
        return Err(input(format!(
            "{filename} exceeds the maximum manifest size limit"
        )));
    }
    let text = std::str::from_utf8(&bytes)
        .map_err(|_| input(format!("{filename} is not valid UTF-8")))?;
    let manifest = if is_toml {
        SecretManifest::parse_toml(text)
    } else {
        SecretManifest::parse_yaml(text)
    }
    .map_err(|error| input(format!("invalid {filename}: {error}")))?;
    let plan = resolve_manifest_plan(&manifest, env, filename)?;
    let names: Vec<String> = plan.mappings.keys().cloned().collect();
    tracing::info!(
        manifest = filename,
        env = %plan.env_name,
        vault = %plan.vault,
        secret_count = names.len(),
        "discovered secrets manifest"
    );
    Ok(names)
}

fn resolve_manifest_plan(
    manifest: &SecretManifest,
    env: Option<&str>,
    filename: &str,
) -> Result<ResolvedManifestPlan, TaskError> {
    if let Some(selected) = env {
        return manifest
            .resolve_for_env(selected)
            .map_err(|error| input(format!("{filename}: {error}")));
    }
    if manifest.environments.is_empty() && manifest.default_vault.is_some() {
        return manifest
            .resolve_for_env("")
            .map_err(|error| input(format!("{filename}: {error}")));
    }
    if manifest.environments.contains_key("production") {
        return manifest
            .resolve_for_env("production")
            .map_err(|error| input(format!("{filename}: {error}")));
    }
    if manifest.environments.contains_key("prod") {
        return manifest
            .resolve_for_env("prod")
            .map_err(|error| input(format!("{filename}: {error}")));
    }
    if manifest.environments.len() == 1 {
        let only = manifest
            .environments
            .keys()
            .next()
            .map_or_default(String::as_str);
        return manifest
            .resolve_for_env(only)
            .map_err(|error| input(format!("{filename}: {error}")));
    }
    if manifest.default_vault.is_some() && !manifest.shared.is_empty() {
        return manifest
            .resolve_for_env("")
            .map_err(|error| input(format!("{filename}: {error}")));
    }
    let available: Vec<&str> = manifest.environments.keys().map(String::as_str).collect();
    Err(input(format!(
        "{filename} requires --env <ENV> to select an environment (available: {})",
        available.join(", ")
    )))
}

/// Normalize declared Worker deployment options and resolve required secret
/// values with `lookup`.
///
/// Fails closed when any declared secret is missing or empty, naming all
/// missing keys. Never logs secret values.
///
/// # Errors
/// Returns a [`TaskError`] when any option is invalid or any secret is absent.
#[tracing::instrument(skip(secrets, allow_emails, lookup), fields(secret_count = secrets.len(), with_cf_access))]
pub fn prepare_worker_options_with_lookup(
    secrets: Vec<String>,
    with_cf_access: bool,
    allow_emails: Vec<String>,
    lookup: impl Fn(&str) -> Option<String>,
) -> Result<(WorkerDeployOptions, Option<Arc<dyn SecretStore>>), TaskError> {
    let options = WorkerDeployOptions {
        secrets,
        with_cf_access,
        allow_emails,
    }
    .normalized()
    .map_err(TaskError::operation)?;
    let store: Option<Arc<dyn SecretStore>> = if options.secrets.is_empty() {
        None
    } else {
        Some(Arc::new(WorkloadEnvSecrets::from_lookup(
            &options.secrets,
            lookup,
        )?))
    };
    Ok((options, store))
}

fn prepare_worker_options(
    secrets: Vec<String>,
    with_cf_access: bool,
    allow_emails: Vec<String>,
) -> Result<(WorkerDeployOptions, Option<Arc<dyn SecretStore>>), TaskError> {
    prepare_worker_options_with_lookup(secrets, with_cf_access, allow_emails, |name| {
        std::env::var(name).ok()
    })
}

async fn deploy_systemd(task: TaskContext, args: SystemdDeployArgs) -> TaskResult {
    let mut env_map = BTreeMap::new();
    for pair in args.env {
        let Some((key, value)) = pair.split_once('=') else {
            return Err(input("pass environment entries as KEY=VALUE"));
        };
        if key.is_empty() {
            return Err(input("environment variable key cannot be empty"));
        }
        env_map.insert(key.to_owned(), value.to_owned());
    }
    let spec = crate::shared::guest_deploy::SystemdServiceSpec {
        name: args.name.as_str().to_owned(),
        version: args.version,
        exec_path: args.exec,
        args: args.args,
        env: env_map,
        user: args.user,
        restart: args.restart,
        working_dir: args.working_dir,
        supplementary_groups: args.groups,
        kill_mode: args.kill_mode,
        create_home: args.create_home,
        environment_file: args.env_file,
    };
    spec.validate().map_err(TaskError::operation)?;

    let files = task.require::<NativeFs>()?;
    let (workload, source) = client_source(
        &files,
        DeployInput::Systemd {
            source: args.source,
            spec,
        },
    )
    .await?;
    let request = DeployRequest {
        host: Some(args.host),
        name: args.name,
        input: workload,
        firecracker_launch: crate::shared::spec::FirecrackerLaunch::HostDefault,
        worker_options: WorkerDeployOptions::default(),
    };
    let limits = crate::shared::limits::SandboxLimits::default().with_create_timeout_seconds(
        None,
        None,
        args.timeout,
    );
    let context = super::task_history::start(
        task.context(),
        &limits,
        request.host.as_ref(),
        Some(&request.name),
        crate::shared::task_history::TaskOperation::Deploy,
    )
    .await?;
    let client = crate::cli::hosts::client(&context, &limits)
        .await
        .map_err(TaskError::operation)?;
    let staging = task.require::<WorkloadStorage>()?.0.clone();
    context.store(task.cancellation().clone());
    let files = DeployFiles {
        source: Arc::new(source),
        staging: Arc::new(staging),
    };
    let progress = Arc::new(|progress| match progress {
        DeployProgress::Accepted => eprintln!("ewe_sandbox: target accepted the systemd service"),
        DeployProgress::Packaged { bytes } => eprintln!("ewe_sandbox: prepared {bytes} bytes"),
        DeployProgress::Sending { bytes, total } if bytes == total => {
            eprintln!("ewe_sandbox: sent {total} bytes, waiting for systemd activation");
        }
        DeployProgress::Activating(step) => eprintln!("ewe_sandbox: activation {step:?}"),
        _ => {}
    });
    let result =
        crate::native::workload::deploy(&context, &client, files, request, limits, progress)
            .await
            .map_err(TaskError::operation);
    super::task_history::finish(&context, result.is_ok()).await?;
    let result = result?;
    let output = match result.service_address {
        Some(address) => format!("{}\n{address}\n", result.id),
        None => format!("{}\n", result.id),
    };
    task.require::<TaskEnv>()?
        .output
        .write(OutputStream::Stdout, output.as_bytes())
        .await
        .map_err(TaskError::operation)
}

fn select_deploy_input(args: &mut DeployArgs) -> Result<DeployInput, TaskError> {
    match (
        args.input.take(),
        args.rootfs.take(),
        args.kernel.take(),
        args.preset.take(),
    ) {
        (project, None, None, Some(selector)) => Ok(DeployInput::Preset {
            project: project.unwrap_or_else(|| PathBuf::from(".")),
            selector,
        }),
        (Some(path), None, None, None) => Ok(DeployInput::ProjectOrArchive(path)),
        (None, Some(disk), Some(kernel), None) => Ok(DeployInput::Guest {
            disk,
            kernel,
            recipe: args.file.take(),
        }),
        _ => Err(input(
            "supply a directory, compressed program, or disk and kernel",
        )),
    }
}

async fn deploy_workload(task: TaskContext, mut args: DeployArgs) -> TaskResult {
    let workload = select_deploy_input(&mut args)?;
    let limits = crate::shared::limits::SandboxLimits::default().with_create_timeout_seconds(
        None,
        None,
        args.timeout,
    );
    let files = task.require::<NativeFs>()?;
    let (workload, source) = client_source(&files, workload).await?;
    let mut declared_secrets = args.secrets;
    if matches!(&workload, DeployInput::ProjectOrArchive(path) if path.as_os_str().is_empty()) {
        let discovered = discover_manifest_secret_names(
            &source,
            args.env.as_deref(),
            limits.max_message_bytes,
        )
        .await?;
        declared_secrets.extend(discovered);
    }
    let (worker_options, secret_store) =
        prepare_worker_options(declared_secrets, args.with_cf_access, args.allow_emails)?;
    let redacted_env = worker_options.secrets.clone();
    let request = DeployRequest {
        host: args.host,
        name: args.name.ok_or_else(|| input("supply a sandbox name"))?,
        input: workload,
        firecracker_launch: if args.unjailed {
            crate::shared::spec::FirecrackerLaunch::Unjailed
        } else {
            crate::shared::spec::FirecrackerLaunch::HostDefault
        },
        worker_options,
    };
    let context = super::task_history::start(
        task.context(),
        &limits,
        request.host.as_ref(),
        Some(&request.name),
        crate::shared::task_history::TaskOperation::Deploy,
    )
    .await?;
    let client = crate::cli::hosts::client(&context, &limits)
        .await
        .map_err(TaskError::operation)?;
    let staging = task.require::<WorkloadStorage>()?.0.clone();
    context.store(task.cancellation().clone());
    install_worker_deployer_with_secrets(&context, &limits, secret_store);
    context.store(worker_builder(
        source.root().to_path_buf(),
        staging.root().to_path_buf(),
        limits.clone(),
        redacted_env,
    ));
    #[cfg(all(target_os = "linux", feature = "images", feature = "artifacts-remote"))]
    context.store(guest_builder(source.root().to_path_buf()).map_err(TaskError::operation)?);
    let files = DeployFiles {
        source: Arc::new(source),
        staging: Arc::new(staging),
    };
    let progress = Arc::new(|progress| match progress {
        DeployProgress::PresetSelected { base } => eprintln!("ewe_sandbox: selected {base}"),
        DeployProgress::Accepted => eprintln!("ewe_sandbox: target accepted the workload"),
        DeployProgress::Packaged { bytes } => eprintln!("ewe_sandbox: prepared {bytes} bytes"),
        DeployProgress::Sending { bytes, total } if bytes == total => {
            eprintln!("ewe_sandbox: sent {total} bytes, waiting for activation");
        }
        DeployProgress::Sending { .. } => {}
        DeployProgress::WorkerReserved { receipt } => {
            eprintln!("ewe_sandbox: reserved Worker receipt {receipt}");
        }
        DeployProgress::Activating(step) => eprintln!("ewe_sandbox: activation {step:?}"),
    });
    let result =
        crate::native::workload::deploy(&context, &client, files, request, limits, progress)
            .await
            .map_err(TaskError::operation);
    super::task_history::finish(&context, result.is_ok()).await?;
    let result = result?;
    let output = match result.service_address {
        Some(address) => format!("{}\n{address}\n", result.id),
        None => format!("{}\n", result.id),
    };
    task.require::<TaskEnv>()?
        .output
        .write(OutputStream::Stdout, output.as_bytes())
        .await
        .map_err(TaskError::operation)
}

pub(super) fn install_worker_deployer(
    ctx: &foundation_context::Ctx,
    limits: &crate::shared::limits::SandboxLimits,
) {
    install_worker_deployer_with_secrets(ctx, limits, None);
}

fn install_worker_deployer_with_secrets(
    ctx: &foundation_context::Ctx,
    limits: &crate::shared::limits::SandboxLimits,
    secrets: Option<Arc<dyn SecretStore>>,
) {
    use crate::host_client::NamedHostError;
    use crate::native::workload::WorkerLocalDeployment;
    use crate::project_deploy::workload_provider::WorkerWorkloadDeployer;
    use crate::shared::error::SandboxError;
    use foundation_deployment_cloudflare::deploy::wrangler::WranglerOutputLimits;

    let http = crate::native::deploy::deployment_http_client(limits);
    let deployer = WorkerWorkloadDeployer::new(http, WranglerOutputLimits::default());
    let mut local = WorkerLocalDeployment::new(deployer, |_| {
        required_env("CLOUDFLARE_API_TOKEN")
            .map(Secret::new)
            .map_err(|_| {
                NamedHostError::Sandbox(SandboxError::Io {
                    op: "read the local Cloudflare credential".into(),
                    message: "CLOUDFLARE_API_TOKEN is required".into(),
                })
            })
    });
    if let Some(store) = secrets {
        local = local.with_secrets(store);
    }
    ctx.store(local);
}

struct WorkloadEnvSecrets(BTreeMap<String, Secret>);

impl WorkloadEnvSecrets {
    fn from_lookup(
        names: &[String],
        lookup: impl Fn(&str) -> Option<String>,
    ) -> Result<Self, TaskError> {
        let mut values = BTreeMap::new();
        let mut missing = Vec::new();
        for name in names {
            if name.eq_ignore_ascii_case("CLOUDFLARE_API_TOKEN") {
                return Err(input(
                    "the account management token cannot be a Worker secret",
                ));
            }
            match lookup(name).filter(|value| !value.is_empty()) {
                Some(value) => {
                    values.insert(name.clone(), Secret::new(value));
                }
                None => {
                    missing.push(name.as_str());
                }
            }
        }
        if missing.len() == 1 {
            return Err(input(format!(
                "Worker secret {} is missing or empty in the local environment",
                missing[0]
            )));
        }
        if !missing.is_empty() {
            return Err(input(format!(
                "Worker secrets missing or empty in the local environment: {}",
                missing.join(", ")
            )));
        }
        Ok(Self(values))
    }
}

impl SecretStore for WorkloadEnvSecrets {
    fn get(
        &self,
        name: &str,
        source: &SecretSource,
    ) -> DeployFuture<'_, Result<Secret, DeployError>> {
        let value = (*source == SecretSource::WorkerSecret)
            .then(|| self.0.get(name).cloned())
            .flatten();
        let name = name.to_owned();
        Box::pin(async move {
            value.ok_or_else(|| DeployError::Auth {
                message: format!("declared Worker secret {name} is unavailable"),
            })
        })
    }
}

fn worker_builder(
    root: PathBuf,
    staging: PathBuf,
    limits: crate::shared::limits::SandboxLimits,
    redacted_env: Vec<String>,
) -> crate::native::workload::WorkerBuild {
    use crate::native::workload::WorkerBuild;
    use crate::shared::error::SandboxError;
    let runner = Arc::new(WorkerCommands {
        output_limit: limits.max_error_message,
        redacted_env,
    });
    WorkerBuild::new(move |ctx, project, target| {
        let runner = runner.clone();
        let project = root.join(project);
        let staging = staging.clone();
        let limits = limits.clone();
        Box::pin(async move {
            crate::project_deploy::workload_build::build_project_worker(
                &ctx, runner, &project, &staging, target, limits,
            )
            .await
            .map_err(|error| {
                crate::host_client::NamedHostError::Sandbox(SandboxError::Io {
                    op: "prepare the Worker modules".into(),
                    message: error.to_string(),
                })
            })
        })
    })
}

struct WorkerCommands {
    output_limit: usize,
    redacted_env: Vec<String>,
}

impl foundation_deployment_cloudflare::deploy::CommandRunner for WorkerCommands {
    fn run(
        &self,
        spec: foundation_deployment_cloudflare::deploy::CommandSpec,
    ) -> foundation_deployment_cloudflare::deploy::DeployFuture<
        '_,
        Result<
            foundation_deployment_cloudflare::deploy::CommandOutput,
            foundation_deployment_cloudflare::deploy::DeployError,
        >,
    > {
        use foundation_deployment_cloudflare::deploy::{CommandOutput, DeployError};
        use std::io::Read as _;
        use std::process::{Command, Stdio};

        let limit = self.output_limit as u64;
        let redacted_env = self.redacted_env.clone();
        Box::pin(async move {
            crate::native::workload::background(move || {
                if spec.stdin.is_some() {
                    return Err(std::io::Error::other("Worker build input must use a file"));
                }
                let mut command = Command::new(spec.program);
                command
                    .args(spec.args)
                    .env_remove("CLOUDFLARE_API_TOKEN")
                    .env_remove("CLOUDFLARE_API_KEY")
                    .env_remove("CLOUDFLARE_EMAIL")
                    .env_remove("CF_API_TOKEN")
                    .env_remove("CF_API_KEY")
                    .env_remove("CF_API_EMAIL")
                    .stdin(Stdio::null())
                    .stdout(Stdio::piped())
                    .stderr(Stdio::null());
                for name in &redacted_env {
                    command.env_remove(name);
                }
                if let Some(directory) = spec.cwd {
                    command.current_dir(directory);
                }
                let mut child = command.spawn()?;
                let mut stdout = child
                    .stdout
                    .take()
                    .ok_or_else(|| std::io::Error::other("Worker build has no output pipe"))?;
                let mut capture = Vec::new();
                let output = (&mut stdout).take(limit).read_to_end(&mut capture);
                let drain = std::io::copy(&mut stdout, &mut std::io::sink());
                let status = child.wait()?;
                output?;
                drain?;
                Ok(CommandOutput {
                    code: status.code().unwrap_or(1),
                    stdout: String::from_utf8_lossy(&capture).into_owned(),
                    stderr: String::new(),
                })
            })
            .await
            .map_err(|error| DeployError::Io {
                op: "run the Worker builder".into(),
                message: error.to_string(),
            })
        })
    }
}

#[cfg(all(target_os = "linux", feature = "images", feature = "artifacts-remote"))]
fn guest_builder(source_root: PathBuf) -> std::io::Result<crate::native::workload::GuestBuild> {
    use crate::native::workload::{background, GuestBuild};
    use crate::shared::spec::GuestArch;
    use std::process::{Command, Stdio};

    let operator = std::env::current_exe()?;
    Ok(GuestBuild::new(move |project, arch| {
        let operator = operator.clone();
        let directory = source_root.join(project);
        Box::pin(background(move || {
            if arch != GuestArch::host() {
                return Err(std::io::Error::other(
                    "this client cannot build the target guest architecture. Supply the portable builds directory or explicit disk and kernel",
                ));
            }
            let selected = match arch {
                GuestArch::X86_64 => "--amd64",
                GuestArch::Aarch64 => "--arm64",
            };
            for command in [["image", "build", "."], ["kernel", "build", selected]] {
                let outcome = Command::new(&operator)
                    .current_dir(&directory)
                    .args(command)
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .status()?;
                if !outcome.success() {
                    return Err(std::io::Error::other(format!(
                        "the {} build failed with {outcome}",
                        command[0]
                    )));
                }
            }
            Ok(())
        }))
    }))
}

struct ClientPaths {
    directory: PathBuf,
    root: PathBuf,
}

impl ClientPaths {
    fn open(first: &Path) -> Result<Self, TaskError> {
        let directory = std::env::current_dir().map_err(TaskError::operation)?;
        let absolute = directory.join(first);
        let root = absolute
            .ancestors()
            .last()
            .ok_or_else(|| input("cannot find the input volume"))?
            .to_path_buf();
        Ok(Self { directory, root })
    }

    fn translate(&self, path: &Path) -> Result<PathBuf, TaskError> {
        let absolute = self.directory.join(path);
        let relative = absolute
            .strip_prefix(&self.root)
            .map_err(|_| input("use one client volume for this deployment"))?;
        let mut result = PathBuf::new();
        for part in relative.components() {
            match part {
                Component::CurDir => {}
                Component::Normal(value) => result.push(value),
                Component::ParentDir if result.pop() => {}
                _ => return Err(input("the input path leaves the client volume")),
            }
        }
        Ok(result)
    }
}

async fn client_source(
    files: &NativeFs,
    input: DeployInput,
) -> Result<(DeployInput, NativeFs), TaskError> {
    let first = match &input {
        DeployInput::ProjectOrArchive(path)
        | DeployInput::Preset { project: path, .. }
        | DeployInput::Guest { disk: path, .. }
        | DeployInput::Systemd { source: path, .. } => path,
    };
    let paths = ClientPaths::open(first)?;
    let filesystem = files
        .scope_directory_async(paths.root.clone())
        .await
        .map_err(TaskError::operation)?;
    let input = match input {
        DeployInput::Preset { project, selector } => {
            let relative = paths.translate(&project)?;
            let source = files
                .scope_directory_async(paths.root.join(relative))
                .await
                .map_err(TaskError::operation)?;
            return Ok((
                DeployInput::Preset {
                    project: PathBuf::new(),
                    selector,
                },
                source,
            ));
        }
        DeployInput::ProjectOrArchive(path) => {
            let path = paths.translate(&path)?;
            let source =
                crate::native::workload::virtual_path(&path).map_err(TaskError::operation)?;
            if filesystem
                .exists_async(source.clone())
                .await
                .map_err(TaskError::operation)?
                && filesystem
                    .stat_async(source)
                    .await
                    .map_err(TaskError::operation)?
                    .file_type
                    == VfsFileType::Directory
            {
                let project = files
                    .scope_directory_async(paths.root.join(path))
                    .await
                    .map_err(TaskError::operation)?;
                return Ok((DeployInput::ProjectOrArchive(PathBuf::new()), project));
            }
            DeployInput::ProjectOrArchive(path)
        }
        DeployInput::Guest {
            disk,
            kernel,
            recipe,
        } => {
            let disk = paths.translate(&disk)?;
            let kernel = paths.translate(&kernel)?;
            let recipe = if let Some(recipe) = recipe {
                paths.translate(&recipe)?
            } else {
                let beside = disk.with_file_name("Sandboxfile");
                let path =
                    crate::native::workload::virtual_path(&beside).map_err(TaskError::operation)?;
                if filesystem
                    .exists_async(path)
                    .await
                    .map_err(TaskError::operation)?
                {
                    beside
                } else {
                    paths.translate(Path::new("Sandboxfile"))?
                }
            };
            DeployInput::Guest {
                disk,
                kernel,
                recipe: Some(recipe),
            }
        }
        DeployInput::Systemd { source, spec } => {
            return client_systemd_source(files, &paths, filesystem, source, spec).await;
        }
    };
    Ok((input, filesystem))
}

async fn client_systemd_source(
    files: &NativeFs,
    paths: &ClientPaths,
    filesystem: NativeFs,
    source: PathBuf,
    spec: crate::shared::guest_deploy::SystemdServiceSpec,
) -> Result<(DeployInput, NativeFs), TaskError> {
    let path = paths.translate(&source)?;
    let vfs_path = crate::native::workload::virtual_path(&path).map_err(TaskError::operation)?;
    if filesystem
        .exists_async(vfs_path.clone())
        .await
        .map_err(TaskError::operation)?
        && filesystem
            .stat_async(vfs_path)
            .await
            .map_err(TaskError::operation)?
            .file_type
            == VfsFileType::Directory
    {
        let dir_fs = files
            .scope_directory_async(paths.root.join(path))
            .await
            .map_err(TaskError::operation)?;
        return Ok((
            DeployInput::Systemd {
                source: PathBuf::new(),
                spec,
            },
            dir_fs,
        ));
    }
    Ok((DeployInput::Systemd { source: path, spec }, filesystem))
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
