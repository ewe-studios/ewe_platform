//! Register named project deployments and record their verified provider state.

#[cfg(feature = "deployment-registry-db")]
mod database;

#[cfg(feature = "deployment-registry-db")]
pub use database::DatabaseRegistry;

#[cfg(all(not(target_family = "wasm"), feature = "deployment-registry-files"))]
mod files;

#[cfg(all(not(target_family = "wasm"), feature = "deployment-registry-files"))]
pub mod storage;

#[cfg(all(
    not(target_family = "wasm"),
    feature = "deployment-registry-files",
    feature = "deploy-cloudflare"
))]
pub(crate) use files::provisioning::{PersonalMutation, ProvisioningJournal};
#[cfg(all(not(target_family = "wasm"), feature = "deployment-registry-files"))]
pub use files::{DeploymentFileLocks, FileRegistry};
#[cfg(all(
    not(target_family = "wasm"),
    feature = "deployment-registry-files",
    feature = "deploy-cloudflare"
))]
pub use files::{PersonalWorkerError, PersonalWorkerRequest};

#[cfg(all(not(target_family = "wasm"), feature = "deployment-registry-files"))]
// The control plane and the address reporter use this re-export. A profile
// with only the file registry does not compile them.
#[allow(unused_imports)]
pub(crate) use files::RegistryFiles;

#[cfg(all(not(target_family = "wasm"), feature = "deployment-registry-files"))]
mod template;

#[cfg(all(not(target_family = "wasm"), feature = "deployment-registry-files"))]
pub use template::{setup_project, ProjectTemplateReport};

#[cfg(all(not(target_family = "wasm"), feature = "deploy-cloudflare"))]
mod cloudflare;

#[cfg(all(not(target_family = "wasm"), feature = "deploy-cloudflare"))]
pub use cloudflare::{
    connect_cloudflare_host, verify_deployment_address, CloudflareRegistryCredentials,
    CloudflareRegistryProvider, DeploymentVerification,
};

/// Map a resolved Cloudflare preset to the project deployer inputs.
#[cfg(all(not(target_family = "wasm"), feature = "deploy-cloudflare"))]
mod preset;

#[cfg(all(not(target_family = "wasm"), feature = "deploy-cloudflare"))]
pub use preset::CloudflarePresetDeployment;

/// The native task adapter for a project-owned plan.
#[cfg(all(not(target_family = "wasm"), feature = "deployment-project-task"))]
pub mod tasks;

use async_trait::async_trait;
use derive_more::{Display, Error, From};
use foundation_context::Ctx;
use serde::{Deserialize, Serialize};

/// The project and deployment names that identify one control plane.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct DeploymentKey {
    project: String,
    name: String,
}

impl DeploymentKey {
    /// Create a key from portable names.
    ///
    /// # Errors
    /// Returns an error when a name is not safe for a project path.
    pub fn new(project: impl Into<String>, name: impl Into<String>) -> Result<Self, RegistryError> {
        let key = Self {
            project: project.into(),
            name: name.into(),
        };
        key.validate()?;
        Ok(key)
    }

    /// The project that owns the deployment.
    #[must_use]
    pub fn project(&self) -> &str {
        &self.project
    }

    /// The name of the deployment in the project.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    fn validate(&self) -> Result<(), RegistryError> {
        validate_name(&self.project, "project")?;
        validate_name(&self.name, "name")
    }
}

fn validate_name(name: &str, field: &'static str) -> Result<(), RegistryError> {
    let valid = name
        .as_bytes()
        .first()
        .is_some_and(u8::is_ascii_alphanumeric)
        && name
            .as_bytes()
            .last()
            .is_some_and(u8::is_ascii_alphanumeric)
        && name
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-');
    let reserved = matches!(name, "con" | "prn" | "aux" | "nul")
        || ["com", "lpt"].iter().any(|prefix| {
            name.strip_prefix(prefix)
                .is_some_and(|suffix| matches!(suffix.as_bytes(), [b'1'..=b'9']))
        });
    if !valid || name.len() > 63 || reserved {
        return Err(RegistryError::InvalidDefinition { field });
    }
    Ok(())
}

/// The Worker binding that holds the location hint for new sandbox objects.
pub const DURABLE_OBJECT_LOCATION_HINT_BINDING: &str = "SANDBOX_DURABLE_OBJECT_LOCATION_HINT";

/// A best-effort Cloudflare location for a new Durable Object.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DurableObjectLocationHint {
    /// Cloudflare location code `wnam`.
    Wnam,
    /// Cloudflare location code `enam`.
    Enam,
    /// Cloudflare location code `sam`.
    Sam,
    /// Cloudflare location code `weur`.
    Weur,
    /// Cloudflare location code `eeur`.
    Eeur,
    /// Cloudflare location code `apac`.
    Apac,
    /// Cloudflare location code `apac-ne`.
    ApacNe,
    /// Cloudflare location code `apac-se`.
    ApacSe,
    /// Cloudflare location code `oc`.
    Oc,
    /// Cloudflare location code `afr`.
    Afr,
    /// Cloudflare location code `me`.
    Me,
}

impl DurableObjectLocationHint {
    /// Return the Cloudflare location code.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Wnam => "wnam",
            Self::Enam => "enam",
            Self::Sam => "sam",
            Self::Weur => "weur",
            Self::Eeur => "eeur",
            Self::Apac => "apac",
            Self::ApacNe => "apac-ne",
            Self::ApacSe => "apac-se",
            Self::Oc => "oc",
            Self::Afr => "afr",
            Self::Me => "me",
        }
    }
}

impl std::str::FromStr for DurableObjectLocationHint {
    type Err = RegistryError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "wnam" => Ok(Self::Wnam),
            "enam" => Ok(Self::Enam),
            "sam" => Ok(Self::Sam),
            "weur" => Ok(Self::Weur),
            "eeur" => Ok(Self::Eeur),
            "apac" => Ok(Self::Apac),
            "apac-ne" => Ok(Self::ApacNe),
            "apac-se" => Ok(Self::ApacSe),
            "oc" => Ok(Self::Oc),
            "afr" => Ok(Self::Afr),
            "me" => Ok(Self::Me),
            _ => Err(RegistryError::InvalidDefinition {
                field: "durable_object_location_hint",
            }),
        }
    }
}

/// The owner's intent for a named deployment. This record holds no secrets.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct DeploymentDefinition {
    /// The key used to find this definition.
    pub key: DeploymentKey,
    /// The Cloudflare account identifier.
    pub account_id: String,
    /// The Worker name in that account.
    pub worker_name: String,
    /// The container application name in that account.
    pub container_name: String,
    /// The caller's reference to the project plan.
    pub plan_ref: String,
    /// Optional placement hint for new sandbox Durable Objects.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub durable_object_location_hint: Option<DurableObjectLocationHint>,
}

impl DeploymentDefinition {
    /// Check the names, account, and plan reference before registration.
    ///
    /// # Errors
    /// Returns the name of the first invalid field.
    pub fn validate(&self) -> Result<(), RegistryError> {
        self.key.validate()?;
        validate_name(&self.worker_name, "worker_name")?;
        validate_name(&self.container_name, "container_name")?;
        if self.account_id.len() != 32
            || !self.account_id.bytes().all(|byte| byte.is_ascii_hexdigit())
        {
            return Err(RegistryError::InvalidDefinition {
                field: "account_id",
            });
        }
        if self.plan_ref.trim().is_empty() || self.plan_ref.chars().any(char::is_control) {
            return Err(RegistryError::InvalidDefinition { field: "plan_ref" });
        }
        Ok(())
    }
}

/// Provider information that is safe to keep in a project record.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ProviderResources {
    /// The Worker identifier returned by the provider.
    pub worker_id: String,
    /// The container application identifier returned by the provider.
    pub container_id: String,
    /// The deployment identifier, when the provider returns one.
    pub deployment_id: Option<String>,
}

/// A provider outcome that passed its readiness checks.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct VerifiedDeployment {
    /// The public address of the selected Worker.
    pub worker_address: String,
    /// The provider resources attached to this deployment.
    pub resources: ProviderResources,
}

/// The last verified provider outcome and its definition revision.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ConfirmedDeployment {
    /// The intent revision that the provider applied.
    pub definition_revision: u64,
    /// The observed address and resource identifiers.
    pub provider: VerifiedDeployment,
}

/// One named definition and its optional verified deployment.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct DeploymentRecord {
    /// Revision of this record for conditional updates.
    pub revision: u64,
    /// Revision of its current intent.
    pub definition_revision: u64,
    /// The current intent.
    pub definition: DeploymentDefinition,
    /// The last verified provider state.
    pub confirmed: Option<ConfirmedDeployment>,
}

impl DeploymentRecord {
    /// Create the initial record for a valid definition.
    ///
    /// # Errors
    /// Returns the name of the first invalid definition field.
    pub fn registered(definition: DeploymentDefinition) -> Result<Self, RegistryError> {
        definition.validate()?;
        Ok(Self {
            revision: 1,
            definition_revision: 1,
            definition,
            confirmed: None,
        })
    }

    /// Apply one checked update to this record before storing it.
    ///
    /// # Errors
    /// Returns a revision conflict or an invalid replacement definition.
    pub fn apply(mut self, expected: u64, update: DeploymentUpdate) -> Result<Self, RegistryError> {
        self.check_revision(expected)?;
        self.revision = self.revision.checked_add(1).ok_or(RegistryError::Storage)?;
        match update {
            DeploymentUpdate::Definition(definition) => {
                definition.validate()?;
                if definition.key != self.definition.key {
                    return Err(RegistryError::InvalidDefinition { field: "key" });
                }
                self.definition = definition;
                self.definition_revision = self.revision;
            }
            DeploymentUpdate::Confirmed(provider) => {
                self.confirmed = Some(ConfirmedDeployment {
                    definition_revision: self.definition_revision,
                    provider,
                });
            }
        }
        Ok(self)
    }

    #[cfg(feature = "deployment-registry-db")]
    fn validate_loaded(&self) -> Result<(), RegistryError> {
        self.definition
            .validate()
            .map_err(|_| RegistryError::Storage)?;
        if self.definition_revision == 0 || self.revision < self.definition_revision {
            return Err(RegistryError::Storage);
        }
        if let Some(confirmed) = &self.confirmed {
            if confirmed.definition_revision == 0
                || confirmed.definition_revision > self.definition_revision
                || confirmed.definition_revision >= self.revision
            {
                return Err(RegistryError::Storage);
            }
        }
        Ok(())
    }

    fn check_revision(&self, expected: u64) -> Result<(), RegistryError> {
        if self.revision != expected {
            return Err(RegistryError::Conflict {
                expected,
                actual: self.revision,
            });
        }
        Ok(())
    }
}

/// A change to the intent or to the verified result of a deployment.
#[derive(Clone, Debug)]
pub enum DeploymentUpdate {
    /// Store new intent for the same key.
    Definition(DeploymentDefinition),
    /// Store a verified result for the current intent.
    Confirmed(VerifiedDeployment),
}

/// A typed registry failure.
#[derive(Clone, Debug, Display, Error, Eq, PartialEq)]
pub enum RegistryError {
    /// A name or another field fails validation.
    #[display("invalid deployment definition field: {field}")]
    InvalidDefinition {
        /// The invalid field name.
        field: &'static str,
    },
    /// The registry cannot find the record.
    #[display("deployment is not registered")]
    Missing,
    /// No verified control plane is recorded for this definition.
    #[display("deployment has no confirmed address")]
    Unconfirmed,
    /// A record already exists for this key.
    #[display("deployment is already registered")]
    Duplicate,
    /// Another operation changed the record after the caller read it.
    #[display("deployment revision conflict: expected {expected}, found {actual}")]
    Conflict {
        /// The caller's revision.
        expected: u64,
        /// The stored revision.
        actual: u64,
    },
    /// Another operation has the write guard for this key.
    #[display("deployment is busy")]
    Busy,
    /// The registry cannot read or write its storage.
    #[display("deployment registry storage failed")]
    Storage,
}

/// A write guard for one deployment key.
///
/// The guard stays in scope while the provider runs and while the registry
/// stores the verified result.
#[async_trait]
pub trait RegistryEntry: Send + Sync {
    /// Read the current record while holding its write guard.
    async fn read(&self) -> Result<DeploymentRecord, RegistryError>;

    /// Update the record if its revision still matches.
    async fn update(
        &mut self,
        expected: u64,
        update: DeploymentUpdate,
    ) -> Result<DeploymentRecord, RegistryError>;
}

/// Storage supplied by the calling application.
#[async_trait]
pub trait DeploymentRegistry: Send + Sync {
    /// Insert a definition without contacting the deployment provider.
    async fn create(
        &self,
        definition: DeploymentDefinition,
    ) -> Result<DeploymentRecord, RegistryError>;

    /// Look up the selected deployment.
    async fn read(&self, key: &DeploymentKey) -> Result<DeploymentRecord, RegistryError>;

    /// Read the address from the last verified provider result.
    async fn confirmed_address(&self, key: &DeploymentKey) -> Result<String, RegistryError> {
        self.read(key)
            .await?
            .confirmed
            .map(|value| value.provider.worker_address)
            .ok_or(RegistryError::Unconfirmed)
    }

    /// List the registered deployments for one project.
    async fn list(&self, project: &str) -> Result<Vec<DeploymentRecord>, RegistryError>;

    /// Acquire the write guard for the selected deployment.
    async fn acquire(
        &self,
        key: &DeploymentKey,
    ) -> Result<Box<dyn RegistryEntry + '_>, RegistryError>;

    /// Apply a conditional update under a write guard.
    async fn compare_update(
        &self,
        key: &DeploymentKey,
        expected: u64,
        update: DeploymentUpdate,
    ) -> Result<DeploymentRecord, RegistryError> {
        let mut entry = self.acquire(key).await?;
        entry.update(expected, update).await
    }
}

/// Resources that the provider can identify after a failed operation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PartialProviderResources {
    /// A Worker that exists under the registered name.
    pub worker_id: Option<String>,
    /// A container application that exists under the registered name.
    pub container_id: Option<String>,
    /// The deployment identifier, when the provider returned it.
    pub deployment_id: Option<String>,
    /// An account lookup failed while collecting the identifiers.
    pub inspection_failed: bool,
}

/// A provider failure with safe information about partial changes.
#[derive(Clone, Debug, Display, Error, Eq, PartialEq)]
#[display("deployment provider failed during {stage}{}{}", diagnostic.as_ref().map_or_else(String::new, |detail| format!(": {detail}")), if partial.is_some() { ". Inspect the registered resources before retrying" } else { "" })]
pub struct ProviderFailure {
    /// The stage that failed, without credentials or provider response text.
    pub stage: &'static str,
    /// The provider's sanitized operation and recovery diagnostic.
    pub diagnostic: Option<String>,
    /// The resources observed after the failure, with no claim of ownership.
    pub partial: Option<PartialProviderResources>,
}

/// The deployment provider that applies the caller's project plan.
#[async_trait]
pub trait ProjectDeploymentProvider: Send + Sync {
    /// The caller's project plan.
    type Plan: Send;
    /// The provider's deployment credential.
    type Credential: Send;

    /// Reconcile the stored names and verify the resulting control plane.
    async fn reconcile(
        &self,
        ctx: &Ctx,
        definition: &DeploymentDefinition,
        plan: Self::Plan,
        credential: Self::Credential,
    ) -> Result<VerifiedDeployment, ProviderFailure>;
}

/// A credential source that the caller supplies at execution time.
#[async_trait]
pub trait DeploymentCredentials<C>: Send + Sync {
    /// Read the deployment credential for the registered account.
    async fn for_account(&self, account_id: &str) -> Result<C, ProjectDeploymentError>;
}

/// A failure of one public project deployment operation.
#[derive(Debug, Display, Error, From)]
pub enum ProjectDeploymentError {
    /// The registry rejected or could not store the operation.
    #[display("{_0}")]
    Registry(RegistryError),
    /// The credential source has no credential for the selected account.
    #[display("deployment credentials are unavailable")]
    Credentials,
    /// The provider returned a failure and any known partial result.
    #[display("{_0}")]
    Provider(ProviderFailure),
    /// The provider verified a result that the registry could not confirm.
    #[display("the provider succeeded but the registry could not confirm the result: {error}")]
    Confirmation {
        /// The registry failure.
        error: RegistryError,
        /// The result that remains on the provider.
        result: VerifiedDeployment,
    },
}

/// The public operations that compose a registry and deployment provider.
pub struct ProjectDeploymentService<'a, P> {
    registry: &'a dyn DeploymentRegistry,
    provider: &'a P,
}

impl<'a, P: ProjectDeploymentProvider> ProjectDeploymentService<'a, P> {
    /// Use the supplied registry and provider.
    #[must_use]
    pub fn new(registry: &'a dyn DeploymentRegistry, provider: &'a P) -> Self {
        Self { registry, provider }
    }

    /// Register intent without reading credentials.
    ///
    /// # Errors
    /// Returns a validation, duplicate, or storage error.
    pub async fn register(
        &self,
        definition: DeploymentDefinition,
    ) -> Result<DeploymentRecord, RegistryError> {
        self.registry.create(definition).await
    }

    /// Read the current definition and the last confirmed state.
    ///
    /// # Errors
    /// Returns a missing record, an invalid key, or a storage error.
    pub async fn read(&self, key: &DeploymentKey) -> Result<DeploymentRecord, RegistryError> {
        self.registry.read(key).await
    }

    /// Resolve a deployment address from its confirmed state.
    ///
    /// # Errors
    /// Returns an error when the record is absent or has no confirmed address.
    pub async fn confirmed_address(&self, key: &DeploymentKey) -> Result<String, RegistryError> {
        self.registry.confirmed_address(key).await
    }

    /// List the deployments registered in a project.
    ///
    /// # Errors
    /// Returns an invalid project name or a storage error.
    pub async fn list(&self, project: &str) -> Result<Vec<DeploymentRecord>, RegistryError> {
        self.registry.list(project).await
    }

    /// Verify a deployment through the provider and store its confirmation.
    ///
    /// # Errors
    /// Returns a registry, credential, provider, or confirmation error.
    pub async fn deploy(
        &self,
        ctx: &Ctx,
        key: &DeploymentKey,
        expected: u64,
        plan: P::Plan,
        credentials: &dyn DeploymentCredentials<P::Credential>,
    ) -> Result<DeploymentRecord, ProjectDeploymentError> {
        let mut entry = self.registry.acquire(key).await?;
        let record = entry.read().await?;
        record.check_revision(expected)?;
        let credential = credentials
            .for_account(&record.definition.account_id)
            .await?;
        let observed = self
            .provider
            .reconcile(ctx, &record.definition, plan, credential)
            .await?;
        entry
            .update(expected, DeploymentUpdate::Confirmed(observed.clone()))
            .await
            .map_err(|error| ProjectDeploymentError::Confirmation {
                error,
                result: observed,
            })
    }
}

#[cfg(feature = "deployment-registry-db")]
use std::{
    collections::BTreeSet,
    sync::{Arc, Mutex},
};

#[cfg(feature = "deployment-registry-db")]
#[derive(Clone, Default)]
struct LocalWriteLocks(Arc<Mutex<BTreeSet<DeploymentKey>>>);

#[cfg(feature = "deployment-registry-db")]
impl LocalWriteLocks {
    fn acquire(&self, key: &DeploymentKey) -> Result<LocalWriteGuard, RegistryError> {
        let mut writes = self.0.lock().map_err(|_| RegistryError::Storage)?;
        if !writes.insert(key.clone()) {
            return Err(RegistryError::Busy);
        }
        Ok(LocalWriteGuard {
            key: key.clone(),
            locks: self.clone(),
        })
    }
}

#[cfg(feature = "deployment-registry-db")]
struct LocalWriteGuard {
    key: DeploymentKey,
    locks: LocalWriteLocks,
}

#[cfg(feature = "deployment-registry-db")]
impl Drop for LocalWriteGuard {
    fn drop(&mut self) {
        self.locks
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .remove(&self.key);
    }
}

#[cfg(all(not(target_family = "wasm"), feature = "worker-publication-service"))]
pub mod workload_authority;

#[cfg(all(not(target_family = "wasm"), feature = "deployment-project-task"))]
pub mod workload_build;

#[cfg(all(not(target_family = "wasm"), feature = "deployment-project-task"))]
pub mod workload_provider;
