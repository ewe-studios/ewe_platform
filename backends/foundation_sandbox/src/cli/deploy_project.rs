//! Argument and output adapter for project deployment registration.

use std::fmt::Write as _;
use std::path::PathBuf;

use clap::{Args, Subcommand};
use foundation_context::Ctx;
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_tasks::{OutputStream, TaskContext, TaskEnv, TaskError, TaskResult};

use crate::project_deploy::{
    setup_project, DeploymentDefinition, DeploymentKey, DeploymentRegistry, DeploymentUpdate,
    DurableObjectLocationHint, FileRegistry,
};

#[derive(Debug, Args)]
pub(super) struct ProjectScope {
    /// Project name recorded in deployment definitions.
    #[arg(long)]
    project: String,
    /// Root of the project that owns the registry.
    #[arg(long, default_value = ".")]
    project_root: PathBuf,
}

#[derive(Debug, Args)]
pub(super) struct NamedDeployment {
    #[command(flatten)]
    scope: ProjectScope,
    /// Name of the registered deployment.
    name: String,
}

#[derive(Debug, Subcommand)]
pub(super) enum ProjectCommand {
    /// Create a project deployment task and its launcher.
    Setup {
        #[command(flatten)]
        scope: ProjectScope,
        /// Path to a checkout of the platform source for the task dependency.
        #[arg(long)]
        platform_root: Option<PathBuf>,
    },
    /// Register a definition before connecting to Cloudflare.
    Register {
        #[command(flatten)]
        deployment: NamedDeployment,
        /// Account that will own the resources.
        #[arg(long)]
        account_id: String,
        /// Worker name. The default combines the project and deployment names.
        #[arg(long)]
        worker: Option<String>,
        /// Container application name. The default is the Worker name.
        #[arg(long)]
        container: Option<String>,
        /// Project plan reference to store in the definition.
        #[arg(long, default_value = "src/tasks/deploy.rs")]
        plan_ref: String,
        /// Cloudflare location hint for new sandbox objects.
        #[arg(long)]
        durable_object_location_hint: Option<DurableObjectLocationHint>,
    },
    /// List the deployments registered for a project.
    List {
        #[command(flatten)]
        scope: ProjectScope,
    },
    /// Show one deployment definition and its confirmed provider state.
    Show(NamedDeployment),
    /// Print the verified address of the selected control plane.
    Address(NamedDeployment),
    /// Update the project definition if the revision still matches.
    Update {
        #[command(flatten)]
        deployment: NamedDeployment,
        /// Revision of the record that the caller reviewed.
        #[arg(long)]
        revision: u64,
        /// New project plan reference.
        #[arg(long, required_unless_present_any = ["durable_object_location_hint", "clear_durable_object_location_hint"])]
        plan_ref: Option<String>,
        /// Cloudflare location hint for new sandbox objects.
        #[arg(long, conflicts_with = "clear_durable_object_location_hint")]
        durable_object_location_hint: Option<DurableObjectLocationHint>,
        /// Clear the location hint.
        #[arg(long)]
        clear_durable_object_location_hint: bool,
    },
}

pub(super) async fn run(task: TaskContext, command: ProjectCommand) -> TaskResult {
    let message = match command {
        ProjectCommand::Setup {
            scope,
            platform_root,
        } => setup(&task, &scope, platform_root).await?,
        ProjectCommand::Register {
            deployment,
            account_id,
            worker,
            container,
            plan_ref,
            durable_object_location_hint,
        } => {
            let (registry, key) = named_registry(task.context(), &deployment).await?;
            let worker_name = worker.unwrap_or_else(|| format!("{}-{}", key.project(), key.name()));
            let container_name = container.unwrap_or_else(|| worker_name.clone());
            let record = registry
                .create(DeploymentDefinition {
                    key,
                    account_id,
                    worker_name,
                    container_name,
                    plan_ref,
                    durable_object_location_hint,
                })
                .await
                .map_err(TaskError::operation)?;
            json(&record)?
        }
        ProjectCommand::List { scope } => {
            let registry = registry(task.context(), &scope).await?;
            json(
                &registry
                    .list(&scope.project)
                    .await
                    .map_err(TaskError::operation)?,
            )?
        }
        ProjectCommand::Show(deployment) => {
            let (registry, key) = named_registry(task.context(), &deployment).await?;
            json(&registry.read(&key).await.map_err(TaskError::operation)?)?
        }
        ProjectCommand::Address(deployment) => {
            let (registry, key) = named_registry(task.context(), &deployment).await?;
            let address = registry
                .confirmed_address(&key)
                .await
                .map_err(TaskError::operation)?;
            format!("{address}\n")
        }
        ProjectCommand::Update {
            deployment,
            revision,
            plan_ref,
            durable_object_location_hint,
            clear_durable_object_location_hint,
        } => {
            let (registry, key) = named_registry(task.context(), &deployment).await?;
            let mut definition = registry
                .read(&key)
                .await
                .map_err(TaskError::operation)?
                .definition;
            if let Some(plan_ref) = plan_ref {
                definition.plan_ref = plan_ref;
            }
            if clear_durable_object_location_hint || durable_object_location_hint.is_some() {
                definition.durable_object_location_hint = durable_object_location_hint;
            }
            let record = registry
                .compare_update(&key, revision, DeploymentUpdate::Definition(definition))
                .await
                .map_err(TaskError::operation)?;
            json(&record)?
        }
    };
    task.require::<TaskEnv>()?
        .output
        .write(OutputStream::Stdout, message.as_bytes())
        .await
        .map_err(TaskError::operation)
}

async fn setup(
    task: &TaskContext,
    scope: &ProjectScope,
    platform_root: Option<PathBuf>,
) -> Result<String, TaskError> {
    let directory = filesystem(task.context(), scope).await?;
    let platform_root = match platform_root {
        Some(path) => Some(
            task.require::<NativeFs>()?
                .canonicalize_path_async(path)
                .await
                .map_err(|_| input("open the platform source checkout"))?,
        ),
        None => None,
    };
    let setup = setup_project(&directory, &scope.project, platform_root.as_deref())
        .await
        .map_err(TaskError::operation)?;
    let mut output = String::new();
    for path in setup.created {
        writeln!(output, "Created {path}").map_err(TaskError::operation)?;
    }
    for path in setup.existing {
        writeln!(output, "Existing {path}").map_err(TaskError::operation)?;
    }
    Ok(output)
}

async fn filesystem(ctx: &Ctx, scope: &ProjectScope) -> Result<NativeFs, TaskError> {
    let files = ctx
        .get::<NativeFs>()
        .ok_or_else(|| input("open the host file system"))?;
    files
        .scope_directory_async(scope.project_root.clone())
        .await
        .map_err(|_| input("open the project root"))
}

async fn registry(ctx: &Ctx, scope: &ProjectScope) -> Result<FileRegistry<NativeFs>, TaskError> {
    FileRegistry::new(ctx, &scope.project, filesystem(ctx, scope).await?)
        .map_err(TaskError::operation)
}

async fn named_registry(
    ctx: &Ctx,
    args: &NamedDeployment,
) -> Result<(FileRegistry<NativeFs>, DeploymentKey), TaskError> {
    let key = DeploymentKey::new(&args.scope.project, &args.name).map_err(TaskError::operation)?;
    Ok((registry(ctx, &args.scope).await?, key))
}

fn json(value: &impl serde::Serialize) -> Result<String, TaskError> {
    let mut body = serde_json::to_string_pretty(value).map_err(TaskError::operation)?;
    body.push('\n');
    Ok(body)
}

fn input(message: &'static str) -> TaskError {
    TaskError::operation(std::io::Error::other(message))
}
