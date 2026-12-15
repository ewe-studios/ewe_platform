//! Managed HTTPS identity and signed host enrollment.

#![allow(
    unused_variables,
    reason = "the service macro generates default handlers that ignore their parameters"
)]

use std::path::Path;
use std::sync::Arc;

use foundation_auth::fingerprint::public_fingerprint;
use foundation_auth::mtls::server_config_optional_mutual;
use foundation_auth::pki::{CaConfig, CaKey, CertificateAuthority, KeyAlgorithm, ServerIdentity};
use foundation_auth::secret::{
    DecodeLimits, SecretDomain, SecretIssuer, SecretRequest, SecretVerifier, SignedSecret,
    SigningKey, VerifyPolicy,
};
use foundation_auth::trust::{
    SqlTrustStore, TrustConfig, TrustFuture, TrustedClient, TrustedClients,
};
use foundation_compact::Duration;
use foundation_connectrpc::{service, ConnectError, ConnectResult, Request, Response, RpcCtx};
use foundation_context::Ctx;
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_nativeapis::shared::vfs::{VfsError, VfsFileType};
use foundation_netio::native::ssl::rustls::ServerConfig;
use serde::{Deserialize, Serialize};

use crate::host_client::{FileHostRegistry, HostIdentity};
use crate::native::storage::NativeDeploymentStore;
use crate::project_deploy::RegistryFiles;
use crate::shared::limits::SandboxLimits;
use crate::shared::Secret;
use foundation_storage::DeploymentStore;

const DOMAIN: SecretDomain = SecretDomain("ewe.sandbox.enroll");
const DIRECTORY: &str = "/sandbox-enrollment";
const RECORD: &str = "identity.toml";

/// Why the managed identity or enrollment fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnrollmentError {
    /// The host address does not name a single HTTPS service.
    Endpoint,
    /// The enrollment secret is invalid, expired, revoked or spent.
    Invite,
    /// The client name, certificate request or nonce is invalid.
    Client,
    /// Host identity, key material or trust storage is unavailable.
    Storage,
    /// The saved enrollment identity differs from the configured native host.
    IdentityMismatch,
}

impl std::fmt::Display for EnrollmentError {
    fn fmt(&self, output: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        output.write_str(match self {
            Self::Endpoint => "the enrollment endpoint must be the configured HTTPS origin",
            Self::Invite => "the enrollment secret is invalid, expired, revoked or spent",
            Self::Client => "the enrollment client details are invalid",
            Self::Storage => "the managed identity or trust storage is unavailable",
            Self::IdentityMismatch => {
                "the saved enrollment identity differs from the configured native host"
            }
        })
    }
}

impl std::error::Error for EnrollmentError {}

/// The policy of a managed listener.
#[derive(Debug, Clone)]
pub struct EnrollmentConfig {
    /// Longest invitation lifetime. Default 24 hours, as in kubeadm.
    pub invite_lifetime: Duration,
    /// Server certificate lifetime. Default 90 days.
    pub server_cert_lifetime: Duration,
    /// Client certificate lifetime. Default 30 days.
    pub client_cert_lifetime: Duration,
    /// Limits for the credential store and the certificate request.
    pub limits: SandboxLimits,
}

impl Default for EnrollmentConfig {
    fn default() -> Self {
        Self {
            invite_lifetime: VerifyPolicy::enroll().max_validity,
            server_cert_lifetime: Duration::from_hours(90 * 24),
            client_cert_lifetime: foundation_auth::pki::DEFAULT_CLIENT_LIFETIME,
            limits: SandboxLimits::default(),
        }
    }
}

/// A signed invitation and the server identity that it specifies.
pub struct EnrollmentInvite {
    /// The HTTPS origin for enrollment and sandbox operations.
    pub endpoint: String,
    /// The server certificate fingerprint used for enrollment.
    pub tls_fingerprint_sha256: String,
    /// The saved control plane identity.
    pub identity: HostIdentity,
    /// The original secret. Keep its encoded form private.
    pub secret: SignedSecret,
}

impl EnrollmentInvite {
    /// Check the signature, time window, endpoint and certificate fingerprint.
    ///
    /// # Errors
    /// Returns an error when the signed invitation is invalid.
    pub fn verify(encoded: &str, ctx: &Ctx) -> Result<Self, EnrollmentError> {
        let secret = SignedSecret::decode(encoded, &DecodeLimits::default())
            .map_err(|_| EnrollmentError::Invite)?;
        let endpoint = secret
            .audience()
            .ok_or(EnrollmentError::Invite)?
            .to_string();
        https_origin(&endpoint)?;
        let policy = invite_policy(
            endpoint.clone(),
            EnrollmentConfig::default().invite_lifetime,
        );
        let verifier =
            SecretVerifier::new(DOMAIN, vec![secret.verifying_key()], ctx.clone(), policy);
        let claims = verifier
            .verify(encoded)
            .map_err(|_| EnrollmentError::Invite)?;
        let subject = claims.subject.as_deref().ok_or(EnrollmentError::Invite)?;
        let (pin, identity) = subject.split_once('.').ok_or(EnrollmentError::Invite)?;
        if pin.len() != 64
            || !pin.bytes().all(|byte| byte.is_ascii_hexdigit())
            || claims.max_uses != Some(1)
        {
            return Err(EnrollmentError::Invite);
        }
        Ok(Self {
            endpoint,
            tls_fingerprint_sha256: pin.to_string(),
            identity: identity.parse().map_err(|_| EnrollmentError::Invite)?,
            secret,
        })
    }
}

fn invite_policy(endpoint: String, lifetime: Duration) -> VerifyPolicy {
    let mut policy = VerifyPolicy::enroll()
        .with_clock_skew(Duration::ZERO)
        .with_max_validity(lifetime);
    policy.audience = Some(endpoint);
    policy
}

/// Select the HTTPS origin advertised by a managed TCP listener.
///
/// # Errors
/// Returns an endpoint error when the address is invalid or ambiguous.
pub fn advertised_https_origin(
    bind: std::net::SocketAddr,
    advertised: Option<&str>,
    addresses: impl IntoIterator<Item = std::net::IpAddr>,
) -> Result<String, EnrollmentError> {
    if bind.port() == 0 {
        return Err(EnrollmentError::Endpoint);
    }
    if let Some(endpoint) = advertised {
        return Ok(https_origin(endpoint)?.origin().ascii_serialization());
    }
    let ip = if bind.ip().is_unspecified() {
        let mut addresses = addresses.into_iter().filter(|ip| {
            ip.is_ipv4() == bind.ip().is_ipv4()
                && !ip.is_unspecified()
                && !ip.is_loopback()
                && !ip.is_multicast()
                && match ip {
                    std::net::IpAddr::V4(ip) => !ip.is_link_local() && !ip.is_broadcast(),
                    std::net::IpAddr::V6(ip) => !ip.is_unicast_link_local(),
                }
        });
        let ip = addresses.next().ok_or(EnrollmentError::Endpoint)?;
        if addresses.any(|other| other != ip) {
            return Err(EnrollmentError::Endpoint);
        }
        ip
    } else {
        bind.ip()
    };
    Ok(format!(
        "https://{}",
        std::net::SocketAddr::new(ip, bind.port())
    ))
}

fn https_origin(endpoint: &str) -> Result<url::Url, EnrollmentError> {
    let url = url::Url::parse(endpoint).map_err(|_| EnrollmentError::Endpoint)?;
    if url.scheme() != "https"
        || !url.has_host()
        || url.port() == Some(0)
        || matches!(url.host(), Some(url::Host::Ipv4(ip)) if ip.is_unspecified())
        || matches!(url.host(), Some(url::Host::Ipv6(ip)) if ip.is_unspecified())
        || url.path() != "/"
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err(EnrollmentError::Endpoint);
    }
    Ok(url)
}

#[derive(Serialize, Deserialize)]
struct IdentityRecord {
    host: String,
    ca_cert: String,
    ca_key: Secret,
    server_cert: String,
    server_key: Secret,
    server_expires_at: u64,
    signing_key: Secret,
}

impl IdentityRecord {
    fn new(ctx: &Ctx, host: String, config: &EnrollmentConfig) -> Result<Self, EnrollmentError> {
        let ca_config = CaConfig::default().with_key_algorithm(KeyAlgorithm::Ed25519);
        let (ca, ca_cert) = CertificateAuthority::generate(&ca_config, ctx).map_err(storage)?;
        let key = CaKey::generate(KeyAlgorithm::Ed25519, ctx).map_err(storage)?;
        let identity = ca
            .issue_server_identity(
                &key,
                std::slice::from_ref(&host),
                config.server_cert_lifetime,
            )
            .map_err(storage)?;
        let signing = SigningKey::generate_ed25519(ctx, None).map_err(storage)?;
        Ok(Self {
            host,
            ca_cert,
            ca_key: Secret::new(ca.key_pem().as_str()),
            server_cert: identity.cert_pem().into(),
            server_key: Secret::new(key.to_pem().as_str()),
            server_expires_at: now(ctx).saturating_add(config.server_cert_lifetime.as_secs()),
            signing_key: Secret::new(signing.to_pkcs8_pem().as_str()),
        })
    }

    fn authority(&self, ctx: &Ctx) -> Result<CertificateAuthority, EnrollmentError> {
        let key = CaKey::from_pem(self.ca_key.expose()).map_err(storage)?;
        let (ca, replacement) = CertificateAuthority::from_key(
            key,
            Some(&self.ca_cert),
            &CaConfig::default().with_key_algorithm(KeyAlgorithm::Ed25519),
            ctx,
        )
        .map_err(storage)?;
        if replacement.is_some() {
            return Err(EnrollmentError::Storage);
        }
        Ok(ca)
    }
}

fn storage(_error: impl std::fmt::Display) -> EnrollmentError {
    EnrollmentError::Storage
}

fn now(ctx: &Ctx) -> u64 {
    u64::try_from(foundation_compact::time::unix_seconds(
        ctx.clock().wall_now(),
    ))
    .unwrap_or(0)
}

/// The persistent identity, certificate authority and trust store of one host.
pub struct EnrollmentServer {
    ctx: Ctx,
    endpoint: String,
    identity: HostIdentity,
    server: ServerIdentity,
    ca: CertificateAuthority,
    issuer: SecretIssuer,
    verifier: SecretVerifier,
    trust: Arc<TrustedClients>,
    config: EnrollmentConfig,
}

impl EnrollmentServer {
    /// Load or provide the saved identity and open its client trust store.
    ///
    /// # Errors
    /// Returns an error when the endpoint or its saved identity is invalid or storage fails.
    pub async fn open(
        ctx: Ctx,
        state_dir: &Path,
        endpoint: &str,
        config: EnrollmentConfig,
    ) -> Result<Self, EnrollmentError> {
        let ManagedIdentity {
            endpoint,
            identity,
            server,
            ca,
            key,
            trust_dir,
        } = ManagedIdentity::open(&ctx, state_dir, endpoint, &config).await?;
        let verifier = SecretVerifier::new(
            DOMAIN,
            vec![key.verifying_key().clone()],
            ctx.clone(),
            invite_policy(endpoint.clone(), config.invite_lifetime),
        );
        let issuer = SecretIssuer::new(DOMAIN, key, ctx.clone(), config.invite_lifetime);
        let open_store: TrustFuture<'_, _> = Box::pin(SqlTrustStore::open_sqlite(
            trust_dir.join("trust.db"),
            ctx.clone(),
        ));
        let store = open_store.await.map_err(storage)?;
        let trust = TrustedClients::open(Arc::new(store), &ctx, TrustConfig::default())
            .await
            .map_err(storage)?;
        Ok(Self {
            ctx,
            endpoint,
            identity,
            server,
            ca,
            issuer,
            verifier,
            trust,
            config,
        })
    }

    /// The operator serve role and the `WireGuard` route read this endpoint.
    ///
    /// A standalone `native-lan` library build compiles no role, so it does
    /// not compile the endpoint, the certificate check or the issue method.
    #[cfg(feature = "deploy-cloudflare-cli")]
    pub(crate) fn endpoint(&self) -> &str {
        &self.endpoint
    }

    #[cfg(feature = "deploy-cloudflare-cli")]
    pub(crate) fn local_certificate_is_current(
        &self,
        certificate: Option<&super::local_tls::LocalCertificate>,
    ) -> bool {
        certificate.is_some_and(|certificate| {
            certificate.expires_at > now(&self.ctx) && certificate.ca_pem == self.ca.ca_cert_pem()
        })
    }

    #[cfg(feature = "deploy-cloudflare-cli")]
    pub(crate) async fn issue_local_certificate(
        &self,
        csr: &str,
    ) -> Result<super::local_tls::LocalCertificate, EnrollmentError> {
        let client_name = "local-operator";
        let cert = self
            .ca
            .sign_client_csr(csr, client_name, self.config.client_cert_lifetime)
            .map_err(storage)?;
        let record = TrustedClient {
            client_id: None,
            client_name: client_name.to_owned(),
            fingerprint_sha256: cert.fingerprint_sha256,
            enrolled_at: now(&self.ctx),
            expires_at: cert.not_after,
            last_seen_at: None,
            revoked_at: None,
        };
        self.trust
            .record_enrollment(record, &cert.cert_pem)
            .await
            .map_err(storage)?;
        Ok(super::local_tls::LocalCertificate {
            client_pem: cert.cert_pem,
            ca_pem: self.ca.ca_cert_pem().into(),
            expires_at: cert.not_after,
        })
    }

    /// The persistent identity returned in authenticated control plane probes.
    #[must_use]
    pub fn identity(&self) -> &HostIdentity {
        &self.identity
    }

    /// Create a one-use invitation for this endpoint and server certificate.
    ///
    /// # Errors
    /// Returns an error for an invalid lifetime or signing failure.
    pub fn issue_invite(&self, validity: Duration) -> Result<SignedSecret, EnrollmentError> {
        sign_invitation(&self.issuer, &self.endpoint, self.subject(), validity)
    }

    /// Issue an invitation for a number of seconds using the saved identity.
    ///
    /// # Errors
    /// Returns an error when the identity, endpoint, or validity is invalid.
    pub async fn issue_invite_from_state_for_seconds(
        ctx: Ctx,
        state_dir: &Path,
        endpoint: &str,
        config: EnrollmentConfig,
        seconds: u64,
    ) -> Result<SignedSecret, EnrollmentError> {
        Self::issue_invite_from_state(
            ctx,
            state_dir,
            endpoint,
            config,
            Duration::from_secs(seconds),
        )
        .await
    }

    /// Load the saved identity and issue an invitation without opening its trust database.
    ///
    /// # Errors
    /// Returns an error when the identity cannot sign the requested invitation.
    pub async fn issue_invite_from_state(
        ctx: Ctx,
        state_dir: &Path,
        endpoint: &str,
        config: EnrollmentConfig,
        validity: Duration,
    ) -> Result<SignedSecret, EnrollmentError> {
        let state = ManagedIdentity::open(&ctx, state_dir, endpoint, &config).await?;
        let subject = format!("{}.{}", state.server.fingerprint_sha256(), state.identity);
        let issuer = SecretIssuer::new(DOMAIN, state.key, ctx, config.invite_lifetime);
        sign_invitation(&issuer, &state.endpoint, subject, validity)
    }

    /// The Transport Layer Security (TLS) configuration of both route groups.
    ///
    /// # Errors
    /// Returns an error when the server certificate cannot configure TLS.
    pub fn tls_config(&self) -> Result<Arc<ServerConfig>, EnrollmentError> {
        server_config_optional_mutual(&self.server, &self.ca, self.trust.index(), &self.ctx)
            .map_err(storage)
    }

    /// The client trust store used for each protected request.
    #[must_use]
    pub fn trust(&self) -> &Arc<TrustedClients> {
        &self.trust
    }

    fn subject(&self) -> String {
        format!("{}.{}", self.server.fingerprint_sha256(), self.identity)
    }

    /// Verify an invitation and sign a certificate for the client's key.
    ///
    /// # Errors
    /// Returns an error for incorrect client details, a refused invitation, or failed storage.
    pub async fn enroll(&self, req: &EnrollRequest) -> Result<EnrollResponse, EnrollmentError> {
        if req.csr_pem.len() > self.config.limits.max_error_message || req.nonce.len() != 32 {
            return Err(EnrollmentError::Client);
        }
        foundation_auth::pki::validate_client_name(&req.client_name)
            .map_err(|_| EnrollmentError::Client)?;
        let verified = self
            .verifier
            .verify(&req.token)
            .map_err(|_| EnrollmentError::Invite)?;
        if verified.subject.as_deref() != Some(self.subject().as_str())
            || verified.max_uses != Some(1)
        {
            return Err(EnrollmentError::Invite);
        }
        self.trust
            .check_secret_not_revoked(&verified.id)
            .await
            .map_err(|_| EnrollmentError::Invite)?;
        let cert = self
            .ca
            .sign_client_csr(
                &req.csr_pem,
                &req.client_name,
                self.config.client_cert_lifetime,
            )
            .map_err(|_| EnrollmentError::Client)?;
        let client_id = self
            .ctx
            .require_env()
            .map_err(storage)?
            .ids()
            .next_id()
            .to_string();
        let proof_key = public_fingerprint(req.csr_pem.as_bytes());
        let server_proof = self
            .issuer
            .sign_enroll_proof(&verified.id, &req.nonce, &proof_key, &client_id)
            .map_err(storage)?;
        self.trust
            .spend_secret(&verified.id, verified.valid_until, 1)
            .await
            .map_err(|_| EnrollmentError::Invite)?;
        let record = TrustedClient {
            fingerprint_sha256: cert.fingerprint_sha256,
            client_id: Some(client_id.clone()),
            client_name: req.client_name.clone(),
            enrolled_at: now(&self.ctx),
            expires_at: cert.not_after,
            last_seen_at: None,
            revoked_at: None,
        };
        self.trust
            .record_enrollment(record, &cert.cert_pem)
            .await
            .map_err(storage)?;
        Ok(EnrollResponse {
            client_cert_pem: cert.cert_pem,
            ca_cert_pem: self.ca.ca_cert_pem().into(),
            client_id,
            server_proof,
        })
    }
}

fn sign_invitation(
    issuer: &SecretIssuer,
    endpoint: &str,
    subject: String,
    validity: Duration,
) -> Result<SignedSecret, EnrollmentError> {
    let mut request = SecretRequest::enroll(validity)
        .with_max_uses(1)
        .with_subject(subject);
    request.audience = Some(endpoint.to_owned());
    issuer.issue(&request).map_err(|_| EnrollmentError::Invite)
}

struct ManagedIdentity {
    endpoint: String,
    identity: HostIdentity,
    server: ServerIdentity,
    ca: CertificateAuthority,
    key: SigningKey,
    trust_dir: std::path::PathBuf,
}

impl ManagedIdentity {
    async fn open(
        ctx: &Ctx,
        state_dir: &Path,
        endpoint: &str,
        config: &EnrollmentConfig,
    ) -> Result<Self, EnrollmentError> {
        let url = https_origin(endpoint)?;
        let endpoint = url.origin().ascii_serialization();
        let host = url.host().ok_or(EnrollmentError::Endpoint)?.to_string();
        let host = host
            .trim_start_matches('[')
            .trim_end_matches(']')
            .to_owned();
        let filesystem = ctx.get::<NativeFs>().ok_or(EnrollmentError::Storage)?;
        let paired = NativeDeploymentStore::from_ctx(ctx).map_err(storage)?;
        let state = filesystem
            .open_owned_directory_async(state_dir.to_path_buf(), false, 0o022)
            .await
            .map_err(storage)?
            .ok_or(EnrollmentError::Storage)?;
        let files = paired.state_files().clone();
        if state.root() != files.root() {
            return Err(EnrollmentError::Storage);
        }
        let identity = paired.key().clone();
        if FileHostRegistry::new(ctx, files.clone())
            .existing_local_identity()
            .await
            .map_err(storage)?
            .is_some_and(|legacy| legacy != identity)
        {
            return Err(EnrollmentError::IdentityMismatch);
        }
        let trust_files = files
            .open_owned_directory_async(DIRECTORY, true, 0o022)
            .await
            .map_err(storage)?
            .ok_or(EnrollmentError::Storage)?;
        let trust_dir = trust_files.root().to_path_buf();
        let mut new_root = ctx.get::<super::local_tls::LocalTlsRoot>();
        if let Some(root) = &new_root {
            let shared_state = filesystem
                .open_owned_directory_async(root.root().join("state"), false, 0o022)
                .await
                .map_err(storage)?;
            if shared_state.is_none_or(|candidate| candidate.root() != files.root()) {
                new_root = None;
            }
        }
        if new_root.is_some() {
            match trust_files
                .symlink_metadata_async(format!("/{RECORD}"))
                .await
            {
                Ok(metadata) if metadata.file_type == VfsFileType::Regular => new_root = None,
                Ok(_) => return Err(EnrollmentError::Storage),
                Err(error) => match error.current_context() {
                    VfsError::Io { source } if source.kind() == std::io::ErrorKind::NotFound => {}
                    VfsError::NotFound { .. } => {}
                    _ => return Err(EnrollmentError::Storage),
                },
            }
        }
        let (files, identity_directory) = if let Some(root) = new_root {
            let scoped = root
                .filesystem(ctx, true)
                .await
                .map_err(storage)?
                .ok_or(EnrollmentError::Endpoint)?;
            (scoped, super::local_tls::DIRECTORY)
        } else {
            (files, DIRECTORY)
        };
        let mut records = RegistryFiles::new(ctx, files);
        records.max_record_bytes = config.limits.max_error_message as u64;
        let (record, ca) = open_identity(ctx, &records, identity_directory, host, config).await?;
        let server_key = CaKey::from_pem(record.server_key.expose()).map_err(storage)?;
        let server = ServerIdentity::from_pem(&record.server_cert, &server_key).map_err(storage)?;
        let key = SigningKey::from_pkcs8_pem(record.signing_key.expose(), None).map_err(storage)?;
        Ok(Self {
            endpoint,
            identity,
            server,
            ca,
            key,
            trust_dir,
        })
    }
}

async fn open_identity(
    ctx: &Ctx,
    records: &RegistryFiles<NativeFs>,
    directory: &str,
    host: String,
    config: &EnrollmentConfig,
) -> Result<(IdentityRecord, CertificateAuthority), EnrollmentError> {
    let _guard = records
        .lock(directory, "identity.lock")
        .await
        .map_err(storage)?;
    let saved: Option<IdentityRecord> = records
        .read_private_file(format!("{directory}/{RECORD}"))
        .await
        .map_err(storage)?;
    let Some(mut record) = saved else {
        let record = IdentityRecord::new(ctx, host, config)?;
        let ca = record.authority(ctx)?;
        records
            .write_private_file(directory, RECORD, &record)
            .await
            .map_err(storage)?;
        return Ok((record, ca));
    };
    let ca = record.authority(ctx)?;
    if record.host != host {
        return Err(EnrollmentError::Endpoint);
    }
    let now = now(ctx);
    if now >= record.server_expires_at {
        let key = CaKey::from_pem(record.server_key.expose()).map_err(storage)?;
        let certificate = ca
            .issue_server_identity(
                &key,
                std::slice::from_ref(&host),
                config.server_cert_lifetime,
            )
            .map_err(storage)?;
        record.server_cert = certificate.cert_pem().into();
        record.server_expires_at = now.saturating_add(config.server_cert_lifetime.as_secs());
        records
            .write_private_file(directory, RECORD, &record)
            .await
            .map_err(storage)?;
    }
    Ok((record, ca))
}

/// A certificate request and the proof data for one invitation.
#[derive(Serialize, Deserialize)]
pub struct EnrollRequest {
    /// The encoded signed invitation.
    pub token: String,
    /// The device name.
    pub client_name: String,
    /// The certificate request made by the client's private key.
    pub csr_pem: String,
    /// The 32 random bytes that bind the reply to this request.
    pub nonce: Vec<u8>,
}

/// The new client certificate and proof from the managed host.
#[derive(Serialize, Deserialize)]
pub struct EnrollResponse {
    /// The signed client certificate.
    pub client_cert_pem: String,
    /// The certificate authority for later connections.
    pub ca_cert_pem: String,
    /// The new identity in the client trust store.
    pub client_id: String,
    /// The server signature over this enrollment exchange.
    pub server_proof: Vec<u8>,
}

/// The bootstrap route of the managed HTTPS listener.
#[service(package = "ewe.sandbox.enrollment.v1", codecs(json))]
pub trait SandboxEnrollment {
    /// Exchange the signed invitation for a client certificate.
    async fn enroll(
        &self,
        ctx: RpcCtx,
        request: Request<EnrollRequest>,
    ) -> ConnectResult<Response<EnrollResponse>>;
}

impl SandboxEnrollment for EnrollmentServer {
    async fn enroll(
        &self,
        _ctx: RpcCtx,
        request: Request<EnrollRequest>,
    ) -> ConnectResult<Response<EnrollResponse>> {
        let reply = self
            .enroll(&request.msg)
            .await
            .map_err(|error| match error {
                EnrollmentError::Invite => ConnectError::unauthenticated(error.to_string()),
                EnrollmentError::Client | EnrollmentError::Endpoint => {
                    ConnectError::invalid_argument(error.to_string())
                }
                EnrollmentError::Storage | EnrollmentError::IdentityMismatch => {
                    ConnectError::unavailable(error.to_string())
                }
            })?;
        Ok(Response::new(reply))
    }
}
