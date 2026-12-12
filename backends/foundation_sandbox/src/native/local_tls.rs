//! Same-account credentials and discovery for the managed listener.

use std::path::PathBuf;

#[cfg(any(feature = "deploy-cloudflare-cli", feature = "installer-runtime"))]
use foundation_auth::pki::{CaKey, KeyAlgorithm};
use foundation_context::Ctx;
#[cfg(feature = "deploy-cloudflare-cli")]
use foundation_nativeapis::native::vfs::native_fs::NativeFileLock;
use foundation_nativeapis::native::vfs::NativeFs;
#[cfg(any(feature = "deploy-cloudflare-cli", feature = "installer-runtime"))]
use foundation_nativeapis::shared::vfs::AsyncVfsFileSystem as _;
#[cfg(any(feature = "deploy-cloudflare-cli", feature = "installer-runtime"))]
use serde::{Deserialize, Serialize};

#[cfg(feature = "deploy-cloudflare-cli")]
use crate::host_client::HostIdentity;
use crate::host_client::NamedHostError;
#[cfg(any(feature = "deploy-cloudflare-cli", feature = "installer-runtime"))]
use crate::project_deploy::{RegistryError, RegistryFiles};
#[cfg(any(feature = "deploy-cloudflare-cli", feature = "installer-runtime"))]
use crate::shared::Secret;

pub(crate) const DIRECTORY: &str = "/ssl/default";
// The operator CLI and the installer read this file. A standalone `native-lan`
// library build compiles neither.
#[cfg(any(feature = "deploy-cloudflare-cli", feature = "installer-runtime"))]
const KEY_FILE: &str = "client.toml";
// The operator CLI publishes and discovers the listener record.
#[cfg(feature = "deploy-cloudflare-cli")]
const ENDPOINT_FILE: &str = ".server.json";
#[cfg(feature = "deploy-cloudflare-cli")]
const LEGACY_ENDPOINT_FILE: &str = ".server";
#[cfg(feature = "deploy-cloudflare-cli")]
const DISCOVERY_VERSION: u8 = 1;
#[cfg(feature = "deploy-cloudflare-cli")]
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
#[cfg(any(feature = "deploy-cloudflare-cli", feature = "installer-runtime"))]
#[derive(Deserialize, Serialize)]
pub(crate) struct LocalCredential {
    pub(crate) key: Secret,
    pub(crate) certificate: Option<LocalCertificate>,
}

#[cfg(any(feature = "deploy-cloudflare-cli", feature = "installer-runtime"))]
#[derive(Clone, Deserialize, Serialize)]
pub(crate) struct LocalCertificate {
    pub(crate) client_pem: String,
    pub(crate) ca_pem: String,
    pub(crate) expires_at: u64,
}

// The operator CLI discovers and publishes these records. A standalone
// `native-lan` library build compiles no role, so it does not compile them.
#[cfg(feature = "deploy-cloudflare-cli")]
#[derive(Deserialize)]
struct LegacyEndpoint {
    endpoint: String,
    identity: HostIdentity,
}

#[cfg(feature = "deploy-cloudflare-cli")]
#[derive(Clone, Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub(crate) enum LocalEndpoint {
    Unix {
        path: PathBuf,
        identity: HostIdentity,
    },
    NamedPipe {
        name: String,
        identity: HostIdentity,
        credential: NamedPipeCredential,
    },
    Tcp {
        address: Option<std::net::SocketAddr>,
        bind: std::net::SocketAddr,
        credential: String,
    },
    WireGuardTls {
        address: String,
        overlay_bind: std::net::SocketAddr,
        udp_bind: std::net::SocketAddr,
        credential: String,
    },
    Https {
        address: String,
        bind: Option<std::net::SocketAddr>,
        identity: HostIdentity,
        credential: HttpsCredential,
    },
}

#[cfg(feature = "deploy-cloudflare-cli")]
#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum NamedPipeCredential {
    SameWindowsAccount,
}

#[cfg(feature = "deploy-cloudflare-cli")]
#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum HttpsCredential {
    LocalCertificate,
    AuthorizedSavedProfile,
}

#[cfg(feature = "deploy-cloudflare-cli")]
#[derive(Clone, Copy, Debug)]
#[cfg_attr(feature = "cli", derive(clap::ValueEnum))]
pub(crate) enum LocalTransport {
    Socket,
    Https,
}

#[cfg(feature = "deploy-cloudflare-cli")]
#[derive(Deserialize, Serialize)]
struct LocalRecord {
    version: u8,
    instance: String,
    endpoints: Vec<LocalEndpoint>,
}

#[cfg(any(feature = "deploy-cloudflare-cli", feature = "installer-runtime"))]
fn registry_error(error: &RegistryError) -> NamedHostError {
    match error {
        RegistryError::Busy => NamedHostError::RegistryBusy,
        _ => NamedHostError::CredentialFailure,
    }
}

#[cfg(any(feature = "deploy-cloudflare-cli", feature = "installer-runtime"))]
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

#[cfg(all(
    feature = "installer-runtime",
    any(target_os = "linux", target_os = "macos")
))]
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

#[cfg(feature = "deploy-cloudflare-cli")]
pub(crate) struct LocalPublication {
    filesystem: NativeFs,
    files: RegistryFiles<NativeFs>,
    instance: String,
    _lease: NativeFileLock,
}

#[cfg(feature = "deploy-cloudflare-cli")]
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

    pub(crate) async fn managed_endpoint(
        &self,
        ctx: &Ctx,
        server: &super::enrollment::EnrollmentServer,
        bind: Option<std::net::SocketAddr>,
    ) -> Result<LocalEndpoint, NamedHostError> {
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
        Ok(LocalEndpoint::Https {
            address: server.endpoint().to_owned(),
            bind,
            identity: server.identity().clone(),
            credential: HttpsCredential::LocalCertificate,
        })
    }

    pub(crate) async fn publish(
        &self,
        endpoints: Vec<LocalEndpoint>,
    ) -> Result<(), NamedHostError> {
        let record = LocalRecord {
            version: DISCOVERY_VERSION,
            instance: self.instance.clone(),
            endpoints,
        };
        self.files
            .write_private_json("/", ENDPOINT_FILE, &record)
            .await
            .map_err(|error| registry_error(&error))
    }

    pub(crate) async fn clear(&self) -> Result<(), NamedHostError> {
        let path = format!("/{ENDPOINT_FILE}");
        let record: Option<LocalRecord> = self
            .files
            .read_private_json(path.clone())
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

#[cfg(feature = "deploy-cloudflare-cli")]
pub(crate) async fn discover(ctx: &Ctx) -> Result<Option<LocalEndpoint>, NamedHostError> {
    let selected = ctx.get::<LocalTransport>();
    let Some(root) = ctx.get::<LocalTlsRoot>() else {
        return Ok(None);
    };
    let Some(filesystem) = root.filesystem(ctx, false).await? else {
        return Ok(None);
    };
    let files = RegistryFiles::new(ctx, filesystem);
    let invalid = |name| NamedHostError::TransportFailure {
        reason: format!(
            "the local listener record is invalid at {}",
            root.root().join(name).display()
        ),
    };
    let record: Option<LocalRecord> = files
        .read_private_json(format!("/{ENDPOINT_FILE}"))
        .await
        .map_err(|_| invalid(ENDPOINT_FILE))?;
    let endpoints = if let Some(record) = record {
        if record.version != DISCOVERY_VERSION
            || record.endpoints.is_empty()
            || record.endpoints.len() > 2
        {
            return Err(invalid(ENDPOINT_FILE));
        }
        record.endpoints
    } else {
        let legacy: Option<LegacyEndpoint> = files
            .read_private_file(format!("/{LEGACY_ENDPOINT_FILE}"))
            .await
            .map_err(|_| invalid(LEGACY_ENDPOINT_FILE))?;
        let Some(legacy) = legacy else {
            return Ok(None);
        };
        vec![LocalEndpoint::Https {
            address: legacy.endpoint,
            bind: None,
            identity: legacy.identity,
            credential: HttpsCredential::LocalCertificate,
        }]
    };
    match files.lock("/", LISTENER_LOCK).await {
        Ok(_) => {
            return Err(NamedHostError::TransportFailure {
                reason: format!(
                    "the local listener has stopped. Run ewe_sandbox serve. See {}",
                    super::diagnostics::ServerLog::path(root.root()).display()
                ),
            })
        }
        Err(RegistryError::Busy) => {}
        Err(error) => return Err(registry_error(&error)),
    }
    let mut socket = None;
    let mut https = None;
    for endpoint in endpoints {
        let slot = match &endpoint {
            #[cfg(unix)]
            LocalEndpoint::Unix { .. } => &mut socket,
            #[cfg(windows)]
            LocalEndpoint::NamedPipe { .. } => &mut socket,
            #[cfg(not(unix))]
            LocalEndpoint::Unix { .. } => return Err(invalid(ENDPOINT_FILE)),
            #[cfg(not(windows))]
            LocalEndpoint::NamedPipe { .. } => return Err(invalid(ENDPOINT_FILE)),
            LocalEndpoint::Https { .. } => &mut https,
            LocalEndpoint::Tcp { .. } | LocalEndpoint::WireGuardTls { .. } => continue,
        };
        if slot.replace(endpoint).is_some() {
            return Err(invalid(ENDPOINT_FILE));
        }
    }
    let choice = match selected.as_deref() {
        Some(LocalTransport::Socket) => socket,
        Some(LocalTransport::Https) => https,
        None => socket.or(https),
    };
    choice
        .map(Some)
        .ok_or_else(|| NamedHostError::TransportFailure {
            reason: "no compatible local management transport is published. Use an explicit authorized connection or saved host".to_owned(),
        })
}

#[cfg(feature = "deploy-cloudflare-cli")]
pub(crate) async fn read_credentials(ctx: &Ctx) -> Result<LocalCredential, NamedHostError> {
    let root = ctx
        .get::<LocalTlsRoot>()
        .ok_or(NamedHostError::ServicesMissing)?;
    let filesystem = root
        .filesystem(ctx, false)
        .await?
        .ok_or(NamedHostError::CredentialFailure)?;
    RegistryFiles::new(ctx, filesystem)
        .read_private_file(format!("{DIRECTORY}/{KEY_FILE}"))
        .await
        .map_err(|error| registry_error(&error))?
        .ok_or(NamedHostError::CredentialFailure)
}
