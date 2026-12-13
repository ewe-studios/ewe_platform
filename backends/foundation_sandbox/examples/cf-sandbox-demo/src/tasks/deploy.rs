//! Own the demo plan and apply it through the native Cloudflare provider.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use clap::Args;
use foundation_context::Ctx;
use foundation_deployment_cloudflare::deploy::{
    Binding, CloudflareDeployer, ContainerDeployment, ContainerImage, DeployError, DeployFuture,
    DeploymentOutcome, DeploymentPlan, DoMigration, FoundationCloudflareDeployer, SecretRef,
    SecretSource, SecretStore, WorkerDeployment,
};
use foundation_deployment_docker::client::DockerClient;
use foundation_netio::{DynNetClient, HttpClientBuilder};
use foundation_sandbox::native::deploy::{cloudflare_project_host, CloudflareAccount};
use foundation_sandbox::shared::{limits::SandboxLimits, Secret};
use foundation_tasks::{OutputStream, TaskContext, TaskEnv, TaskError, TaskResult, TaskSet};
use serde::Deserialize;

const CONFIG: &str = include_str!("../../wrangler.toml");

type DemoError = Box<dyn std::error::Error + Send + Sync>;

/// Inputs to the native deployment operation.
#[derive(Debug)]
pub struct DemoDeployment {
    /// Override the production Worker name for an isolated preview.
    pub name: Option<String>,
    /// JavaScript entry of the prepared Worker bundle.
    pub worker_main: PathBuf,
    /// Prepared Linux AMD64 guest image in Docker Engine.
    pub guest_image: String,
    /// Account that owns the Worker and container application.
    pub account: CloudflareAccount,
    /// Model credential for the configured provider.
    pub openrouter_key: Secret,
}

/// Build the demo plan from the checked project settings.
///
/// # Errors
/// Returns an error for invalid project settings or an unsupported plan.
pub fn plan(
    name: Option<String>,
    worker_main: PathBuf,
    guest_image: String,
) -> Result<DeploymentPlan, DemoError> {
    let config: ProjectConfig = toml::from_str(CONFIG)?;
    let container = config
        .containers
        .into_iter()
        .next()
        .ok_or_else(|| std::io::Error::other("the demo configuration has no container"))?;
    let container_name = name.clone().unwrap_or(container.name);
    let secret = config
        .vars
        .get("OPENROUTER_SECRET")
        .cloned()
        .ok_or_else(|| std::io::Error::other("the demo configuration has no model secret"))?;
    let mut bindings = config
        .durable_objects
        .bindings
        .into_iter()
        .map(|binding| Binding::DurableObject {
            name: binding.name,
            class_name: binding.class_name,
        })
        .collect::<Vec<_>>();
    bindings.push(Binding::Ai {
        name: config.ai.binding,
    });
    bindings.extend(
        config
            .vars
            .into_iter()
            .map(|(name, value)| Binding::PlainText { name, value }),
    );
    let plan = DeploymentPlan {
        worker: WorkerDeployment {
            name: name.unwrap_or(config.name),
            main: worker_main,
            compatibility_date: config.compatibility_date,
            cpu_ms: config.limits.map(|limits| limits.cpu_ms),
        },
        bindings,
        migrations: config
            .migrations
            .into_iter()
            .map(|migration| DoMigration {
                tag: migration.tag,
                new_sqlite_classes: migration.new_sqlite_classes,
                renamed_classes: migration
                    .renamed_classes
                    .into_iter()
                    .map(|class| (class.from, class.to))
                    .collect(),
            })
            .collect(),
        containers: vec![ContainerDeployment {
            class_name: container.class_name,
            name: container_name,
            image: ContainerImage::LocalImage(guest_image),
            max_instances: container.max_instances,
            instance_type: container.instance_type,
        }],
        routes: Vec::new(),
        secrets: vec![SecretRef {
            name: secret,
            source: SecretSource::WorkerSecret,
        }],
    };
    foundation_deployment_cloudflare::deploy::plan::validate(&plan)?;
    Ok(plan)
}

/// Apply the project's plan to the supplied account.
///
/// # Errors
/// Returns an invalid plan, a missing bundle, or a provider error.
pub async fn deploy(
    ctx: &Ctx,
    engine: DockerClient,
    http: DynNetClient,
    request: DemoDeployment,
    limits: SandboxLimits,
) -> Result<DeploymentOutcome, DemoError> {
    let mut plan = plan(
        request.name,
        request.worker_main,
        request.guest_image.clone(),
    )?;
    let host = cloudflare_project_host(
        engine,
        http,
        request.account,
        &plan.worker.name,
        &request.guest_image,
    )
    .await?;
    if let Some(Binding::PlainText { value, .. }) = plan
        .bindings
        .iter_mut()
        .find(|binding| binding.name() == "AGENT_RPC_PUBLIC_URL")
    {
        value.clone_from(&host.worker_url);
    }
    let container_name = plan.containers[0].name.clone();
    let deploy_ctx = ctx.fork();
    deploy_ctx.store(host.deployment.clone().with_secrets(Arc::new(DemoSecret {
        name: plan.secrets[0].name.clone(),
        value: request.openrouter_key,
    })));
    let outcome = FoundationCloudflareDeployer::new()
        .deploy(deploy_ctx, plan)
        .await?;
    Ok(host
        .wait_for_placement(ctx, &container_name, outcome, &limits)
        .await?)
}

/// Register the demo task at `tasks deploy`.
///
/// # Errors
/// Returns a task registration error for an invalid name or path.
pub fn task_set() -> Result<TaskSet, TaskError> {
    let mut tasks = TaskSet::new("cf-sandbox-demo").with_namespace("demo");
    tasks.add("deploy", "Deploy the Cloudflare sandbox demo", run_task)?;
    tasks.expose("deploy", &["tasks", "deploy"])?;
    Ok(tasks)
}

#[derive(Debug, Args)]
struct DeployArgs {
    /// Worker and application name for an isolated preview.
    #[arg(long)]
    name: Option<String>,
    /// JavaScript entry of the prepared Worker bundle.
    #[arg(long, default_value = "build/index.js")]
    worker_main: PathBuf,
    /// Prepared Linux AMD64 guest image in Docker Engine.
    #[arg(long, default_value = "ewe-cf-demo:local")]
    guest_image: String,
}

async fn run_task(task: TaskContext, args: DeployArgs) -> TaskResult {
    if task.cancellation().is_cancelled() {
        return Err(TaskError::Cancelled);
    }
    let account = CloudflareAccount {
        id: credential("CLOUDFLARE_ACCOUNT_ID")?,
        token: Secret::new(credential("CLOUDFLARE_API_TOKEN")?),
    };
    let openrouter_key = Secret::new(credential("OPENROUTER_API_KEY")?);
    let worker_main = args.worker_main.canonicalize().map_err(|_| {
        TaskError::operation(std::io::Error::other("open the prepared Worker bundle"))
    })?;
    let engine = DockerClient::connect_with_defaults().map_err(TaskError::operation)?;
    let limits = SandboxLimits::default().for_cloudflare();
    let http = HttpClientBuilder::new()
        .read_timeout(limits.boot_timeout)
        .build();
    let env = task.require::<TaskEnv>()?;
    let outcome = deploy(
        task.context(),
        engine,
        http,
        DemoDeployment {
            name: args.name,
            worker_main,
            guest_image: args.guest_image,
            account,
            openrouter_key,
        },
        limits,
    )
    .await
    .map_err(TaskError::operation)?;
    let message = format!(
        "Deployment {}\nAddress {}\nImage {}\n",
        outcome.id,
        outcome.worker_url,
        outcome.container_tags.join("\nImage ")
    );
    env.output
        .write(OutputStream::Stdout, message.as_bytes())
        .await
        .map_err(TaskError::operation)
}

fn credential(name: &str) -> Result<String, TaskError> {
    std::env::var(name)
        .ok()
        .filter(|value| !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_graphic()))
        .ok_or_else(|| TaskError::operation(std::io::Error::other(format!("set {name}"))))
}

struct DemoSecret {
    name: String,
    value: Secret,
}

impl SecretStore for DemoSecret {
    fn get(
        &self,
        name: &str,
        source: &SecretSource,
    ) -> DeployFuture<'_, Result<Secret, DeployError>> {
        let matches = name == self.name && *source == SecretSource::WorkerSecret;
        Box::pin(async move {
            if !matches {
                return Err(DeployError::InvalidPlan {
                    field: "secrets".to_string(),
                    reason: "the demo does not provide that secret".to_string(),
                });
            }
            Ok(self.value.clone())
        })
    }
}

#[derive(Deserialize)]
struct ProjectConfig {
    name: String,
    compatibility_date: String,
    vars: BTreeMap<String, String>,
    durable_objects: DurableObjects,
    ai: Ai,
    migrations: Vec<Migration>,
    containers: Vec<Container>,
    limits: Option<Limits>,
}

#[derive(Deserialize)]
struct DurableObjects {
    bindings: Vec<BindingConfig>,
}

#[derive(Deserialize)]
struct BindingConfig {
    name: String,
    class_name: String,
}

#[derive(Deserialize)]
struct Ai {
    binding: String,
}

#[derive(Deserialize)]
struct Migration {
    tag: String,
    #[serde(default)]
    new_sqlite_classes: Vec<String>,
    #[serde(default)]
    renamed_classes: Vec<RenamedClass>,
}

#[derive(Deserialize)]
struct RenamedClass {
    from: String,
    to: String,
}

#[derive(Deserialize)]
struct Container {
    name: String,
    class_name: String,
    max_instances: u32,
    instance_type: String,
}

#[derive(Deserialize)]
struct Limits {
    cpu_ms: u32,
}
