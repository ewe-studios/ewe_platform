//! The primary deploy path: the Rust adapter.
//!
//! The adapter applies one [`DeploymentPlan`] in nine steps. A failure before
//! the traffic switch (step 8) leaves the previous Worker live.

use std::path::Path;

use foundation_context::Ctx;

use crate::deploy::host::{require, CommandSpec, ContainerPrewriteRecovery, StagedWorker};
use crate::deploy::plan::{
    validate, Binding, ContainerDeployment, ContainerImage, DeploymentId, DeploymentOutcome,
    DeploymentPlan, DeploymentStatus, DoMigration, WorkerDeployment,
};

use crate::deploy::{
    deployed_unix_ms, host_from, CloudflareDeployHost, CloudflareDeployer, DeployError,
    DeployFuture, DeploymentApi, DeploymentCheckpoint, DeploymentPending, DeploymentProgress,
    DeploymentResume, PreparedWorkerBundle,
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

    /// Record the operator's confirmation that a preliminary container read failed.
    ///
    /// Call this with the original verified plan and its saved active deployment.
    ///
    /// # Errors
    /// Rejects conflicting progress, provider evidence, or a failed journal write.
    pub async fn recover_container_prewrite(
        &self,
        ctx: &Ctx,
        plan: &DeploymentPlan,
        name: &str,
        expected_deployment: &DeploymentId,
    ) -> Result<(), DeployError> {
        validate(plan)?;
        let host = host_from(ctx)?;
        let api = require(host.api.clone(), "api")?;
        let resume = require(ctx.get::<DeploymentResume>(), "deployment progress")?;
        let _running = resume.begin()?;
        let progress = resume.snapshot();
        let mismatch = || DeployError::Conflict {
            message: "the original pending container has conflicting recovery evidence".into(),
        };
        if !progress.can_recover_container_prewrite(name)
            || progress.worker.is_none()
            || progress
                .promotion
                .as_ref()
                .is_some_and(|id| id != expected_deployment)
        {
            return Err(mismatch());
        }
        let container = plan
            .containers
            .iter()
            .find(|entry| entry.name == name)
            .ok_or_else(mismatch)?;
        let image = progress.images.get(name).ok_or_else(mismatch)?;
        verify_progress(ctx, &host, &*api, plan, &progress).await?;
        let (deployment, namespace) = api
            .verify_container_prewrite_recovery(&plan.worker.name, expected_deployment, container)
            .await?;
        if progress
            .promotion
            .as_ref()
            .is_some_and(|id| id != &deployment)
        {
            return Err(mismatch());
        }
        resume
            .checkpoint(DeploymentCheckpoint::ContainerPrewriteRecovery {
                name: name.to_owned(),
                proof: ContainerPrewriteRecovery {
                    worker: plan.worker.name.clone(),
                    deployment,
                    namespace,
                    image: image.clone(),
                },
            })
            .await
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
        if let Some(resume) = ctx.get::<DeploymentResume>() {
            return tracked_deploy(&ctx, &host, &*api, &resume, &plan, bundle.as_ref()).await;
        }

        let secrets = if bundle.is_some() && plan.secrets.is_empty() {
            None
        } else {
            Some(require(host.secrets.clone(), "secrets")?)
        };

        prepare_deployment_worker(&host, &plan, bundle.as_ref()).await?;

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

async fn tracked_deploy(
    ctx: &Ctx,
    host: &CloudflareDeployHost,
    api: &dyn DeploymentApi,
    resume: &DeploymentResume,
    plan: &DeploymentPlan,
    bundle: Option<&PreparedWorkerBundle>,
) -> Result<DeploymentOutcome, DeployError> {
    let _running = resume.begin()?;
    let progress = resume.snapshot();
    if let Some(step) = progress.pending.as_ref() {
        if !matches!(step, DeploymentPending::ContainerRead(_)) {
            return Err(DeployError::PendingMutation { step: step.clone() });
        }
    }
    verify_progress(ctx, host, api, plan, &progress).await?;
    let progress = if let Some(DeploymentPending::ContainerRead(name)) = &progress.pending {
        recover_container_read(ctx, api, resume, plan, &progress, name).await?;
        resume.snapshot()
    } else {
        progress
    };
    let container_tags = tracked_images(host, resume, plan, &progress).await?;
    let staged = if let Some(staged) = progress.worker.clone() {
        staged
    } else {
        let staged = tracked_stage(ctx, host, api, resume, plan, bundle).await?;
        // Save the receipt before any provider reads can fail.
        resume
            .checkpoint(DeploymentCheckpoint::Worker(staged.clone()))
            .await?;
        if matches!(staged, StagedWorker::FirstDeployment(_)) {
            api.verify_staged_worker(&plan.worker.name, &staged).await?;
        }
        staged
    };
    let update_after_promotion = matches!(staged, StagedWorker::ExistingDeployment(_));
    if !update_after_promotion {
        tracked_containers(ctx, api, resume, plan, &progress, &container_tags).await?;
    }
    for route in &plan.routes {
        if !progress.routes.contains_key(&route.pattern) {
            let saved = progress
                .route_owners
                .get(&route.pattern)
                .map(String::as_str);
            let id = if let Some(saved) = saved {
                saved.to_owned()
            } else {
                resume
                    .run_step(DeploymentPending::Route(route.pattern.clone()), async {
                        api.set_route_tracked(&plan.worker.name, route, None).await
                    })
                    .await?
            };
            resume
                .checkpoint(DeploymentCheckpoint::Route {
                    pattern: route.pattern.clone(),
                    id,
                })
                .await?;
        }
    }
    let deployment = if let Some(deployment) = progress.promotion.clone() {
        deployment
    } else {
        tracked_promotion(api, resume, &plan.worker.name, &staged).await?
    };
    if update_after_promotion {
        tracked_containers(ctx, api, resume, plan, &progress, &container_tags).await?;
    }
    let worker_url = if let Some(address) = progress.address {
        address
    } else {
        let address = resume
            .run_step(DeploymentPending::Address, async {
                api.address_tracked(
                    &plan.worker.name,
                    &staged,
                    &deployment,
                    plan.routes.first(),
                    None,
                )
                .await
            })
            .await?;
        resume
            .checkpoint(DeploymentCheckpoint::Address(address.clone()))
            .await?;
        address
    };
    Ok(DeploymentOutcome {
        id: deployment,
        worker_url,
        container_tags,
        deployed_unix_ms: deployed_unix_ms(ctx),
    })
}

async fn tracked_promotion(
    api: &dyn DeploymentApi,
    resume: &DeploymentResume,
    worker: &str,
    staged: &StagedWorker,
) -> Result<DeploymentId, DeployError> {
    // The first upload already selects traffic. This step only reads it.
    let deployment = if matches!(staged, StagedWorker::FirstDeployment(_)) {
        api.promote_tracked(worker, staged, None).await?
    } else {
        resume
            .run_step(DeploymentPending::Promotion, async {
                api.promote_tracked(worker, staged, None).await
            })
            .await?
    };
    resume
        .checkpoint(DeploymentCheckpoint::Promotion(deployment.clone()))
        .await?;
    Ok(deployment)
}

async fn verify_progress(
    ctx: &Ctx,
    host: &CloudflareDeployHost,
    api: &dyn DeploymentApi,
    plan: &DeploymentPlan,
    progress: &DeploymentProgress,
) -> Result<(), DeployError> {
    let mismatch = || DeployError::Conflict {
        message: "the saved progress does not match the plan".into(),
    };
    let container_exists = |name: &String| {
        plan.containers
            .iter()
            .any(|container| &container.name == name)
    };
    if progress
        .images
        .keys()
        .chain(progress.containers.keys())
        .chain(progress.rollouts.keys())
        .any(|name| !container_exists(name))
        || progress
            .routes
            .keys()
            .any(|pattern| !plan.routes.iter().any(|route| &route.pattern == pattern))
        || (progress.promotion.is_some() && progress.worker.is_none())
        || (progress.address.is_some() && progress.promotion.is_none())
    {
        return Err(mismatch());
    }
    api.verify_provisioning_worker(&plan.worker.name).await?;
    verify_saved_worker(api, plan, progress).await?;
    for container in &plan.containers {
        let previous = progress.container_owners.get(&container.name);
        if let Some(id) = previous {
            api.verify_container_owner(&plan.worker.name, container, id)
                .await?;
        }
        if let Some(rollout) = progress.rollouts.get(&container.name) {
            let application = progress
                .containers
                .get(&container.name)
                .or(previous)
                .ok_or_else(mismatch)?;
            api.verify_container_rollout(&plan.worker.name, container, application, rollout)
                .await?;
        }
        let image = if let Some(reference) = progress.images.get(&container.name) {
            let confirmed =
                tracked_image(host, None, &plan.worker.name, container, Some(reference)).await?;
            if &confirmed != reference {
                return Err(mismatch());
            }
            Some(reference)
        } else {
            None
        };
        if let Some(id) = progress.containers.get(&container.name) {
            let image = image.ok_or_else(mismatch)?;
            let confirmed = api
                .ensure_container_tracked(ctx, &plan.worker.name, container, image, Some(id))
                .await?;
            if &confirmed != id {
                return Err(mismatch());
            }
        }
    }
    for route in &plan.routes {
        if let Some(id) = progress
            .routes
            .get(&route.pattern)
            .or_else(|| progress.route_owners.get(&route.pattern))
        {
            let confirmed = api
                .set_route_tracked(&plan.worker.name, route, Some(id))
                .await?;
            if &confirmed != id {
                return Err(mismatch());
            }
        }
    }
    Ok(())
}

async fn verify_saved_worker(
    api: &dyn DeploymentApi,
    plan: &DeploymentPlan,
    progress: &DeploymentProgress,
) -> Result<(), DeployError> {
    let mismatch = || DeployError::Conflict {
        message: "the provider reported a different deployment or address".into(),
    };
    if let Some(staged) = &progress.worker {
        api.verify_staged_worker(&plan.worker.name, staged).await?;
        if let Some(deployment) = &progress.promotion {
            let confirmed = api
                .promote_tracked(&plan.worker.name, staged, Some(deployment))
                .await?;
            if &confirmed != deployment {
                return Err(mismatch());
            }
            if let Some(address) = &progress.address {
                let confirmed = api
                    .address_tracked(
                        &plan.worker.name,
                        staged,
                        deployment,
                        plan.routes.first(),
                        Some(address),
                    )
                    .await?;
                if &confirmed != address {
                    return Err(mismatch());
                }
            }
        }
    }
    Ok(())
}

async fn tracked_images(
    host: &CloudflareDeployHost,
    resume: &DeploymentResume,
    plan: &DeploymentPlan,
    progress: &DeploymentProgress,
) -> Result<Vec<String>, DeployError> {
    let mut references = Vec::with_capacity(plan.containers.len());
    for container in &plan.containers {
        let reference = if let Some(saved) = progress.images.get(&container.name) {
            saved.clone()
        } else {
            tracked_image(host, Some(resume), &plan.worker.name, container, None).await?
        };
        references.push(reference);
    }
    Ok(references)
}

async fn tracked_image(
    host: &CloudflareDeployHost,
    resume: Option<&DeploymentResume>,
    worker: &str,
    container: &ContainerDeployment,
    saved: Option<&str>,
) -> Result<String, DeployError> {
    if let ContainerImage::Registry {
        tag,
        digest: Some(digest),
    } = &container.image
    {
        let reference = super::plan::registry_reference(tag, Some(digest));
        if let Some(resume) = resume {
            checkpoint_image(resume, container, &reference).await?;
        }
        return Ok(reference);
    }
    let images = require(host.images.clone(), "images")?;
    let tag = match &container.image {
        ContainerImage::Registry { tag, .. } => tag.clone(),
        _ => images.reference(&container_tag(worker, container)),
    };
    if let Some(saved) = saved {
        return verify_image_reference(&*images, &tag, saved).await;
    }
    let resume = resume.ok_or_else(|| DeployError::HostNotConfigured {
        entry: "deployment progress".into(),
    })?;
    match &container.image {
        ContainerImage::Registry { .. } => {
            let reference = validated_image_reference(images.confirm_image(&tag, None).await?)?;
            checkpoint_image(resume, container, &reference).await?;
            return Ok(reference);
        }
        ContainerImage::Dockerfile(path) => images.build(path, &tag).await?,
        ContainerImage::LocalImage(name) => images.tag_local(name, &tag).await?,
    }
    let reference = validated_image_reference(
        resume
            .run_step(DeploymentPending::Image(container.name.clone()), async {
                images.push_tracked(&tag).await
            })
            .await?,
    )?;
    checkpoint_image(resume, container, &reference).await?;
    verify_image_reference(&*images, &tag, &reference).await
}

async fn checkpoint_image(
    resume: &DeploymentResume,
    container: &ContainerDeployment,
    reference: &str,
) -> Result<(), DeployError> {
    resume
        .checkpoint(DeploymentCheckpoint::Image {
            name: container.name.clone(),
            reference: reference.to_owned(),
        })
        .await
}

async fn verify_image_reference(
    images: &dyn crate::deploy::ImageBuilder,
    tag: &str,
    expected: &str,
) -> Result<String, DeployError> {
    let reference = validated_image_reference(images.confirm_image(tag, Some(expected)).await?)?;
    if reference != expected {
        return Err(DeployError::Conflict {
            message: "the published image digest changed".into(),
        });
    }
    Ok(reference)
}

fn validated_image_reference(reference: String) -> Result<String, DeployError> {
    if !reference
        .rsplit_once("@sha256:")
        .is_some_and(|(name, digest)| {
            !name.is_empty()
                && digest.len() == 64
                && digest
                    .bytes()
                    .all(|byte| byte.is_ascii_digit() || matches!(byte, b'a'..=b'f'))
        })
    {
        return Err(DeployError::Conflict {
            message: "the provider did not confirm an immutable image digest".into(),
        });
    }
    Ok(reference)
}

async fn prepare_deployment_worker(
    host: &CloudflareDeployHost,
    plan: &DeploymentPlan,
    bundle: Option<&PreparedWorkerBundle>,
) -> Result<(), DeployError> {
    if bundle.is_some() {
        return Ok(());
    }
    if let Some(commands) = &host.commands {
        return build_worker(&**commands, &plan.worker, None).await;
    }
    if !plan.worker.main.is_file() {
        return Err(DeployError::Build {
            step: "worker module".to_string(),
            code: None,
            message: format!(
                "the Worker entry module {} is absent",
                plan.worker.main.display()
            ),
        });
    }
    Ok(())
}

async fn tracked_stage(
    ctx: &Ctx,
    host: &CloudflareDeployHost,
    api: &dyn DeploymentApi,
    resume: &DeploymentResume,
    plan: &DeploymentPlan,
    bundle: Option<&PreparedWorkerBundle>,
) -> Result<StagedWorker, DeployError> {
    prepare_deployment_worker(host, plan, bundle).await?;
    let mut values = Vec::with_capacity(plan.secrets.len());
    if !plan.secrets.is_empty() {
        let secrets = require(host.secrets.clone(), "secrets")?;
        for secret in &plan.secrets {
            values.push((
                secret.name.clone(),
                secrets.get(&secret.name, &secret.source).await?,
            ));
        }
    }
    resume
        .run_step(DeploymentPending::Worker, async {
            match bundle {
                Some(bundle) => api.stage_prepared_worker(ctx, plan, bundle, &values).await,
                None => api.stage_worker_in(ctx, plan, &values).await,
            }
        })
        .await
}

async fn recover_container_read(
    ctx: &Ctx,
    api: &dyn DeploymentApi,
    resume: &DeploymentResume,
    plan: &DeploymentPlan,
    progress: &DeploymentProgress,
    name: &str,
) -> Result<(), DeployError> {
    let mismatch = || DeployError::Conflict {
        message: "the saved container creation does not match the plan".into(),
    };
    let container = plan
        .containers
        .iter()
        .find(|container| container.name == name)
        .ok_or_else(mismatch)?;
    let id = progress.container_owners.get(name).ok_or_else(mismatch)?;
    let image = progress.images.get(name).ok_or_else(mismatch)?;
    let verified = api
        .ensure_container_tracked(ctx, &plan.worker.name, container, image, Some(id))
        .await?;
    if &verified != id {
        return Err(mismatch());
    }
    resume
        .checkpoint(DeploymentCheckpoint::Container {
            name: name.into(),
            id: verified,
        })
        .await
}

async fn tracked_containers(
    ctx: &Ctx,
    api: &dyn DeploymentApi,
    resume: &DeploymentResume,
    plan: &DeploymentPlan,
    progress: &DeploymentProgress,
    images: &[String],
) -> Result<(), DeployError> {
    for (container, image) in plan.containers.iter().zip(images) {
        if !progress.containers.contains_key(&container.name) {
            let id = api
                .apply_container_tracked(ctx, resume, &plan.worker.name, container, image)
                .await?;
            resume
                .checkpoint(DeploymentCheckpoint::Container {
                    name: container.name.clone(),
                    id,
                })
                .await?;
        }
    }
    Ok(())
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
