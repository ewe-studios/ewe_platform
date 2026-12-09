//! The native task adapter for deployment plans that a project owns.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;

use async_trait::async_trait;
use clap::Args;
use foundation_deployment_cloudflare::deploy::wrangler::{
    prepare_wrangler_output, wrangler_toml_for_built_module, WranglerOutputLimits,
};
use foundation_deployment_cloudflare::deploy::{
    validate, DeployError, DeployFuture, SecretRef, SecretSource, SecretStore,
};
use foundation_deployment_docker::client::DockerClient;
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_nativeapis::shared::vfs::{AsyncVfsFile, AsyncVfsFileSystem, OpenMode, VfsFileType};
use foundation_netio::HttpClientBuilder;
use foundation_tasks::{OutputStream, TaskContext, TaskEnv, TaskResult};

pub use foundation_deployment_cloudflare::deploy::{
    Binding, ContainerImage, DeploymentPlan, SandboxWorkerBuild, SandboxWorkerImage,
};
pub use foundation_tasks::{TaskError, TaskSet};

use super::{
    CloudflareRegistryCredentials, CloudflareRegistryProvider, DeploymentCredentials,
    DeploymentDefinition, DeploymentKey, DeploymentRegistry, DeploymentUpdate,
    DurableObjectLocationHint, FileRegistry, ProjectDeploymentError, ProjectDeploymentService,
};
use crate::shared::ids::SandboxId;
use crate::shared::image_reference::{OciReference, DOCKER_HUB_REGISTRY};
use crate::shared::{limits::SandboxLimits, Secret};

/// Inputs that the project's plan function uses to select its own settings.
pub struct ProjectPlanInputs<'a> {
    /// The selected registered deployment.
    pub definition: &'a DeploymentDefinition,
    /// The prepared Worker bundle entry path.
    pub worker_main: PathBuf,
    /// The tag of the image already in Docker Engine.
    pub guest_image: String,
}

/// Register deploy and Wrangler configuration tasks for one project-owned plan.
///
/// # Errors
/// Returns a task registration error for invalid names.
pub fn project_task_set<F>(project: &'static str, plan: F) -> Result<TaskSet, TaskError>
where
    F: Fn(ProjectPlanInputs<'_>) -> Result<DeploymentPlan, TaskError> + Send + Sync + 'static,
{
    let mut tasks = TaskSet::new(project).with_namespace("project");
    let plan = Arc::new(plan);
    let deploy_plan = Arc::clone(&plan);
    tasks.add(
        "deploy",
        "Deploy one registered Cloudflare control plane",
        move |task, args| {
            let plan = Arc::clone(&deploy_plan);
            async move { deploy(task, project, args, &*plan).await }
        },
    )?;
    tasks.expose("deploy", &["tasks", "deploy"])?;
    tasks.add(
        "wrangler-config",
        "Write Wrangler configuration for a built Worker module",
        move |task, args| {
            let plan = Arc::clone(&plan);
            async move { wrangler_config(task, project, args, &*plan).await }
        },
    )?;
    tasks.expose("wrangler-config", &["tasks", "wrangler-config"])?;
    Ok(tasks)
}

/// Run a project's native task set with the command environment.
pub fn run_native_tasks(tasks: Result<TaskSet, TaskError>) -> ExitCode {
    foundation_tasks::run_entry("project", move |mut runner| {
        Box::pin(async move {
            runner.register(tasks?)?;
            runner.run().await
        })
    })
}

#[derive(Debug, Args)]
struct WranglerConfigArgs {
    /// Name of a registered deployment in this project.
    name: String,
    /// Directory that contains the project deployment registry.
    #[arg(long, default_value = ".")]
    project_root: PathBuf,
    /// Path to the built Worker entry module.
    #[arg(long)]
    worker_main: PathBuf,
    /// Tag of the prepared Linux AMD64 image in Docker Engine.
    #[arg(long)]
    guest_image: String,
}

async fn wrangler_config<F>(
    task: TaskContext,
    project: &str,
    args: WranglerConfigArgs,
    plan: &F,
) -> TaskResult
where
    F: Fn(ProjectPlanInputs<'_>) -> Result<DeploymentPlan, TaskError> + Sync,
{
    if task.cancellation().is_cancelled() {
        return Err(TaskError::Cancelled);
    }
    let key = DeploymentKey::new(project, args.name).map_err(TaskError::operation)?;
    let (root, registry) = open_registry(&task, project, &args.project_root)?;
    let record = registry.read(&key).await.map_err(TaskError::operation)?;
    let mut plan = plan(ProjectPlanInputs {
        definition: &record.definition,
        worker_main: root.join(args.worker_main),
        guest_image: args.guest_image,
    })?;
    validate(&plan).map_err(TaskError::operation)?;
    for container in &mut plan.containers {
        if let ContainerImage::LocalImage(tag) = &mut container.image {
            let mut reference = OciReference::parse(tag).map_err(TaskError::operation)?;
            if reference.registry == DOCKER_HUB_REGISTRY {
                "docker.io".clone_into(&mut reference.registry);
            }
            *tag = reference.to_string();
        }
    }
    let config = wrangler_toml_for_built_module(&plan);
    task.require::<TaskEnv>()?
        .output
        .write(OutputStream::Stdout, config.as_bytes())
        .await
        .map_err(TaskError::operation)
}

fn open_registry(
    task: &TaskContext,
    project: &str,
    path: &Path,
) -> Result<(PathBuf, FileRegistry<NativeFs>), TaskError> {
    let root = NativeFs::new(path)
        .map_err(|_| TaskError::operation(std::io::Error::other("open the project root")))?;
    let path = root.root().to_path_buf();
    let registry =
        FileRegistry::new(task.context(), project, root).map_err(TaskError::operation)?;
    Ok((path, registry))
}

#[derive(Debug, Args)]
struct DeployArgs {
    /// Name of a registered deployment in this project.
    name: String,
    /// Directory that contains the project deployment registry.
    #[arg(long, default_value = ".")]
    project_root: PathBuf,
    /// JavaScript source path, or module name in the Wrangler output.
    #[arg(long)]
    worker_main: Option<PathBuf>,
    /// Multipart artifact written by Wrangler dry-run.
    #[arg(long)]
    wrangler_output: Option<PathBuf>,
    /// Tag of the prepared Linux AMD64 image in Docker Engine.
    #[arg(long)]
    guest_image: String,
    /// Private file that holds the control plane bearer token.
    #[arg(long)]
    token_file: PathBuf,
    /// Store the placement hint on the selected deployment.
    #[arg(long)]
    durable_object_location_hint: Option<DurableObjectLocationHint>,
}

async fn deploy<F>(task: TaskContext, project: &str, args: DeployArgs, plan: &F) -> TaskResult
where
    F: Fn(ProjectPlanInputs<'_>) -> Result<DeploymentPlan, TaskError> + Sync,
{
    if task.cancellation().is_cancelled() {
        return Err(TaskError::Cancelled);
    }
    let key = DeploymentKey::new(project, args.name).map_err(TaskError::operation)?;
    let (project_root, registry) = open_registry(&task, project, &args.project_root)?;
    let mut record = registry.read(&key).await.map_err(TaskError::operation)?;
    if let Some(hint) = args.durable_object_location_hint {
        if record.definition.durable_object_location_hint != Some(hint) {
            let mut definition = record.definition.clone();
            definition.durable_object_location_hint = Some(hint);
            record = registry
                .compare_update(
                    &key,
                    record.revision,
                    DeploymentUpdate::Definition(definition),
                )
                .await
                .map_err(TaskError::operation)?;
        }
    }
    let worker_main = match (&args.wrangler_output, args.worker_main) {
        (Some(_), Some(name)) => name,
        (Some(_), None) => PathBuf::from("index.js"),
        (None, entry) => {
            project_root.join(entry.unwrap_or_else(|| PathBuf::from("build/index.js")))
        }
    };
    let plan = plan(ProjectPlanInputs {
        definition: &record.definition,
        worker_main,
        guest_image: args.guest_image,
    })?;
    let mut staged = None;
    let prepared = if let Some(path) = args.wrangler_output {
        let directory = WorkerStage::new(&project_root, task.context())?;
        let bundle = prepare_wrangler_output(
            &project_root.join(path),
            &directory.0,
            &plan,
            WranglerOutputLimits::default(),
        )
        .await
        .map_err(TaskError::operation)?;
        staged = Some(directory);
        Some(bundle)
    } else {
        None
    };
    let limits = SandboxLimits::default().for_cloudflare();
    let maximum_token_bytes = limits.max_error_message;
    let http = HttpClientBuilder::new()
        .read_timeout(limits.boot_timeout)
        .build();
    let engine = DockerClient::connect_with_defaults().map_err(TaskError::operation)?;
    let mut provider = CloudflareRegistryProvider::new(engine, http, limits);
    if let Some(bundle) = prepared {
        provider = provider.with_prepared_worker(bundle);
    }
    let credentials = TaskCredentials {
        token_file: args.token_file,
        maximum_token_bytes,
        references: plan.secrets.clone(),
    };
    let record = ProjectDeploymentService::new(&registry, &provider)
        .deploy(task.context(), &key, record.revision, plan, &credentials)
        .await
        .map_err(TaskError::operation)?;
    drop(staged);
    let confirmed = record.confirmed.ok_or_else(|| {
        TaskError::operation(std::io::Error::other(
            "the provider did not confirm the deployment",
        ))
    })?;
    let resources = confirmed.provider.resources;
    let message = format!(
        "Address {}\nWorker {}\nApplication {}\n",
        confirmed.provider.worker_address, resources.worker_id, resources.container_id,
    );
    task.require::<TaskEnv>()?
        .output
        .write(OutputStream::Stdout, message.as_bytes())
        .await
        .map_err(TaskError::operation)
}

struct WorkerStage(PathBuf);

impl WorkerStage {
    fn new(project_root: &Path, ctx: &foundation_context::Ctx) -> Result<Self, TaskError> {
        let stage = project_root.join(format!(".worker-upload-{}", SandboxId::generate(ctx)));
        let mut builder = std::fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt as _;
            builder.mode(0o700);
        }
        builder.create(&stage).map_err(TaskError::operation)?;
        Ok(Self(stage))
    }
}

impl Drop for WorkerStage {
    fn drop(&mut self) {
        if let Err(error) = std::fs::remove_dir_all(&self.0) {
            tracing::warn!(%error, path = %self.0.display(), "cannot remove the Worker upload directory");
        }
    }
}

struct TaskCredentials {
    token_file: PathBuf,
    maximum_token_bytes: usize,
    references: Vec<SecretRef>,
}

#[async_trait]
impl DeploymentCredentials<CloudflareRegistryCredentials> for TaskCredentials {
    async fn for_account(
        &self,
        _account_id: &str,
    ) -> Result<CloudflareRegistryCredentials, ProjectDeploymentError> {
        let deployment_token = std::env::var("CLOUDFLARE_API_TOKEN")
            .ok()
            .filter(|token| !token.is_empty())
            .map(Secret::new)
            .ok_or(ProjectDeploymentError::Credentials)?;
        let control_token = read_private_token(&self.token_file, self.maximum_token_bytes).await?;
        let mut secrets = BTreeMap::new();
        for reference in &self.references {
            if reference.source != SecretSource::WorkerSecret {
                return Err(ProjectDeploymentError::Credentials);
            }
            let value = if reference.name == "SANDBOX_TOKEN" {
                control_token.clone()
            } else {
                std::env::var(&reference.name)
                    .ok()
                    .filter(|value| !value.is_empty())
                    .map(Secret::new)
                    .ok_or(ProjectDeploymentError::Credentials)?
            };
            secrets.insert(reference.name.clone(), value);
        }
        Ok(CloudflareRegistryCredentials {
            deployment_token,
            control_token,
            worker_secrets: Arc::new(ProjectSecrets(secrets)),
        })
    }
}

pub(crate) async fn read_private_token(
    file: &Path,
    maximum: usize,
) -> Result<Secret, ProjectDeploymentError> {
    let parent = file
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let leaf = file
        .file_name()
        .and_then(std::ffi::OsStr::to_str)
        .ok_or(ProjectDeploymentError::Credentials)?;
    let root = NativeFs::new(parent).map_err(|_| ProjectDeploymentError::Credentials)?;
    let file = root
        .open_async(format!("/{leaf}"), OpenMode::Read)
        .await
        .map_err(|_| ProjectDeploymentError::Credentials)?;
    let meta = file
        .metadata_async()
        .await
        .map_err(|_| ProjectDeploymentError::Credentials)?;
    if meta.file_type != VfsFileType::Regular {
        return Err(ProjectDeploymentError::Credentials);
    }
    #[cfg(unix)]
    if meta.permissions & 0o077 != 0 {
        return Err(ProjectDeploymentError::Credentials);
    }
    let size = usize::try_from(meta.size).map_err(|_| ProjectDeploymentError::Credentials)?;
    if size > maximum {
        return Err(ProjectDeploymentError::Credentials);
    }
    let bytes = file
        .read_at_async(size, 0)
        .await
        .map_err(|_| ProjectDeploymentError::Credentials)?;
    let token = std::str::from_utf8(&bytes)
        .map_err(|_| ProjectDeploymentError::Credentials)?
        .lines()
        .next()
        .unwrap_or_default()
        .trim();
    if token.is_empty() || !token.bytes().all(|byte| byte.is_ascii_graphic()) {
        return Err(ProjectDeploymentError::Credentials);
    }
    Ok(Secret::new(token))
}

struct ProjectSecrets(BTreeMap<String, Secret>);

impl SecretStore for ProjectSecrets {
    fn get(
        &self,
        name: &str,
        source: &SecretSource,
    ) -> DeployFuture<'_, Result<Secret, DeployError>> {
        let value = self
            .0
            .get(name)
            .filter(|_| *source == SecretSource::WorkerSecret)
            .cloned();
        Box::pin(async move {
            value.ok_or_else(|| DeployError::InvalidPlan {
                field: "secrets".into(),
                reason: "unknown project secret reference".into(),
            })
        })
    }
}
