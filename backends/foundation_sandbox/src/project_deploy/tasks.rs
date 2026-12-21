//! The native task adapter for deployment plans that a project owns.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;

use async_trait::async_trait;
use clap::{Args, ValueEnum};
use foundation_context::Ctx;
use foundation_deployment_cloudflare::deploy::wrangler::{
    prepare_release_worker, prepare_wrangler_output, wrangler_toml_for_built_module,
    WranglerOutputLimits,
};
use foundation_deployment_cloudflare::deploy::{
    validate, DeployError, DeployFuture, PreparedWorkerBundle, SecretRef, SecretSource, SecretStore,
};
use foundation_deployment_docker::client::DockerClient;
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_nativeapis::shared::vfs::{AsyncVfsFile, AsyncVfsFileSystem, OpenMode, VfsFileType};
use foundation_sandbox_release::preset::{
    resolve_preset, PresetReference, PresetResolutionError, PresetTarget,
};
use foundation_sandbox_release::worker_archive::extract_worker_upload;
use foundation_sandbox_release::{Catalog, GuestArch, CATALOG_FILE, VERIFIED_CATALOG_DIRECTORY};
use foundation_tasks::{OutputStream, TaskContext, TaskEnv, TaskResult};

pub use foundation_deployment_cloudflare::deploy::{
    Binding, ContainerImage, DeploymentPlan, SandboxWorkerBuild, SandboxWorkerImage,
};
pub use foundation_tasks::{TaskError, TaskSet};

use super::{
    CloudflarePresetDeployment, CloudflareRegistryCredentials, CloudflareRegistryProvider,
    DeploymentCredentials, DeploymentDefinition, DeploymentKey, DeploymentRecord,
    DeploymentRegistry, DeploymentUpdate, DeploymentVerification, DurableObjectLocationHint,
    FileRegistry, ProjectDeploymentError, ProjectDeploymentService,
};
use crate::host_client::{FileHostRegistry, HostName};
use crate::native::task_history::{TaskRun, TaskStore};
use crate::shared::control::record::created_unix_ms;
use crate::shared::host::{HostConfig as SandboxHostConfig, SandboxHost};
use crate::shared::ids::SandboxId;
use crate::shared::image_reference::{OciReference, DOCKER_HUB_REGISTRY};
use crate::shared::task_history::{
    TaskCaller, TaskDescriptor, TaskEvidence, TaskId, TaskOperation, TaskReason, TaskScope,
    TaskState, TaskStep, TaskTarget,
};
use crate::shared::{limits::SandboxLimits, Secret};

/// Inputs that the project's plan function uses to select its own settings.
pub struct ProjectPlanInputs<'a> {
    /// The selected registered deployment.
    pub definition: &'a DeploymentDefinition,
    /// The prepared Worker bundle entry path.
    pub worker_main: PathBuf,
    /// The tag of the image already in Docker Engine.
    ///
    /// A Cloudflare preset replaces this image with its pinned registry image.
    /// The value is empty when the caller supplies no `--guest-image`.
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
            async move {
                let scoped = open_task(&task, TaskOperation::Provision).await?;
                let result = deploy(TaskContext::new(scoped.clone()), project, args, &*plan).await;
                finish_task(&scoped, result).await
            }
        },
    )?;
    tasks.expose("deploy", &["tasks", "deploy"])?;
    tasks.add(
        "wrangler-config",
        "Write Wrangler configuration for a built Worker module",
        move |task, args| {
            let plan = Arc::clone(&plan);
            async move {
                let scoped = open_task(&task, TaskOperation::Build).await?;
                let result =
                    wrangler_config(TaskContext::new(scoped.clone()), project, args, &*plan).await;
                finish_task(&scoped, result).await
            }
        },
    )?;
    tasks.expose("wrangler-config", &["tasks", "wrangler-config"])?;
    Ok(tasks)
}

async fn open_task(task: &TaskContext, operation: TaskOperation) -> Result<Ctx, TaskError> {
    let ctx = task.context();
    if task.cancellation().is_cancelled() {
        return Err(TaskError::Cancelled);
    }
    let host = SandboxHost::from_ctx(ctx).map_err(TaskError::operation)?;
    let files = task.require::<NativeFs>()?;
    let registry_root = host.config.registry_dir.clone();
    files
        .create_directory_tree_async(registry_root.clone(), 0o700)
        .await
        .map_err(TaskError::operation)?;
    let files = files
        .scope_directory_async(registry_root)
        .await
        .map_err(TaskError::operation)?;
    let plane = FileHostRegistry::new(ctx, files.clone())
        .local_identity(ctx)
        .await
        .map_err(TaskError::operation)?;
    let descriptor = TaskDescriptor {
        id: TaskId::generate(ctx),
        parent: None,
        operation,
        scope: TaskScope {
            plane,
            personal: None,
            caller: TaskCaller::Local,
        },
        target: TaskTarget {
            host: HostName::local(),
            workload: None,
        },
        created_ms: created_unix_ms(ctx),
    };
    let store = Arc::new(TaskStore::new(ctx, files, &SandboxLimits::default()));
    let run = TaskRun::start(ctx, store, descriptor, None)
        .await
        .map_err(TaskError::operation)?;
    let scoped = ctx.fork();
    scoped.store(run);
    Ok(scoped)
}

async fn finish_task(ctx: &Ctx, result: TaskResult) -> TaskResult {
    let run = ctx.get::<TaskRun>().ok_or_else(|| {
        TaskError::operation(std::io::Error::other(
            "the project task has no saved history",
        ))
    })?;
    let current = run.current().await.map_err(TaskError::operation)?;
    if current.state == TaskState::Completed {
        return result;
    }
    let (state, reason) = if result.is_ok() {
        (TaskState::Completed, None)
    } else if current
        .client_events
        .iter()
        .any(|event| event.step == TaskStep::Publish)
    {
        (TaskState::Blocked, Some(TaskReason::ProviderOutcomeUnknown))
    } else {
        (TaskState::Failed, Some(TaskReason::RequestFailed))
    };
    let recorded = run
        .event(ctx, TaskStep::Complete, state, None, reason)
        .await
        .map(|_| ())
        .map_err(TaskError::operation);
    result.and(recorded)
}

async fn record_project_revision(
    task: &TaskContext,
    step: TaskStep,
    state: TaskState,
    record: &DeploymentRecord,
) -> TaskResult {
    let history = task.require::<TaskRun>()?;
    if state == TaskState::Running {
        history.check_cancel().await.map_err(TaskError::operation)?;
    }
    let definition = &record.definition;
    history
        .event(
            task.context(),
            step,
            state,
            Some(TaskEvidence::ProjectRevision {
                project: definition.key.project().to_owned(),
                deployment: definition.key.name().to_owned(),
                account: definition.account_id.clone(),
                revision: record.revision,
            }),
            None,
        )
        .await
        .map(|_| ())
        .map_err(TaskError::operation)
}

/// Run a project's native task set with the command environment.
pub fn run_native_tasks(tasks: Result<TaskSet, TaskError>) -> ExitCode {
    foundation_tasks::run_entry("project", move |mut runner| {
        Box::pin(async move {
            let files =
                crate::native::host::native_host_file_system().map_err(TaskError::operation)?;
            let directory = std::env::current_exe()
                .ok()
                .and_then(|path| path.parent().map(Path::to_path_buf))
                .unwrap_or_else(|| PathBuf::from("."));
            let dynamic =
                foundation_nativeapis::shared::vfs::dynfs::DynFs::from_async(files.clone());
            let config =
                SandboxHostConfig::discover(&dynamic, |name| std::env::var(name).ok(), &directory);
            runner.context().store(SandboxHost::native(config));
            runner.context().store(files);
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
    let (root, registry) = open_registry(&task, project, &args.project_root).await?;
    let record = registry.read(&key).await.map_err(TaskError::operation)?;
    record_project_revision(&task, TaskStep::Build, TaskState::Running, &record).await?;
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

async fn open_registry(
    task: &TaskContext,
    project: &str,
    path: &Path,
) -> Result<(PathBuf, FileRegistry<NativeFs>), TaskError> {
    let root = task
        .require::<NativeFs>()?
        .scope_directory_async(path.to_path_buf())
        .await
        .map_err(|_| TaskError::operation(std::io::Error::other("open the project root")))?;
    let path = root.root().to_path_buf();
    let registry =
        FileRegistry::new(task.context(), project, root).map_err(TaskError::operation)?;
    Ok((path, registry))
}

/// The form of a Cloudflare preset in the release catalog.
#[derive(Clone, Copy, Debug, Eq, PartialEq, ValueEnum)]
pub enum PresetForm {
    /// A Worker with preset modules and a compatible image.
    Worker,
    /// A container image that runs with the project Worker.
    Container,
}

impl PresetForm {
    /// The catalog target that supplies this form.
    #[must_use]
    pub const fn target(self) -> PresetTarget {
        match self {
            Self::Worker => PresetTarget::CloudflareWorker,
            Self::Container => PresetTarget::CloudflareContainer,
        }
    }
}

impl From<PresetForm> for DeploymentVerification {
    fn from(form: PresetForm) -> Self {
        match form {
            PresetForm::Worker => Self::PresetWorker,
            PresetForm::Container => Self::SandboxControlPlane,
        }
    }
}

/// The failure of one Cloudflare preset deployment.
#[derive(Debug, derive_more::Display, derive_more::Error, derive_more::From)]
pub enum PresetDeploymentError {
    /// The selected definition belongs to another project.
    #[display("the registered deployment belongs to another project")]
    WrongProject,
    /// The Worker preset has no local modules archive.
    #[display("the selected Worker preset needs its modules archive")]
    MissingModules,
    /// The selected preset claims the native workload archive.
    #[display("a Cloudflare preset never uses the native workload archive")]
    NativeArchive,
    /// The selected preset belongs to another Cloudflare form.
    #[display("the selected preset belongs to another Cloudflare form")]
    WrongForm,
    /// The preset mapping rejected the selected entry.
    #[display("{_0}")]
    Preset(crate::host_client::NamedHostError),
    /// The Worker modules archive failed its checks.
    #[display("{_0}")]
    Artifact(std::io::Error),
    /// The Worker bundle is invalid.
    #[display("{_0}")]
    Worker(DeployError),
    /// The project deployment authority failed.
    #[display("{_0}")]
    Deployment(Box<ProjectDeploymentError>),
}

/// The deployment authority of one registered project.
#[async_trait]
pub trait ProjectDeploymentAuthority: Send + Sync {
    /// Apply one checked plan and store the verified result.
    ///
    /// # Errors
    /// Returns a registry, credential, provider, or confirmation failure.
    async fn apply(
        &self,
        ctx: &Ctx,
        definition: &DeploymentDefinition,
        expected_revision: u64,
        plan: DeploymentPlan,
        bundle: Option<PreparedWorkerBundle>,
    ) -> Result<DeploymentRecord, ProjectDeploymentError>;
}

/// Apply one Cloudflare preset through a project deployment authority.
///
/// The preset supplies the Worker modules and the digest-pinned image. The
/// project plan supplies its bindings, migrations, routes and secret
/// references. The caller supplies a private staging directory. The native
/// workload archive is never read.
///
/// # Errors
/// Returns wrong project, missing modules, digest, Worker, or deployment errors.
#[expect(
    clippy::too_many_arguments,
    reason = "the selected project, preset, staging and authority stay explicit"
)]
pub async fn deploy_preset<A>(
    ctx: &Ctx,
    project: &str,
    definition: &DeploymentDefinition,
    expected_revision: u64,
    preset: &CloudflarePresetDeployment,
    form: PresetForm,
    mut plan: DeploymentPlan,
    modules_archive: Option<&Path>,
    staging: &Path,
    limits: WranglerOutputLimits,
    authority: &A,
) -> Result<DeploymentRecord, PresetDeploymentError>
where
    A: ProjectDeploymentAuthority + ?Sized,
{
    if definition.key.project() != project {
        return Err(PresetDeploymentError::WrongProject);
    }
    if preset.uses_native_archive() {
        return Err(PresetDeploymentError::NativeArchive);
    }
    let target = form.target();
    if preset.target != target {
        return Err(PresetDeploymentError::WrongForm);
    }
    let bundle = match &preset.modules {
        Some(modules) => {
            let archive = modules_archive.ok_or(PresetDeploymentError::MissingModules)?;
            let upload = stage_preset_upload(
                ctx,
                archive,
                staging,
                modules.sha256.clone(),
                limits.max_artifact_bytes,
            )
            .await?;
            let bundle = prepare_release_worker(&upload, staging, limits)
                .await
                .map_err(PresetDeploymentError::Worker)?;
            plan.worker.main = PathBuf::from(&bundle.main_module);
            Some(bundle)
        }
        None => None,
    };
    preset
        .apply_image(&mut plan, target)
        .map_err(PresetDeploymentError::Preset)?;
    authority
        .apply(ctx, definition, expected_revision, plan, bundle)
        .await
        .map_err(|error| PresetDeploymentError::Deployment(Box::new(error)))
}

/// Turn the preset modules archive into the prepared Worker upload.
///
/// The archive and the staging directory use the injected native filesystem.
/// The extraction target is a bounded staging artifact, so it can hold the
/// verified upload in memory up to the configured limit.
async fn stage_preset_upload(
    ctx: &Ctx,
    archive: &Path,
    staging: &Path,
    expected_sha256: String,
    maximum: u64,
) -> Result<PathBuf, PresetDeploymentError> {
    let files = ctx
        .get::<NativeFs>()
        .ok_or_else(|| artifact_error("the sandbox host is not configured"))?;
    let parent = archive
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let leaf = archive
        .file_name()
        .and_then(std::ffi::OsStr::to_str)
        .ok_or_else(|| artifact_error("the preset modules archive has no file name"))?;
    let source_root = files
        .scope_directory_async(parent.to_path_buf())
        .await
        .map_err(artifact_error)?;
    let source = source_root
        .open_async(format!("/{leaf}"), OpenMode::Read)
        .await
        .map_err(artifact_error)?;
    if source
        .metadata_async()
        .await
        .map_err(artifact_error)?
        .file_type
        != VfsFileType::Regular
    {
        return Err(artifact_error(
            "the preset modules archive must be a regular file",
        ));
    }
    let upload = extract_worker_upload(source.into_reader(), Vec::new(), maximum, expected_sha256)
        .await
        .map_err(PresetDeploymentError::Artifact)?;
    let staging_root = files
        .scope_directory_async(staging.to_path_buf())
        .await
        .map_err(artifact_error)?;
    let output = staging_root
        .create_async("/worker.multipart".to_string(), 0o600)
        .await
        .map_err(artifact_error)?;
    let mut offset = 0;
    while offset < upload.len() {
        let written = output
            .write_at_async(upload[offset..].to_vec(), offset as u64)
            .await
            .map_err(artifact_error)?;
        if written == 0 || written > upload.len() - offset {
            return Err(artifact_error(
                "the preset modules upload stopped before its end",
            ));
        }
        offset += written;
    }
    output.sync_data_async().await.map_err(artifact_error)?;
    drop(output);
    Ok(staging.join("worker.multipart"))
}

fn artifact_error(error: impl std::fmt::Display) -> PresetDeploymentError {
    PresetDeploymentError::Artifact(std::io::Error::other(error.to_string()))
}

/// Connect to Docker Engine only when an image needs local inspection.
///
/// A digest-pinned registry image needs no Docker Engine. A local image needs
/// the Engine to inspect the image digest and target before publication.
fn docker_engine_for(needs_engine: bool) -> Result<Option<DockerClient>, TaskError> {
    if !needs_engine {
        return Ok(None);
    }
    DockerClient::connect_with_defaults()
        .map(Some)
        .map_err(|error| {
            TaskError::operation(std::io::Error::other(format!(
                "Docker Engine is required to inspect the local guest image: {error}"
            )))
        })
}

fn image_needs_docker(image: &ContainerImage) -> bool {
    matches!(image, ContainerImage::LocalImage(_))
}

struct CloudflareProjectAuthority<'a> {
    registry: &'a FileRegistry<NativeFs>,
    engine: Option<DockerClient>,
    http: foundation_netio::DynNetClient,
    limits: SandboxLimits,
    credentials: &'a TaskCredentials,
    verification: DeploymentVerification,
}

#[async_trait]
impl ProjectDeploymentAuthority for CloudflareProjectAuthority<'_> {
    async fn apply(
        &self,
        ctx: &Ctx,
        definition: &DeploymentDefinition,
        expected_revision: u64,
        plan: DeploymentPlan,
        bundle: Option<PreparedWorkerBundle>,
    ) -> Result<DeploymentRecord, ProjectDeploymentError> {
        let mut provider = CloudflareRegistryProvider::new(
            self.engine.clone(),
            self.http.clone(),
            self.limits.clone(),
        )
        .with_verification(self.verification);
        if let Some(bundle) = bundle {
            provider = provider.with_prepared_worker(bundle);
        }
        let registry: &dyn DeploymentRegistry = self.registry;
        ProjectDeploymentService::new(registry, &provider)
            .deploy(
                ctx,
                &definition.key,
                expected_revision,
                plan,
                self.credentials,
            )
            .await
    }
}

fn installed_catalog(task: &TaskContext) -> Result<PathBuf, TaskError> {
    let host = SandboxHost::from_ctx(task.context()).map_err(TaskError::operation)?;
    Ok(host
        .config
        .cache_dir
        .join(VERIFIED_CATALOG_DIRECTORY)
        .join(CATALOG_FILE))
}

async fn read_catalog(files: &NativeFs, path: &Path, maximum: usize) -> Result<Catalog, TaskError> {
    let limit = u64::try_from(maximum).unwrap_or(u64::MAX).saturating_add(1);
    let bytes = files
        .read_file_prefix_async(path.to_path_buf(), limit)
        .await
        .map_err(|_| TaskError::operation(std::io::Error::other("read the release catalog")))?;
    if bytes.len() > maximum {
        return Err(TaskError::operation(std::io::Error::other(
            "the release catalog exceeds its size limit",
        )));
    }
    let catalog: Catalog = serde_json::from_slice(&bytes)
        .map_err(|_| TaskError::operation(std::io::Error::other("decode the release catalog")))?;
    catalog.validate(None).map_err(|_| {
        TaskError::operation(std::io::Error::other(
            "the release catalog is not valid for this operator",
        ))
    })?;
    Ok(catalog)
}

fn resolve_cloudflare_preset<'a>(
    catalog: &'a Catalog,
    selector: &str,
    form: PresetForm,
) -> Result<&'a foundation_sandbox_release::preset::PresetEntry, TaskError> {
    let target = form.target();
    let reference = if selector.starts_with("ewe/") {
        PresetReference::Base(selector)
    } else {
        PresetReference::Preset(selector)
    };
    resolve_preset(
        catalog.presets_for(target),
        reference,
        target,
        GuestArch::X86_64,
    )
    .map_err(|error| {
        TaskError::operation(std::io::Error::other(match error {
            PresetResolutionError::InvalidName => "the preset name is invalid",
            PresetResolutionError::Missing => "the release catalog has no such preset",
            PresetResolutionError::Ambiguous => "the release catalog has two matching presets",
            PresetResolutionError::InvalidArtifact => {
                "the preset artifact is not usable for Cloudflare"
            }
        }))
    })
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
    #[arg(long, conflicts_with = "preset")]
    wrangler_output: Option<PathBuf>,
    /// Tag of the prepared Linux AMD64 image in Docker Engine.
    ///
    /// Omit it when --preset supplies the pinned image.
    #[arg(long)]
    guest_image: Option<String>,
    /// Private file that holds the control plane bearer token.
    #[arg(long)]
    token_file: PathBuf,
    /// Store the placement hint on the selected deployment.
    #[arg(long)]
    durable_object_location_hint: Option<DurableObjectLocationHint>,
    /// Start from a Cloudflare preset in the installed release catalog.
    #[arg(long)]
    preset: Option<String>,
    /// Form of the selected Cloudflare preset.
    #[arg(long, value_enum, default_value_t = PresetForm::Worker, requires = "preset")]
    preset_form: PresetForm,
    /// Local archive that holds the preset Worker modules.
    #[arg(long, requires = "preset")]
    preset_modules: Option<PathBuf>,
    /// Release catalog that holds the preset.
    #[arg(long, requires = "preset")]
    preset_catalog: Option<PathBuf>,
}

#[expect(
    clippy::too_many_lines,
    reason = "the preset and the project publication paths share the plan and credential setup"
)]
async fn deploy<F>(task: TaskContext, project: &str, args: DeployArgs, plan: &F) -> TaskResult
where
    F: Fn(ProjectPlanInputs<'_>) -> Result<DeploymentPlan, TaskError> + Sync,
{
    if task.cancellation().is_cancelled() {
        return Err(TaskError::Cancelled);
    }
    let key = DeploymentKey::new(project, args.name).map_err(TaskError::operation)?;
    let (project_root, registry) = open_registry(&task, project, &args.project_root).await?;
    let mut record = registry.read(&key).await.map_err(TaskError::operation)?;
    record_project_revision(&task, TaskStep::Resolve, TaskState::Running, &record).await?;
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
    let guest_image = match (&args.preset, &args.guest_image) {
        (Some(_), _) => args.guest_image.clone().unwrap_or_default(),
        (None, Some(image)) => image.clone(),
        (None, None) => {
            return Err(TaskError::operation(std::io::Error::other(
                "supply --guest-image when the deployment uses no preset",
            )))
        }
    };
    let plan = plan(ProjectPlanInputs {
        definition: &record.definition,
        worker_main,
        guest_image,
    })?;
    let files = task.require::<NativeFs>()?;
    let limits = SandboxLimits::default().for_cloudflare();
    let maximum_token_bytes = limits.max_error_message;
    let http = crate::native::deploy::deployment_http_client(&limits);
    let credentials = TaskCredentials {
        files: Arc::clone(&files),
        token_file: args.token_file,
        maximum_token_bytes,
        references: plan.secrets.clone(),
    };
    if let Some(selector) = args.preset {
        let catalog_path = match args.preset_catalog {
            Some(path) => project_root.join(path),
            None => installed_catalog(&task)?,
        };
        let catalog = read_catalog(&files, &catalog_path, limits.max_message_bytes).await?;
        let entry = resolve_cloudflare_preset(&catalog, &selector, args.preset_form)?;
        let preset = CloudflarePresetDeployment::for_entry(entry).map_err(TaskError::operation)?;
        let image = preset
            .container_image(args.preset_form.target())
            .map_err(TaskError::operation)?;
        let engine = docker_engine_for(image_needs_docker(&image))?;
        let modules = args.preset_modules.map(|path| project_root.join(path));
        let directory = project_root.join(format!(
            ".worker-preset-{}",
            SandboxId::generate(task.context())
        ));
        let stage = files
            .create_staging_directory_async(directory.clone(), 0o700)
            .await
            .map_err(TaskError::operation)?;
        let authority = CloudflareProjectAuthority {
            registry: &registry,
            engine,
            http,
            limits: limits.clone(),
            credentials: &credentials,
            verification: args.preset_form.into(),
        };
        record_project_revision(&task, TaskStep::Publish, TaskState::Running, &record).await?;
        let record = deploy_preset(
            task.context(),
            project,
            &record.definition,
            record.revision,
            &preset,
            args.preset_form,
            plan,
            modules.as_deref(),
            &directory,
            WranglerOutputLimits::default(),
            &authority,
        )
        .await
        .map_err(TaskError::operation)?;
        drop(stage);
        return write_confirmed(&task, record).await;
    }
    let engine = docker_engine_for(
        plan.containers
            .iter()
            .any(|container| image_needs_docker(&container.image)),
    )?;
    let mut staged = None;
    let prepared = if let Some(path) = args.wrangler_output {
        let directory = project_root.join(format!(
            ".worker-upload-{}",
            SandboxId::generate(task.context())
        ));
        let stage = files
            .create_staging_directory_async(directory.clone(), 0o700)
            .await
            .map_err(TaskError::operation)?;
        let bundle = prepare_wrangler_output(
            &project_root.join(path),
            &directory,
            &plan,
            WranglerOutputLimits::default(),
        )
        .await
        .map_err(TaskError::operation)?;
        staged = Some(stage);
        Some(bundle)
    } else {
        None
    };
    let mut provider = CloudflareRegistryProvider::new(engine, http, limits);
    if let Some(bundle) = prepared {
        provider = provider.with_prepared_worker(bundle);
    }
    record_project_revision(&task, TaskStep::Publish, TaskState::Running, &record).await?;
    let record = ProjectDeploymentService::new(&registry, &provider)
        .deploy(task.context(), &key, record.revision, plan, &credentials)
        .await
        .map_err(TaskError::operation)?;
    drop(staged);
    write_confirmed(&task, record).await
}

async fn write_confirmed(task: &TaskContext, record: DeploymentRecord) -> TaskResult {
    let confirmed = record.confirmed.as_ref().ok_or_else(|| {
        TaskError::operation(std::io::Error::other(
            "the provider did not confirm the deployment",
        ))
    })?;
    record_project_revision(task, TaskStep::Complete, TaskState::Completed, &record).await?;
    let resources = &confirmed.provider.resources;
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

struct TaskCredentials {
    files: Arc<NativeFs>,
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
        let control_token =
            read_private_token(&self.files, &self.token_file, self.maximum_token_bytes).await?;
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
    files: &NativeFs,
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
    let root = files
        .scope_directory_async(parent.to_path_buf())
        .await
        .map_err(|_| ProjectDeploymentError::Credentials)?;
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
