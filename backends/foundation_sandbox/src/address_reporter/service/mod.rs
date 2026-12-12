//! Native reporter setup for a process that runs under a service manager.

mod https;
#[cfg(target_os = "linux")]
mod router_wan;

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
use foundation_nativeapis::shared::vfs::{
    AsyncVfsFile, AsyncVfsFileSystem, OpenMode, VfsError, VfsFileType,
};
use foundation_netio::HttpClientBuilder;
use serde::{Deserialize, Serialize};

use crate::project_deploy::{RegistryError, RegistryFiles};

use super::{
    run, AddressDiscovery, AddressFamily, CloudflareDnsDestination, CredentialSource, Destination,
    Discovery, EffectError, GatewayHttpsDiscovery, Manifest, ManifestError, ReporterEnv,
    ReporterError, ReporterState, ReportingDestination,
};

pub use https::HttpsAddressDestination;
#[cfg(target_os = "linux")]
pub use router_wan::linux_router_wan_discovery;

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
    #[display("the standalone reporter supports gateway-https or Linux router-wan with ipv4")]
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
    ///
    /// # Errors
    /// Return a [`ServiceError`] if either path is invalid or both identify the same file.
    pub async fn open(
        files: &NativeFs,
        manifest_path: &Path,
        state_path: &Path,
    ) -> Result<Self, ServiceError> {
        let manifest = ScopedFile::open(files, manifest_path)
            .await
            .ok_or(ServiceError::ManifestFile)?;
        let state = ScopedFile::open(files, state_path)
            .await
            .ok_or(ServiceError::StateFile)?;
        let manifest_entry = manifest.native_path();
        let state_entry = state.native_path();
        if !files
            .stat_path_async(manifest_entry.clone())
            .await
            .is_ok_and(|metadata| metadata.file_type == VfsFileType::Regular)
        {
            return Err(ServiceError::ManifestFile);
        }
        if manifest_entry == state_entry
            || files
                .canonicalize_path_async(state_entry.clone())
                .await
                .ok()
                .zip(files.canonicalize_path_async(manifest_entry).await.ok())
                .is_some_and(|(state, manifest)| state == manifest)
        {
            return Err(ServiceError::StateFile);
        }
        match files.stat_path_async(state_entry).await {
            Ok(metadata) if metadata.file_type == VfsFileType::Regular => {}
            Err(error)
                if matches!(error.current_context(), VfsError::Io { source }
                if source.kind() == ErrorKind::NotFound) => {}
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

    let http = HttpClientBuilder::new()
        .max_redirects(0)
        .refuse_https_downgrade(true)
        .build();
    let discovery: Arc<dyn AddressDiscovery> = match manifest.discovery() {
        Discovery::GatewayHttps { .. } => Arc::new(GatewayHttpsDiscovery::new(http.clone())),
        #[cfg(target_os = "linux")]
        Discovery::RouterWan { .. } => {
            let files = ctx.get::<NativeFs>().ok_or(ServiceError::Environment)?;
            Arc::new(linux_router_wan_discovery(
                ctx,
                (*files).clone(),
                environment.timer().ok_or(ServiceError::Environment)?,
                manifest.router_timeout(),
                state_storage.max_record_bytes,
            ))
        }
        _ => return Err(ServiceError::Source),
    };
    let _state_lock = state_storage
        .lock("/", &format!(".{}.lock", state_file.name))
        .await
        .map_err(|error| match error {
            RegistryError::Busy => ServiceError::StateInUse,
            _ => ServiceError::StateFile,
        })?;
    let reporting: Arc<dyn ReportingDestination> = match manifest.destination() {
        Destination::CloudflareDns { .. } => {
            Arc::new(CloudflareDnsDestination::new(ApiClient::new(http)))
        }
        Destination::Https { .. } => Arc::new(HttpsAddressDestination::new(http)),
    };
    ctx.store(ReporterEnv::new(
        discovery,
        Arc::new(EnvironmentSecrets),
        reporting,
        Arc::new(FileState {
            storage: state_storage,
            name: state_file.name,
        }),
        environment.timer().ok_or(ServiceError::Environment)?,
    ));
    run(ctx, &manifest).await.map_err(ServiceError::Runtime)
}

struct ScopedFile {
    root: NativeFs,
    name: String,
}

impl ScopedFile {
    async fn open(files: &NativeFs, path: &Path) -> Option<Self> {
        let name = path.file_name()?.to_str()?.to_owned();
        let directory = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        Some(Self {
            root: files
                .scope_directory_async(directory.to_path_buf())
                .await
                .ok()?,
            name,
        })
    }

    fn native_path(&self) -> PathBuf {
        self.root.root().join(&self.name)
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
