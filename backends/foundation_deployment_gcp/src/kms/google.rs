//! The Google Cloud Platform (GCP) Cloud Key Management Service (KMS) test
//! resource.
//!
//! WHY: The GCP KMS backend needs a repeatable test. A test must not start
//! localgcp or make a key by hand.
//!
//! WHAT: [`GcpKmsDeployment`] starts localgcp (the emulator layer) or reaches
//! the real account (the live layer), makes a key ring and two keys, and
//! returns a typed deployment. [`Deployable::destroy`] stops the emulator or
//! schedules destruction of the live key versions.
//!
//! HOW: localgcp is a Go binary, not a container. The provider downloads the
//! pinned release, checks its sha256, starts it, and makes the keys over
//! `gRPC`. The live layer uses the Cloud KMS REST API and an OAuth 2.0 access
//! token from the environment or from the Google Cloud CLI.

use std::collections::HashMap;
use std::fs;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use foundation_connectrpc::{
    Client, ClientOptions, Codec, CodecError, CodecFor, H2Transport, ProcedureCodecs, Request,
    RpcCtx, Transport,
};
use foundation_context::Ctx;
use foundation_db::core::state::FileStateStore;
use foundation_gcp_kms_types::proto::google::cloud::kms::v1::{
    crypto_key::CryptoKeyPurpose,
    crypto_key_version::{CryptoKeyVersionAlgorithm, CryptoKeyVersionState},
    CryptoKey, CryptoKeyVersion, CryptoKeyVersionTemplate, KeyRing,
};
use foundation_netio::{DynNetClient, PreparedRequestBuilder};
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use foundation_deployment::error::DeploymentError;
use foundation_deployment::provider_client::ProviderClient;
use foundation_deployment::providers::kms::KmsLayer;
use foundation_deployment::traits::{BoxFuture, Deployable};

use super::util::{free_port, hex_lower, read_error, read_text, run_process, wait_for_port};

/// The pinned localgcp release. It serves Cloud KMS over gRPC on the KMS port.
const DEFAULT_RELEASE: &str = "0.6.0";

/// The shared test ring. The live test keeps the ring and its key metadata.
const DEFAULT_KEY_RING: &str = "ewe-live-test";

/// Cloud KMS creates version 1 when it creates a new test key.
const INITIAL_KEY_VERSION: &str = "1";

/// The endpoint of the real Cloud KMS REST API.
const LIVE_ENDPOINT: &str = "https://cloudkms.googleapis.com";

/// The default longest wait for localgcp to open its port, in seconds.
const READY_TIMEOUT_SECONDS: u64 = 60;

/// The default interval between readiness checks, in milliseconds.
const POLL_MILLISECONDS: u64 = 250;

/// The token that localgcp accepts. It is not a secret.
const EMULATOR_TOKEN: &str = "localgcp";

/// The Cloud KMS gRPC service path.
const SERVICE: &str = "google.cloud.kms.v1.KeyManagementService";

type PreparedKeys = (
    String,
    Zeroizing<String>,
    Option<ServiceState>,
    String,
    String,
);

/// The GCP Cloud KMS test resource: the endpoint, the token and both keys.
pub struct GcpKmsTestResource {
    layer: KmsLayer,
    endpoint: String,
    project: String,
    location: String,
    key_ring: String,
    key_name: String,
    wrong_key_name: String,
    token: Zeroizing<String>,
}

impl std::fmt::Debug for GcpKmsTestResource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GcpKmsTestResource")
            .field("layer", &self.layer)
            .field("endpoint", &self.endpoint)
            .field("project", &self.project)
            .field("location", &self.location)
            .field("key_ring", &self.key_ring)
            .field("key_name", &self.key_name)
            .field("wrong_key_name", &self.wrong_key_name)
            .finish_non_exhaustive()
    }
}

impl GcpKmsTestResource {
    /// The layer of this deployment.
    #[must_use]
    pub fn layer(&self) -> KmsLayer {
        self.layer
    }

    /// The KMS endpoint: the localgcp origin, or the real REST endpoint.
    #[must_use]
    pub fn endpoint(&self) -> &str {
        &self.endpoint
    }

    /// The Google Cloud project.
    #[must_use]
    pub fn project(&self) -> &str {
        &self.project
    }

    /// The location of the key ring.
    #[must_use]
    pub fn location(&self) -> &str {
        &self.location
    }

    /// The key ring identifier.
    #[must_use]
    pub fn key_ring(&self) -> &str {
        &self.key_ring
    }

    /// The full name of the right key.
    #[must_use]
    pub fn key_name(&self) -> &str {
        &self.key_name
    }

    /// The full name of the wrong key.
    #[must_use]
    pub fn wrong_key_name(&self) -> &str {
        &self.wrong_key_name
    }

    /// The access token. Never print it.
    #[must_use]
    pub fn token(&self) -> &str {
        self.token.as_str()
    }
}

/// A deployment of the GCP Cloud KMS test resource.
///
/// [`GcpKmsDeployment::emulator`] starts localgcp. [`GcpKmsDeployment::live`]
/// reaches the real account. Both make a right key and a wrong key.
#[derive(Clone)]
pub struct GcpKmsDeployment {
    layer: KmsLayer,
    project: String,
    location: String,
    key_ring: String,
    access_token: Option<Zeroizing<String>>,
    port: Option<u16>,
    release: String,
    binary: Option<PathBuf>,
    cache_dir: Option<PathBuf>,
    ready_timeout: Duration,
    poll: Duration,
    /// The emulator children that this provider started. The map holds the
    /// `Child`, so a stop can reap it and leave no zombie.
    children: Arc<Mutex<HashMap<u32, std::process::Child>>>,
}

impl GcpKmsDeployment {
    /// A deployment against localgcp in `project` and `location`.
    #[must_use]
    pub fn emulator(project: impl Into<String>, location: impl Into<String>) -> Self {
        Self::new(KmsLayer::Emulator, project, location)
    }

    /// A deployment against the real Google Cloud account.
    /// Its client context must contain the effects bundle for key identifiers.
    #[must_use]
    pub fn live(project: impl Into<String>, location: impl Into<String>) -> Self {
        Self::new(KmsLayer::Live, project, location)
    }

    fn new(layer: KmsLayer, project: impl Into<String>, location: impl Into<String>) -> Self {
        Self {
            layer,
            project: project.into(),
            location: location.into(),
            key_ring: DEFAULT_KEY_RING.to_string(),
            access_token: None,
            port: None,
            release: DEFAULT_RELEASE.to_string(),
            binary: None,
            cache_dir: None,
            ready_timeout: Duration::from_secs(READY_TIMEOUT_SECONDS),
            poll: Duration::from_millis(POLL_MILLISECONDS),
            children: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Use an explicit live access token for the deployment.
    #[must_use]
    pub fn with_access_token(mut self, token: Zeroizing<String>) -> Self {
        self.access_token = Some(token);
        self
    }

    fn live_token(&self) -> Result<Zeroizing<String>, DeploymentError> {
        match &self.access_token {
            Some(token) => Ok(token.clone()),
            None => live_token(),
        }
    }

    /// Use a fixed KMS port for localgcp. The default is a free port.
    #[must_use]
    pub fn with_port(mut self, port: u16) -> Self {
        self.port = Some(port);
        self
    }

    /// Use another localgcp release.
    #[must_use]
    pub fn with_release(mut self, release: impl Into<String>) -> Self {
        self.release = release.into();
        self
    }

    /// Use an installed localgcp binary and skip the download.
    #[must_use]
    pub fn with_binary(mut self, binary: impl Into<PathBuf>) -> Self {
        self.binary = Some(binary.into());
        self
    }

    /// Keep the downloaded localgcp release in `directory`.
    #[must_use]
    pub fn with_cache_dir(mut self, directory: impl Into<PathBuf>) -> Self {
        self.cache_dir = Some(directory.into());
        self
    }

    /// Set the longest wait for localgcp to open its KMS port.
    #[must_use]
    pub fn with_ready_timeout(mut self, timeout: Duration) -> Self {
        self.ready_timeout = timeout;
        self
    }

    /// Set the interval between readiness checks.
    #[must_use]
    pub fn with_poll_interval(mut self, poll: Duration) -> Self {
        self.poll = poll;
        self
    }

    /// Use another key ring name.
    #[must_use]
    pub fn with_key_ring(mut self, key_ring: impl Into<String>) -> Self {
        self.key_ring = key_ring.into();
        self
    }

    /// The layer of this deployment.
    #[must_use]
    pub fn layer(&self) -> KmsLayer {
        self.layer
    }

    async fn deploy_inner(
        &self,
        instance_id: usize,
        client: ProviderClient<FileStateStore>,
    ) -> Result<GcpKmsTestResource, DeploymentError> {
        let ctx = client.ctx.clone();
        let state_key = instance_id.to_string();
        let (endpoint, token, service, right_id, wrong_id) = match self.layer {
            KmsLayer::Emulator => {
                let (endpoint, token, service, right, wrong) = self.start_emulator(&ctx).await?;
                (endpoint, Some(token), service, right, wrong)
            }
            KmsLayer::Live => {
                let effects = ctx
                    .require_env()
                    .map_err(|error| DeploymentError::Generic(error.to_string()))?;
                let run_id = effects.ids().next_id();
                let right_id = format!("ewe-live-test-{run_id}");
                let wrong_id = format!("ewe-live-test-wrong-{run_id}");
                (LIVE_ENDPOINT.to_string(), None, None, right_id, wrong_id)
            }
        };

        let key_name = self.key_name(&right_id);
        let wrong_key_name = self.key_name(&wrong_id);
        let mut state = GcpKmsState {
            layer: layer_name(self.layer).to_string(),
            endpoint: endpoint.clone(),
            project: self.project.clone(),
            location: self.location.clone(),
            key_ring: self.key_ring.clone(),
            key_name: key_name.clone(),
            wrong_key_name: wrong_key_name.clone(),
            live_key_versions: Vec::new(),
            pending_create: (self.layer == KmsLayer::Live).then_some(PendingCreate::First),
            service,
        };
        let token = if let Some(token) = token {
            if let Err(error) = self.checkpoint(&client, &state_key, &state).await {
                let cleanup = match state.service {
                    Some(ServiceState::LocalGcp { pid }) => {
                        self.stop_process(pid, self.ready_timeout, self.poll, &ctx)
                            .await
                    }
                    None => Ok(()),
                };
                return Err(with_cleanup_error(error, cleanup));
            }
            token
        } else {
            let reserved = self
                .store(&client)
                .store_typed_if_absent(&state_key, &state, &ctx)
                .await
                .map_err(|error| DeploymentError::StateFailed(error.to_string()))?;
            if !reserved {
                return Err(DeploymentError::StateFailed(
                    "the live deployment has an existing record".to_string(),
                ));
            }
            let token = match self.live_token() {
                Ok(token) => token,
                Err(error) => {
                    let cleanup = self
                        .store(&client)
                        .remove(&state_key)
                        .await
                        .map_err(|error| DeploymentError::StateFailed(error.to_string()));
                    return Err(with_cleanup_error(error, cleanup));
                }
            };
            if let Err(error) = self
                .create_live_keys(
                    &client,
                    &state_key,
                    &token,
                    [&right_id, &wrong_id],
                    &mut state,
                )
                .await
            {
                let cleanup = self
                    .rollback_live(&client, &state_key, &token, &state)
                    .await;
                return Err(with_cleanup_error(error, cleanup));
            }
            token
        };

        Ok(GcpKmsTestResource {
            layer: self.layer,
            endpoint,
            project: self.project.clone(),
            location: self.location.clone(),
            key_ring: self.key_ring.clone(),
            key_name,
            wrong_key_name,
            token,
        })
    }

    async fn checkpoint(
        &self,
        client: &ProviderClient<FileStateStore>,
        state_key: &str,
        state: &GcpKmsState,
    ) -> Result<(), DeploymentError> {
        self.store(client)
            .store_typed(state_key, state, &client.ctx)
            .await
            .map_err(|error| DeploymentError::StateFailed(error.to_string()))
    }

    async fn rollback_live(
        &self,
        client: &ProviderClient<FileStateStore>,
        state_key: &str,
        token: &str,
        state: &GcpKmsState,
    ) -> Result<(), DeploymentError> {
        let mut failures = Vec::new();
        // A failed confirmation write can leave only the earlier intent on disk.
        let checkpoint_failed = if state.live_key_versions.is_empty() {
            false
        } else if let Err(error) = self.checkpoint(client, state_key, state).await {
            failures.push(format!("save confirmed ownership before cleanup: {error}"));
            true
        } else {
            false
        };
        let cleanup =
            schedule_live_versions(&client.http_client, token, &state.live_key_versions).await;
        if let Some(pending) = state.pending_create {
            failures.push(pending.error().to_string());
        }
        let retain = cleanup.is_err() || state.pending_create.is_some();
        if let Err(error) = cleanup {
            failures.push(error.to_string());
        }
        if retain {
            if checkpoint_failed {
                if let Err(error) = self.checkpoint(client, state_key, state).await {
                    failures.push(format!("retain confirmed ownership after cleanup: {error}"));
                }
            }
        } else if let Err(error) = self.store(client).remove(state_key).await {
            failures.push(format!("remove completed cleanup state: {error}"));
        }
        if failures.is_empty() {
            Ok(())
        } else {
            Err(DeploymentError::Generic(failures.join("\n")))
        }
    }

    /// Start the emulator and make both test keys.
    async fn start_emulator(&self, ctx: &Ctx) -> Result<PreparedKeys, DeploymentError> {
        let binary = self.install()?;
        let attempts = if self.port.is_some() { 1 } else { 3 };
        let mut last_error = None;
        for _ in 0..attempts {
            let port = match self.port {
                Some(port) => port,
                None => free_port()?,
            };
            let child = spawn_localgcp(&binary, port)?;
            let pid = child.id();
            self.register_child(child);
            let endpoint = format!("http://127.0.0.1:{port}");
            if let Err(error) = wait_for_port(port, self.ready_timeout, self.poll, ctx).await {
                let _ = self
                    .stop_process(pid, self.ready_timeout, self.poll, ctx)
                    .await;
                last_error = Some(error);
                continue;
            }
            let right_id = "ewe-live-test";
            let wrong_id = "ewe-live-test-wrong";
            if let Err(error) = self
                .create_emulator_keys(&endpoint, right_id, wrong_id, ctx)
                .await
            {
                let _ = self
                    .stop_process(pid, self.ready_timeout, self.poll, ctx)
                    .await;
                last_error = Some(error);
                continue;
            }
            return Ok((
                endpoint,
                Zeroizing::new(EMULATOR_TOKEN.to_string()),
                Some(ServiceState::LocalGcp { pid }),
                right_id.to_string(),
                wrong_id.to_string(),
            ));
        }
        Err(last_error
            .unwrap_or_else(|| DeploymentError::Generic("localgcp did not start".to_string())))
    }

    async fn destroy_inner(
        &self,
        instance_id: usize,
        client: ProviderClient<FileStateStore>,
    ) -> Result<(), DeploymentError> {
        let ctx = client.ctx.clone();
        let store = self.store(&client);
        let key = instance_id.to_string();
        let state: Option<GcpKmsState> = store
            .get_typed(&key)
            .await
            .map_err(|e| DeploymentError::StateFailed(e.to_string()))?;
        let Some(state) = state else {
            return Ok(());
        };
        if state.layer != layer_name(self.layer) {
            return Err(DeploymentError::StateFailed(
                "the saved deployment layer does not match".to_string(),
            ));
        }
        match &state.service {
            Some(ServiceState::LocalGcp { pid }) => {
                self.stop_process(*pid, self.ready_timeout, self.poll, &ctx)
                    .await?;
            }
            None => {
                if state.project != self.project
                    || state.location != self.location
                    || state.key_ring != self.key_ring
                    || (state.live_key_versions.is_empty() && state.pending_create.is_none())
                {
                    return Err(DeploymentError::StateFailed(
                        "the live record has no version ownership data for this deployment"
                            .to_string(),
                    ));
                }
                let expected_versions = [
                    initial_key_version(&state.key_name),
                    initial_key_version(&state.wrong_key_name),
                ];
                if !state
                    .live_key_versions
                    .iter()
                    .all(|version| expected_versions.contains(version))
                {
                    return Err(DeploymentError::StateFailed(
                        "the live record names an unexpected key version".to_string(),
                    ));
                }
                if let Some(pending) = state.pending_create {
                    let pending_version = match pending {
                        PendingCreate::First => &expected_versions[0],
                        PendingCreate::Second => &expected_versions[1],
                    };
                    if state.live_key_versions.contains(pending_version) {
                        return Err(DeploymentError::StateFailed(
                            "the pending key version also appears in confirmed ownership".into(),
                        ));
                    }
                }
                let cleanup = if state.live_key_versions.is_empty() {
                    Ok(())
                } else {
                    match self.live_token() {
                        Ok(token) => {
                            schedule_live_versions(
                                &client.http_client,
                                &token,
                                &state.live_key_versions,
                            )
                            .await
                        }
                        Err(error) => Err(error),
                    }
                };
                if let Some(pending) = state.pending_create {
                    return Err(with_cleanup_error(pending.error(), cleanup));
                }
                cleanup?;
            }
        }
        store
            .remove(&key)
            .await
            .map_err(|e| DeploymentError::StateFailed(e.to_string()))?;
        Ok(())
    }

    /// Keep the emulator child so a stop can reap it.
    fn register_child(&self, child: std::process::Child) {
        let pid = child.id();
        let mut children = self
            .children
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        children.insert(pid, child);
    }

    /// Stop the emulator `pid` and reap it.
    ///
    /// The child that this provider started is reaped here, so no zombie holds
    /// the process identifier. A process that this provider did not start (a
    /// deployment from an earlier process) falls back to a signal and a wait.
    async fn stop_process(
        &self,
        pid: u32,
        timeout: Duration,
        poll: Duration,
        ctx: &Ctx,
    ) -> Result<(), DeploymentError> {
        let child = self
            .children
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .remove(&pid);
        if let Some(mut child) = child {
            let _ = child.kill();
            let _ = child.wait();
            return Ok(());
        }
        stop_process_by_signal(pid, timeout, poll, ctx).await
    }

    /// The full resource name of `key_id`.
    fn key_name(&self, key_id: &str) -> String {
        format!(
            "projects/{}/locations/{}/keyRings/{}/cryptoKeys/{key_id}",
            self.project, self.location, self.key_ring
        )
    }

    /// The download cache. The default is a directory in the temporary
    /// directory, so a second run reuses the release.
    fn cache_dir(&self) -> PathBuf {
        self.cache_dir
            .clone()
            .unwrap_or_else(|| std::env::temp_dir().join("ewe-localgcp"))
    }

    /// Find or download the localgcp binary.
    ///
    /// # Errors
    /// [`DeploymentError::Generic`] when the host has no release or the
    /// checksum differs.
    fn install(&self) -> Result<PathBuf, DeploymentError> {
        if let Some(binary) = &self.binary {
            if binary.is_file() {
                return Ok(binary.clone());
            }
            return Err(DeploymentError::Generic(format!(
                "the localgcp binary {} does not exist",
                binary.display()
            )));
        }
        if let Some(binary) = std::env::var_os("LOCALGCP_BIN")
            .map(PathBuf::from)
            .filter(|path| path.is_file())
        {
            return Ok(binary);
        }
        let directory = self.cache_dir().join(&self.release);
        let name = if cfg!(windows) {
            "localgcp.exe"
        } else {
            "localgcp"
        };
        let binary = directory.join(name);
        if binary.is_file() {
            return Ok(binary);
        }
        fs::create_dir_all(&directory)?;
        // Serialize downloads across concurrent test processes so one unpack never
        // corrupts or deletes another process's archive.
        let lock_file = fs::OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .truncate(false)
            .open(directory.join(".install.lock"))?;
        lock_file.lock()?;
        let result = self.install_locked(&directory, &binary, name);
        let _ = lock_file.unlock();
        result
    }

    fn install_locked(
        &self,
        directory: &Path,
        binary: &Path,
        binary_name: &str,
    ) -> Result<PathBuf, DeploymentError> {
        if binary.is_file() {
            return Ok(binary.to_path_buf());
        }
        let asset = release_asset(&self.release)?;
        let base = format!(
            "https://github.com/slokam-ai/localgcp/releases/download/v{}",
            self.release
        );
        let staging = directory.join(format!("staging-{}", std::process::id()));
        if staging.exists() {
            let _ = fs::remove_dir_all(&staging);
        }
        fs::create_dir_all(&staging)?;
        let install_result = (|| -> Result<PathBuf, DeploymentError> {
            let checksums = staging.join("checksums.txt");
            download(&format!("{base}/checksums.txt"), &checksums)?;
            let archive = staging.join(&asset);
            download(&format!("{base}/{asset}"), &archive)?;
            let text = fs::read_to_string(&checksums)?;
            let expected = expected_checksum(&text, &asset)?;
            let actual = sha256_file(&archive)?;
            if expected != actual {
                return Err(DeploymentError::Generic(format!(
                    "localgcp {asset}: sha256 {actual} is not the release value {expected}"
                )));
            }
            let file = fs::File::open(&archive)?;
            let mut tar = tar::Archive::new(flate2::read::GzDecoder::new(file));
            tar.unpack(&staging)?;
            let staged_binary = staging.join(binary_name);
            if !staged_binary.is_file() {
                return Err(DeploymentError::Generic(format!(
                    "the localgcp release holds no binary at {}",
                    staged_binary.display()
                )));
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt as _;
                fs::set_permissions(&staged_binary, fs::Permissions::from_mode(0o755))?;
            }
            fs::rename(&staged_binary, binary)?;
            Ok(binary.to_path_buf())
        })();
        let _ = fs::remove_dir_all(&staging);
        install_result
    }

    /// Start localgcp and make the key ring and both keys over gRPC.
    async fn create_emulator_keys(
        &self,
        endpoint: &str,
        right_id: &str,
        wrong_id: &str,
        ctx: &Ctx,
    ) -> Result<(), DeploymentError> {
        grpc_call_retry(
            endpoint,
            "CreateKeyRing",
            create_key_ring_request(&self.parent(), &self.key_ring),
            self.poll,
            ctx,
        )
        .await?;
        for key_id in [right_id, wrong_id] {
            grpc_call_retry(
                endpoint,
                "CreateCryptoKey",
                create_crypto_key_request(&self.key_ring_name(), key_id),
                self.poll,
                ctx,
            )
            .await?;
        }
        Ok(())
    }

    /// Create both keys and record only the versions this request creates.
    async fn create_live_keys(
        &self,
        client: &ProviderClient<FileStateStore>,
        state_key: &str,
        token: &str,
        key_ids: [&str; 2],
        state: &mut GcpKmsState,
    ) -> Result<(), DeploymentError> {
        let url = format!(
            "{LIVE_ENDPOINT}/v1/{}/keyRings?keyRingId={}",
            self.parent(),
            self.key_ring
        );
        let template = CryptoKeyVersionTemplate {
            algorithm: buffa::EnumValue::Known(
                CryptoKeyVersionAlgorithm::GOOGLE_SYMMETRIC_ENCRYPTION,
            ),
            ..Default::default()
        };
        let key = CryptoKey {
            purpose: buffa::EnumValue::Known(CryptoKeyPurpose::ENCRYPT_DECRYPT),
            version_template: buffa::MessageField::some(template),
            labels: [("purpose".to_string(), "ewe-live-test".to_string())]
                .into_iter()
                .collect(),
            ..Default::default()
        };
        let ring = json_body("CreateKeyRing", &KeyRing::default())
            .and_then(|ring| json_body("CreateCryptoKey", &key).map(|key| (ring, key)));
        let (ring, body) = match ring {
            Ok(bodies) => bodies,
            Err(error) => {
                state.pending_create = None;
                return Err(error);
            }
        };
        let http = &client.http_client;
        match rest_request(http, "POST", &url, token, Some(&ring), false).await {
            Ok(answer) if is_success(answer.status) || is_already_exists(&answer) => {}
            answer => {
                state.pending_create = None;
                return Err(match answer {
                    Ok(answer) => rest_error("CreateKeyRing", &answer),
                    Err(error) => error,
                });
            }
        }
        for (key_id, next) in [
            (key_ids[0], Some(PendingCreate::Second)),
            (key_ids[1], None),
        ] {
            let url = format!(
                "{LIVE_ENDPOINT}/v1/{}/cryptoKeys?cryptoKeyId={key_id}",
                self.key_ring_name()
            );
            let answer = rest_request(http, "POST", &url, token, Some(&body), false).await?;
            if !is_success(answer.status) {
                if matches!(answer.status, 400 | 401 | 403 | 404 | 409 | 412 | 422) {
                    state.pending_create = None;
                }
                return Err(rest_error("CreateCryptoKey", &answer));
            }
            state
                .live_key_versions
                .push(initial_key_version(&self.key_name(key_id)));
            state.pending_create = next;
            if let Err(error) = self.checkpoint(client, state_key, state).await {
                // The next request has not started. Roll back only confirmed versions.
                state.pending_create = None;
                return Err(error);
            }
        }
        Ok(())
    }

    /// `projects/{project}/locations/{location}`.
    fn parent(&self) -> String {
        format!("projects/{}/locations/{}", self.project, self.location)
    }

    /// `projects/{project}/locations/{location}/keyRings/{ring}`.
    fn key_ring_name(&self) -> String {
        format!("{}/keyRings/{}", self.parent(), self.key_ring)
    }
}

impl Deployable for GcpKmsDeployment {
    const NAMESPACE: &'static str = "gcp/kms/test-resource";

    type DeployOutput = GcpKmsTestResource;
    type DestroyOutput = ();
    type Error = DeploymentError;
    type Store = FileStateStore;

    fn deploy(
        &self,
        instance_id: usize,
        client: ProviderClient<Self::Store>,
    ) -> BoxFuture<'static, Result<Self::DeployOutput, Self::Error>> {
        let this = self.clone();
        Box::pin(async move { this.deploy_inner(instance_id, client).await })
    }

    fn destroy(
        &self,
        instance_id: usize,
        client: ProviderClient<Self::Store>,
    ) -> BoxFuture<'static, Result<Self::DestroyOutput, Self::Error>> {
        let this = self.clone();
        Box::pin(async move { this.destroy_inner(instance_id, client).await })
    }
}

impl Drop for GcpKmsDeployment {
    fn drop(&mut self) {
        // The last clone stops any emulator that a failed test left behind.
        if Arc::strong_count(&self.children) != 1 {
            return;
        }
        let mut children = self
            .children
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        for (_, mut child) in children.drain() {
            let _ = child.kill();
            let _ = child.try_wait();
        }
    }
}

/// The state that a deploy records for its destroy.
#[derive(Debug, Serialize, Deserialize)]
struct GcpKmsState {
    layer: String,
    endpoint: String,
    project: String,
    location: String,
    key_ring: String,
    key_name: String,
    wrong_key_name: String,
    #[serde(default)]
    live_key_versions: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pending_create: Option<PendingCreate>,
    service: Option<ServiceState>,
}

/// The key whose creation has not been durably resolved.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum PendingCreate {
    First,
    Second,
}

impl PendingCreate {
    fn error(self) -> DeploymentError {
        let key = match self {
            Self::First => "first",
            Self::Second => "second",
        };
        DeploymentError::StateFailed(format!(
            "creation of the {key} Google Cloud key is unconfirmed"
        ))
    }
}

/// How the emulator runs, so a later destroy can stop it.
#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "kind")]
enum ServiceState {
    /// A localgcp process with a process identifier.
    LocalGcp { pid: u32 },
}

/// The layer as state text.
fn layer_name(layer: KmsLayer) -> &'static str {
    match layer {
        KmsLayer::Emulator => "emulator",
        KmsLayer::Live => "live",
    }
}

fn initial_key_version(key: &str) -> String {
    format!("{key}/cryptoKeyVersions/{INITIAL_KEY_VERSION}")
}

/// Attempt all recorded versions and report every failure.
async fn schedule_live_versions(
    http: &DynNetClient,
    token: &str,
    versions: &[String],
) -> Result<(), DeploymentError> {
    let mut failures = Vec::new();
    for version in versions {
        if let Err(error) = schedule_live_version(http, token, version).await {
            failures.push(format!("{version}: {error}"));
        }
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(DeploymentError::Generic(failures.join("\n")))
    }
}

/// Schedule one version and verify the state the service reports.
async fn schedule_live_version(
    http: &DynNetClient,
    token: &str,
    version: &str,
) -> Result<(), DeploymentError> {
    let url = format!("{LIVE_ENDPOINT}/v1/{version}");
    let answer = rest_request(http, "GET", &url, token, None, true).await?;
    if destruction_pending("GetCryptoKeyVersion", &answer)? {
        return Ok(());
    }

    let url = format!("{url}:destroy");
    let answer = rest_request(http, "POST", &url, token, None, true).await?;
    if destruction_pending("DestroyCryptoKeyVersion", &answer)? {
        Ok(())
    } else {
        Err(DeploymentError::Generic(
            "Cloud KMS did not confirm version destruction".to_string(),
        ))
    }
}

/// Check the state in a successful Cloud KMS version response.
fn destruction_pending(step: &str, answer: &RestAnswer) -> Result<bool, DeploymentError> {
    if !is_success(answer.status) {
        return Err(rest_error(step, answer));
    }
    let version: CryptoKeyVersion = serde_json::from_str(&answer.body)
        .map_err(|error| DeploymentError::Generic(format!("{step}: {error}")))?;
    if version.state
        == buffa::EnumValue::Known(CryptoKeyVersionState::CRYPTO_KEY_VERSION_STATE_UNSPECIFIED)
    {
        return Err(DeploymentError::Generic(format!(
            "{step}: the version has no state"
        )));
    }
    Ok(matches!(
        version.state,
        buffa::EnumValue::Known(
            CryptoKeyVersionState::DESTROY_SCHEDULED | CryptoKeyVersionState::DESTROYED
        )
    ))
}

/// Keep the operation error and any cleanup error.
fn with_cleanup_error(
    error: DeploymentError,
    cleanup: Result<(), DeploymentError>,
) -> DeploymentError {
    match cleanup {
        Ok(()) => error,
        Err(cleanup) => DeploymentError::Generic(format!("{error}. Cleanup failed. {cleanup}")),
    }
}

/// The access token of the real account: the environment first, then the
/// Google Cloud command-line interface (CLI).
fn live_token() -> Result<Zeroizing<String>, DeploymentError> {
    if let Ok(token) = std::env::var("GCP_ACCESS_TOKEN") {
        if !token.trim().is_empty() {
            return Ok(Zeroizing::new(token));
        }
    }
    let output = run_process(
        "gcloud",
        &["auth".to_string(), "print-access-token".to_string()],
    )?;
    if !output.status.success() {
        return Err(DeploymentError::ProcessFailed {
            command: "gcloud auth print-access-token".to_string(),
            exit_code: output.status.code(),
            stdout: String::new(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        });
    }
    let token = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if token.is_empty() {
        return Err(DeploymentError::Generic(
            "the Google Cloud CLI returned an empty access token".to_string(),
        ));
    }
    Ok(Zeroizing::new(token))
}

/// The name of the localgcp release archive for this host.
///
/// # Errors
/// [`DeploymentError::Generic`] for a host that the release does not name.
fn release_asset(version: &str) -> Result<String, DeploymentError> {
    let host = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("macos", "aarch64") => "darwin_arm64",
        ("macos", "x86_64") => "darwin_amd64",
        ("linux", "aarch64") => "linux_arm64",
        ("linux", "x86_64") => "linux_amd64",
        ("windows", _) => {
            return Err(DeploymentError::Generic(
                "the localgcp Windows release is a zip; set a localgcp binary".to_string(),
            ));
        }
        (os, arch) => {
            return Err(DeploymentError::Generic(format!(
                "localgcp has no release for {os}-{arch}"
            )));
        }
    };
    Ok(format!("localgcp_{version}_{host}.tar.gz"))
}

/// The expected sha256 of `asset` from the release `checksums.txt`.
fn expected_checksum(text: &str, asset: &str) -> Result<String, DeploymentError> {
    text.lines()
        .find_map(|line| {
            let (hash, name) = line.split_once("  ")?;
            (name.trim() == asset).then(|| hash.trim().to_string())
        })
        .ok_or_else(|| DeploymentError::Generic(format!("{asset} is not in the release checksums")))
}

/// The sha256 of a file, as lowercase hexadecimal text.
fn sha256_file(path: &Path) -> Result<String, DeploymentError> {
    use sha2::Digest as _;

    let mut file = fs::File::open(path)?;
    let mut hasher = sha2::Sha256::new();
    let mut buffer = vec![0_u8; 64 * 1024];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hex_lower(&hasher.finalize()))
}

/// Download `url` to `path` with `curl`, which streams the body to the file.
fn download(url: &str, path: &Path) -> Result<(), DeploymentError> {
    let output = run_process(
        "curl",
        &[
            "-fsSL".to_string(),
            "--retry".to_string(),
            "5".to_string(),
            "--retry-delay".to_string(),
            "2".to_string(),
            "--retry-all-errors".to_string(),
            "--connect-timeout".to_string(),
            "15".to_string(),
            url.to_string(),
            "-o".to_string(),
            path.to_string_lossy().into_owned(),
        ],
    )?;
    if output.status.success() {
        Ok(())
    } else {
        Err(DeploymentError::ProcessFailed {
            command: format!("curl {url}"),
            exit_code: output.status.code(),
            stdout: String::new(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        })
    }
}

/// Start localgcp as a child process.
fn spawn_localgcp(binary: &Path, port: u16) -> Result<std::process::Child, DeploymentError> {
    let child = std::process::Command::new(binary)
        .arg("up")
        .arg("--no-docker")
        .arg("--quiet")
        // Only the KMS listener needs a known port.
        .args([
            "--port-gcs=0",
            "--port-pubsub=0",
            "--port-secretmanager=0",
            "--port-firestore=0",
            "--port-cloudtasks=0",
            "--port-vertexai=0",
            "--port-logging=0",
            "--port-cloudrun=0",
        ])
        .arg("--port-kms")
        .arg(port.to_string())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|e| DeploymentError::ProcessFailed {
            command: format!("{} up --port-kms {port}", binary.display()),
            exit_code: None,
            stdout: String::new(),
            stderr: e.to_string(),
        })?;
    Ok(child)
}

/// Stop the process `pid`, first with a polite signal and then with a kill.
async fn stop_process_by_signal(
    pid: u32,
    timeout: Duration,
    poll: Duration,
    ctx: &Ctx,
) -> Result<(), DeploymentError> {
    if !alive(pid) {
        return Ok(());
    }
    signal(pid, false)?;
    let deadline = ctx
        .clock()
        .now()
        .checked_add(timeout)
        .ok_or_else(|| DeploymentError::Generic("the stop deadline is too far".to_string()))?;
    while alive(pid) {
        if ctx.clock().now() >= deadline {
            signal(pid, true)?;
            if alive(pid) {
                return Err(DeploymentError::Generic(format!(
                    "the localgcp process {pid} did not stop"
                )));
            }
            break;
        }
        foundation_context::timer::sleep_for(poll, ctx).await;
    }
    Ok(())
}

/// Whether `pid` names a live process.
#[cfg(unix)]
fn alive(pid: u32) -> bool {
    std::process::Command::new("kill")
        .arg("-0")
        .arg(pid.to_string())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

/// Whether `pid` names a live process.
#[cfg(windows)]
fn alive(pid: u32) -> bool {
    std::process::Command::new("tasklist")
        .args(["/FI", &format!("PID eq {pid}"), "/NH", "/FO", "CSV"])
        .output()
        .is_ok_and(|output| String::from_utf8_lossy(&output.stdout).contains(&format!("\"{pid}\"")))
}

/// Ask the process `pid` to stop, or to stop now.
#[cfg(unix)]
fn signal(pid: u32, now: bool) -> Result<(), DeploymentError> {
    let flag = if now { "-KILL" } else { "-TERM" };
    let output = run_process("kill", &[flag.to_string(), pid.to_string()])?;
    if output.status.success() {
        Ok(())
    } else {
        Err(DeploymentError::ProcessFailed {
            command: format!("kill {flag} {pid}"),
            exit_code: output.status.code(),
            stdout: String::new(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        })
    }
}

/// Ask the process `pid` to stop, or to stop now.
#[cfg(windows)]
fn signal(pid: u32, _now: bool) -> Result<(), DeploymentError> {
    let output = run_process(
        "taskkill",
        &[
            "/PID".to_string(),
            pid.to_string(),
            "/T".to_string(),
            "/F".to_string(),
        ],
    )?;
    if output.status.success() {
        Ok(())
    } else {
        Err(DeploymentError::ProcessFailed {
            command: format!("taskkill /PID {pid} /T /F"),
            exit_code: output.status.code(),
            stdout: String::new(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        })
    }
}

/// One REST answer.
struct RestAnswer {
    status: usize,
    body: String,
}

/// Whether `status` is a 2xx status.
fn is_success(status: usize) -> bool {
    (200..=299).contains(&status)
}

/// Whether the answer says that the resource already exists.
fn is_already_exists(answer: &RestAnswer) -> bool {
    answer.status == 409 || answer.body.contains("ALREADY_EXISTS")
}

/// Encode the generated message for the Cloud KMS REST binding.
fn json_body(step: &str, message: &impl Serialize) -> Result<String, DeploymentError> {
    serde_json::to_string(message)
        .map_err(|error| DeploymentError::Generic(format!("{step}: {error}")))
}

/// The error for a failed REST call.
fn rest_error(step: &str, answer: &RestAnswer) -> DeploymentError {
    DeploymentError::Generic(format!(
        "Cloud KMS {step} answered HTTP {}: {}",
        answer.status,
        answer.body.trim_end_matches('\n')
    ))
}

/// Send one Cloud KMS REST request.
async fn rest_request(
    http: &DynNetClient,
    method: &str,
    url: &str,
    token: &str,
    body: Option<&str>,
    read_success_body: bool,
) -> Result<RestAnswer, DeploymentError> {
    let builder = match method {
        "GET" => PreparedRequestBuilder::get(url),
        "POST" => PreparedRequestBuilder::post(url),
        other => {
            return Err(DeploymentError::Generic(format!(
                "Cloud KMS REST method {other} is not supported"
            )));
        }
    }
    .map_err(|e| DeploymentError::Generic(format!("the Cloud KMS URL {url}: {e}")))?;
    let mut builder = builder.header("Authorization".to_string(), format!("Bearer {token}"));
    if let Some(body) = body {
        builder = builder
            .header("Content-Type".to_string(), "application/json".to_string())
            .body_text(body);
    }
    let response = http
        .send_async(builder.build())
        .await
        .map_err(|e| DeploymentError::Generic(format!("the Cloud KMS request: {e}")))?;
    let status: usize = response.get_status().into();
    let body = response.take_async_body();
    let text = if !is_success(status) {
        read_error(body).await
    } else if read_success_body {
        read_text(body).await?
    } else {
        String::new()
    };
    Ok(RestAnswer { status, body: text })
}

/// A codec that passes bytes through unchanged.
///
/// The provider makes a few Cloud KMS messages by hand, so the gRPC client
/// needs no generated message type. The response is not parsed.
struct RawCodec;

impl Codec for RawCodec {
    fn name(&self) -> &'static str {
        "proto"
    }

    fn is_binary(&self) -> bool {
        true
    }
}

impl CodecFor<Vec<u8>> for RawCodec {
    fn marshal(&self, message: &Vec<u8>) -> Result<bytes::Bytes, CodecError> {
        Ok(bytes::Bytes::copy_from_slice(message))
    }

    fn unmarshal(&self, data: bytes::Bytes) -> Result<Vec<u8>, CodecError> {
        Ok(data.to_vec())
    }

    fn marshal_stable(&self, message: &Vec<u8>) -> Result<bytes::Bytes, CodecError> {
        self.marshal(message)
    }

    fn marshal_append(&self, buffer: &mut Vec<u8>, message: &Vec<u8>) -> Result<(), CodecError> {
        buffer.extend_from_slice(message);
        Ok(())
    }
}

/// Send one Cloud KMS gRPC request, and retry while the service starts.
///
/// localgcp opens its port before its gRPC handler answers. A short retry turns
/// that race into a wait. An `ALREADY_EXISTS` answer means that an earlier call
/// succeeded.
async fn grpc_call_retry(
    endpoint: &str,
    method: &str,
    request: Vec<u8>,
    poll: Duration,
    ctx: &Ctx,
) -> Result<Vec<u8>, DeploymentError> {
    let mut last = None;
    for _ in 0..40 {
        match grpc_call(endpoint, method, request.clone()).await {
            Ok(answer) => return Ok(answer),
            Err(error) => {
                if error.to_string().contains("ALREADY_EXISTS") {
                    return Ok(Vec::new());
                }
                last = Some(error);
                foundation_context::timer::sleep_for(poll, ctx).await;
            }
        }
    }
    Err(last.unwrap_or_else(|| {
        DeploymentError::Generic(format!("Cloud KMS gRPC {method} did not answer"))
    }))
}

/// Send one unary Cloud KMS gRPC request.
async fn grpc_call(
    endpoint: &str,
    method: &str,
    request: Vec<u8>,
) -> Result<Vec<u8>, DeploymentError> {
    let authority = endpoint.strip_prefix("http://").unwrap_or(endpoint);
    let transport: Arc<dyn Transport> = Arc::new(H2Transport::new());
    let url = format!("http://{authority}/{SERVICE}/{method}");
    let client = Client::<Vec<u8>, Vec<u8>>::new(
        transport,
        &url,
        ProcedureCodecs::only(RawCodec),
        ClientOptions::new()
            .with_grpc()
            .with_header(
                "authorization".to_string(),
                format!("Bearer {EMULATOR_TOKEN}"),
            )
            .with_timeout(Duration::from_secs(30)),
    )
    .map_err(|e| DeploymentError::Generic(format!("the Cloud KMS gRPC client: {e}")))?;
    let response = client
        .unary(RpcCtx::background(), Request::new(request))
        .await
        .map_err(|e| {
            let cause = e.current_context();
            DeploymentError::Generic(format!(
                "Cloud KMS gRPC {SERVICE}/{method}: {}: {}",
                cause.code(),
                cause.message()
            ))
        })?;
    Ok(response.msg)
}

/// Encode a protobuf varint.
// The mask keeps seven bits of `value`, so the cast cannot lose a bit that the
// encoding needs.
#[allow(clippy::cast_possible_truncation)]
fn put_varint(out: &mut Vec<u8>, mut value: u64) {
    while value >= 0x80 {
        out.push((value as u8) | 0x80);
        value >>= 7;
    }
    out.push(value as u8);
}

/// Encode a protobuf tag.
fn put_tag(out: &mut Vec<u8>, field: u32, wire: u32) {
    put_varint(out, (u64::from(field) << 3) | u64::from(wire));
}

/// Encode a length-delimited protobuf field.
fn put_bytes(out: &mut Vec<u8>, field: u32, bytes: &[u8]) {
    put_tag(out, field, 2);
    put_varint(
        out,
        u64::try_from(bytes.len()).expect("a protobuf message fits in u64"),
    );
    out.extend_from_slice(bytes);
}

/// Encode a varint protobuf field.
fn put_enum(out: &mut Vec<u8>, field: u32, value: u64) {
    put_tag(out, field, 0);
    put_varint(out, value);
}

/// The `CreateKeyRingRequest` bytes.
fn create_key_ring_request(parent: &str, key_ring_id: &str) -> Vec<u8> {
    let mut out = Vec::new();
    put_bytes(&mut out, 1, parent.as_bytes());
    put_bytes(&mut out, 2, key_ring_id.as_bytes());
    // `KeyRing` with no fields.
    put_bytes(&mut out, 3, &[]);
    out
}

/// The `CreateCryptoKeyRequest` bytes. The purpose is `ENCRYPT_DECRYPT`.
fn create_crypto_key_request(key_ring_name: &str, key_id: &str) -> Vec<u8> {
    // `CryptoKeyVersionTemplate.algorithm` is field 3; 1 is
    // `GOOGLE_SYMMETRIC_ENCRYPTION`.
    let mut template = Vec::new();
    put_enum(&mut template, 3, 1);
    // `CryptoKey.purpose` is field 3; 1 is `ENCRYPT_DECRYPT`.
    let mut key = Vec::new();
    put_enum(&mut key, 3, 1);
    // `CryptoKey.version_template` is field 11.
    put_bytes(&mut key, 11, &template);
    let mut out = Vec::new();
    put_bytes(&mut out, 1, key_ring_name.as_bytes());
    put_bytes(&mut out, 2, key_id.as_bytes());
    put_bytes(&mut out, 3, &key);
    out
}
