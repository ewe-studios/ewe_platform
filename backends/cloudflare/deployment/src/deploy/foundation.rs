//! The primary deploy path: the Rust adapter.
//!
//! The adapter applies one [`DeploymentPlan`] in nine steps. A failure before
//! the traffic switch (step 8) leaves the previous Worker live.

use std::path::Path;

use foundation_context::Ctx;

use crate::deploy::host::{require, CommandSpec, StagedWorker};
use crate::deploy::plan::{
    validate, Binding, ContainerDeployment, ContainerImage, DeploymentId, DeploymentOutcome,
    DeploymentPlan, DeploymentStatus, DoMigration, WorkerDeployment,
};

use crate::deploy::{
    deployed_unix_ms, host_from, CloudflareDeployer, DeployError, DeployFuture,
    PreparedWorkerBundle,
};

/// The primary deploy adapter.
///
/// It reads the [`crate::deploy::CloudflareDeployHost`] from the `Ctx`: the API
/// client, the image builder, the command runner and the secret store. A
/// missing entry is [`DeployError::HostNotConfigured`].
#[derive(Clone, Copy, Debug, Default)]
pub struct FoundationCloudflareDeployer;

impl FoundationCloudflareDeployer {
    /// The adapter.
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// The exact version of the Rust deployment tool.
    pub const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    /// Build the configured entry without publishing any assets.
    ///
    /// # Errors
    /// Reports the build error or missing entry module.
    pub async fn prepare_worker(
        &self,
        commands: &dyn crate::deploy::CommandRunner,
        worker: &WorkerDeployment,
        project: &Path,
    ) -> Result<(), DeployError> {
        build_worker(commands, worker, Some(project)).await
    }

    /// Publish modules from a completed build with the approved deployment plan.
    ///
    /// Set `plan.worker.main` to the entry's upload name. Use verified bindings in `plan`.
    ///
    /// # Errors
    /// Returns the first validation, host, upload, or activation error.
    pub async fn deploy_prepared(
        &self,
        ctx: Ctx,
        plan: DeploymentPlan,
        bundle: PreparedWorkerBundle,
    ) -> Result<DeploymentOutcome, DeployError> {
        Self::deploy_steps(ctx, plan, Some(bundle)).await
    }

    /// Steps 1 to 9 of feature 08, section 6.8.
    async fn deploy_steps(
        ctx: Ctx,
        plan: DeploymentPlan,
        bundle: Option<PreparedWorkerBundle>,
    ) -> Result<DeploymentOutcome, DeployError> {
        // Step 1: validate the plan. Nothing reaches Cloudflare on a failure.
        validate(&plan)?;
        if let Some(bundle) = &bundle {
            bundle.validate(&plan.worker)?;
        }
        let host = host_from(&ctx)?;
        let api = require(host.api.clone(), "api")?;
        let secrets = if bundle.is_some() && plan.secrets.is_empty() {
            None
        } else {
            Some(require(host.secrets.clone(), "secrets")?)
        };

        // Step 2: build the Worker, or use the wasm module that the plan names.
        if bundle.is_none() {
            if let Some(commands) = &host.commands {
                build_worker(&**commands, &plan.worker, None).await?;
            } else if !plan.worker.main.is_file() {
                return Err(DeployError::Build {
                    step: "worker module".to_string(),
                    code: None,
                    message: format!(
                        "the Worker entry module {} is absent",
                        plan.worker.main.display()
                    ),
                });
            }
        }

        // Step 3: build and push each container image.
        let mut container_tags = Vec::with_capacity(plan.containers.len());
        for container in &plan.containers {
            let tag = match &container.image {
                ContainerImage::Dockerfile(path) => {
                    let images = require(host.images.clone(), "images")?;
                    let tag = images.reference(&container_tag(&plan.worker.name, container));
                    images.build(path, &tag).await?;
                    images.push(&tag).await?;
                    tag
                }
                ContainerImage::LocalImage(name) => {
                    let images = require(host.images.clone(), "images")?;
                    let tag = images.reference(&container_tag(&plan.worker.name, container));
                    images.tag_local(name, &tag).await?;
                    images.push(&tag).await?;
                    tag
                }
                ContainerImage::Registry { tag, digest } => {
                    super::plan::registry_reference(tag, digest.as_deref())
                }
            };
            container_tags.push(tag);
        }

        // Upload credentials with the version so a script-wide secret write
        // cannot change the live deployment.
        let mut values = Vec::with_capacity(plan.secrets.len());
        if let Some(secrets) = secrets {
            for secret in &plan.secrets {
                let value = secrets.get(&secret.name, &secret.source).await?;
                values.push((secret.name.clone(), value));
            }
        }
        let version = match &bundle {
            Some(bundle) => {
                api.stage_prepared_worker(&ctx, &plan, bundle, &values)
                    .await?
            }
            None => api.stage_worker_in(&ctx, &plan, &values).await?,
        };

        let with_first_deployment = |source| match &version {
            StagedWorker::FirstDeployment(deployment) => DeployError::PartialDeployment {
                deployment: deployment.clone(),
                source: Box::new(source),
            },
            _ => source,
        };

        // A first upload creates the namespace before the application can bind to it.
        // On updates, keep the old guest image until the Worker promotion succeeds.
        let update_after_promotion = matches!(version, StagedWorker::ExistingDeployment(_));
        if !update_after_promotion {
            for (container, tag) in plan.containers.iter().zip(&container_tags) {
                api.ensure_container_in(&ctx, &plan.worker.name, container, tag)
                    .await
                    .map_err(&with_first_deployment)?;
            }
        }

        // Step 7: set the routes.
        for route in &plan.routes {
            api.set_route(&plan.worker.name, route)
                .await
                .map_err(&with_first_deployment)?;
        }

        // Step 8: promote the version. This is the traffic switch. The first
        // route of the plan is the public address when the plan names one.
        let promotion = api
            .activate_worker(&plan.worker.name, version, plan.routes.first())
            .await?;

        if update_after_promotion {
            for (container, tag) in plan.containers.iter().zip(&container_tags) {
                api.ensure_container_in(&ctx, &plan.worker.name, container, tag)
                    .await
                    .map_err(|source| DeployError::PostPromotion {
                        deployment: promotion.deployment_id.clone(),
                        container: container.name.clone(),
                        source: Box::new(source),
                    })?;
            }
        }

        // Step 9: the outcome.
        Ok(DeploymentOutcome {
            id: promotion.deployment_id,
            worker_url: promotion.worker_url,
            container_tags,
            deployed_unix_ms: deployed_unix_ms(&ctx),
        })
    }
}

impl CloudflareDeployer for FoundationCloudflareDeployer {
    fn deploy(
        &self,
        ctx: Ctx,
        plan: DeploymentPlan,
    ) -> DeployFuture<'_, Result<DeploymentOutcome, DeployError>> {
        Box::pin(Self::deploy_steps(ctx, plan, None))
    }

    fn status(
        &self,
        ctx: Ctx,
        id: &DeploymentId,
    ) -> DeployFuture<'_, Result<DeploymentStatus, DeployError>> {
        let id = id.clone();
        Box::pin(async move {
            let host = host_from(&ctx)?;
            let api = require(host.api.clone(), "api")?;
            api.status(&id).await
        })
    }

    fn rollback(&self, ctx: Ctx, id: &DeploymentId) -> DeployFuture<'_, Result<(), DeployError>> {
        let id = id.clone();
        Box::pin(async move {
            let host = host_from(&ctx)?;
            let api = require(host.api.clone(), "api")?;
            api.rollback(&id).await
        })
    }
}

/// The image tag of one container: the Worker name and the container name.
#[must_use]
pub fn container_tag(worker_name: &str, container: &ContainerDeployment) -> String {
    format!("{worker_name}-{}", container.name)
}

/// Builds the Worker, or accepts the wasm module that the plan names.
///
/// A `main` that ends in `.wasm` is a module that another build made. Every
/// other `main` comes from `worker-build --release` in the Worker directory.
async fn build_worker(
    commands: &dyn crate::deploy::CommandRunner,
    worker: &WorkerDeployment,
    project: Option<&Path>,
) -> Result<(), DeployError> {
    if is_wasm_module(&worker.main) {
        if !worker.main.is_file() {
            return Err(DeployError::Build {
                step: "worker module".to_string(),
                code: None,
                message: format!("the wasm module {} is absent", worker.main.display()),
            });
        }
        return Ok(());
    }
    let cwd = project.map_or_else(|| worker_dir(&worker.main), Path::to_path_buf);
    let mut args = vec!["--release".to_string()];
    if project.is_some() {
        args.extend([".", "--", "--locked"].map(str::to_owned));
    }
    let output = commands
        .run(CommandSpec {
            program: "worker-build".to_string(),
            args,
            cwd: Some(cwd),
            stdin: None,
        })
        .await
        .map_err(|error| DeployError::Build {
            step: "worker-build".to_string(),
            code: None,
            message: error.to_string(),
        })?;
    if output.code != 0 {
        return Err(DeployError::Build {
            step: "worker-build".to_string(),
            code: Some(output.code),
            message: bounded(&output.stderr, &output.stdout),
        });
    }
    if !worker.main.is_file() {
        return Err(DeployError::Build {
            step: "worker-build".to_string(),
            code: Some(0),
            message: format!("the build left no main module at {}", worker.main.display()),
        });
    }
    Ok(())
}

/// Whether `main` is a WebAssembly module.
fn is_wasm_module(main: &Path) -> bool {
    main.extension()
        .and_then(std::ffi::OsStr::to_str)
        .is_some_and(|extension| extension.eq_ignore_ascii_case("wasm"))
}

/// The Worker directory of one `main`.
///
/// The `worker-build` output is `build/index.js`, so the directory is two
/// levels above it. Every other module sits in the Worker directory itself.
fn worker_dir(main: &Path) -> std::path::PathBuf {
    let parent = main.parent().unwrap_or_else(|| Path::new("."));
    if parent.file_name().and_then(std::ffi::OsStr::to_str) == Some("build") {
        parent.parent().unwrap_or(parent).to_path_buf()
    } else {
        parent.to_path_buf()
    }
}

/// The standard error of one command, or its standard output when the error is
/// empty, cut to 64 KiB.
fn bounded(stderr: &str, stdout: &str) -> String {
    const LIMIT: usize = 64 * 1024;
    let text = if stderr.trim().is_empty() {
        stdout
    } else {
        stderr
    };
    let mut end = text.len().min(LIMIT);
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    text[..end].to_string()
}

/// The names that one plan gives to the deploy, in the order that both adapters
/// read them.
///
/// A test compares this shape for the plan that each adapter received.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanShape {
    /// The Worker name.
    pub worker: String,
    /// One entry for each binding.
    pub bindings: Vec<String>,
    /// One entry for each migration tag.
    pub migrations: Vec<String>,
    /// One entry for each container class.
    pub containers: Vec<String>,
    /// One entry for each route pattern.
    pub routes: Vec<String>,
}

/// The shape of one plan.
#[must_use]
pub fn plan_shape(plan: &DeploymentPlan) -> PlanShape {
    PlanShape {
        worker: plan.worker.name.clone(),
        bindings: plan
            .bindings
            .iter()
            .map(|binding| match binding {
                Binding::DurableObject { name, class_name } => format!("DO {name} {class_name}"),
                other => other.name().to_string(),
            })
            .collect(),
        migrations: plan
            .migrations
            .iter()
            .map(|DoMigration { tag, .. }| tag.clone())
            .collect(),
        containers: plan
            .containers
            .iter()
            .map(|container| container.class_name.clone())
            .collect(),
        routes: plan
            .routes
            .iter()
            .map(|route| route.pattern.clone())
            .collect(),
    }
}
