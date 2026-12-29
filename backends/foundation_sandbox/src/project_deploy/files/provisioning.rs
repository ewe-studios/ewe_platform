//! Keep in-progress provider writes separate from the last verified release.

use std::sync::Arc;

use foundation_context::Ctx;
use foundation_deployment_cloudflare::deploy::{
    DeployError, DeployFuture, DeploymentId, DeploymentOutcome, DeploymentPending,
    DeploymentProgress, DeploymentRecorder, DeploymentResume,
};
use foundation_nativeapis::native::vfs::NativeFs;
use futures::lock::Mutex;
use serde::{Deserialize, Serialize};

use crate::project_deploy::RegistryError;
use crate::shared::personal_host::PersonalHostKey;

use super::{FileRegistry, RegistryFiles};

const JOURNAL: &str = "provisioning.json";

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct VerifiedRelease {
    fingerprint: String,
    deployment: DeploymentId,
    address: String,
    images: Vec<String>,
    deployed_unix_ms: u64,
    progress: DeploymentProgress,
}

impl VerifiedRelease {
    fn outcome(&self) -> DeploymentOutcome {
        DeploymentOutcome {
            id: self.deployment.clone(),
            worker_url: self.address.clone(),
            container_tags: self.images.clone(),
            deployed_unix_ms: self.deployed_unix_ms,
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Attempt {
    fingerprint: String,
    provider: DeploymentProgress,
    candidate: Option<VerifiedRelease>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub(crate) enum PersonalMutation {
    ReserveWorker,
    UploadBootstrap,
    CreateAccess,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ProvisioningRecord {
    host: PersonalHostKey,
    worker: String,
    reservation: Option<String>,
    pending: Option<PersonalMutation>,
    bootstrap: Option<DeploymentId>,
    #[serde(default)]
    bootstrap_closed: bool,
    attempt: Option<Attempt>,
    last_verified: Option<VerifiedRelease>,
}

/// A durable operation journal held under the outer personal host write lock.
pub(crate) struct ProvisioningJournal {
    storage: RegistryFiles<NativeFs>,
    directory: String,
    record: Mutex<ProvisioningRecord>,
}

impl ProvisioningJournal {
    pub(crate) async fn open_direct(
        ctx: &Ctx,
        registry: NativeFs,
        host: &PersonalHostKey,
        worker: &str,
        existing: bool,
    ) -> Result<
        (
            Arc<Self>,
            foundation_nativeapis::native::vfs::native_fs::NativeFileLock,
        ),
        RegistryError,
    > {
        use crate::project_deploy::storage::{
            DeploymentManager, DeploymentStore, DeploymentStoreProvider,
        };
        let manager = DeploymentManager::direct(ctx, registry, host.clone())?;
        let paired = if existing {
            manager.open(host.clone()).await?
        } else {
            manager.initialize().await?
        };
        let repository = paired.repository();
        let directory = "/provisioning";
        let lock = repository.storage.lock(directory, ".lock").await?;
        let journal = Self::open(ctx, repository, directory, host, worker).await?;
        Ok((journal, lock))
    }

    pub(crate) async fn open(
        ctx: &Ctx,
        repository: &FileRegistry<NativeFs>,
        directory: &str,
        host: &PersonalHostKey,
        worker: &str,
    ) -> Result<Arc<Self>, RegistryError> {
        let saved = repository
            .storage
            .read_record_bytes(format!("{directory}/{JOURNAL}"), true)
            .await?
            .map(|bytes| {
                serde_json::from_slice::<ProvisioningRecord>(&bytes)
                    .map_err(|_| RegistryError::Storage)
            })
            .transpose()?;
        let record = saved.unwrap_or_else(|| ProvisioningRecord {
            host: host.clone(),
            worker: worker.to_owned(),
            reservation: None,
            pending: None,
            bootstrap: None,
            bootstrap_closed: false,
            attempt: None,
            last_verified: None,
        });
        if &record.host != host || record.worker != worker {
            return Err(RegistryError::Storage);
        }
        Ok(Arc::new(Self {
            storage: RegistryFiles::new(ctx, repository.storage.files.clone()),
            directory: directory.to_owned(),
            record: Mutex::new(record),
        }))
    }

    async fn write(&self, record: &ProvisioningRecord) -> Result<(), RegistryError> {
        let bytes = serde_json::to_vec(record).map_err(|_| RegistryError::Storage)?;
        self.storage
            .write_record_bytes(&self.directory, JOURNAL, &bytes, 0o600)
            .await
    }

    pub(crate) async fn mutate<T>(
        &self,
        step: PersonalMutation,
        operation: impl std::future::Future<Output = Result<T, DeployError>>,
    ) -> Result<T, DeployError> {
        {
            let mut state = self.record.lock().await;
            if let Some(pending) = state.pending {
                return Err(DeployError::Conflict {
                    message: format!(
                        "the provisioning receipt has an unconfirmed {pending:?}; inspect the provider resource before retrying"
                    ),
                });
            }
            let mut next = state.clone();
            next.pending = Some(step);
            self.write(&next).await.map_err(|error| {
                checkpoint_error("save the pending personal provisioning step", &error)
            })?;
            *state = next;
        }
        match operation.await {
            Err(error @ DeployError::MutationRejected { .. }) => {
                self.finish_mutation(step)
                    .await
                    .map_err(|write| DeployError::RecoveryWrite {
                        operation: Box::new(error.clone()),
                        source: Box::new(checkpoint_error("record the provider refusal", &write)),
                    })?;
                Err(error)
            }
            outcome => outcome,
        }
    }

    pub(crate) async fn finish_mutation(
        &self,
        step: PersonalMutation,
    ) -> Result<(), RegistryError> {
        let mut state = self.record.lock().await;
        match state.pending {
            Some(pending) if pending == step => {}
            None => return Ok(()),
            _ => return Err(RegistryError::Storage),
        }
        let mut next = state.clone();
        next.pending = None;
        self.write(&next).await?;
        *state = next;
        Ok(())
    }

    pub(crate) async fn reserve(&self, id: &str) -> Result<(), RegistryError> {
        let mut state = self.record.lock().await;
        if let Some(saved) = &state.reservation {
            return if saved == id {
                Ok(())
            } else {
                Err(RegistryError::Storage)
            };
        }
        let mut next = state.clone();
        next.reservation = Some(id.to_owned());
        if next.pending == Some(PersonalMutation::ReserveWorker) {
            next.pending = None;
        }
        self.write(&next).await?;
        *state = next;
        Ok(())
    }

    pub(crate) async fn reservation(&self) -> Option<String> {
        self.record.lock().await.reservation.clone()
    }

    pub(crate) async fn save_bootstrap(&self, id: &DeploymentId) -> Result<(), RegistryError> {
        let mut state = self.record.lock().await;
        if let Some(saved) = &state.bootstrap {
            return if saved == id {
                Ok(())
            } else {
                Err(RegistryError::Storage)
            };
        }
        let mut next = state.clone();
        next.bootstrap = Some(id.clone());
        if next.pending == Some(PersonalMutation::UploadBootstrap) {
            next.pending = None;
        }
        self.write(&next).await?;
        *state = next;
        Ok(())
    }

    pub(crate) async fn bootstrap(&self) -> Option<DeploymentId> {
        self.record.lock().await.bootstrap.clone()
    }

    pub(crate) async fn verify_closed_bootstrap(
        &self,
        id: &DeploymentId,
    ) -> Result<(), RegistryError> {
        let mut state = self.record.lock().await;
        if state.bootstrap.as_ref() != Some(id) {
            return Err(RegistryError::Storage);
        }
        if !state.bootstrap_closed {
            let mut next = state.clone();
            next.bootstrap_closed = true;
            self.write(&next).await?;
            *state = next;
        }
        Ok(())
    }

    pub(crate) async fn verified_outcome(
        &self,
        fingerprint: &str,
    ) -> Result<Option<DeploymentOutcome>, DeployError> {
        let state = self.record.lock().await;
        if let Some(saved) = &state.last_verified {
            if saved.fingerprint == fingerprint {
                return Ok(Some(saved.outcome()));
            }
        }
        Ok(None)
    }

    pub(crate) async fn clear_confirmed_undeployed_worker(&self) -> Result<(), RegistryError> {
        let mut state = self.record.lock().await;
        let Some(attempt) = &state.attempt else {
            return Ok(());
        };
        let only_pending_worker = attempt.candidate.is_none()
            && attempt.provider.worker.is_none()
            && attempt.provider.containers.is_empty()
            && attempt.provider.rollouts.is_empty()
            && attempt.provider.routes.is_empty()
            && attempt.provider.promotion.is_none()
            && attempt.provider.address.is_none()
            && attempt.provider.container_prewrite_recoveries.is_empty()
            && matches!(
                attempt.provider.pending,
                None | Some(DeploymentPending::Worker)
            );
        if !only_pending_worker {
            return Ok(());
        }
        let mut next = state.clone();
        next.attempt = None;
        self.write(&next).await?;
        *state = next;
        Ok(())
    }

    pub(crate) async fn begin(
        self: &Arc<Self>,
        fingerprint: String,
    ) -> Result<DeploymentResume, DeployError> {
        let mut state = self.record.lock().await;
        if let Some(attempt) = &state.attempt {
            if attempt.fingerprint == fingerprint {
                return Ok(DeploymentResume::new(
                    attempt.provider.clone(),
                    self.clone(),
                ));
            }
            let has_provider_progress = attempt.candidate.is_some()
                || attempt.provider.worker.is_some()
                || !attempt.provider.containers.is_empty()
                || !attempt.provider.rollouts.is_empty()
                || !attempt.provider.routes.is_empty()
                || attempt.provider.promotion.is_some()
                || attempt.provider.address.is_some()
                || attempt.provider.pending.is_some()
                || !attempt.provider.container_prewrite_recoveries.is_empty();
            if has_provider_progress {
                return Err(DeployError::Conflict {
                    message: "the unfinished provisioning attempt requires its original input"
                        .into(),
                });
            }
        }
        let mut next = state.clone();
        let provider = match &next.last_verified {
            Some(last) => DeploymentProgress {
                container_owners: last.progress.containers.clone(),
                route_owners: last.progress.routes.clone(),
                ..DeploymentProgress::default()
            },
            None => DeploymentProgress::default(),
        };
        next.attempt = Some(Attempt {
            fingerprint,
            provider: provider.clone(),
            candidate: None,
        });
        self.write(&next)
            .await
            .map_err(|error| checkpoint_error("start provisioning", &error))?;
        *state = next;
        Ok(DeploymentResume::new(provider, self.clone()))
    }

    pub(crate) async fn begin_container_recovery(
        self: &Arc<Self>,
        fingerprint: &str,
        name: &str,
        reservation: Option<&str>,
    ) -> Result<(DeploymentResume, DeploymentId), DeployError> {
        let conflict = |message: &str| DeployError::Conflict {
            message: message.to_owned(),
        };
        let state = self.record.lock().await;
        let attempt = state.attempt.as_ref().ok_or_else(|| {
            conflict("container recovery requires an unfinished provisioning attempt")
        })?;
        if attempt.fingerprint != fingerprint {
            return Err(conflict(
                "the unfinished provisioning attempt requires its original input",
            ));
        }
        if state.pending.is_some()
            || reservation.is_none()
            || state.reservation.as_deref() != reservation
            || attempt.candidate.is_some()
            || attempt.provider.pending != Some(DeploymentPending::Container(name.to_owned()))
        {
            return Err(conflict(
                "the saved provisioning step does not match this recovery",
            ));
        }
        let bootstrap = state
            .bootstrap
            .as_ref()
            .filter(|_| state.bootstrap_closed)
            .ok_or_else(|| conflict("container recovery requires a verified closed bootstrap"))?;
        let deployment = attempt
            .provider
            .promotion
            .as_ref()
            .unwrap_or(bootstrap)
            .clone();
        Ok((
            DeploymentResume::new(attempt.provider.clone(), self.clone()),
            deployment,
        ))
    }

    pub(crate) async fn known_container(&self, name: &str) -> Option<String> {
        let state = self.record.lock().await;
        state
            .attempt
            .as_ref()
            .and_then(|attempt| {
                attempt
                    .provider
                    .containers
                    .get(name)
                    .or_else(|| attempt.provider.container_owners.get(name))
            })
            .or_else(|| {
                state
                    .last_verified
                    .as_ref()
                    .and_then(|release| release.progress.containers.get(name))
            })
            .cloned()
    }

    pub(crate) async fn await_registration(
        &self,
        outcome: &DeploymentOutcome,
    ) -> Result<(), DeployError> {
        let mut state = self.record.lock().await;
        let mut next = state.clone();
        let attempt = next.attempt.as_mut().ok_or_else(|| {
            checkpoint_error("save the candidate deployment", &RegistryError::Storage)
        })?;
        attempt.candidate = Some(VerifiedRelease {
            fingerprint: attempt.fingerprint.clone(),
            deployment: outcome.id.clone(),
            address: outcome.worker_url.clone(),
            images: outcome.container_tags.clone(),
            deployed_unix_ms: outcome.deployed_unix_ms,
            progress: attempt.provider.clone(),
        });
        self.write(&next)
            .await
            .map_err(|error| DeployError::PartialDeployment {
                deployment: outcome.id.clone(),
                source: Box::new(checkpoint_error("save the candidate deployment", &error)),
            })?;
        *state = next;
        Ok(())
    }

    pub(crate) async fn registration_candidate(
        &self,
        endpoint: &str,
        deployment: &DeploymentId,
    ) -> Result<DeploymentOutcome, DeployError> {
        let state = self.record.lock().await;
        let selected = match state.attempt.as_ref() {
            Some(attempt) => attempt.candidate.as_ref(),
            None => state.last_verified.as_ref(),
        };
        let candidate = selected
            .filter(|candidate| {
                candidate.address == endpoint && &candidate.deployment == deployment
            })
            .ok_or_else(|| DeployError::Conflict {
                message:
                    "the verified registration does not match the current candidate deployment"
                        .into(),
            })?;
        Ok(candidate.outcome())
    }

    pub(crate) async fn verify(&self, outcome: &DeploymentOutcome) -> Result<(), DeployError> {
        let mut state = self.record.lock().await;
        let mut next = state.clone();
        if next.attempt.is_none()
            && next
                .last_verified
                .as_ref()
                .is_some_and(|saved| saved.deployment == outcome.id)
        {
            return Ok(());
        }
        let attempt = next
            .attempt
            .take()
            .ok_or_else(|| checkpoint_error("mark provisioning ready", &RegistryError::Storage))?;
        next.last_verified = Some(VerifiedRelease {
            fingerprint: attempt.fingerprint,
            deployment: outcome.id.clone(),
            address: outcome.worker_url.clone(),
            images: outcome.container_tags.clone(),
            deployed_unix_ms: outcome.deployed_unix_ms,
            progress: attempt.provider,
        });
        self.write(&next)
            .await
            .map_err(|error| DeployError::PartialDeployment {
                deployment: outcome.id.clone(),
                source: Box::new(checkpoint_error("mark provisioning ready", &error)),
            })?;
        *state = next;
        Ok(())
    }
}

impl DeploymentRecorder for ProvisioningJournal {
    fn save(&self, progress: &DeploymentProgress) -> DeployFuture<'_, Result<(), DeployError>> {
        let progress = progress.clone();
        Box::pin(async move {
            let mut state = self.record.lock().await;
            let mut next = state.clone();
            let attempt = next.attempt.as_mut().ok_or_else(|| {
                checkpoint_error("save provider progress", &RegistryError::Storage)
            })?;
            attempt.provider = progress;
            self.write(&next)
                .await
                .map_err(|error| checkpoint_error("save provider progress", &error))?;
            *state = next;
            Ok(())
        })
    }
}

fn checkpoint_error(operation: &str, error: &RegistryError) -> DeployError {
    DeployError::Io {
        op: operation.into(),
        message: error.to_string(),
    }
}
