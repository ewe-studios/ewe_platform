//! Store host records in a file that a client can reopen after restart.

use async_trait::async_trait;
use foundation_context::Ctx;
use foundation_nativeapis::shared::vfs::AsyncVfsFileSystem;
use serde::{Deserialize, Serialize};

use crate::project_deploy::{DeploymentFileLocks, RegistryError, RegistryFiles};
use crate::shared::ids::SlaveName;

use super::{HostIdentity, HostName, HostRegistry, NamedHostError, RegisteredHost, SandboxRoute};

const DIRECTORY: &str = "/sandbox-hosts";
const RECORDS: &str = "registry.toml";
const LOCAL_IDENTITY: &str = "local.toml";

/// Store named hosts and sandbox routes through a scoped virtual filesystem.
pub struct FileHostRegistry<F>(RegistryFiles<F>);

impl<F> FileHostRegistry<F> {
    /// Use the host's scoped filesystem and the caller's effect context.
    #[must_use]
    pub fn new(ctx: &Ctx, files: F) -> Self {
        Self(RegistryFiles::new(ctx, files))
    }

    /// Set the largest registry file. The default is 32 KiB, the total of
    /// the four default large request header buffers in nginx.
    #[must_use]
    pub fn with_max_record_bytes(mut self, bytes: u64) -> Self {
        self.0.max_record_bytes = bytes;
        self
    }
}

#[derive(Default, Serialize, Deserialize)]
struct Records {
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    personal_v2:
        std::collections::BTreeMap<HostName, crate::shared::personal_host::PersonalHostKey>,
    #[serde(flatten)]
    preserved_fields: std::collections::BTreeMap<String, toml::Value>,
    hosts: Vec<RegisteredHost>,
    routes: Vec<SandboxRoute>,
}

#[derive(Serialize, Deserialize)]
struct LocalRecord {
    identity: HostIdentity,
}

#[derive(Default, Serialize, Deserialize)]
struct PersonalRecords {
    registrations: Vec<RegisteredHost>,
}

fn registry_error(error: &RegistryError) -> NamedHostError {
    match error {
        RegistryError::Busy => NamedHostError::RegistryBusy,
        _ => NamedHostError::RegistryFailure,
    }
}

impl<F: AsyncVfsFileSystem + DeploymentFileLocks> FileHostRegistry<F> {
    /// Read the existing local identity without creating a replacement.
    ///
    /// # Errors
    /// Returns an error if the registry cannot read the saved identity.
    pub async fn existing_local_identity(&self) -> Result<Option<HostIdentity>, NamedHostError> {
        self.0
            .read_file::<LocalRecord>(format!("{DIRECTORY}/{LOCAL_IDENTITY}"))
            .await
            .map(|record| record.map(|record| record.identity))
            .map_err(|error| registry_error(&error))
    }

    /// Publish the confirmed identity of an enrollment-only native installation.
    #[cfg(feature = "control")]
    pub(crate) async fn bind_migrated_identity(
        &self,
        identity: &HostIdentity,
    ) -> Result<(), NamedHostError> {
        let _guard = self.lock().await?;
        if let Some(existing) = self.existing_local_identity().await? {
            return if &existing == identity {
                Ok(())
            } else {
                Err(NamedHostError::RegistryFailure)
            };
        }
        self.0
            .write_file(
                DIRECTORY,
                LOCAL_IDENTITY,
                &LocalRecord {
                    identity: identity.clone(),
                },
            )
            .await
            .map_err(|error| registry_error(&error))
    }

    /// Read or create the stable identity of this machine's control plane.
    /// # Errors
    /// Returns an error when the registry or the entropy source fails.
    pub async fn local_identity(&self, ctx: &Ctx) -> Result<HostIdentity, NamedHostError> {
        let path = format!("{DIRECTORY}/{LOCAL_IDENTITY}");
        if let Some(record) = self
            .0
            .read_file::<LocalRecord>(path.clone())
            .await
            .map_err(|error| registry_error(&error))?
        {
            return Ok(record.identity);
        }
        let _guard = self.lock().await?;
        if let Some(record) = self
            .0
            .read_file::<LocalRecord>(path)
            .await
            .map_err(|error| registry_error(&error))?
        {
            return Ok(record.identity);
        }
        // The saved binding requires its original identity.
        let binding = format!("{DIRECTORY}/{}", crate::native::storage::ANCHOR);
        if self
            .0
            .read_file::<toml::Value>(binding)
            .await
            .map_err(|error| registry_error(&error))?
            .is_some()
        {
            return Err(NamedHostError::RegistryFailure);
        }
        let mut fingerprint = [0; 32];
        ctx.get::<foundation_context::env::Env>()
            .ok_or(NamedHostError::ServicesMissing)?
            .entropy()
            .fill(&mut fingerprint)
            .map_err(|_| NamedHostError::RegistryFailure)?;
        let record = LocalRecord {
            identity: HostIdentity::new(fingerprint),
        };
        self.0
            .write_file(DIRECTORY, LOCAL_IDENTITY, &record)
            .await
            .map_err(|error| registry_error(&error))?;
        Ok(record.identity)
    }

    async fn read(&self) -> Result<Records, NamedHostError> {
        Ok(self
            .0
            .read_file(format!("{DIRECTORY}/{RECORDS}"))
            .await
            .map_err(|error| registry_error(&error))?
            .unwrap_or_default())
    }

    async fn write(&self, records: &Records) -> Result<(), NamedHostError> {
        self.0
            .write_file(DIRECTORY, RECORDS, records)
            .await
            .map_err(|error| registry_error(&error))
    }

    async fn personal(
        &self,
        key: &crate::shared::personal_host::PersonalHostKey,
    ) -> Result<Vec<RegisteredHost>, NamedHostError> {
        let digest = key.digest();
        let path = format!("{DIRECTORY}/{digest}/registrations.toml");
        let hosts: Vec<RegisteredHost> = self
            .0
            .read_file::<PersonalRecords>(path)
            .await
            .map_err(|error| registry_error(&error))?
            .unwrap_or_default()
            .registrations;
        for host in &hosts {
            let Some((stored, _)) = host.registration.endpoint.personal_plane() else {
                return Err(NamedHostError::RegistryFailure);
            };
            if stored != key {
                return Err(NamedHostError::RegistryFailure);
            }
        }
        Ok(hosts)
    }

    async fn lock(&self) -> Result<F::Guard, NamedHostError> {
        self.0
            .lock(DIRECTORY, ".lock")
            .await
            .map_err(|error| registry_error(&error))
    }
}

#[async_trait]
impl<F: AsyncVfsFileSystem + DeploymentFileLocks> HostRegistry for FileHostRegistry<F> {
    async fn insert_host(&self, host: RegisteredHost) -> Result<(), NamedHostError> {
        let name = &host.registration.name;
        if name.is_local() {
            return Err(NamedHostError::ReservedName);
        }
        let _guard = self.lock().await?;
        let mut records = self.read().await?;
        if let Some((key, _)) = host.registration.endpoint.personal_plane() {
            if records
                .personal_v2
                .get(name)
                .is_some_and(|stored| stored != key)
                || records
                    .hosts
                    .iter()
                    .any(|old| &old.registration.name == name)
            {
                return Err(NamedHostError::HostConflict { name: name.clone() });
            }
            let digest = key.digest();
            let mut registrations = self.personal(key).await?;
            for previous in &registrations {
                if !previous
                    .registration
                    .endpoint
                    .same_personal_plane(&host.registration.endpoint)
                    || previous.identity != host.identity
                    || previous.registration.name == *name
                    || previous.registration.endpoint.personal_user()
                        == host.registration.endpoint.personal_user()
                {
                    return Err(NamedHostError::HostConflict { name: name.clone() });
                }
            }
            let directory = format!("{DIRECTORY}/{digest}");
            let _scope_guard = self
                .0
                .lock(&directory, ".lock")
                .await
                .map_err(|error| registry_error(&error))?;
            // Publish an empty index entry first. A retry can finish the record after interruption.
            if !records.personal_v2.contains_key(name) {
                records.personal_v2.insert(name.clone(), key.clone());
                self.write(&records).await?;
            }
            registrations.push(host);
            return self
                .0
                .write_file(
                    &directory,
                    "registrations.toml",
                    &PersonalRecords { registrations },
                )
                .await
                .map_err(|error| registry_error(&error));
        }
        if records.personal_v2.contains_key(name) {
            return Err(NamedHostError::HostConflict { name: name.clone() });
        }
        if records
            .hosts
            .iter()
            .any(|known| &known.registration.name == name)
        {
            return Err(NamedHostError::HostConflict { name: name.clone() });
        }
        records.hosts.push(host);
        self.write(&records).await
    }

    async fn personal_hosts(
        &self,
        key: &crate::shared::personal_host::PersonalHostKey,
    ) -> Result<Vec<RegisteredHost>, NamedHostError> {
        let records = self.read().await?;
        if !records.personal_v2.values().any(|stored| stored == key) {
            return Ok(Vec::new());
        }
        self.personal(key).await
    }

    async fn host(&self, name: &HostName) -> Result<RegisteredHost, NamedHostError> {
        self.select_host(name, None, None).await
    }

    async fn select_host(
        &self,
        name: &HostName,
        owner: Option<&str>,
        signed_in: Option<&str>,
    ) -> Result<RegisteredHost, NamedHostError> {
        let records = self.read().await?;
        let candidates = if let Some(key) = records.personal_v2.get(name) {
            self.personal(key).await?
        } else {
            records.hosts
        };
        super::operations::select_registration(candidates, name, owner, signed_in)
    }

    async fn hosts(&self) -> Result<Vec<RegisteredHost>, NamedHostError> {
        let Records {
            mut hosts,
            personal_v2,
            ..
        } = self.read().await?;
        for (alias, key) in personal_v2 {
            hosts.extend(
                self.personal(&key)
                    .await?
                    .into_iter()
                    .filter(|record| record.registration.name == alias),
            );
        }
        Ok(hosts)
    }

    async fn routes(&self, name: &SlaveName) -> Result<Vec<SandboxRoute>, NamedHostError> {
        Ok(self
            .read()
            .await?
            .routes
            .into_iter()
            .filter(|route| &route.name == name)
            .collect())
    }

    async fn insert_route(&self, route: SandboxRoute) -> Result<(), NamedHostError> {
        let _guard = self.lock().await?;
        let mut records = self.read().await?;
        if !route.host.is_local() {
            let known = self.hosts().await?;
            let mut candidates = known
                .iter()
                .filter(|host| host.registration.name == route.host)
                .peekable();
            if candidates.peek().is_none() {
                return Err(NamedHostError::UnknownHost { name: route.host });
            }
            if !candidates.any(|host| host.identity == route.identity) {
                return Err(NamedHostError::HostIdentityChanged { name: route.host });
            }
        }
        if records.routes.iter().any(|known| {
            known.host == route.host && known.identity == route.identity && known.name == route.name
        }) {
            return Err(NamedHostError::DuplicateRoute { name: route.name });
        }
        records.routes.push(route);
        self.write(&records).await
    }

    async fn replace_route(
        &self,
        previous: &SandboxRoute,
        replacement: SandboxRoute,
    ) -> Result<(), NamedHostError> {
        if previous.host != replacement.host
            || previous.name != replacement.name
            || previous.identity != replacement.identity
        {
            return Err(NamedHostError::RegistryFailure);
        }
        let _guard = self.lock().await?;
        let mut records = self.read().await?;
        let current = records
            .routes
            .iter_mut()
            .find(|route| {
                route.host == previous.host
                    && route.identity == previous.identity
                    && route.name == previous.name
            })
            .ok_or(NamedHostError::RegistryFailure)?;
        if current == &replacement {
            return Ok(());
        }
        if current != previous {
            return Err(NamedHostError::RegistryFailure);
        }
        *current = replacement;
        self.write(&records).await
    }

    async fn remove_route(&self, route: &SandboxRoute) -> Result<(), NamedHostError> {
        let _guard = self.lock().await?;
        let mut records = self.read().await?;
        let Some(index) = records.routes.iter().position(|known| known == route) else {
            return Ok(());
        };
        records.routes.remove(index);
        self.write(&records).await
    }
}
