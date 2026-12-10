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
    hosts: Vec<RegisteredHost>,
    routes: Vec<SandboxRoute>,
}

#[derive(Serialize, Deserialize)]
struct LocalRecord {
    identity: HostIdentity,
}

fn registry_error(error: &RegistryError) -> NamedHostError {
    match error {
        RegistryError::Busy => NamedHostError::RegistryBusy,
        _ => NamedHostError::RegistryFailure,
    }
}

impl<F: AsyncVfsFileSystem + DeploymentFileLocks> FileHostRegistry<F> {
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

    async fn host(&self, name: &HostName) -> Result<RegisteredHost, NamedHostError> {
        self.read()
            .await?
            .hosts
            .into_iter()
            .find(|host| &host.registration.name == name)
            .ok_or_else(|| NamedHostError::UnknownHost { name: name.clone() })
    }

    async fn hosts(&self) -> Result<Vec<RegisteredHost>, NamedHostError> {
        Ok(self.read().await?.hosts)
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
            let host = records
                .hosts
                .iter()
                .find(|host| host.registration.name == route.host)
                .ok_or_else(|| NamedHostError::UnknownHost {
                    name: route.host.clone(),
                })?;
            if host.identity != route.identity {
                return Err(NamedHostError::HostIdentityChanged { name: route.host });
            }
        }
        if records
            .routes
            .iter()
            .any(|known| known.host == route.host && known.name == route.name)
        {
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
            .find(|route| route.host == previous.host && route.name == previous.name)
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
