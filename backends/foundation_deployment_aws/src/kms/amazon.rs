//! The Amazon Web Services (AWS) key management service (KMS) test resource.
//!
//! WHY: The `AwsKmsBackend` needs a repeatable test. A test must not start
//! moto or make a key by hand.
//!
//! WHAT: [`AwsKmsDeployment`] starts moto (the emulator layer) or reaches the
//! real account (the live layer), makes two keys and returns a typed
//! deployment. [`Deployable::destroy`] removes the keys and the service again.
//!
//! HOW: moto runs as a Docker container. A key is made with a signed `SigV4`
//! `CreateKey` request, so the emulator and the real account use one path. The
//! credentials of the live layer come from the environment or from the AWS
//! command-line interface (CLI).

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use foundation_context::Ctx;
use foundation_db::core::state::FileStateStore;
use foundation_netio::shared::http::{SimpleHeader, Status};
use foundation_netio::{DynNetClient, PreparedRequestBuilder};
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use foundation_deployment::error::DeploymentError;
use foundation_deployment::provider_client::ProviderClient;
use foundation_deployment::providers::kms::KmsLayer;
use foundation_deployment::traits::{BoxFuture, Deployable};

use super::util::{free_port, read_error, read_text, run_process, wait_for_http};
use super::wire::{
    CreateKeyRequest, CreateKeyResponse, DescribeKeyRequest, DescribeKeyResponse,
    ErrorDiscriminator, KeyState, ScheduleKeyDeletionRequest, ScheduleKeyDeletionResponse,
    CREATE_KEY, DESCRIBE_KEY, INVALID_STATE_CODE, INVALID_STATE_STATUS, SCHEDULE_KEY_DELETION,
};

/// The default moto image, pinned by digest so a laptop run and a CI run use
/// the same bytes. It is the image of `ci/local-services/docker-compose.yml`.
const MOTO_IMAGE: &str =
    "motoserver/moto@sha256:344e076f31ad1f5ff1ec4492f741e7d42911d1c7a1ef9b1590f56c340b968513";

/// The default longest wait for moto to answer its health check, in seconds.
///
/// 60 s gives a cold container pull and start the same budget as the local
/// services compose file.
const READY_TIMEOUT_SECONDS: u64 = 60;

/// The default interval between readiness checks, in milliseconds.
const POLL_MILLISECONDS: u64 = 250;

/// A counter for the container name, so two deployments in one process differ.
static NEXT_CONTAINER: AtomicU64 = AtomicU64::new(0);

/// The AWS KMS test resource: the endpoint, the credentials and both keys.
pub struct AwsKmsTestResource {
    layer: KmsLayer,
    region: String,
    endpoint: String,
    access_key: Zeroizing<String>,
    secret_key: Zeroizing<String>,
    session_token: Option<Zeroizing<String>>,
    key_id: String,
    wrong_key_id: String,
}

impl std::fmt::Debug for AwsKmsTestResource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AwsKmsTestResource")
            .field("layer", &self.layer)
            .field("region", &self.region)
            .field("endpoint", &self.endpoint)
            .field("key_id", &self.key_id)
            .field("wrong_key_id", &self.wrong_key_id)
            .finish_non_exhaustive()
    }
}

impl AwsKmsTestResource {
    /// The layer of this deployment.
    #[must_use]
    pub fn layer(&self) -> KmsLayer {
        self.layer
    }

    /// The AWS region.
    #[must_use]
    pub fn region(&self) -> &str {
        &self.region
    }

    /// The KMS endpoint: the moto origin, or the regional real endpoint.
    #[must_use]
    pub fn endpoint(&self) -> &str {
        &self.endpoint
    }

    /// The access key identifier.
    #[must_use]
    pub fn access_key(&self) -> &str {
        self.access_key.as_str()
    }

    /// The secret access key. Never print it.
    #[must_use]
    pub fn secret_key(&self) -> &str {
        self.secret_key.as_str()
    }

    /// The session token, when the credentials are temporary.
    #[must_use]
    pub fn session_token(&self) -> Option<&str> {
        self.session_token.as_deref().map(String::as_str)
    }

    /// The key that the right sealer uses.
    #[must_use]
    pub fn key_id(&self) -> &str {
        &self.key_id
    }

    /// The key that the wrong sealer uses.
    #[must_use]
    pub fn wrong_key_id(&self) -> &str {
        &self.wrong_key_id
    }
}

/// A deployment of the AWS KMS test resource.
///
/// [`AwsKmsDeployment::emulator`] starts moto. [`AwsKmsDeployment::live`]
/// reaches the real account. Both make a right key and a wrong key.
#[derive(Clone)]
pub struct AwsKmsDeployment {
    layer: KmsLayer,
    region: String,
    image: String,
    port: Option<u16>,
    ready_timeout: Duration,
    poll: Duration,
    description: String,
    credentials: Option<Credentials>,
}

impl AwsKmsDeployment {
    /// A deployment against a local moto container in `region`.
    #[must_use]
    pub fn emulator(region: impl Into<String>) -> Self {
        Self::new(KmsLayer::Emulator, region)
    }

    /// A deployment against the real AWS account in `region`.
    #[must_use]
    pub fn live(region: impl Into<String>) -> Self {
        Self::new(KmsLayer::Live, region)
    }

    fn new(layer: KmsLayer, region: impl Into<String>) -> Self {
        Self {
            layer,
            region: region.into(),
            image: MOTO_IMAGE.to_string(),
            port: None,
            ready_timeout: Duration::from_secs(READY_TIMEOUT_SECONDS),
            poll: Duration::from_millis(POLL_MILLISECONDS),
            description: "ewe foundation KMS test key".to_string(),
            credentials: None,
        }
    }

    /// Use explicit live credentials for this deployment.
    #[must_use]
    pub fn with_live_credentials(
        mut self,
        access_key: Zeroizing<String>,
        secret_key: Zeroizing<String>,
        session_token: Option<Zeroizing<String>>,
    ) -> Self {
        self.credentials = Some(Credentials {
            access_key,
            secret_key,
            session_token,
        });
        self
    }

    fn live_credentials(&self) -> Result<Credentials, DeploymentError> {
        match &self.credentials {
            Some(credentials) => Ok(credentials.clone()),
            None => live_credentials(),
        }
    }

    /// Use another moto image.
    #[must_use]
    pub fn with_moto_image(mut self, image: impl Into<String>) -> Self {
        self.image = image.into();
        self
    }

    /// Use a fixed host port for moto. The default is a free port.
    #[must_use]
    pub fn with_moto_port(mut self, port: u16) -> Self {
        self.port = Some(port);
        self
    }

    /// Set the longest wait for moto to answer.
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

    /// Set the description of both keys.
    #[must_use]
    pub fn with_key_description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }

    /// The layer of this deployment.
    #[must_use]
    pub fn layer(&self) -> KmsLayer {
        self.layer
    }

    /// The regional endpoint of the real service.
    fn regional_endpoint(&self) -> String {
        format!("https://kms.{}.amazonaws.com", self.region)
    }

    async fn deploy_inner(
        &self,
        instance_id: usize,
        client: ProviderClient<FileStateStore>,
    ) -> Result<AwsKmsTestResource, DeploymentError> {
        let state_key = instance_id.to_string();
        let (endpoint, credentials, service, emulator_port) = match self.layer {
            KmsLayer::Emulator => {
                let port = match self.port {
                    Some(port) => port,
                    None => free_port()?,
                };
                let container = format!(
                    "ewe-kms-moto-{}-{}",
                    std::process::id(),
                    NEXT_CONTAINER.fetch_add(1, Ordering::Relaxed)
                );
                (
                    format!("http://127.0.0.1:{port}"),
                    test_credentials(),
                    Some(ServiceState::MotoUnconfirmed { container }),
                    Some(port),
                )
            }
            KmsLayer::Live => (
                self.regional_endpoint(),
                self.live_credentials()?,
                None,
                None,
            ),
        };
        let mut state = AwsKmsState {
            layer: layer_name(self.layer).into(),
            region: self.region.clone(),
            endpoint: endpoint.clone(),
            key_id: None,
            wrong_key_id: None,
            key_deletion_scheduled: false,
            wrong_key_deletion_scheduled: false,
            provisioning: Provisioning::KnownResources,
            service,
        };
        let reserved = self
            .store(&client)
            .store_typed_if_absent(&state_key, &state, &client.ctx)
            .await
            .map_err(|error| DeploymentError::StateFailed(error.to_string()))?;
        if !reserved {
            return Err(DeploymentError::StateFailed(
                "this AWS key deployment already has an ownership record".into(),
            ));
        }

        let (key_id, wrong_key_id) = match self
            .provision(&client, &state_key, &mut state, &credentials, emulator_port)
            .await
        {
            Ok(keys) => keys,
            Err(error) => {
                return Err(self
                    .fail_deployment(&client, &state_key, state, &credentials, error)
                    .await);
            }
        };

        Ok(AwsKmsTestResource {
            layer: self.layer,
            region: self.region.clone(),
            endpoint,
            access_key: credentials.access_key,
            secret_key: credentials.secret_key,
            session_token: credentials.session_token,
            key_id,
            wrong_key_id,
        })
    }

    async fn provision(
        &self,
        client: &ProviderClient<FileStateStore>,
        state_key: &str,
        state: &mut AwsKmsState,
        credentials: &Credentials,
        emulator_port: Option<u16>,
    ) -> Result<(String, String), DeploymentError> {
        if let (Some(port), Some(ServiceState::MotoUnconfirmed { container })) =
            (emulator_port, &state.service)
        {
            self.start_moto(container, port)?;
            state.service = Some(ServiceState::Moto {
                container: container.clone(),
            });
            self.save_deployment(client, state_key, state).await?;
            wait_for_http(
                &client.http_client,
                &format!("{}/moto-api/", state.endpoint),
                self.ready_timeout,
                self.poll,
                &client.ctx,
            )
            .await?;
        }

        let key_id = self
            .provision_key(
                client,
                state_key,
                state,
                credentials,
                Provisioning::FirstUnconfirmed,
            )
            .await?;
        state.key_id = Some(key_id.clone());
        let wrong_key_id = self
            .provision_key(
                client,
                state_key,
                state,
                credentials,
                Provisioning::SecondUnconfirmed,
            )
            .await?;
        if owned_key_id(&key_id, &self.region) == owned_key_id(&wrong_key_id, &self.region) {
            return Err(DeploymentError::Generic(
                "the second CreateKey answer identifies the first key".into(),
            ));
        }
        state.wrong_key_id = Some(wrong_key_id.clone());
        state.provisioning = Provisioning::Ready;
        if let Err(error) = self.save_deployment(client, state_key, state).await {
            state.provisioning = Provisioning::KnownResources;
            return Err(error);
        }
        Ok((key_id, wrong_key_id))
    }

    async fn provision_key(
        &self,
        client: &ProviderClient<FileStateStore>,
        state_key: &str,
        state: &mut AwsKmsState,
        credentials: &Credentials,
        pending: Provisioning,
    ) -> Result<String, DeploymentError> {
        state.provisioning = pending;
        if let Err(error) = self.save_deployment(client, state_key, state).await {
            state.provisioning = Provisioning::KnownResources;
            return Err(error);
        }
        match self
            .create_key(
                &client.http_client,
                &state.endpoint,
                credentials,
                &client.ctx,
            )
            .await
        {
            Ok(id) => Ok(id),
            Err(failure) => {
                if !failure.unconfirmed {
                    state.provisioning = Provisioning::KnownResources;
                }
                Err(failure.error)
            }
        }
    }

    async fn save_deployment(
        &self,
        client: &ProviderClient<FileStateStore>,
        state_key: &str,
        state: &AwsKmsState,
    ) -> Result<(), DeploymentError> {
        self.store(client)
            .store_typed(state_key, state, &client.ctx)
            .await
            .map_err(|error| DeploymentError::StateFailed(error.to_string()))
    }

    async fn fail_deployment(
        &self,
        client: &ProviderClient<FileStateStore>,
        state_key: &str,
        state: AwsKmsState,
        credentials: &Credentials,
        original: DeploymentError,
    ) -> DeploymentError {
        match self
            .cleanup_record(client, state_key, state, Some(credentials))
            .await
        {
            Ok(()) => original,
            Err(cleanup) => DeploymentError::Generic(format!("{original}. Rollback: {cleanup}")),
        }
    }

    async fn destroy_inner(
        &self,
        instance_id: usize,
        client: ProviderClient<FileStateStore>,
    ) -> Result<(), DeploymentError> {
        let key = instance_id.to_string();
        let state = self
            .store(&client)
            .get_typed(&key)
            .await
            .map_err(|error| DeploymentError::StateFailed(error.to_string()))?;
        if let Some(state) = state {
            self.cleanup_record(&client, &key, state, None).await?;
        }
        Ok(())
    }

    async fn cleanup_record(
        &self,
        client: &ProviderClient<FileStateStore>,
        state_key: &str,
        mut state: AwsKmsState,
        supplied: Option<&Credentials>,
    ) -> Result<(), DeploymentError> {
        if state.layer != layer_name(self.layer) || state.region != self.region {
            return Err(DeploymentError::StateFailed(
                "the saved layer or AWS region does not match this deployment".into(),
            ));
        }
        let mut failures = Vec::new();
        match (&state.service, self.layer) {
            (Some(service), KmsLayer::Emulator) => match Self::stop_service(service) {
                Ok(()) => state.service = Some(ServiceState::MotoStopped),
                Err(error) => failures.push(error.to_string()),
            },
            (None, KmsLayer::Live) if state.endpoint == self.regional_endpoint() => {
                self.validate_keys(&state)?;
                let keys = [
                    (state.key_id.as_deref(), &mut state.key_deletion_scheduled),
                    (
                        state.wrong_key_id.as_deref(),
                        &mut state.wrong_key_deletion_scheduled,
                    ),
                ];
                if keys
                    .iter()
                    .any(|(id, scheduled)| id.is_some() && !**scheduled)
                {
                    let resolved;
                    let credentials = match supplied {
                        Some(credentials) => credentials,
                        None => {
                            resolved = self.live_credentials()?;
                            &resolved
                        }
                    };
                    for (key_id, scheduled) in keys {
                        let Some(key_id) = key_id.filter(|_| !*scheduled) else {
                            continue;
                        };
                        match self
                            .schedule_deletion(
                                &client.http_client,
                                &state.endpoint,
                                credentials,
                                key_id,
                                &client.ctx,
                            )
                            .await
                        {
                            Ok(()) => *scheduled = true,
                            Err(error) => failures.push(format!("{key_id}: {error}")),
                        }
                    }
                }
                match state.provisioning {
                    Provisioning::FirstUnconfirmed => {
                        failures.push("creation of the first AWS key is unconfirmed".into());
                    }
                    Provisioning::SecondUnconfirmed => {
                        failures.push("creation of the second AWS key is unconfirmed".into());
                    }
                    Provisioning::Ready | Provisioning::KnownResources => {}
                }
            }
            _ => {
                return Err(DeploymentError::StateFailed(
                    "the saved service or endpoint does not match this deployment".into(),
                ));
            }
        }

        if failures.is_empty() {
            match self.store(client).remove(state_key).await {
                Ok(()) => return Ok(()),
                Err(error) => {
                    failures.push(format!("remove the completed cleanup record: {error}"))
                }
            }
        }

        if let Err(error) = self.save_deployment(client, state_key, &state).await {
            failures.push(format!(
                "save cleanup state for keys {:?} and {:?}: {error}",
                state.key_id, state.wrong_key_id
            ));
        }
        Err(DeploymentError::Generic(failures.join("\n")))
    }

    fn validate_keys(&self, state: &AwsKmsState) -> Result<(), DeploymentError> {
        let first = state
            .key_id
            .as_deref()
            .and_then(|id| owned_key_id(id, &self.region));
        let second = state
            .wrong_key_id
            .as_deref()
            .and_then(|id| owned_key_id(id, &self.region));
        let phase_is_valid = match state.provisioning {
            Provisioning::Ready => first.is_some() && second.is_some(),
            Provisioning::KnownResources => true,
            Provisioning::FirstUnconfirmed => first.is_none() && second.is_none(),
            Provisioning::SecondUnconfirmed => first.is_some() && second.is_none(),
        };
        if !phase_is_valid
            || first.is_some_and(|id| second == Some(id))
            || (first.is_none() && (state.key_id.is_some() || state.key_deletion_scheduled))
            || (second.is_none()
                && (state.wrong_key_id.is_some() || state.wrong_key_deletion_scheduled))
        {
            return Err(DeploymentError::StateFailed(
                "the saved deployment has invalid AWS key ownership".into(),
            ));
        }
        Ok(())
    }

    fn start_moto(&self, container: &str, port: u16) -> Result<(), DeploymentError> {
        let args = vec![
            "run".to_string(),
            "-d".to_string(),
            "--rm".to_string(),
            "--name".to_string(),
            container.to_string(),
            "-p".to_string(),
            format!("{port}:5000"),
            self.image.clone(),
        ];
        let started = run_process("docker", &args)?;
        if !started.status.success() {
            return Err(DeploymentError::ProcessFailed {
                command: format!("docker {}", args.join(" ")),
                exit_code: started.status.code(),
                stdout: String::from_utf8_lossy(&started.stdout).into_owned(),
                stderr: String::from_utf8_lossy(&started.stderr).into_owned(),
            });
        }
        Ok(())
    }

    fn stop_service(service: &ServiceState) -> Result<(), DeploymentError> {
        match service {
            ServiceState::MotoUnconfirmed { container } => Err(DeploymentError::StateFailed(
                format!("emulator launch is unconfirmed for {container}"),
            )),
            ServiceState::MotoStopped => Ok(()),
            ServiceState::Moto { container } => {
                let output = run_process(
                    "docker",
                    &["rm".to_string(), "-f".to_string(), container.clone()],
                )?;
                if output.status.success() {
                    Ok(())
                } else {
                    Err(DeploymentError::ProcessFailed {
                        command: format!("docker rm -f {container}"),
                        exit_code: output.status.code(),
                        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
                        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
                    })
                }
            }
        }
    }

    async fn create_key(
        &self,
        http: &DynNetClient,
        endpoint: &str,
        credentials: &Credentials,
        ctx: &Ctx,
    ) -> Result<String, CreateKeyFailure> {
        let body = request_json(&CreateKeyRequest {
            description: Some(self.description.clone()),
        })
        .map_err(CreateKeyFailure::not_created)?;
        let answer = aws_request(
            http,
            endpoint,
            &self.region,
            credentials,
            CREATE_KEY,
            &body,
            ctx,
        )
        .await
        .map_err(CreateKeyFailure::unconfirmed)?;
        let rejected = (400..500).contains(&answer.status);
        let answer = answer.success().map_err(|error| CreateKeyFailure {
            error,
            unconfirmed: !rejected,
        })?;
        let answer: CreateKeyResponse =
            response_json(CREATE_KEY, &answer).map_err(CreateKeyFailure::unconfirmed)?;
        let metadata = answer.key_metadata.ok_or_else(|| {
            CreateKeyFailure::unconfirmed(DeploymentError::Generic(
                "the CreateKey answer has no key metadata".into(),
            ))
        })?;
        let key_id = metadata.arn.unwrap_or(metadata.key_id);
        if owned_key_id(&key_id, &self.region).is_none() {
            return Err(CreateKeyFailure::unconfirmed(DeploymentError::Generic(
                "the CreateKey answer has an invalid key identifier".into(),
            )));
        }
        Ok(key_id)
    }

    async fn schedule_deletion(
        &self,
        http: &DynNetClient,
        endpoint: &str,
        credentials: &Credentials,
        key_id: &str,
        ctx: &Ctx,
    ) -> Result<(), DeploymentError> {
        let expected = owned_key_id(key_id, &self.region).ok_or_else(|| {
            DeploymentError::StateFailed("the saved AWS key identifier is invalid".into())
        })?;
        let body = request_json(&ScheduleKeyDeletionRequest {
            key_id: key_id.into(),
            pending_window_in_days: Some(7),
        })?;
        let answer = aws_request(
            http,
            endpoint,
            &self.region,
            credentials,
            SCHEDULE_KEY_DELETION,
            &body,
            ctx,
        )
        .await?;
        if !answer.invalid_state() {
            let response: ScheduleKeyDeletionResponse =
                response_json(SCHEDULE_KEY_DELETION, &answer.success()?)?;
            let returned = response
                .key_id
                .as_deref()
                .and_then(|id| owned_key_id(id, &self.region));
            if returned != Some(expected)
                || response.key_state.is_some_and(|state| {
                    !matches!(
                        state,
                        KeyState::PendingDeletion | KeyState::PendingReplicaDeletion
                    )
                })
            {
                return Err(DeploymentError::Generic(
                    "the ScheduleKeyDeletion answer does not confirm the owned key".into(),
                ));
            }
            return Ok(());
        }

        let original = answer.error();
        let checked = self
            .describe_key_state(http, endpoint, credentials, key_id, expected, ctx)
            .await
            .map_err(|error| {
                DeploymentError::Generic(format!("{original}. Check the key state: {error}"))
            })?;
        if matches!(
            checked,
            Some(KeyState::PendingDeletion | KeyState::PendingReplicaDeletion)
        ) {
            Ok(())
        } else {
            Err(original)
        }
    }

    async fn describe_key_state(
        &self,
        http: &DynNetClient,
        endpoint: &str,
        credentials: &Credentials,
        key_id: &str,
        expected: &str,
        ctx: &Ctx,
    ) -> Result<Option<KeyState>, DeploymentError> {
        let body = request_json(&DescribeKeyRequest {
            key_id: key_id.into(),
        })?;
        let answer = aws_request(
            http,
            endpoint,
            &self.region,
            credentials,
            DESCRIBE_KEY,
            &body,
            ctx,
        )
        .await?
        .success()?;
        let response: DescribeKeyResponse = response_json(DESCRIBE_KEY, &answer)?;
        let metadata = response.key_metadata.ok_or_else(|| {
            DeploymentError::Generic("the DescribeKey answer has no key metadata".into())
        })?;
        if metadata.key_id != expected
            || metadata
                .arn
                .as_deref()
                .is_some_and(|arn| owned_key_id(arn, &self.region) != Some(expected))
        {
            return Err(DeploymentError::Generic(
                "the DescribeKey answer identifies a different key".into(),
            ));
        }
        Ok(metadata.key_state)
    }
}

impl Deployable for AwsKmsDeployment {
    const NAMESPACE: &'static str = "aws/kms/test-resource";

    type DeployOutput = AwsKmsTestResource;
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

/// The state that a deploy records for its destroy.
#[derive(Debug, Serialize, Deserialize)]
struct AwsKmsState {
    layer: String,
    region: String,
    endpoint: String,
    key_id: Option<String>,
    wrong_key_id: Option<String>,
    #[serde(default)]
    key_deletion_scheduled: bool,
    #[serde(default)]
    wrong_key_deletion_scheduled: bool,
    #[serde(default)]
    provisioning: Provisioning,
    service: Option<ServiceState>,
}

/// How the emulator runs, so a later destroy can stop it.
#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "kind")]
enum ServiceState {
    /// A moto container with a name.
    Moto {
        container: String,
    },
    /// A requested launch whose result did not confirm ownership.
    MotoUnconfirmed {
        container: String,
    },
    MotoStopped,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Provisioning {
    #[default]
    Ready,
    KnownResources,
    FirstUnconfirmed,
    SecondUnconfirmed,
}

struct CreateKeyFailure {
    error: DeploymentError,
    unconfirmed: bool,
}

impl CreateKeyFailure {
    fn not_created(error: DeploymentError) -> Self {
        Self {
            error,
            unconfirmed: false,
        }
    }

    fn unconfirmed(error: DeploymentError) -> Self {
        Self {
            error,
            unconfirmed: true,
        }
    }
}

/// The layer as state text.
fn layer_name(layer: KmsLayer) -> &'static str {
    match layer {
        KmsLayer::Emulator => "emulator",
        KmsLayer::Live => "live",
    }
}

/// The credentials that moto accepts. They are not secrets.
fn test_credentials() -> Credentials {
    Credentials {
        access_key: Zeroizing::new("test".to_string()),
        secret_key: Zeroizing::new("test".to_string()),
        session_token: None,
    }
}

/// The credentials of the real account: the environment first, then the AWS
/// command-line interface (CLI).
///
/// The CLI call is `aws configure export-credentials --format env`, which
/// resolves a role or a profile to the three values. A value is never printed.
fn live_credentials() -> Result<Credentials, DeploymentError> {
    if let (Ok(access_key), Ok(secret_key)) = (
        std::env::var("AWS_ACCESS_KEY_ID"),
        std::env::var("AWS_SECRET_ACCESS_KEY"),
    ) {
        if !access_key.trim().is_empty() && !secret_key.trim().is_empty() {
            return Ok(Credentials {
                access_key: Zeroizing::new(access_key),
                secret_key: Zeroizing::new(secret_key),
                session_token: std::env::var("AWS_SESSION_TOKEN").ok().map(Zeroizing::new),
            });
        }
    }
    let output = run_process(
        "aws",
        &[
            "configure".to_string(),
            "export-credentials".to_string(),
            "--format".to_string(),
            "env".to_string(),
        ],
    )?;
    if !output.status.success() {
        return Err(DeploymentError::ProcessFailed {
            command: "aws configure export-credentials".to_string(),
            exit_code: output.status.code(),
            stdout: String::new(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        });
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let (mut access_key, mut secret_key, mut session_token) = (None, None, None);
    for line in text.lines() {
        let Some(rest) = line.trim().strip_prefix("export ") else {
            continue;
        };
        let Some((name, value)) = rest.split_once('=') else {
            continue;
        };
        let value = value.trim().trim_matches(['"', '\'']);
        match name {
            "AWS_ACCESS_KEY_ID" => access_key = Some(Zeroizing::new(value.to_string())),
            "AWS_SECRET_ACCESS_KEY" => secret_key = Some(Zeroizing::new(value.to_string())),
            "AWS_SESSION_TOKEN" => session_token = Some(Zeroizing::new(value.to_string())),
            _ => {}
        }
    }
    let (Some(access_key), Some(secret_key)) = (access_key, secret_key) else {
        return Err(DeploymentError::Generic(
            "the AWS CLI returned no access key pair".to_string(),
        ));
    };
    Ok(Credentials {
        access_key,
        secret_key,
        session_token,
    })
}

/// One pair of AWS credentials.
#[derive(Clone)]
struct Credentials {
    access_key: Zeroizing<String>,
    secret_key: Zeroizing<String>,
    session_token: Option<Zeroizing<String>>,
}

/// Read the key ID from a plain identifier or a key ARN in this region.
fn owned_key_id<'a>(value: &'a str, region: &str) -> Option<&'a str> {
    let fields: Vec<_> = value.splitn(6, ':').collect();
    let id = match fields.as_slice() {
        [id] => *id,
        ["arn", partition, "kms", key_region, account, resource]
            if partition.starts_with("aws")
                && *key_region == region
                && account.len() == 12
                && account.bytes().all(|byte| byte.is_ascii_digit()) =>
        {
            resource.strip_prefix("key/")?
        }
        _ => return None,
    };
    if let Some(hex) = id.strip_prefix("mrk-") {
        return (hex.len() == 32 && hex.bytes().all(|byte| byte.is_ascii_hexdigit())).then_some(id);
    }
    let mut groups = id.split('-');
    let valid = [8, 4, 4, 4, 12].into_iter().all(|size| {
        groups.next().is_some_and(|group| {
            group.len() == size && group.bytes().all(|byte| byte.is_ascii_hexdigit())
        })
    });
    (valid && groups.next().is_none()).then_some(id)
}

fn request_json(request: &impl Serialize) -> Result<String, DeploymentError> {
    serde_json::to_string(request)
        .map_err(|error| DeploymentError::Generic(format!("the AWS KMS request: {error}")))
}

fn response_json<T: serde::de::DeserializeOwned>(
    operation: &str,
    answer: &str,
) -> Result<T, DeploymentError> {
    serde_json::from_str(answer)
        .map_err(|error| DeploymentError::Generic(format!("the {operation} answer: {error}")))
}

struct AwsKmsAnswer {
    status: usize,
    body: String,
    error_headers: Vec<String>,
}

impl AwsKmsAnswer {
    fn invalid_state(&self) -> bool {
        // The AWS API reference lists Bad Request. The Smithy model lists Conflict.
        let bad_request: usize = Status::BadRequest.into();
        if self.status != INVALID_STATE_STATUS && self.status != bad_request {
            return false;
        }
        let body = serde_json::from_str::<ErrorDiscriminator>(&self.body).ok();
        let mut kinds = self
            .error_headers
            .iter()
            .map(String::as_str)
            .chain(body.as_ref().and_then(|error| error.shape_type.as_deref()))
            .chain(body.as_ref().and_then(|error| error.code.as_deref()))
            .peekable();
        kinds.peek().is_some()
            && kinds.all(|kind| {
                let code = kind.split_once(':').map_or(kind, |(name, _)| name);
                code.split_once('#').map_or(code, |(_, name)| name) == INVALID_STATE_CODE
            })
    }

    fn error(&self) -> DeploymentError {
        DeploymentError::Generic(format!(
            "the KMS answered HTTP {}: {}",
            self.status,
            self.body.trim_end_matches('\n')
        ))
    }

    fn success(self) -> Result<String, DeploymentError> {
        if (200..=299).contains(&self.status) {
            Ok(self.body)
        } else {
            Err(self.error())
        }
    }
}

/// Send one signed AWS KMS JSON request and read its answer.

async fn aws_request(
    http: &DynNetClient,
    endpoint: &str,
    region: &str,
    credentials: &Credentials,
    target: &str,
    body: &str,
    ctx: &Ctx,
) -> Result<AwsKmsAnswer, DeploymentError> {
    let uri = foundation_core::url::Uri::parse(endpoint)
        .map_err(|e| DeploymentError::Generic(format!("the AWS KMS endpoint {endpoint}: {e}")))?;
    let host_name = uri
        .host_str()
        .ok_or_else(|| DeploymentError::Generic("the AWS KMS endpoint has no host".to_string()))?;
    let host = match uri.port() {
        Some(port) => format!("{host_name}:{port}"),
        None => host_name,
    };
    let url = format!("{}/", endpoint.trim_end_matches('/'));
    let now: chrono::DateTime<chrono::Utc> = ctx.clock().wall_now().into();
    let content_type = "application/x-amz-json-1.1";
    let signed = foundation_infracore::signer::sign(
        &foundation_infracore::signer::SigV4 {
            service: "kms",
            region,
            host: &host,
            method: "POST",
            path: "/",
            query: "",
            headers: &[("content-type", content_type), ("x-amz-target", target)],
            body: body.as_bytes(),
            timestamp: now,
        },
        &foundation_infracore::signer::Credentials {
            access_key: credentials.access_key.as_str(),
            secret_key: credentials.secret_key.as_str(),
            session_token: credentials.session_token.as_deref().map(String::as_str),
        },
    )
    .map_err(|e| DeploymentError::Generic(format!("the AWS KMS signature: {e}")))?;

    let mut request = PreparedRequestBuilder::post(&url)?
        .header("Content-Type".to_string(), content_type)
        .header("X-Amz-Date".to_string(), signed.amz_date)
        .header("X-Amz-Target".to_string(), target.to_string())
        .header("Authorization".to_string(), signed.authorization)
        .body_text(body);
    if let Some(token) = &credentials.session_token {
        request = request.header("X-Amz-Security-Token".to_string(), token.as_str());
    }
    let response = http.send_async(request.build()).await?;
    let status: usize = response.get_status().into();
    let error_headers = response
        .get_headers_ref()
        .get(&SimpleHeader::custom("X-Amzn-Errortype"))
        .cloned()
        .unwrap_or_default();
    let body = response.take_async_body();
    let body = if (200..=299).contains(&status) {
        read_text(body).await?
    } else {
        read_error(body).await
    };
    Ok(AwsKmsAnswer {
        status,
        body,
        error_headers,
    })
}
