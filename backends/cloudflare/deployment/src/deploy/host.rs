//! The injected side effects of a deployment.
//!
//! The deployers read a [`CloudflareDeployHost`] from the `Ctx`. The host holds
//! the Cloudflare application programming interface (API) client, the image
//! builder, the command runner and the secret store. Tests give fakes, so no
//! network call and no container engine run.

use std::collections::BTreeMap;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use foundation_auth::server_credential::Secret;
use foundation_context::Ctx;
use serde::{Deserialize, Serialize};

use crate::deploy::plan::{
    Binding, ContainerDeployment, DeploymentId, DeploymentPlan, DeploymentStatus, DoMigration,
    Route, SecretSource, WorkerDeployment,
};
use crate::deploy::{DeployError, PreparedWorkerBundle};

/// A boxed future that is `Send`.
pub type DeployFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Provider evidence for the operator's confirmation of a failed preliminary read.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ContainerPrewriteRecovery {
    /// The Worker whose namespace the provider confirmed.
    pub worker: String,
    /// The active traffic deployment.
    pub deployment: DeploymentId,
    /// The exact namespace for the container class.
    pub namespace: String,
    /// The immutable image reference in the verified plan.
    pub image: String,
}

/// Confirmed provider resources for one provisioning attempt.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct DeploymentProgress {
    /// Container image references with immutable digests.
    pub images: BTreeMap<String, String>,
    /// The staged Worker version or first upload deployment.
    pub worker: Option<StagedWorker>,
    /// Provider application identifiers by plan container name.
    pub containers: BTreeMap<String, String>,
    /// Application identifiers from the last verified deployment.
    pub container_owners: BTreeMap<String, String>,
    /// Route identifiers from the last verified deployment.
    pub route_owners: BTreeMap<String, String>,
    /// Provider rollout identifiers by plan container name.
    pub rollouts: BTreeMap<String, String>,
    /// Provider route identifiers by plan route pattern.
    pub routes: BTreeMap<String, String>,
    /// The Cloudflare traffic deployment identifier.
    pub promotion: Option<DeploymentId>,
    /// The verified Worker address.
    pub address: Option<String>,
    /// A provider change without a durably confirmed result.
    pub pending: Option<DeploymentPending>,
    /// Completed preliminary-read recoveries by container name.
    pub container_prewrite_recoveries: BTreeMap<String, ContainerPrewriteRecovery>,
}

impl DeploymentProgress {
    pub(super) fn can_recover_container_prewrite(&self, name: &str) -> bool {
        matches!(&self.pending, Some(DeploymentPending::Container(pending)) if pending == name)
            && !self.containers.contains_key(name)
            && !self.container_owners.contains_key(name)
            && !self.rollouts.contains_key(name)
            && !self.container_prewrite_recoveries.contains_key(name)
    }
}

/// A provisioning step reserved before its provider request.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DeploymentPending {
    /// Publish one container image.
    Image(String),
    /// Upload the selected Worker.
    Worker,
    /// A container step saved before preliminary reads by the original workflow.
    Container(String),
    /// Create or update one container application after preliminary reads.
    ContainerWrite(String),
    /// Verify a container whose creation response already supplied its identifier.
    ContainerRead(String),
    /// Create one route.
    Route(String),
    /// Change Worker traffic.
    Promotion,
    /// Make the verified address available.
    Address,
}

/// The confirmed resource that the deployer must save before the next change.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DeploymentCheckpoint {
    /// Reserve a step before its request, or record a definite refusal.
    Pending(Option<DeploymentPending>),
    /// Store the immutable reference of a published image.
    Image { name: String, reference: String },
    /// Store the Worker upload identifier.
    Worker(StagedWorker),
    /// Store the identifier of a container application.
    Container { name: String, id: String },
    /// Store ownership of an application before its configuration completes.
    ContainerOwner { name: String, id: String },
    /// Confirm a failed preliminary read and clear its matching pending step.
    ContainerPrewriteRecovery {
        name: String,
        proof: ContainerPrewriteRecovery,
    },
    /// Store an active rollout identifier.
    Rollout { name: String, id: String },
    /// Store the identifier of a Worker route.
    Route { pattern: String, id: String },
    /// Store the deployment that received traffic.
    Promotion(DeploymentId),
    /// Store the verified Worker address.
    Address(String),
}

impl DeploymentCheckpoint {
    fn completes(&self, pending: &DeploymentPending) -> bool {
        match (self, pending) {
            (Self::Image { name, .. }, DeploymentPending::Image(expected))
            | (Self::Rollout { name, .. }, DeploymentPending::ContainerWrite(expected))
            | (
                Self::ContainerPrewriteRecovery { name, .. },
                DeploymentPending::Container(expected),
            )
            | (
                Self::Container { name, .. },
                DeploymentPending::Container(expected)
                | DeploymentPending::ContainerWrite(expected)
                | DeploymentPending::ContainerRead(expected),
            )
            | (Self::Route { pattern: name, .. }, DeploymentPending::Route(expected)) => {
                name == expected
            }
            (Self::Worker(_), DeploymentPending::Worker)
            | (Self::Promotion(_), DeploymentPending::Promotion)
            | (Self::Address(_), DeploymentPending::Address) => true,
            _ => false,
        }
    }
}

/// Write progress to the host's verified repository.
pub trait DeploymentRecorder: Send + Sync + 'static {
    /// Save the confirmed resources atomically.
    fn save<'a>(
        &'a self,
        progress: &'a DeploymentProgress,
    ) -> DeployFuture<'a, Result<(), DeployError>>;
}

/// An attempt's saved progress and recorder. Store this in its context fork.
pub struct DeploymentResume {
    progress: Mutex<DeploymentProgress>,
    recorder: Arc<dyn DeploymentRecorder>,
    saving: AtomicBool,
    running: AtomicBool,
}

pub(super) struct DeploymentGuard<'a>(&'a AtomicBool);

impl Drop for DeploymentGuard<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

impl DeploymentResume {
    /// Open an already verified attempt with its saved progress.
    #[must_use]
    pub fn new(progress: DeploymentProgress, recorder: Arc<dyn DeploymentRecorder>) -> Self {
        Self {
            progress: Mutex::new(progress),
            recorder,
            saving: AtomicBool::new(false),
            running: AtomicBool::new(false),
        }
    }

    pub(super) fn begin(&self) -> Result<DeploymentGuard<'_>, DeployError> {
        if self.running.swap(true, Ordering::AcqRel) {
            return Err(DeployError::Conflict {
                message: "the provisioning attempt is already active".into(),
            });
        }
        Ok(DeploymentGuard(&self.running))
    }

    /// Read the last complete update.
    pub fn snapshot(&self) -> DeploymentProgress {
        self.progress
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    /// Run a provider operation only after the repository reserves its step.
    ///
    /// # Errors
    /// Reports an unresolved operation, a recorder failure or a provider error.
    pub async fn run_step<T>(
        &self,
        step: DeploymentPending,
        operation: impl Future<Output = Result<T, DeployError>> + Send,
    ) -> Result<T, DeployError> {
        self.checkpoint(DeploymentCheckpoint::Pending(Some(step)))
            .await?;
        let result = operation.await;
        if let Err(error @ DeployError::MutationRejected { .. }) = result {
            if let Err(source) = self.checkpoint(DeploymentCheckpoint::Pending(None)).await {
                return Err(DeployError::RecoveryWrite {
                    operation: Box::new(error),
                    source: Box::new(source),
                });
            }
            return Err(error);
        }
        result
    }

    /// Save a confirmed step and preserve it in the error if the write fails.
    ///
    /// # Errors
    /// Returns a conflict during another save, or the saved-resource write error.
    pub async fn checkpoint(&self, checkpoint: DeploymentCheckpoint) -> Result<(), DeployError> {
        if self.saving.swap(true, Ordering::AcqRel) {
            return Err(DeployError::Conflict {
                message: "another deployment checkpoint is active".into(),
            });
        }
        let _saving = DeploymentGuard(&self.saving);
        let mut progress = self.snapshot();
        if let (DeploymentCheckpoint::Pending(Some(_)), Some(pending)) =
            (&checkpoint, &progress.pending)
        {
            return Err(DeployError::PendingMutation {
                step: pending.clone(),
            });
        }
        if let DeploymentCheckpoint::ContainerPrewriteRecovery { name, .. } = &checkpoint {
            if !progress.can_recover_container_prewrite(name) {
                return Err(DeployError::Conflict {
                    message: "the pending container cannot use preliminary-read recovery".into(),
                });
            }
        }
        if progress
            .pending
            .as_ref()
            .is_some_and(|pending| checkpoint.completes(pending))
        {
            progress.pending = None;
        }
        match checkpoint.clone() {
            DeploymentCheckpoint::Pending(step) => progress.pending = step,
            DeploymentCheckpoint::Image { name, reference } => {
                progress.images.insert(name, reference);
            }
            DeploymentCheckpoint::Worker(worker) => progress.worker = Some(worker),
            DeploymentCheckpoint::Container { name, id } => {
                progress.containers.insert(name, id);
            }
            DeploymentCheckpoint::ContainerOwner { name, id } => {
                if matches!(
                    &progress.pending,
                    Some(DeploymentPending::Container(pending) | DeploymentPending::ContainerWrite(pending))
                        if pending == &name
                ) {
                    progress.pending = Some(DeploymentPending::ContainerRead(name.clone()));
                }
                progress.container_owners.insert(name, id);
            }
            DeploymentCheckpoint::ContainerPrewriteRecovery { name, proof } => {
                progress.container_prewrite_recoveries.insert(name, proof);
            }
            DeploymentCheckpoint::Rollout { name, id } => {
                progress.rollouts.insert(name, id);
            }
            DeploymentCheckpoint::Route { pattern, id } => {
                progress.routes.insert(pattern, id);
            }
            DeploymentCheckpoint::Promotion(promotion) => progress.promotion = Some(promotion),
            DeploymentCheckpoint::Address(address) => progress.address = Some(address),
        }
        self.recorder
            .save(&progress)
            .await
            .map_err(|source| DeployError::CheckpointWrite {
                checkpoint: Box::new(checkpoint),
                source: Box::new(source),
            })?;
        *self
            .progress
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = progress;
        Ok(())
    }
}

fn unsupported_tracking<T>(step: &'static str) -> DeployFuture<'static, Result<T, DeployError>> {
    Box::pin(async move { Err(DeployError::Unsupported { what: step.into() }) })
}

/// The Cloudflare API operations of one deploy.
pub trait DeploymentApi: Send + Sync + 'static {
    /// Creates or updates the container application and the container class of
    /// the Worker.
    ///
    /// # Errors
    /// [`DeployError::Api`] when the platform refuses the call.
    fn ensure_container(
        &self,
        worker_name: &str,
        container: &ContainerDeployment,
        tag: &str,
    ) -> DeployFuture<'_, Result<(), DeployError>>;

    /// Apply the container configuration with the caller's clock and timers.
    fn ensure_container_in(
        &self,
        _ctx: &Ctx,
        worker_name: &str,
        container: &ContainerDeployment,
        tag: &str,
    ) -> DeployFuture<'_, Result<(), DeployError>> {
        self.ensure_container(worker_name, container, tag)
    }

    /// Verify the selected Worker scope before tracked deployment mutates resources.
    fn verify_provisioning_worker(
        &self,
        _worker: &str,
    ) -> DeployFuture<'_, Result<(), DeployError>> {
        unsupported_tracking("verify the provisioning Worker")
    }

    /// Verify an application belongs to this Worker and container class.
    fn verify_container_owner(
        &self,
        _worker: &str,
        _container: &ContainerDeployment,
        _id: &str,
    ) -> DeployFuture<'_, Result<(), DeployError>> {
        unsupported_tracking("verify the container application owner")
    }

    /// Verify a saved rollout belongs to the confirmed application.
    fn verify_container_rollout(
        &self,
        _worker: &str,
        _container: &ContainerDeployment,
        _application: &str,
        _rollout: &str,
    ) -> DeployFuture<'_, Result<(), DeployError>> {
        unsupported_tracking("verify the container rollout owner")
    }

    /// Confirm a container application, or create it when no saved identifier exists.
    fn ensure_container_tracked(
        &self,
        _ctx: &Ctx,
        _worker: &str,
        _container: &ContainerDeployment,
        _image: &str,
        _saved: Option<&str>,
    ) -> DeployFuture<'_, Result<String, DeployError>> {
        unsupported_tracking("track the container application")
    }

    /// Apply a container change with a reservation before its first mutation.
    fn apply_container_tracked<'a>(
        &'a self,
        ctx: &'a Ctx,
        resume: &'a DeploymentResume,
        worker: &'a str,
        container: &'a ContainerDeployment,
        image: &'a str,
    ) -> DeployFuture<'a, Result<String, DeployError>> {
        Box::pin(async move {
            resume
                .run_step(
                    DeploymentPending::Container(container.name.clone()),
                    async {
                        self.ensure_container_tracked(ctx, worker, container, image, None)
                            .await
                    },
                )
                .await
        })
    }

    /// Verify the active deployment and read the namespace of an absent application.
    fn verify_container_prewrite_recovery(
        &self,
        _worker: &str,
        _deployment: &DeploymentId,
        _container: &ContainerDeployment,
    ) -> DeployFuture<'_, Result<(DeploymentId, String), DeployError>> {
        unsupported_tracking("verify the container preliminary-read recovery")
    }

    /// Verify that the saved upload belongs to the selected Worker.
    fn verify_staged_worker(
        &self,
        _worker: &str,
        _staged: &StagedWorker,
    ) -> DeployFuture<'_, Result<(), DeployError>> {
        unsupported_tracking("verify the staged Worker")
    }

    /// Confirm a route or provision it when no saved identifier exists.
    fn set_route_tracked(
        &self,
        _worker: &str,
        _route: &Route,
        _saved: Option<&str>,
    ) -> DeployFuture<'_, Result<String, DeployError>> {
        unsupported_tracking("track the Worker route")
    }

    /// Confirm traffic selection separately from public address activation.
    fn promote_tracked(
        &self,
        _worker: &str,
        _staged: &StagedWorker,
        _saved: Option<&DeploymentId>,
    ) -> DeployFuture<'_, Result<DeploymentId, DeployError>> {
        unsupported_tracking("track Worker promotion")
    }

    /// Resolve an address or verify the exact saved address.
    fn address_tracked(
        &self,
        _worker: &str,
        _staged: &StagedWorker,
        _deployment: &DeploymentId,
        _route: Option<&Route>,
        _saved: Option<&str>,
    ) -> DeployFuture<'_, Result<String, DeployError>> {
        unsupported_tracking("track the public Worker address")
    }

    /// Uploads a new Worker version. The version is not live yet.
    ///
    /// # Errors
    /// [`DeployError::Api`] when the platform refuses the call.
    fn upload_version(
        &self,
        worker: &WorkerDeployment,
        bindings: &[Binding],
        migrations: &[DoMigration],
    ) -> DeployFuture<'_, Result<String, DeployError>>;

    /// Writes one secret on one Worker version.
    ///
    /// The value is never logged.
    ///
    /// # Errors
    /// [`DeployError::Api`] when the platform refuses the call.
    fn put_secret(
        &self,
        worker_name: &str,
        version: &str,
        name: &str,
        value: &Secret,
    ) -> DeployFuture<'_, Result<(), DeployError>>;

    /// Upload the Worker and place its secrets in the target version.
    ///
    /// # Errors
    /// Returns the first error from the API.
    fn stage_worker(
        &self,
        plan: &DeploymentPlan,
        values: &[(String, Secret)],
    ) -> DeployFuture<'_, Result<StagedWorker, DeployError>> {
        let plan = plan.clone();
        let values = values.to_vec();
        Box::pin(async move {
            let version = self
                .upload_version(&plan.worker, &plan.bindings, &plan.migrations)
                .await?;
            for (name, value) in values {
                self.put_secret(&plan.worker.name, &version, &name, &value)
                    .await?;
            }
            Ok(StagedWorker::Version(version))
        })
    }

    /// Upload modules from the native Worker build with the deployment context.
    ///
    /// # Errors
    /// Returns the first error from the API.
    fn stage_worker_in(
        &self,
        _ctx: &Ctx,
        plan: &DeploymentPlan,
        values: &[(String, Secret)],
    ) -> DeployFuture<'_, Result<StagedWorker, DeployError>> {
        self.stage_worker(plan, values)
    }

    /// Upload an explicit module list with the bindings and secrets in the plan.
    ///
    /// # Errors
    /// Returns an error if the adapter cannot upload the prepared modules.
    fn stage_prepared_worker(
        &self,
        _ctx: &Ctx,
        _plan: &DeploymentPlan,
        _bundle: &PreparedWorkerBundle,
        _values: &[(String, Secret)],
    ) -> DeployFuture<'_, Result<StagedWorker, DeployError>> {
        Box::pin(async {
            Err(DeployError::Unsupported {
                what: "prepared Worker module upload".to_string(),
            })
        })
    }

    /// Activate a staged version and return its public address.
    ///
    /// # Errors
    /// Returns an error when Cloudflare does not activate the version.
    fn activate_worker(
        &self,
        worker_name: &str,
        worker: StagedWorker,
        route: Option<&Route>,
    ) -> DeployFuture<'_, Result<Promotion, DeployError>> {
        let worker_name = worker_name.to_string();
        let route = route.cloned();
        Box::pin(async move {
            match worker {
                StagedWorker::Version(version) | StagedWorker::ExistingDeployment(version) => {
                    self.promote(&worker_name, &version, route.as_ref()).await
                }
                StagedWorker::FirstDeployment(_) => Err(DeployError::Unsupported {
                    what: "first Worker deployment activation".to_string(),
                }),
            }
        })
    }

    /// Sets one route.
    ///
    /// # Errors
    /// [`DeployError::Api`] when the platform refuses the call.
    fn set_route(
        &self,
        worker_name: &str,
        route: &Route,
    ) -> DeployFuture<'_, Result<(), DeployError>>;

    /// Promotes a version to serve traffic.
    ///
    /// `route` is the first route of the plan when the plan names one. The
    /// route is the public address of the Worker, so the promotion reads the
    /// account subdomain only when the plan has no route.
    ///
    /// # Errors
    /// [`DeployError::Api`] when the platform refuses the call.
    fn promote(
        &self,
        worker_name: &str,
        version: &str,
        route: Option<&Route>,
    ) -> DeployFuture<'_, Result<Promotion, DeployError>>;

    /// Reads the state of one deployment.
    ///
    /// # Errors
    /// [`DeployError::Api`] when the platform refuses the call.
    fn status(&self, id: &DeploymentId) -> DeployFuture<'_, Result<DeploymentStatus, DeployError>>;

    /// Restores the previous Worker version and container tags.
    ///
    /// # Errors
    /// [`DeployError::Api`] when the platform refuses the call.
    fn rollback(&self, id: &DeploymentId) -> DeployFuture<'_, Result<(), DeployError>>;
}

/// The result of uploading the Worker without enabling its public route.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StagedWorker {
    /// An existing service has a new version ready for promotion.
    Version(String),
    /// An existing Worker will receive a staged version before its image changes.
    ExistingDeployment(String),
    /// The first script upload created a deployment and its namespaces.
    FirstDeployment(DeploymentId),
}

/// What one traffic switch left behind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Promotion {
    /// The Worker URL.
    pub worker_url: String,
    /// The deployment identifier that a status read or a rollback names.
    pub deployment_id: DeploymentId,
}

/// Builds and pushes one container image.
pub trait ImageBuilder: Send + Sync + 'static {
    /// Resolve a plan image tag to the registry name that the builder pushes.
    fn reference(&self, tag: &str) -> String {
        tag.to_string()
    }

    /// Builds an image for `linux/amd64` from `dockerfile` and tags it `tag`.
    ///
    /// # Errors
    /// [`DeployError::Build`] when the build fails.
    fn build(&self, dockerfile: &Path, tag: &str) -> DeployFuture<'_, Result<(), DeployError>>;

    /// Tags a local image for publication.
    ///
    /// # Errors
    /// Returns an error when the image cannot be tagged.
    fn tag_local(&self, _name: &str, _tag: &str) -> DeployFuture<'_, Result<(), DeployError>> {
        Box::pin(async {
            Err(DeployError::Unsupported {
                what: "local Docker image tagging".to_string(),
            })
        })
    }

    /// Push an image and return the immutable digest confirmed by the push response.
    fn push_tracked(&self, _tag: &str) -> DeployFuture<'_, Result<String, DeployError>> {
        unsupported_tracking("push and confirm the image digest")
    }

    /// Read the immutable published image, or verify an exact saved reference.
    fn confirm_image(
        &self,
        _tag: &str,
        _saved_reference: Option<&str>,
    ) -> DeployFuture<'_, Result<String, DeployError>> {
        unsupported_tracking("confirm the published image digest")
    }

    /// Pushes `tag` to its registry.
    ///
    /// # Errors
    /// [`DeployError::Push`] when the push fails.
    fn push(&self, tag: &str) -> DeployFuture<'_, Result<(), DeployError>>;
}

/// One command to run.
///
/// The standard input carries a secret value, so this type has no `Debug`.
pub struct CommandSpec {
    /// The program.
    pub program: String,
    /// The arguments.
    pub args: Vec<String>,
    /// The working directory.
    pub cwd: Option<PathBuf>,
    /// The text for the standard input.
    pub stdin: Option<Secret>,
}

/// What one command printed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandOutput {
    /// The exit code.
    pub code: i32,
    /// The standard output.
    pub stdout: String,
    /// The standard error.
    pub stderr: String,
}

/// Runs one program.
pub trait CommandRunner: Send + Sync + 'static {
    /// Runs `spec` to its end.
    ///
    /// # Errors
    /// [`DeployError::Io`] when the program cannot run.
    fn run(&self, spec: CommandSpec) -> DeployFuture<'_, Result<CommandOutput, DeployError>>;
}

/// Reads one secret value from its source.
pub trait SecretStore: Send + Sync + 'static {
    /// Reads the value of `name` from `source`.
    ///
    /// # Errors
    /// [`DeployError::Auth`] when the secret is absent or the store refuses the
    /// read.
    fn get(
        &self,
        name: &str,
        source: &SecretSource,
    ) -> DeployFuture<'_, Result<Secret, DeployError>>;
}

/// The side effects of one deployment.
///
/// The foundation adapter needs `api`, `images`, `commands` and `secrets`. The
/// `wrangler` adapter needs `commands` and `secrets`. A missing entry is
/// [`DeployError::HostNotConfigured`].
#[derive(Clone, Default)]
pub struct CloudflareDeployHost {
    /// The Cloudflare API client.
    pub api: Option<Arc<dyn DeploymentApi>>,
    /// The container image builder.
    pub images: Option<Arc<dyn ImageBuilder>>,
    /// The command runner.
    pub commands: Option<Arc<dyn CommandRunner>>,
    /// The secret store.
    pub secrets: Option<Arc<dyn SecretStore>>,
}

impl CloudflareDeployHost {
    /// A host with no entry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The same host with an API client.
    #[must_use]
    pub fn with_api(mut self, api: Arc<dyn DeploymentApi>) -> Self {
        self.api = Some(api);
        self
    }

    /// The same host with an image builder.
    #[must_use]
    pub fn with_images(mut self, images: Arc<dyn ImageBuilder>) -> Self {
        self.images = Some(images);
        self
    }

    /// The same host with a command runner.
    #[must_use]
    pub fn with_commands(mut self, commands: Arc<dyn CommandRunner>) -> Self {
        self.commands = Some(commands);
        self
    }

    /// The same host with a secret store.
    #[must_use]
    pub fn with_secrets(mut self, secrets: Arc<dyn SecretStore>) -> Self {
        self.secrets = Some(secrets);
        self
    }
}

impl std::fmt::Debug for CloudflareDeployHost {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("CloudflareDeployHost")
            .field("api", &self.api.is_some())
            .field("images", &self.images.is_some())
            .field("commands", &self.commands.is_some())
            .field("secrets", &self.secrets.is_some())
            .finish()
    }
}

/// The host entry of one type, or [`DeployError::HostNotConfigured`].
pub(crate) fn require<T: ?Sized>(entry: Option<Arc<T>>, name: &str) -> Result<Arc<T>, DeployError> {
    entry.ok_or_else(|| DeployError::HostNotConfigured {
        entry: name.to_string(),
    })
}
