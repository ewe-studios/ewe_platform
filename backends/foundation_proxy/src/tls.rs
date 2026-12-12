//! TLS certificate provisioning and SSL acceptor building.
//!
//! WHY: Decision 18 — the proxy must terminate TLS for testbed services,
//! zero-downtime deploys, and wildcard certs.  `foundation_http` already
//! supports TLS when a `ServerConfig.tls_acceptor` is provided; this module
//! builds that acceptor from the proxy's `SslConfig`.
//!
//! WHAT: [`CertManager`] trait (pluggable cert provisioning), [`StaticCertManager`]
//! (reads PEM cert+key from disk, stage 2), [`build_acceptor`] (`SslConfig` →
//! Arc<SSLAcceptor>).
//!
//! HOW: `RustlsAcceptor::from_pem` handles PEM parsing and rustls config.
//! Stage 2 implements only `StaticCertManager`; ACME and Cloudflare are deferred.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use foundation_context::Ctx;
use foundation_netio::netcap::ssl::SSLAcceptor;
use foundation_netio::DynNetClient;

use crate::acme::{AcmeClient, Dns01Setter, ACME_PRODUCTION};
use crate::config::{ProxyConfig, ProxyError, ProxyResult, SslConfig, SslProvider};

/// A loaded cert + key pair.
#[derive(Debug, Clone)]
pub struct CertPair {
    /// PEM-encoded certificate chain.
    pub cert_chain: Vec<u8>,
    /// PEM-encoded private key.
    pub private_key: Vec<u8>,
}

/// Pluggable certificate provisioning interface.
pub trait CertManager: Send + Sync {
    /// Return the current cert pair, provisioning if needed.
    ///
    /// # Errors
    ///
    /// Returns an error if the operation fails.
    fn get_cert(&self) -> ProxyResult<CertPair>;
    /// Force renewal. For `StaticCertManager`, re-reads from disk.
    ///
    /// # Errors
    ///
    /// Returns an error if the operation fails.
    fn renew_cert(&self) -> ProxyResult<CertPair>;
}

// ── StaticCertManager ──

/// Cert manager that reads PEM files from disk.
pub struct StaticCertManager {
    cert_path: PathBuf,
    key_path: PathBuf,
    cached: Mutex<Option<CertPair>>,
}

impl StaticCertManager {
    pub fn new(cert: impl Into<PathBuf>, key: impl Into<PathBuf>) -> Self {
        Self {
            cert_path: cert.into(),
            key_path: key.into(),
            cached: Mutex::new(None),
        }
    }

    fn load_from_disk(&self) -> ProxyResult<CertPair> {
        let cert_chain = std::fs::read(&self.cert_path)
            .map_err(|e| ProxyError::Ssl(format!("read cert {}: {e}", self.cert_path.display())))?;
        let private_key = std::fs::read(&self.key_path)
            .map_err(|e| ProxyError::Ssl(format!("read key {}: {e}", self.key_path.display())))?;
        Ok(CertPair {
            cert_chain,
            private_key,
        })
    }
}

impl CertManager for StaticCertManager {
    fn get_cert(&self) -> ProxyResult<CertPair> {
        let mut cache = self.cached.lock().unwrap();
        if let Some(ref pair) = *cache {
            return Ok(pair.clone());
        }
        let pair = self.load_from_disk()?;
        *cache = Some(pair.clone());
        Ok(pair)
    }

    fn renew_cert(&self) -> ProxyResult<CertPair> {
        let mut cache = self.cached.lock().unwrap();
        let pair = self.load_from_disk()?;
        *cache = Some(pair.clone());
        Ok(pair)
    }
}

// ── AcmeCertManager ──

/// Certificate manager that provisions a cert from an ACME CA (Decision 18, F15).
///
/// WHY: `StaticCertManager` reads a pre-issued cert from disk; this one obtains
/// one automatically over ACME (RFC 8555) — the Let's Encrypt path.
///
/// HOW: generates a fresh P-256 account key (for JWS auth) and a certificate
/// key + CSR, then drives the full [`AcmeClient`] flow (account → order →
/// DNS-01 challenge → finalize → download). The provisioned PEM chain plus the
/// generated private key become the [`CertPair`] the acceptor is built from. The
/// DNS-01 TXT records are published through a caller-supplied setter.
pub struct AcmeCertManager {
    domains: Vec<String>,
    email: String,
    directory_url: String,
    client: DynNetClient,
    dns_setter: Dns01Setter,
    /// The context whose clock the ACME DNS wait reads.
    ctx: Ctx,
    cached: Mutex<Option<CertPair>>,
}

impl AcmeCertManager {
    /// Build a manager for `domains`, authenticating to the CA at
    /// `directory_url` (`AcmeClient::PRODUCTION`/`STAGING`, or a private CA).
    /// `ctx` supplies the clock that times the DNS-01 propagation wait.
    pub fn new(
        domains: Vec<String>,
        email: impl Into<String>,
        directory_url: impl Into<String>,
        client: DynNetClient,
        dns_setter: Dns01Setter,
        ctx: Ctx,
    ) -> Self {
        Self {
            domains,
            email: email.into(),
            directory_url: directory_url.into(),
            client,
            dns_setter,
            ctx,
            cached: Mutex::new(None),
        }
    }

    /// Run one full ACME provisioning round and return the resulting cert+key.
    fn provision(&self) -> ProxyResult<CertPair> {
        use base64::Engine;
        use p256::ecdsa::{signature::Signer, Signature, SigningKey};
        use p256::pkcs8::EncodePrivateKey as _;

        // Account key (P-256) → JWK + ES256 JWS signer. The scalar comes from
        // the injected entropy source. A value outside the curve order is
        // rejected, so draw again.
        let entropy = self
            .ctx
            .require_env()
            .map_err(|e| ProxyError::Ssl(format!("effect environment: {e}")))?
            .entropy();
        let account_key = loop {
            let mut bytes = [0u8; 32];
            entropy
                .fill(&mut bytes)
                .map_err(|e| ProxyError::Ssl(format!("entropy source unavailable: {e}")))?;
            if let Ok(key) = SigningKey::from_slice(&bytes) {
                break key;
            }
        };
        let jwk = ec_jwk(account_key.verifying_key());
        let signing_key = account_key.clone();
        let signer = move |input: &str| -> Result<String, String> {
            let sig: Signature = signing_key.sign(input.as_bytes());
            Ok(base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(sig.to_bytes()))
        };

        // Certificate key + CSR for the requested domains. The key material
        // also comes from the injected entropy source, so a replay repeats it.
        let cert_signing_key = loop {
            let mut bytes = [0u8; 32];
            entropy
                .fill(&mut bytes)
                .map_err(|e| ProxyError::Ssl(format!("entropy source unavailable: {e}")))?;
            if let Ok(key) = SigningKey::from_slice(&bytes) {
                break key;
            }
        };
        let cert_pem = cert_signing_key
            .to_pkcs8_pem(p256::pkcs8::LineEnding::LF)
            .map_err(|e| ProxyError::Ssl(format!("encode cert key: {e}")))?;
        let cert_key = rcgen::KeyPair::from_pkcs8_pem_and_sign_algo(
            cert_pem.as_str(),
            &rcgen::PKCS_ECDSA_P256_SHA256,
        )
        .map_err(|e| ProxyError::Ssl(format!("load cert key: {e}")))?;
        let params = rcgen::CertificateParams::new(self.domains.clone())
            .map_err(|e| ProxyError::Ssl(format!("build CSR params: {e}")))?;
        let csr = params
            .serialize_request(&cert_key)
            .map_err(|e| ProxyError::Ssl(format!("serialize CSR: {e}")))?;

        // Drive the ACME flow. Its client I/O and the DNS wait are async; the
        // flow yields during the DNS wait and block_on polls it again on wake.
        let dns_setter = Arc::clone(&self.dns_setter);
        let acme = AcmeClient::with_directory(
            DynNetClient::clone(&self.client),
            self.directory_url.clone(),
            self.ctx.clone(),
        )
        .with_jwk(jwk)
        .with_signer(signer)
        .with_dns_setter(move |name, value| dns_setter(name, value));

        let (cert_pem, _raw) = futures_lite::future::block_on(acme.provision(
            &self.domains,
            &self.email,
            csr.der().as_ref(),
        ))
        .map_err(|e| ProxyError::Ssl(format!("ACME provisioning failed: {e}")))?;

        Ok(CertPair {
            cert_chain: cert_pem.into_bytes(),
            private_key: cert_key.serialize_pem().into_bytes(),
        })
    }
}

impl CertManager for AcmeCertManager {
    fn get_cert(&self) -> ProxyResult<CertPair> {
        let mut cache = self.cached.lock().unwrap();
        if let Some(pair) = &*cache {
            return Ok(pair.clone());
        }
        let pair = self.provision()?;
        *cache = Some(pair.clone());
        Ok(pair)
    }

    fn renew_cert(&self) -> ProxyResult<CertPair> {
        let pair = self.provision()?;
        *self.cached.lock().unwrap() = Some(pair.clone());
        Ok(pair)
    }
}

/// Build the RFC 7638 EC public JWK for a P-256 verifying key.
fn ec_jwk(vk: &p256::ecdsa::VerifyingKey) -> serde_json::Value {
    use base64::Engine;
    // The coordinate array type of the encoded point. The method reference
    // below names it, so no closure is written.
    use p256::elliptic_curve::generic_array::GenericArray;
    let point = vk.to_encoded_point(false); // uncompressed: 0x04 || x || y
    let b64 = |b: &[u8]| base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(b);
    serde_json::json!({
        "kty": "EC",
        "crv": "P-256",
        // `point.x()` and `point.y()` are 32-byte coordinates.
        "x": b64(point.x().map_or_default(GenericArray::as_slice)),
        "y": b64(point.y().map_or_default(GenericArray::as_slice)),
    })
}

// ── Cert-manager selection + acceptor builder ──

/// Select the [`CertManager`] for the proxy's SSL provider (Decision 18).
///
/// `Static` reads PEM from disk; `LetsEncrypt` provisions over ACME (needs the
/// ACME runtime hooks on the config — a DNS-01 setter, optional directory URL).
///
/// # Errors
///
/// Returns an error if the operation fails.
pub fn build_cert_manager(
    config: &ProxyConfig,
    client: DynNetClient,
    ctx: Ctx,
) -> ProxyResult<Arc<dyn CertManager>> {
    match &config.ssl.provider {
        SslProvider::Static { cert, key } => {
            Ok(Arc::new(StaticCertManager::new(cert.clone(), key.clone())))
        }
        SslProvider::LetsEncrypt { email } => {
            let acme = config.acme.as_ref().ok_or_else(|| {
                ProxyError::Ssl(
                    "Let's Encrypt provider requires ACME runtime hooks — call \
                     ProxyConfig::acme(dns01_setter, directory_url)"
                        .into(),
                )
            })?;
            let directory = acme
                .directory_url
                .clone()
                .unwrap_or_else(|| ACME_PRODUCTION.to_string());
            Ok(Arc::new(AcmeCertManager::new(
                acme_domains(config),
                email.clone(),
                directory,
                client,
                Arc::clone(&acme.dns01_setter),
                ctx,
            )))
        }
        SslProvider::Cloudflare { zone_id } => Err(ProxyError::Ssl(format!(
            "Cloudflare Origin CA (zone {zone_id}) not yet supported; provision \
             an Origin CA cert and configure it via the Static provider."
        ))
        .into()),
        SslProvider::None => {
            Err(ProxyError::Ssl("TLS requested but no SSL provider configured".into()).into())
        }
    }
}

/// Build an `Arc<SSLAcceptor>` from a cert manager's current cert pair.
///
/// # Errors
///
/// Returns an error if the operation fails.
pub fn acceptor_from_cert_manager(mgr: &dyn CertManager) -> ProxyResult<Arc<SSLAcceptor>> {
    acceptor_from_pair(&mgr.get_cert()?)
}

/// Build an `Arc<SSLAcceptor>` from an already-obtained cert pair. Useful when
/// the same cert also feeds the HTTP/3 (QUIC) server.
///
/// # Errors
///
/// Returns an error if the operation fails.
pub fn acceptor_from_pair(pair: &CertPair) -> ProxyResult<Arc<SSLAcceptor>> {
    let acceptor = SSLAcceptor::from_pem(pair.cert_chain.clone(), pair.private_key.clone().into())
        .map_err(|e| ProxyError::Ssl(format!("build TLS acceptor: {e}")))?;
    Ok(Arc::new(acceptor))
}

/// The set of domains a provisioned cert should cover: the proxy domain plus
/// every distinct service host.
fn acme_domains(config: &ProxyConfig) -> Vec<String> {
    let mut domains = vec![config.domain.clone()];
    for svc in &config.services {
        if !domains.contains(&svc.host) {
            domains.push(svc.host.clone());
        }
    }
    domains
}

// ── Acceptor builder ──

/// Build an `Arc<SSLAcceptor>` from the proxy's `SslConfig`.
///
/// # Errors
///
/// Returns an error if the operation fails.
pub fn build_acceptor(config: &SslConfig) -> ProxyResult<Arc<SSLAcceptor>> {
    match &config.provider {
        SslProvider::Static { cert, key } => {
            let manager = StaticCertManager::new(cert.clone(), key.clone());
            let pair = manager.get_cert()?;
            let acceptor = SSLAcceptor::from_pem(pair.cert_chain, pair.private_key.into())
                .map_err(|e| ProxyError::Ssl(format!("build TLS acceptor: {e}")))?;
            Ok(Arc::new(acceptor))
        }
        SslProvider::LetsEncrypt { email } => Err(ProxyError::Ssl(format!(
            "Let's Encrypt ACME configured for {email}. \
                 Set ACME_SIGNER_KEY_PATH to your account private key (PEM) \
                 or ACME_SIGNER_CMD to a JWS-signing subprocess."
        ))
        .into()),
        SslProvider::Cloudflare { zone_id } => Err(ProxyError::Ssl(format!(
            "Cloudflare Origin CA configured for zone {zone_id}. \
                 Use the cloudflare API to provision an Origin CA certificate \
                 and configure it via the Static provider."
        ))
        .into()),
        SslProvider::None => {
            Err(ProxyError::Ssl("TLS requested but no SSL provider configured".into()).into())
        }
    }
}
