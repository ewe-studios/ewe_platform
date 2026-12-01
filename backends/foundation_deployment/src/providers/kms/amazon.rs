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
use foundation_netio::{DynNetClient, PreparedRequestBuilder};
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use crate::error::DeploymentError;
use crate::provider_client::ProviderClient;
use crate::traits::{BoxFuture, Deployable};

use super::util::{free_port, hex_lower, read_error, read_text, run_process, wait_for_http};
use super::KmsLayer;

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
        let ctx = client.ctx.clone();
        let store = self.store(&client);
        let (endpoint, credentials, service) = match self.layer {
            KmsLayer::Emulator => {
                let (endpoint, credentials, container) =
                    self.start_moto(&client.http_client, &ctx).await?;
                (endpoint, credentials, Some(ServiceState::Moto { container }))
            }
            KmsLayer::Live => (
                self.regional_endpoint(),
                live_credentials()?,
                None::<ServiceState>,
            ),
        };

        let key_id = match self
            .create_key(&client.http_client, &endpoint, &credentials, &ctx)
            .await
        {
            Ok(key) => key,
            Err(error) => {
                if let Some(service) = &service {
                    let _ = self.stop_service(service);
                }
                return Err(error);
            }
        };
        let wrong_key_id = match self
            .create_key(&client.http_client, &endpoint, &credentials, &ctx)
            .await
        {
            Ok(key) => key,
            Err(error) => {
                if let Some(service) = &service {
                    let _ = self.stop_service(service);
                } else {
                    let _ = self
                        .schedule_deletion(&client.http_client, &endpoint, &credentials, &key_id, &ctx)
                        .await;
                }
                return Err(error);
            }
        };

        let state = AwsKmsState {
            layer: layer_name(self.layer).to_string(),
            region: self.region.clone(),
            endpoint: endpoint.clone(),
            key_id: key_id.clone(),
            wrong_key_id: wrong_key_id.clone(),
            service,
        };
        store
            .store_typed(&instance_id.to_string(), &state, &ctx)
            .await
            .map_err(|e| DeploymentError::StateFailed(e.to_string()))?;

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

    async fn destroy_inner(
        &self,
        instance_id: usize,
        client: ProviderClient<FileStateStore>,
    ) -> Result<(), DeploymentError> {
        let ctx = client.ctx.clone();
        let store = self.store(&client);
        let key = instance_id.to_string();
        let state: Option<AwsKmsState> = store
            .get_typed(&key)
            .await
            .map_err(|e| DeploymentError::StateFailed(e.to_string()))?;
        let Some(state) = state else {
            return Ok(());
        };
        if let Some(service) = &state.service {
            self.stop_service(service)?;
        } else {
            let credentials = live_credentials()?;
            let http = &client.http_client;
            self.schedule_deletion(http, &state.endpoint, &credentials, &state.key_id, &ctx)
                .await?;
            self.schedule_deletion(
                http,
                &state.endpoint,
                &credentials,
                &state.wrong_key_id,
                &ctx,
            )
            .await?;
        }
        store
            .remove(&key)
            .await
            .map_err(|e| DeploymentError::StateFailed(e.to_string()))?;
        Ok(())
    }

    async fn start_moto(
        &self,
        http: &DynNetClient,
        ctx: &Ctx,
    ) -> Result<(String, Credentials, String), DeploymentError> {
        let port = match self.port {
            Some(port) => port,
            None => free_port()?,
        };
        let container = format!(
            "ewe-kms-moto-{}-{}",
            std::process::id(),
            NEXT_CONTAINER.fetch_add(1, Ordering::Relaxed)
        );
        let args = vec![
            "run".to_string(),
            "-d".to_string(),
            "--rm".to_string(),
            "--name".to_string(),
            container.clone(),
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
        let endpoint = format!("http://127.0.0.1:{port}");
        let ready = wait_for_http(
            http,
            &format!("{endpoint}/moto-api/"),
            self.ready_timeout,
            self.poll,
            ctx,
        )
        .await;
        if let Err(error) = ready {
            let _ = run_process(
                "docker",
                &["rm".to_string(), "-f".to_string(), container.clone()],
            );
            return Err(error);
        }
        Ok((endpoint, test_credentials(), container))
    }

    fn stop_service(&self, service: &ServiceState) -> Result<(), DeploymentError> {
        match service {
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
    ) -> Result<String, DeploymentError> {
        let body = serde_json::json!({ "Description": self.description }).to_string();
        let answer = aws_request(
            http,
            endpoint,
            &self.region,
            credentials,
            "TrentService.CreateKey",
            &body,
            ctx,
        )
        .await?;
        let value: serde_json::Value = serde_json::from_str(&answer)
            .map_err(|e| DeploymentError::Generic(format!("the CreateKey answer: {e}")))?;
        let metadata = value
            .get("KeyMetadata")
            .ok_or_else(|| DeploymentError::Generic("the CreateKey answer has no metadata".into()))?;
        for field in ["Arn", "KeyId"] {
            if let Some(text) = metadata.get(field).and_then(serde_json::Value::as_str) {
                return Ok(text.to_string());
            }
        }
        Err(DeploymentError::Generic(
            "the CreateKey answer has no key identifier".to_string(),
        ))
    }

    async fn schedule_deletion(
        &self,
        http: &DynNetClient,
        endpoint: &str,
        credentials: &Credentials,
        key_id: &str,
        ctx: &Ctx,
    ) -> Result<(), DeploymentError> {
        let body = serde_json::json!({
            "KeyId": key_id,
            "PendingWindowInDays": 7,
        })
        .to_string();
        aws_request(
            http,
            endpoint,
            &self.region,
            credentials,
            "TrentService.ScheduleKeyDeletion",
            &body,
            ctx,
        )
        .await
        .map(|_| ())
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
    key_id: String,
    wrong_key_id: String,
    service: Option<ServiceState>,
}

/// How the emulator runs, so a later destroy can stop it.
#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "kind")]
enum ServiceState {
    /// A moto container with a name.
    Moto { container: String },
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
struct Credentials {
    access_key: Zeroizing<String>,
    secret_key: Zeroizing<String>,
    session_token: Option<Zeroizing<String>>,
}

/// Send one signed AWS KMS JSON request and return a 2xx answer.
async fn aws_request(
    http: &DynNetClient,
    endpoint: &str,
    region: &str,
    credentials: &Credentials,
    target: &str,
    body: &str,
    ctx: &Ctx,
) -> Result<String, DeploymentError> {
    use sha2::Digest as _;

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
    let amz_date = now.format("%Y%m%dT%H%M%SZ").to_string();
    let date = now.format("%Y%m%d").to_string();
    let content_type = "application/x-amz-json-1.1";

    let mut signed = vec![
        ("content-type", content_type.to_string()),
        ("host", host),
        ("x-amz-date", amz_date.clone()),
    ];
    if let Some(token) = &credentials.session_token {
        signed.push(("x-amz-security-token", token.as_str().to_string()));
    }
    signed.push(("x-amz-target", target.to_string()));
    let canonical_headers = signed
        .iter()
        .map(|(name, value)| format!("{name}:{value}\n"))
        .collect::<String>();
    let signed_headers = signed
        .iter()
        .map(|(name, _)| *name)
        .collect::<Vec<_>>()
        .join(";");
    let payload_hash = hex_lower(&sha2::Sha256::digest(body.as_bytes()));
    let canonical_request =
        format!("POST\n/\n\n{canonical_headers}\n{signed_headers}\n{payload_hash}");
    let scope = format!("{date}/{region}/kms/aws4_request");
    let string_to_sign = format!(
        "AWS4-HMAC-SHA256\n{amz_date}\n{scope}\n{}",
        hex_lower(&sha2::Sha256::digest(canonical_request.as_bytes()))
    );
    let signature = signature(credentials.secret_key.as_str(), &date, region, &string_to_sign);
    let authorization = format!(
        "AWS4-HMAC-SHA256 Credential={}/{scope}, SignedHeaders={signed_headers}, Signature={signature}",
        credentials.access_key.as_str()
    );

    let mut request = PreparedRequestBuilder::post(&url)?
        .header("Content-Type".to_string(), content_type)
        .header("X-Amz-Date".to_string(), amz_date)
        .header("X-Amz-Target".to_string(), target.to_string())
        .header("Authorization".to_string(), authorization)
        .body_text(body);
    if let Some(token) = &credentials.session_token {
        request = request.header("X-Amz-Security-Token".to_string(), token.as_str());
    }
    let mut response = http.send_async(request.build()).await?;
    let status: usize = response.get_status().into();
    let body = response.take_async_body();
    if (200..=299).contains(&status) {
        read_text(body).await
    } else {
        let text = read_error(body).await;
        Err(DeploymentError::Generic(format!(
            "the KMS answered HTTP {status}: {}",
            text.trim_end_matches('\n')
        )))
    }
}

/// The `SigV4` signature of a string-to-sign.
fn signature(secret_key: &str, date: &str, region: &str, string_to_sign: &str) -> String {
    use hmac::{Hmac, KeyInit as _, Mac as _};
    use sha2::Sha256;

    type HmacSha256 = Hmac<Sha256>;
    let hmac = |key: &[u8], data: &[u8]| -> Vec<u8> {
        let mut mac = HmacSha256::new_from_slice(key).expect("HMAC takes any key length");
        mac.update(data);
        mac.finalize().into_bytes().to_vec()
    };
    let k_date = hmac(format!("AWS4{secret_key}").as_bytes(), date.as_bytes());
    let k_region = hmac(&k_date, region.as_bytes());
    let k_service = hmac(&k_region, b"kms");
    let k_signing = hmac(&k_service, b"aws4_request");
    hex_lower(&hmac(&k_signing, string_to_sign.as_bytes()))
}
