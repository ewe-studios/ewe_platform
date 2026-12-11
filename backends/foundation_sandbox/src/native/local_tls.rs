//! Same-account credentials and discovery for the managed listener.

use std::path::PathBuf;

use foundation_auth::pki::{CaKey, KeyAlgorithm};
use foundation_context::Ctx;
use foundation_nativeapis::native::vfs::{native_fs::NativeFile, NativeFs};
use foundation_nativeapis::shared::vfs::AsyncVfsFileSystem as _;
use serde::{Deserialize, Serialize};

use crate::host_client::{HostIdentity, NamedHostError};
use crate::project_deploy::{RegistryError, RegistryFiles};
use crate::shared::Secret;

pub(crate) const DIRECTORY: &str = "/ssl/default";
const KEY_FILE: &str = "client.toml";
const ENDPOINT_FILE: &str = ".server";
const LISTENER_LOCK: &str = ".server.lock";

/// The private configuration directory for local network credentials.
pub struct LocalTlsRoot(PathBuf);

impl LocalTlsRoot {
    /// Select the explicit override or the user's configuration directory.
    #[must_use]
    pub fn discover(env: impl Fn(&str) -> Option<String>) -> Self {
        Self(super::host::SandboxPaths::root_from_env(env))
    }

    pub(crate) fn root(&self) -> &std::path::Path {
        &self.0
    }

    pub(crate) async fn filesystem(
        &self,
        ctx: &Ctx,
        create: bool,
    ) -> Result<Option<NativeFs>, NamedHostError> {
        let host = ctx
            .get::<NativeFs>()
            .ok_or(NamedHostError::ServicesMissing)?;
        let path = self.0.to_str().ok_or(NamedHostError::CredentialFailure)?;
        let Some(root) = host
            .open_owned_directory_async(path.to_owned(), create, 0o022)
            .await
            .map_err(|_| NamedHostError::CredentialFailure)?
        else {
            return Ok(None);
        };
        if let Some(ssl) = root
            .open_owned_directory_async("/ssl".to_owned(), create, 0o022)
            .await
            .map_err(|_| NamedHostError::CredentialFailure)?
        {
            ssl.open_owned_directory_async("/default".to_owned(), create, 0o077)
                .await
                .map_err(|_| NamedHostError::CredentialFailure)?;
        }
        Ok(Some(root))
    }
}

/// Credentials presented by the same user. The server never receives the private key.
#[derive(Deserialize, Serialize)]
pub(crate) struct LocalCredential {
    pub(crate) key: Secret,
    pub(crate) certificate: Option<LocalCertificate>,
}

#[derive(Clone, Deserialize, Serialize)]
pub(crate) struct LocalCertificate {
    pub(crate) client_pem: String,
    pub(crate) ca_pem: String,
    pub(crate) expires_at: u64,
}

#[derive(Deserialize, Serialize)]
pub(crate) struct LocalEndpoint {
    pub(crate) endpoint: String,
    pub(crate) identity: HostIdentity,
    instance: String,
}

fn registry_error(error: &RegistryError) -> NamedHostError {
    match error {
        RegistryError::Busy => NamedHostError::RegistryBusy,
        _ => NamedHostError::CredentialFailure,
    }
}

async fn credential(
    ctx: &Ctx,
    files: &RegistryFiles<NativeFs>,
) -> Result<LocalCredential, NamedHostError> {
    let _lock = files
        .lock(DIRECTORY, "client.lock")
        .await
        .map_err(|error| registry_error(&error))?;
    if let Some(record) = files
        .read_private_file(format!("{DIRECTORY}/{KEY_FILE}"))
        .await
        .map_err(|error| registry_error(&error))?
    {
        return Ok(record);
    }
    ctx.require_env()
        .map_err(|_| NamedHostError::ServicesMissing)?;
    let key = CaKey::generate(KeyAlgorithm::Ed25519, ctx)
        .map_err(|_| NamedHostError::CredentialFailure)?;
    let record = LocalCredential {
        key: Secret::new(key.to_pem().as_str()),
        certificate: None,
    };
    files
        .write_private_file(DIRECTORY, KEY_FILE, &record)
        .await
        .map_err(|error| registry_error(&error))?;
    Ok(record)
}

pub(crate) async fn provision(ctx: &Ctx) -> Result<(), NamedHostError> {
    if let Some(root) = ctx.get::<LocalTlsRoot>() {
        let files = root
            .filesystem(ctx, true)
            .await?
            .ok_or(NamedHostError::CredentialFailure)?;
        credential(ctx, &RegistryFiles::new(ctx, files)).await?;
    }
    Ok(())
}

pub(crate) struct LocalPublication {
    filesystem: NativeFs,
    files: RegistryFiles<NativeFs>,
    instance: String,
    _lease: NativeFile,
}

impl LocalPublication {
    pub(crate) async fn prepare(ctx: &Ctx) -> Result<Option<Self>, NamedHostError> {
        let Some(root) = ctx.get::<LocalTlsRoot>() else {
            return Ok(None);
        };
        let filesystem = root
            .filesystem(ctx, true)
            .await?
            .ok_or(NamedHostError::CredentialFailure)?;
        let files = RegistryFiles::new(ctx, filesystem.clone());
        let lease = files
            .lock("/", LISTENER_LOCK)
            .await
            .map_err(|error| registry_error(&error))?;
        let instance = ctx
            .require_env()
            .map_err(|_| NamedHostError::ServicesMissing)?
            .ids()
            .next_id()
            .to_string();
        Ok(Some(Self {
            filesystem,
            files,
            instance,
            _lease: lease,
        }))
    }

    pub(crate) async fn publish(
        &self,
        ctx: &Ctx,
        server: &super::enrollment::EnrollmentServer,
    ) -> Result<(), NamedHostError> {
        let mut local = credential(ctx, &self.files).await?;
        if !server.local_certificate_is_current(local.certificate.as_ref()) {
            let key = CaKey::from_pem(local.key.expose())
                .map_err(|_| NamedHostError::CredentialFailure)?;
            let csr = key
                .csr_pem("local-operator")
                .map_err(|_| NamedHostError::CredentialFailure)?;
            local.certificate = Some(
                server
                    .issue_local_certificate(&csr)
                    .await
                    .map_err(|_| NamedHostError::CredentialFailure)?,
            );
            self.files
                .write_private_file(DIRECTORY, KEY_FILE, &local)
                .await
                .map_err(|error| registry_error(&error))?;
        }
        let endpoint = LocalEndpoint {
            endpoint: server.endpoint().to_owned(),
            identity: server.identity().clone(),
            instance: self.instance.clone(),
        };
        self.files
            .write_private_file("/", ENDPOINT_FILE, &endpoint)
            .await
            .map_err(|error| registry_error(&error))
    }

    pub(crate) async fn clear(&self) -> Result<(), NamedHostError> {
        let path = format!("/{ENDPOINT_FILE}");
        let record: Option<LocalEndpoint> = self
            .files
            .read_private_file(path.clone())
            .await
            .map_err(|error| registry_error(&error))?;
        if record.is_some_and(|record| record.instance == self.instance) {
            self.filesystem
                .remove_async(path)
                .await
                .map_err(|_| NamedHostError::RegistryFailure)?;
        }
        Ok(())
    }
}

pub(crate) async fn discover(
    ctx: &Ctx,
) -> Result<Option<(LocalEndpoint, LocalCredential)>, NamedHostError> {
    let Some(root) = ctx.get::<LocalTlsRoot>() else {
        return Ok(None);
    };
    let Some(filesystem) = root.filesystem(ctx, false).await? else {
        return Ok(None);
    };
    let files = RegistryFiles::new(ctx, filesystem);
    let endpoint: Option<LocalEndpoint> = files
        .read_private_file(format!("/{ENDPOINT_FILE}"))
        .await
        .map_err(|_| NamedHostError::TransportFailure {
            reason: format!(
                "the local .server record is invalid at {}",
                root.root().join(ENDPOINT_FILE).display()
            ),
        })?;
    let Some(endpoint) = endpoint else {
        return Ok(None);
    };
    match files.lock("/", LISTENER_LOCK).await {
        Ok(_) => {
            return Err(NamedHostError::TransportFailure {
                reason: format!(
                "the local listener at {} has stopped. Run ewe_sandbox serve to start it. See {}",
                endpoint.endpoint,
                super::diagnostics::ServerLog::path(root.root()).display()
            ),
            })
        }
        Err(RegistryError::Busy) => {}
        Err(error) => return Err(registry_error(&error)),
    }
    let credentials = files
        .read_private_file(format!("{DIRECTORY}/{KEY_FILE}"))
        .await
        .map_err(|error| registry_error(&error))?
        .ok_or(NamedHostError::CredentialFailure)?;
    Ok(Some((endpoint, credentials)))
}
