//! Native reporter setup for a process that runs under a service manager.

mod https;

use std::io::ErrorKind;
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use async_trait::async_trait;
use derive_more::{Display, Error};
use foundation_auth::Secret;
use foundation_cloudflare_zones::shared::ApiClient;
use foundation_context::Ctx;
use foundation_core::env::Env;
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_nativeapis::shared::vfs::{AsyncVfsFile, AsyncVfsFileSystem, OpenMode};
use foundation_netio::HttpClientBuilder;
use serde::{Deserialize, Serialize};

use crate::project_deploy::{RegistryError, RegistryFiles};

use super::{
    run, AddressFamily, CloudflareDnsDestination, CredentialSource, Destination, Discovery,
    EffectError, GatewayHttpsDiscovery, Manifest, ManifestError, ReporterEnv, ReporterError,
    ReporterState, ReportingDestination,
};

pub use https::HttpsAddressDestination;

/// Why the native reporter cannot start or continue.
#[derive(Debug, Display, Error)]
#[non_exhaustive]
pub enum ServiceError {
    /// The host effect environment is missing.
    #[display("the reporter effects are not available")]
    Environment,
    /// The manifest cannot be read as a bounded text file.
    #[display("the reporter manifest cannot be read")]
    ManifestFile,
    /// The manifest cannot be parsed or validated.
    #[display("{_0}")]
    Manifest(ManifestError),
    /// The selected discovery source needs a different native adapter.
    #[display("the standalone reporter requires the gateway-https discovery source")]
    Source,
    /// The state path cannot be opened or is also the manifest path.
    #[display("the reporter state file path is not available")]
    StateFile,
    /// Another process holds the state lock.
    #[display("another reporter uses this state file")]
    StateInUse,
    /// The reporter run loop returned an error.
    #[display("{_0}")]
    Runtime(ReporterError),
}

/// The native file roots for the service manifest and saved address.
pub struct ServiceFiles {
    manifest: ScopedFile,
    state: ScopedFile,
}

impl ServiceFiles {
    /// Open the file roots and check that the manifest and state paths differ.
    /// Call from the host before it starts the asynchronous reporter.
    ///
    /// # Errors
    /// Return a [`ServiceError`] if either path is invalid or both identify the same file.
    pub fn open(manifest_path: &Path, state_path: &Path) -> Result<Self, ServiceError> {
        let manifest = ScopedFile::new(manifest_path).ok_or(ServiceError::ManifestFile)?;
        let state = ScopedFile::new(state_path).ok_or(ServiceError::StateFile)?;
        if !manifest
            .native_path()
            .metadata()
            .is_ok_and(|meta| meta.is_file())
        {
            return Err(ServiceError::ManifestFile);
        }
        if manifest.same_as(&state) {
            return Err(ServiceError::StateFile);
        }
        match state.native_path().metadata() {
            Ok(metadata) if metadata.is_file() => {}
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            _ => return Err(ServiceError::StateFile),
        }
        Ok(Self { manifest, state })
    }
}

/// Read the manifest and run one reporter under a host supervisor.
///
/// Keep the last verified address in the state file. Hold an exclusive lock until
/// the service stops. The host context supplies the clock and timer. The process
/// reads selected credential names from its environment.
///
/// # Errors
/// Return a [`ServiceError`] if setup or the reporter run loop fails.
pub async fn run_service(ctx: &Ctx, files: ServiceFiles) -> Result<(), ServiceError> {
    let environment = ctx.get::<Env>().ok_or(ServiceError::Environment)?;
    let ServiceFiles {
        manifest: manifest_file,
        state: state_file,
    } = files;
    let state_storage = RegistryFiles::new(&ctx.fork(), state_file.root.clone());
    let manifest = manifest_file
        .read_manifest(state_storage.max_record_bytes)
        .await?;
    if !matches!(manifest.discovery(), Discovery::GatewayHttps { .. }) {
        return Err(ServiceError::Source);
    }
    let _state_lock = state_storage
        .lock("/", &format!(".{}.lock", state_file.name))
        .await
        .map_err(|error| match error {
            RegistryError::Busy => ServiceError::StateInUse,
            _ => ServiceError::StateFile,
        })?;
    let http = HttpClientBuilder::new()
        .max_redirects(0)
        .refuse_https_downgrade(true)
        .build();
    let reporting: Arc<dyn ReportingDestination> = match manifest.destination() {
        Destination::CloudflareDns { .. } => {
            Arc::new(CloudflareDnsDestination::new(ApiClient::new(http.clone())))
        }
        Destination::Https { .. } => Arc::new(HttpsAddressDestination::new(http.clone())),
    };
    ctx.store(ReporterEnv::new(
        Arc::new(GatewayHttpsDiscovery::new(http)),
        Arc::new(EnvironmentSecrets),
        reporting,
        Arc::new(FileState {
            storage: state_storage,
            name: state_file.name,
        }),
        environment.timer(),
    ));
    run(ctx, &manifest).await.map_err(ServiceError::Runtime)
}

struct ScopedFile {
    root: NativeFs,
    name: String,
}

impl ScopedFile {
    fn new(path: &Path) -> Option<Self> {
        let name = path.file_name()?.to_str()?.to_owned();
        let directory = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        Some(Self {
            root: NativeFs::new(directory).ok()?,
            name,
        })
    }

    fn native_path(&self) -> PathBuf {
        self.root.root().join(&self.name)
    }

    fn same_as(&self, other: &Self) -> bool {
        let manifest = self.native_path();
        let state = other.native_path();
        manifest == state
            || state
                .canonicalize()
                .ok()
                .zip(manifest.canonicalize().ok())
                .is_some_and(|(state, manifest)| state == manifest)
    }

    async fn read_manifest(&self, maximum: u64) -> Result<Manifest, ServiceError> {
        let file = self
            .root
            .open_async(format!("/{}", self.name), OpenMode::Read)
            .await
            .map_err(|_| ServiceError::ManifestFile)?;
        let size = file
            .size_async()
            .await
            .map_err(|_| ServiceError::ManifestFile)?;
        if size > maximum {
            return Err(ServiceError::ManifestFile);
        }
        let size = usize::try_from(size).map_err(|_| ServiceError::ManifestFile)?;
        let bytes = file
            .read_at_async(size, 0)
            .await
            .map_err(|_| ServiceError::ManifestFile)?;
        if bytes.len() != size {
            return Err(ServiceError::ManifestFile);
        }
        let text = std::str::from_utf8(&bytes).map_err(|_| ServiceError::ManifestFile)?;
        Manifest::from_toml(text).map_err(ServiceError::Manifest)
    }
}

struct EnvironmentSecrets;

#[async_trait]
impl CredentialSource for EnvironmentSecrets {
    async fn read(&self, reference: &str) -> Result<Secret, EffectError> {
        std::env::var(reference)
            .map(Secret::new)
            .map_err(|error| match error {
                std::env::VarError::NotPresent => EffectError::Missing,
                std::env::VarError::NotUnicode(_) => EffectError::Invalid,
            })
    }
}

struct FileState {
    storage: RegistryFiles<NativeFs>,
    name: String,
}

#[derive(Deserialize, Serialize)]
struct Checkpoint {
    destination: String,
    address: IpAddr,
}

#[async_trait]
impl ReporterState for FileState {
    async fn read(
        &self,
        destination: &Destination,
        family: AddressFamily,
    ) -> Result<Option<IpAddr>, EffectError> {
        let saved: Option<Checkpoint> = self
            .storage
            .read_file(format!("/{}", self.name))
            .await
            .map_err(|_| EffectError::Unavailable)?;
        let key = state_identity(destination);
        Ok(saved
            .filter(|record| record.destination == key && family.matches(record.address))
            .map(|record| record.address))
    }

    async fn write(
        &self,
        destination: &Destination,
        _family: AddressFamily,
        address: IpAddr,
    ) -> Result<(), EffectError> {
        let checkpoint = Checkpoint {
            destination: state_identity(destination),
            address,
        };
        self.storage
            .write_file("", &self.name, &checkpoint)
            .await
            .map_err(|_| EffectError::Unavailable)
    }
}

fn state_identity(destination: &Destination) -> String {
    match destination {
        Destination::CloudflareDns {
            record,
            zone_id_env,
            ..
        } => format!("{zone_id_env}/{record}"),
        Destination::Https { url, .. } => url.clone(),
    }
}
