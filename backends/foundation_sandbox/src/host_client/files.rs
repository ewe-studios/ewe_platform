//! Store host records in a file that a client can reopen after restart.

use async_trait::async_trait;
use foundation_context::Ctx;
use foundation_nativeapis::shared::vfs::AsyncVfsFileSystem;
use serde::{Deserialize, Serialize};

use crate::project_deploy::{DeploymentFileLocks, RegistryError, RegistryFiles};
use crate::shared::ids::SlaveName;

use super::{
    HostEndpoint, HostIdentity, HostName, HostRegistry, NamedHostError, RegisteredHost,
    SandboxRoute,
};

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
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    personal: Vec<String>,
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

    async fn personal(&self, digest: &str) -> Result<Vec<RegisteredHost>, NamedHostError> {
        if digest.len() != 64
            || !digest
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return Err(NamedHostError::RegistryFailure);
        }
        let path = format!("{DIRECTORY}/{digest}/registrations.toml");
        let hosts: Vec<RegisteredHost> = self
            .0
            .read_file::<PersonalRecords>(path)
            .await
            .map_err(|error| registry_error(&error))?
            .unwrap_or_default()
            .registrations;
        let mut owner = None;
        for host in &hosts {
            let HostEndpoint::CloudflarePersonal { session, .. } = &host.registration.endpoint
            else {
                return Err(NamedHostError::RegistryFailure);
            };
            if session.host.digest() != digest
                || session.host.name() != host.registration.name.to_string()
                || owner.as_ref().is_some_and(|known| known != &session.host)
            {
                return Err(NamedHostError::RegistryFailure);
            }
            owner = Some(session.host.clone());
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
        if let HostEndpoint::CloudflarePersonal { session, url } = &host.registration.endpoint {
            if session.host.name() != name.to_string()
                || records
                    .hosts
                    .iter()
                    .any(|old| &old.registration.name == name)
            {
                return Err(NamedHostError::HostConflict { name: name.clone() });
            }
            let digest = session.host.digest();
            let mut registrations = self.personal(&digest).await?;
            for previous in &registrations {
                let HostEndpoint::CloudflarePersonal {
                    session: old,
                    url: previous_url,
                } = &previous.registration.endpoint
                else {
                    return Err(NamedHostError::RegistryFailure);
                };
                if old.host != session.host
                    || old.application != session.application
                    || old.audience != session.audience
                    || previous.identity != host.identity
                    || previous_url != url
                    || old.signed_in_email == session.signed_in_email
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
            if !records.personal.contains(&digest) {
                records.personal.push(digest);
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
        for digest in &records.personal {
            if self
                .personal(digest)
                .await?
                .iter()
                .any(|old| &old.registration.name == name)
            {
                return Err(NamedHostError::HostConflict { name: name.clone() });
            }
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

    async fn migrate_personal_host(
        &self,
        previous: &RegisteredHost,
        replacement: RegisteredHost,
    ) -> Result<(), NamedHostError> {
        let name = &previous.registration.name;
        if replacement.identity != previous.identity || replacement.registration.name != *name {
            return Err(NamedHostError::HostIdentityChanged { name: name.clone() });
        }
        let (HostEndpoint::Cloudflare { url: old_url }
            | HostEndpoint::CloudflareAccess { url: old_url }) = &previous.registration.endpoint
        else {
            return Err(NamedHostError::HostConflict { name: name.clone() });
        };
        let HostEndpoint::CloudflarePersonal { session, url } = &replacement.registration.endpoint
        else {
            return Err(NamedHostError::RegistryFailure);
        };
        if old_url != url || session.host.name() != name.to_string() {
            return Err(NamedHostError::HostConflict { name: name.clone() });
        }
        let _guard = self.lock().await?;
        let mut records = self.read().await?;
        let Some(index) = records.hosts.iter().position(|entry| entry == previous) else {
            return Err(NamedHostError::HostConflict { name: name.clone() });
        };
        let digest = session.host.digest();
        if records.personal.contains(&digest) {
            return Err(NamedHostError::HostConflict { name: name.clone() });
        }
        let directory = format!("{DIRECTORY}/{digest}");
        let _scope_guard = self
            .0
            .lock(&directory, ".lock")
            .await
            .map_err(|e| registry_error(&e))?;
        let orphan = self.personal(&digest).await?;
        if !orphan.is_empty()
            && !matches!(orphan.as_slice(), [old] if old.identity == replacement.identity && old.registration.endpoint == replacement.registration.endpoint)
        {
            return Err(NamedHostError::HostConflict { name: name.clone() });
        }
        self.0
            .write_file(
                &directory,
                "registrations.toml",
                &PersonalRecords {
                    registrations: vec![replacement],
                },
            )
            .await
            .map_err(|e| registry_error(&e))?;
        records.hosts.remove(index);
        records.personal.push(digest);
        self.write(&records).await
    }

    async fn host(&self, name: &HostName) -> Result<RegisteredHost, NamedHostError> {
        self.select_host(name, None, None).await
    }

    async fn hosts(&self) -> Result<Vec<RegisteredHost>, NamedHostError> {
        let Records {
            mut hosts,
            personal,
            ..
        } = self.read().await?;
        for digest in personal {
            hosts.extend(self.personal(&digest).await?);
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
