//! Runtime secret bag with three-tier resolution, fail-closed validation,
//! zeroizing memory, redacted debug output, and clock-driven refresh.
//!
//! [`SecretBag`] resolves secrets declared in a [`SecretManifest`] in strict
//! tier order:
//!
//! 1. Cloudflare Worker Service Binding (`SECRETS_VAULT` by default).
//! 2. Scoped vault token over authenticated Hypertext Transfer Protocol Secure
//!    (HTTPS) using `SECRETS_VAULT_URL` and `SECRETS_VAULT_TOKEN`, plus
//!    optional Cloudflare Access service-token headers.
//! 3. Deploy-time environment fallback from Worker bindings or host
//!    environment variables.
//!
//! Plaintext secret values stay in [`Zeroizing`] memory and are wiped on drop.
//! Every [`core::fmt::Debug`] and [`tracing`] record emits key names and
//! metadata only.

use std::collections::BTreeMap;
use std::time::Duration;

use derive_more::{Display, Error};
use foundation_context::Ctx;
use tracing::{debug, error, info, instrument, warn};
use zeroize::{Zeroize as _, ZeroizeOnDrop, Zeroizing};

use crate::error::SecretsError;
use crate::manifest::{
    build_resolve_request_json, parse_resolve_response_json, resolve_route_path, ResolvedEnv,
    ResolvedManifestPlan, SecretManifest,
};

#[cfg(not(target_family = "wasm"))]
use std::sync::OnceLock;

#[cfg(not(target_family = "wasm"))]
use foundation_core::valtron::{initialize_pool, PoolGuard};
#[cfg(not(target_family = "wasm"))]
use foundation_netio::shared::client::body_reader::collect_bytes_bounded;
#[cfg(not(target_family = "wasm"))]
use foundation_netio::shared::http::SimpleHeader;
#[cfg(not(target_family = "wasm"))]
use foundation_netio::{DynNetClient, HttpClientBuilder, PreparedRequestBuilder};

/// Resolution tier that populated a [`SecretBag`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecretBagSource {
    /// Resolved over a Cloudflare Worker Service Binding.
    ServiceBinding,
    /// Resolved over authenticated HTTPS with a scoped vault token.
    ScopedVaultToken,
    /// Resolved from deploy-time environment bindings or process variables.
    EnvironmentFallback,
}

/// Configuration for [`SecretBag`] resolution, timeouts, response caps, and
/// refresh time to live (TTL).
#[derive(Clone, PartialEq, Eq)]
pub struct SecretBagConfig {
    /// Cloudflare Worker Service Binding name for the vault Worker.
    ///
    /// Defaults to `"SECRETS_VAULT"`.
    pub service_binding: String,
    /// Environment variable name that holds the remote vault base URL.
    ///
    /// Defaults to `"SECRETS_VAULT_URL"`.
    pub vault_url_env: String,
    /// Environment variable name that holds the vault-scoped bearer token.
    ///
    /// Defaults to `"SECRETS_VAULT_TOKEN"`.
    pub vault_token_env: String,
    /// Environment variable name for the Cloudflare Access client identifier.
    ///
    /// Defaults to `"CF_ACCESS_CLIENT_ID"`.
    pub cf_access_client_id_env: String,
    /// Environment variable name for the Cloudflare Access client secret.
    ///
    /// Defaults to `"CF_ACCESS_CLIENT_SECRET"`.
    pub cf_access_client_secret_env: String,
    /// Maximum age before [`SecretBag::is_stale`] returns `true`.
    ///
    /// Defaults to 300 seconds (5 minutes), matching standard short-lived
    /// secret cache windows.
    pub refresh_ttl: Duration,
    /// Connect, read, and write timeout for outbound HTTPS resolve requests.
    ///
    /// Defaults to 10 seconds, matching common reverse-proxy client timeouts
    /// such as nginx and Go `net/http`.
    pub request_timeout: Duration,
    /// Maximum JSON response body size accepted from a resolve endpoint.
    ///
    /// Defaults to 4,194,304 bytes (4 MiB), matching `CliConfig::default()`.
    pub max_response_bytes: usize,
    /// Maximum error body size read from a non-2xx resolve response.
    ///
    /// Defaults to 8,192 bytes (8 KiB), matching nginx default large header
    /// buffers.
    pub max_error_bytes: usize,
    /// Optional explicit vault base URL that overrides `vault_url_env`.
    pub vault_url: Option<String>,
    /// Optional explicit vault bearer token that overrides `vault_token_env`.
    pub vault_token: Option<Zeroizing<String>>,
    /// Optional explicit Cloudflare Access client identifier.
    pub cf_access_client_id: Option<String>,
    /// Optional explicit Cloudflare Access client secret.
    pub cf_access_client_secret: Option<Zeroizing<String>>,
    /// Allow plain `http://` vault URLs for non-loopback hosts.
    ///
    /// Defaults to `false`. Loopback hosts (`localhost`, `127.0.0.1`, `[::1]`)
    /// always allow `http://` for local development.
    pub allow_insecure_http: bool,
}

impl core::fmt::Debug for SecretBagConfig {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("SecretBagConfig")
            .field("service_binding", &self.service_binding)
            .field("vault_url_env", &self.vault_url_env)
            .field("vault_token_env", &self.vault_token_env)
            .field("cf_access_client_id_env", &self.cf_access_client_id_env)
            .field(
                "cf_access_client_secret_env",
                &self.cf_access_client_secret_env,
            )
            .field("refresh_ttl", &self.refresh_ttl)
            .field("request_timeout", &self.request_timeout)
            .field("max_response_bytes", &self.max_response_bytes)
            .field("max_error_bytes", &self.max_error_bytes)
            .field("vault_url", &self.vault_url)
            .field(
                "vault_token",
                &self.vault_token.as_ref().map(|_| "<redacted>"),
            )
            .field("cf_access_client_id", &self.cf_access_client_id)
            .field(
                "cf_access_client_secret",
                &self.cf_access_client_secret.as_ref().map(|_| "<redacted>"),
            )
            .field("allow_insecure_http", &self.allow_insecure_http)
            .finish()
    }
}

impl Default for SecretBagConfig {
    fn default() -> Self {
        Self {
            service_binding: "SECRETS_VAULT".to_string(),
            vault_url_env: "SECRETS_VAULT_URL".to_string(),
            vault_token_env: "SECRETS_VAULT_TOKEN".to_string(),
            cf_access_client_id_env: "CF_ACCESS_CLIENT_ID".to_string(),
            cf_access_client_secret_env: "CF_ACCESS_CLIENT_SECRET".to_string(),
            refresh_ttl: Duration::from_secs(300),
            request_timeout: Duration::from_secs(10),
            max_response_bytes: 4 * 1024 * 1024,
            max_error_bytes: 8_192,
            vault_url: None,
            vault_token: None,
            cf_access_client_id: None,
            cf_access_client_secret: None,
            allow_insecure_http: false,
        }
    }
}

impl SecretBagConfig {
    /// Override the Cloudflare Worker Service Binding name.
    #[must_use]
    pub fn with_service_binding(mut self, binding: impl Into<String>) -> Self {
        self.service_binding = binding.into();
        self
    }

    /// Override the refresh time to live (TTL) used by [`SecretBag::is_stale`].
    #[must_use]
    pub fn with_refresh_ttl(mut self, ttl: Duration) -> Self {
        self.refresh_ttl = ttl;
        self
    }

    /// Override the outbound HTTP request timeout.
    #[must_use]
    pub fn with_request_timeout(mut self, timeout: Duration) -> Self {
        self.request_timeout = timeout;
        self
    }

    /// Override the maximum accepted resolve response body size in bytes.
    #[must_use]
    pub fn with_max_response_bytes(mut self, bytes: usize) -> Self {
        self.max_response_bytes = bytes.max(1_024);
        self
    }

    /// Override the maximum error body size read from non-2xx responses.
    #[must_use]
    pub fn with_max_error_bytes(mut self, bytes: usize) -> Self {
        self.max_error_bytes = bytes.max(256);
        self
    }

    /// Set an explicit remote vault base URL.
    #[must_use]
    pub fn with_vault_url(mut self, url: impl Into<String>) -> Self {
        self.vault_url = Some(url.into());
        self
    }

    /// Set an explicit vault-scoped bearer token in zeroizing memory.
    #[must_use]
    pub fn with_vault_token(mut self, token: impl Into<String>) -> Self {
        self.vault_token = Some(Zeroizing::new(token.into()));
        self
    }

    /// Set explicit Cloudflare Access service-token credentials.
    #[must_use]
    pub fn with_cf_access_credentials(
        mut self,
        client_id: impl Into<String>,
        client_secret: impl Into<String>,
    ) -> Self {
        self.cf_access_client_id = Some(client_id.into());
        self.cf_access_client_secret = Some(Zeroizing::new(client_secret.into()));
        self
    }

    /// Allow plain `http://` vault URLs for non-loopback hosts.
    #[must_use]
    pub fn with_allow_insecure_http(mut self, allow: bool) -> Self {
        self.allow_insecure_http = allow;
        self
    }
}

/// Failure modes for [`SecretBag`] resolution, validation, and refresh.
#[derive(Debug, Clone, PartialEq, Eq, Display, Error)]
pub enum SecretBagError {
    /// One required secret key is missing from the bag.
    #[display("missing required secret key: {key}")]
    MissingRequired {
        /// Name of the missing secret key.
        key: String,
    },

    /// One or more required secret keys are missing after resolution.
    #[display("missing required secret keys: {}", missing.join(", "))]
    MissingRequiredKeys {
        /// Sorted list of missing secret key names.
        missing: Vec<String>,
    },

    /// Manifest parsing, vault validation, or response decoding failed.
    #[display("secrets error: {_0}")]
    Secrets(SecretsError),

    /// An outbound Service Binding or HTTPS transport call failed.
    #[display("secret transport error: {_0}")]
    Transport(#[error(not(source))] String),

    /// The vault resolve endpoint returned a non-2xx HTTP status.
    #[display("vault resolve returned HTTP {status}: {message}")]
    HttpStatus {
        /// HTTP status code returned by the vault service.
        status: u16,
        /// Safe error message extracted from the response body.
        message: String,
    },

    /// The bag configuration or URL is invalid.
    #[display("invalid secret bag configuration: {_0}")]
    Configuration(#[error(not(source))] String),
}

impl From<SecretsError> for SecretBagError {
    fn from(value: SecretsError) -> Self {
        Self::Secrets(value)
    }
}

/// Outbound HTTP request sent to `POST /internal/vaults/:vault/secrets/resolve`.
#[derive(Clone)]
pub struct SecretResolveHttpRequest {
    /// Full target URL for the resolve call.
    pub url: String,
    /// Route path (`/internal/vaults/:vault/secrets/resolve`).
    pub path: String,
    /// Serialized JavaScript Object Notation (JSON) request payload.
    pub body_json: String,
    /// Optional vault-scoped bearer token held in zeroizing memory.
    pub bearer_token: Option<Zeroizing<String>>,
    /// Optional Cloudflare Access headers (`name`, zeroizing `value`).
    pub cf_access_headers: Vec<(String, Zeroizing<String>)>,
}

impl core::fmt::Debug for SecretResolveHttpRequest {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let cf_header_names: Vec<&str> = self
            .cf_access_headers
            .iter()
            .map(|(name, _)| name.as_str())
            .collect();
        f.debug_struct("SecretResolveHttpRequest")
            .field("url", &self.url)
            .field("path", &self.path)
            .field("body_len", &self.body_json.len())
            .field(
                "bearer_token",
                &self.bearer_token.as_ref().map(|_| "<redacted>"),
            )
            .field("cf_access_headers", &cf_header_names)
            .finish()
    }
}

/// Raw HTTP response returned by a [`SecretBagTransport`].
#[derive(Clone)]
pub struct SecretResolveHttpResponse {
    /// HTTP status code.
    pub status: u16,
    /// Response body text held in zeroizing memory.
    pub body: Zeroizing<String>,
}

impl core::fmt::Debug for SecretResolveHttpResponse {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("SecretResolveHttpResponse")
            .field("status", &self.status)
            .field("body_len", &self.body.len())
            .finish()
    }
}

/// Portable transport abstraction for Service Binding and HTTPS resolve calls.
#[cfg_attr(target_family = "wasm", async_trait::async_trait(?Send))]
#[cfg_attr(not(target_family = "wasm"), async_trait::async_trait)]
pub trait SecretBagTransport: Send + Sync {
    /// Send a `POST` request to the vault resolve endpoint.
    async fn resolve(
        &self,
        request: SecretResolveHttpRequest,
    ) -> Result<SecretResolveHttpResponse, SecretBagError>;
}

/// Native HTTPS transport backed by `foundation_netio`.
#[cfg(not(target_family = "wasm"))]
pub struct NativeHttpSecretTransport {
    http: DynNetClient,
    max_response_bytes: usize,
    max_error_bytes: usize,
}

#[cfg(not(target_family = "wasm"))]
impl core::fmt::Debug for NativeHttpSecretTransport {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("NativeHttpSecretTransport")
            .field("max_response_bytes", &self.max_response_bytes)
            .field("max_error_bytes", &self.max_error_bytes)
            .finish_non_exhaustive()
    }
}

#[cfg(not(target_family = "wasm"))]
static BAG_VALTRON_POOL: OnceLock<PoolGuard> = OnceLock::new();

#[cfg(not(target_family = "wasm"))]
fn ensure_valtron_pool() {
    let _ = BAG_VALTRON_POOL.get_or_init(|| initialize_pool(42, None));
}

#[cfg(not(target_family = "wasm"))]
impl NativeHttpSecretTransport {
    /// Build a native HTTP transport configured from `config`.
    #[must_use]
    pub fn from_config(config: &SecretBagConfig) -> Self {
        ensure_valtron_pool();
        let http = HttpClientBuilder::new()
            .connect_timeout(config.request_timeout)
            .read_timeout(config.request_timeout)
            .write_timeout(config.request_timeout)
            .build();
        Self {
            http,
            max_response_bytes: config.max_response_bytes,
            max_error_bytes: config.max_error_bytes,
        }
    }
}

#[cfg(not(target_family = "wasm"))]
#[async_trait::async_trait]
impl SecretBagTransport for NativeHttpSecretTransport {
    #[instrument(skip_all, fields(path = %request.path))]
    async fn resolve(
        &self,
        request: SecretResolveHttpRequest,
    ) -> Result<SecretResolveHttpResponse, SecretBagError> {
        let mut builder = PreparedRequestBuilder::post(&request.url).map_err(|err| {
            SecretBagError::Configuration(format!("invalid resolve URL {:?}: {err}", request.url))
        })?;
        builder = builder
            .header(SimpleHeader::CONTENT_TYPE, "application/json")
            .body_text(&request.body_json);
        if let Some(ref token) = request.bearer_token {
            builder = builder.header(
                SimpleHeader::AUTHORIZATION,
                format!("Bearer {}", token.as_str()),
            );
        }
        for (header_name, header_value) in &request.cf_access_headers {
            builder = builder.header(header_name.clone(), header_value.as_str().to_string());
        }

        let response = self.http.send_async(builder.build()).await.map_err(|err| {
            SecretBagError::Transport(format!("HTTPS secret resolve request failed: {err}"))
        })?;

        let status_usize: usize = response.get_status().into();
        let status = u16::try_from(status_usize).unwrap_or(500);

        if !(200..=299).contains(&status) {
            let err_bytes =
                collect_bytes_bounded(response.take_async_body(), self.max_error_bytes).await;
            let message = extract_http_error_message(&err_bytes, status);
            return Err(SecretBagError::HttpStatus { status, message });
        }

        let cap = self.max_response_bytes.saturating_add(1);
        let bytes = collect_bytes_bounded(response.take_async_body(), cap).await;
        if bytes.len() > self.max_response_bytes {
            return Err(SecretBagError::Transport(format!(
                "resolve response exceeded limit of {} bytes",
                self.max_response_bytes
            )));
        }
        let text = String::from_utf8(bytes).map_err(|err| {
            SecretBagError::Transport(format!("resolve response is not valid UTF-8: {err}"))
        })?;
        Ok(SecretResolveHttpResponse {
            status,
            body: Zeroizing::new(text),
        })
    }
}

/// Runtime container of resolved secrets held in zeroizing memory.
///
/// Plaintext secret values are zeroized on drop. [`core::fmt::Debug`] prints
/// secret key names and metadata only.
#[derive(Clone)]
pub struct SecretBag {
    values: BTreeMap<String, Zeroizing<String>>,
    source: SecretBagSource,
    loaded_at: Duration,
    config: SecretBagConfig,
}

impl Drop for SecretBag {
    fn drop(&mut self) {
        for value in self.values.values_mut() {
            value.zeroize();
        }
        self.values.clear();
    }
}

impl ZeroizeOnDrop for SecretBag {}

impl core::fmt::Debug for SecretBag {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let keys: Vec<&str> = self.values.keys().map(String::as_str).collect();
        f.debug_struct("SecretBag")
            .field("source", &self.source)
            .field("keys", &keys)
            .field("loaded_at", &self.loaded_at)
            .field("refresh_ttl", &self.config.refresh_ttl)
            .finish()
    }
}

impl SecretBag {
    /// Construct a [`SecretBag`] from an existing [`ResolvedEnv`].
    #[must_use]
    pub fn from_resolved_env(
        resolved: ResolvedEnv,
        source: SecretBagSource,
        config: SecretBagConfig,
        ctx: &Ctx,
    ) -> Self {
        Self {
            values: resolved.into_inner(),
            source,
            loaded_at: ctx.clock().elapsed(),
            config,
        }
    }

    /// Borrow one secret value by key name.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&str> {
        self.values.get(key).map(|value| value.as_str())
    }

    /// Borrow one required secret value or fail closed when missing.
    ///
    /// # Errors
    /// Returns [`SecretBagError::MissingRequired`] when `key` is absent.
    pub fn require(&self, key: &str) -> Result<&str, SecretBagError> {
        self.get(key)
            .ok_or_else(|| SecretBagError::MissingRequired {
                key: key.to_string(),
            })
    }

    /// Verify that every key in `keys` is present in the bag.
    ///
    /// # Errors
    /// Returns [`SecretBagError::MissingRequiredKeys`] with all missing keys
    /// sorted when one or more keys are absent.
    pub fn validate_required(&self, keys: &[&str]) -> Result<(), SecretBagError> {
        let mut missing: Vec<String> = keys
            .iter()
            .filter(|key| !self.values.contains_key(**key))
            .map(|key| (*key).to_string())
            .collect();
        if missing.is_empty() {
            return Ok(());
        }
        missing.sort();
        missing.dedup();
        Err(SecretBagError::MissingRequiredKeys { missing })
    }

    /// Return the resolution tier that populated this bag.
    #[must_use]
    pub fn source(&self) -> SecretBagSource {
        self.source
    }

    /// Return the monotonic timestamp recorded when this bag was loaded.
    #[must_use]
    pub fn loaded_at(&self) -> Duration {
        self.loaded_at
    }

    /// Return the active [`SecretBagConfig`].
    #[must_use]
    pub fn config(&self) -> &SecretBagConfig {
        &self.config
    }

    /// Return the number of secrets stored in this bag.
    #[must_use]
    pub fn len(&self) -> usize {
        self.values.len()
    }

    /// Return `true` when the bag contains no secrets.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// Iterate over secret key names in deterministic sorted order.
    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.values.keys().map(String::as_str)
    }

    /// Return `true` when the bag age equals or exceeds `config.refresh_ttl`.
    #[must_use]
    pub fn is_stale(&self, ctx: &Ctx) -> bool {
        let elapsed = ctx.clock().elapsed().saturating_sub(self.loaded_at);
        elapsed >= self.config.refresh_ttl
    }

    /// Resolve a [`SecretManifest`] using injected Service Binding, HTTPS, and
    /// environment lookup providers.
    ///
    /// Precedence order:
    /// 1. `service_binding` when `Some`.
    /// 2. `https_transport` when vault URL and vault token are configured.
    /// 3. `env_lookup` deploy-time fallback.
    ///
    /// Fails closed when any key declared in the manifest environment is
    /// missing.
    ///
    /// # Errors
    /// Returns [`SecretBagError`] when manifest resolution, transport calls,
    /// response decoding, or required-key validation fails.
    #[instrument(skip_all, fields(env_name, service_binding = %config.service_binding))]
    pub async fn load_with_providers(
        manifest: &SecretManifest,
        env_name: &str,
        config: SecretBagConfig,
        ctx: &Ctx,
        service_binding: Option<&dyn SecretBagTransport>,
        https_transport: Option<&dyn SecretBagTransport>,
        env_lookup: &(dyn Fn(&str) -> Option<String> + Send + Sync),
    ) -> Result<Self, SecretBagError> {
        let (values, source) = resolve_with_providers(
            manifest,
            env_name,
            &config,
            service_binding,
            https_transport,
            env_lookup,
        )
        .await?;
        let loaded_at = ctx.clock().elapsed();
        Ok(Self {
            values,
            source,
            loaded_at,
            config,
        })
    }

    /// Reload secret values using injected providers and update the bag on
    /// success.
    ///
    /// Previous values stay intact if the refresh fails.
    ///
    /// # Errors
    /// Returns [`SecretBagError`] when resolution or validation fails.
    #[instrument(skip_all, fields(env_name, current_source = ?self.source))]
    pub async fn refresh_with_providers(
        &mut self,
        manifest: &SecretManifest,
        env_name: &str,
        ctx: &Ctx,
        service_binding: Option<&dyn SecretBagTransport>,
        https_transport: Option<&dyn SecretBagTransport>,
        env_lookup: &(dyn Fn(&str) -> Option<String> + Send + Sync),
    ) -> Result<(), SecretBagError> {
        let (new_values, new_source) = resolve_with_providers(
            manifest,
            env_name,
            &self.config,
            service_binding,
            https_transport,
            env_lookup,
        )
        .await?;
        self.values = new_values;
        self.source = new_source;
        self.loaded_at = ctx.clock().elapsed();
        info!(
            source = ?self.source,
            key_count = self.values.len(),
            "refreshed secret bag"
        );
        Ok(())
    }

    /// Refresh the bag with injected providers only when [`Self::is_stale`] is
    /// `true`.
    ///
    /// Returns `Ok(true)` when a refresh ran and `Ok(false)` when the cached
    /// values are still fresh.
    ///
    /// # Errors
    /// Returns [`SecretBagError`] when a triggered refresh fails.
    #[instrument(skip_all, fields(env_name, current_source = ?self.source))]
    pub async fn refresh_if_stale_with_providers(
        &mut self,
        manifest: &SecretManifest,
        env_name: &str,
        ctx: &Ctx,
        service_binding: Option<&dyn SecretBagTransport>,
        https_transport: Option<&dyn SecretBagTransport>,
        env_lookup: &(dyn Fn(&str) -> Option<String> + Send + Sync),
    ) -> Result<bool, SecretBagError> {
        if !self.is_stale(ctx) {
            debug!(
                source = ?self.source,
                key_count = self.values.len(),
                "secret bag is fresh; skipping refresh"
            );
            return Ok(false);
        }
        self.refresh_with_providers(
            manifest,
            env_name,
            ctx,
            service_binding,
            https_transport,
            env_lookup,
        )
        .await?;
        Ok(true)
    }

    /// Resolve a [`SecretManifest`] on a native host using `foundation_netio`
    /// for scoped vault token HTTPS resolution and `std::env::var` for
    /// environment fallback.
    ///
    /// # Errors
    /// Returns [`SecretBagError`] when resolution or required-key validation
    /// fails.
    #[cfg(not(target_family = "wasm"))]
    #[instrument(skip_all, fields(env_name))]
    pub async fn load_native(
        manifest: &SecretManifest,
        env_name: &str,
        config: SecretBagConfig,
        ctx: &Ctx,
    ) -> Result<Self, SecretBagError> {
        let transport = NativeHttpSecretTransport::from_config(&config);
        let env_lookup = |key: &str| std::env::var(key).ok();
        Self::load_with_providers(
            manifest,
            env_name,
            config,
            ctx,
            None,
            Some(&transport),
            &env_lookup,
        )
        .await
    }

    /// Reload this [`SecretBag`] on a native host.
    ///
    /// # Errors
    /// Returns [`SecretBagError`] when refresh or required-key validation
    /// fails.
    #[cfg(not(target_family = "wasm"))]
    #[instrument(skip_all, fields(env_name, current_source = ?self.source))]
    pub async fn refresh_native(
        &mut self,
        manifest: &SecretManifest,
        env_name: &str,
        ctx: &Ctx,
    ) -> Result<(), SecretBagError> {
        let transport = NativeHttpSecretTransport::from_config(&self.config);
        let env_lookup = |key: &str| std::env::var(key).ok();
        self.refresh_with_providers(manifest, env_name, ctx, None, Some(&transport), &env_lookup)
            .await
    }

    /// Refresh this [`SecretBag`] on a native host only when
    /// [`Self::is_stale`] is `true`.
    ///
    /// # Errors
    /// Returns [`SecretBagError`] when a triggered refresh fails.
    #[cfg(not(target_family = "wasm"))]
    #[instrument(skip_all, fields(env_name, current_source = ?self.source))]
    pub async fn refresh_if_stale_native(
        &mut self,
        manifest: &SecretManifest,
        env_name: &str,
        ctx: &Ctx,
    ) -> Result<bool, SecretBagError> {
        if !self.is_stale(ctx) {
            return Ok(false);
        }
        self.refresh_native(manifest, env_name, ctx).await?;
        Ok(true)
    }

    /// Resolve a [`SecretManifest`] inside a Cloudflare Worker using the
    /// three-tier precedence:
    ///
    /// 1. Service Binding (`config.service_binding`, default `SECRETS_VAULT`).
    /// 2. Scoped vault token over HTTPS via `worker::Fetch`.
    /// 3. Worker `env.secret(key)` / `env.var(key)` fallback.
    ///
    /// # Errors
    /// Returns [`SecretBagError`] when resolution or required-key validation
    /// fails.
    #[cfg(all(target_family = "wasm", feature = "worker"))]
    #[instrument(skip_all, fields(env_name, service_binding = %config.service_binding))]
    pub async fn load_worker(
        manifest: &SecretManifest,
        env_name: &str,
        env: &worker::Env,
        config: SecretBagConfig,
        ctx: &Ctx,
    ) -> Result<Self, SecretBagError> {
        let (values, source) = resolve_worker(manifest, env_name, env, &config).await?;
        let loaded_at = ctx.clock().elapsed();
        Ok(Self {
            values,
            source,
            loaded_at,
            config,
        })
    }

    /// Reload this [`SecretBag`] inside a Cloudflare Worker.
    ///
    /// # Errors
    /// Returns [`SecretBagError`] when refresh or required-key validation
    /// fails.
    #[cfg(all(target_family = "wasm", feature = "worker"))]
    #[instrument(skip_all, fields(env_name, current_source = ?self.source))]
    pub async fn refresh_worker(
        &mut self,
        manifest: &SecretManifest,
        env_name: &str,
        env: &worker::Env,
        ctx: &Ctx,
    ) -> Result<(), SecretBagError> {
        let (new_values, new_source) =
            resolve_worker(manifest, env_name, env, &self.config).await?;
        self.values = new_values;
        self.source = new_source;
        self.loaded_at = ctx.clock().elapsed();
        info!(
            source = ?self.source,
            key_count = self.values.len(),
            "refreshed worker secret bag"
        );
        Ok(())
    }

    /// Refresh this [`SecretBag`] inside a Cloudflare Worker only when
    /// [`Self::is_stale`] is `true`.
    ///
    /// # Errors
    /// Returns [`SecretBagError`] when a triggered refresh fails.
    #[cfg(all(target_family = "wasm", feature = "worker"))]
    #[instrument(skip_all, fields(env_name, current_source = ?self.source))]
    pub async fn refresh_if_stale_worker(
        &mut self,
        manifest: &SecretManifest,
        env_name: &str,
        env: &worker::Env,
        ctx: &Ctx,
    ) -> Result<bool, SecretBagError> {
        if !self.is_stale(ctx) {
            return Ok(false);
        }
        self.refresh_worker(manifest, env_name, env, ctx).await?;
        Ok(true)
    }
}

fn lookup_trimmed(
    override_val: Option<&str>,
    env_var: &str,
    env_lookup: &dyn Fn(&str) -> Option<String>,
) -> Option<String> {
    override_val
        .map(str::to_string)
        .or_else(|| env_lookup(env_var))
        .map(|val| val.trim().to_string())
        .filter(|val| !val.is_empty())
}

fn lookup_secret_trimmed(
    override_val: Option<&Zeroizing<String>>,
    env_var: &str,
    env_lookup: &dyn Fn(&str) -> Option<String>,
) -> Option<Zeroizing<String>> {
    override_val
        .map(|val| val.as_str().trim().to_string())
        .or_else(|| env_lookup(env_var).map(|val| val.trim().to_string()))
        .filter(|val| !val.is_empty())
        .map(Zeroizing::new)
}

fn collect_cf_access_headers(
    config: &SecretBagConfig,
    env_lookup: &dyn Fn(&str) -> Option<String>,
) -> Vec<(String, Zeroizing<String>)> {
    let mut headers = Vec::new();
    if let Some(client_id) = lookup_trimmed(
        config.cf_access_client_id.as_deref(),
        &config.cf_access_client_id_env,
        env_lookup,
    ) {
        headers.push(("CF-Access-Client-Id".to_string(), Zeroizing::new(client_id)));
    }
    if let Some(client_secret) = lookup_secret_trimmed(
        config.cf_access_client_secret.as_ref(),
        &config.cf_access_client_secret_env,
        env_lookup,
    ) {
        headers.push(("CF-Access-Client-Secret".to_string(), client_secret));
    }
    headers
}

fn validate_plan_keys(
    plan: &ResolvedManifestPlan,
    values: &BTreeMap<String, Zeroizing<String>>,
) -> Result<(), SecretBagError> {
    let mut missing: Vec<String> = plan
        .mappings
        .keys()
        .filter(|key| !values.contains_key(*key))
        .cloned()
        .collect();
    if missing.is_empty() {
        return Ok(());
    }
    missing.sort();
    Err(SecretBagError::MissingRequiredKeys { missing })
}

fn parse_and_validate_resolve_response(
    plan: &ResolvedManifestPlan,
    response: &SecretResolveHttpResponse,
) -> Result<BTreeMap<String, Zeroizing<String>>, SecretBagError> {
    if !(200..=299).contains(&response.status) {
        let message = extract_http_error_message(response.body.as_bytes(), response.status);
        return Err(SecretBagError::HttpStatus {
            status: response.status,
            message,
        });
    }
    let resolved = parse_resolve_response_json(response.body.as_str())?;
    let map = resolved.into_inner();
    validate_plan_keys(plan, &map)?;
    Ok(map)
}

fn extract_http_error_message(bytes: &[u8], status: u16) -> String {
    if let Ok(value) = serde_json::from_slice::<serde_json::Value>(bytes) {
        if let Some(msg) = value.get("error").and_then(serde_json::Value::as_str) {
            return msg.to_string();
        }
    }
    let text = String::from_utf8_lossy(bytes).trim().to_string();
    if text.is_empty() {
        format!("vault resolve failed with HTTP {status}")
    } else {
        format!("vault resolve failed with HTTP {status}: {text}")
    }
}

fn resolve_from_env_fallback(
    plan: &ResolvedManifestPlan,
    env_lookup: &dyn Fn(&str) -> Option<String>,
) -> Result<BTreeMap<String, Zeroizing<String>>, SecretBagError> {
    let mut values = BTreeMap::new();
    let mut missing = Vec::new();
    for key in plan.mappings.keys() {
        match env_lookup(key).filter(|val| !val.is_empty()) {
            Some(val) => {
                values.insert(key.clone(), Zeroizing::new(val));
            }
            None => {
                missing.push(key.clone());
            }
        }
    }
    if !missing.is_empty() {
        missing.sort();
        warn!(
            vault = %plan.vault,
            env_name = %plan.env_name,
            missing_keys = ?missing,
            "deploy-time environment fallback is missing required secrets"
        );
        return Err(SecretBagError::MissingRequiredKeys { missing });
    }
    Ok(values)
}

async fn resolve_via_service_binding(
    plan: &ResolvedManifestPlan,
    route_path: String,
    body_json: String,
    vault_token: Option<Zeroizing<String>>,
    binding_name: &str,
    binding_transport: &dyn SecretBagTransport,
) -> Result<(BTreeMap<String, Zeroizing<String>>, SecretBagSource), SecretBagError> {
    debug!(
        vault = %plan.vault,
        env_name = %plan.env_name,
        binding = %binding_name,
        "resolving secrets via service binding"
    );
    let request = SecretResolveHttpRequest {
        url: format!("https://internal{route_path}"),
        path: route_path,
        body_json,
        bearer_token: vault_token,
        cf_access_headers: Vec::new(),
    };
    let response = binding_transport.resolve(request).await.map_err(|err| {
        error!(
            vault = %plan.vault,
            env_name = %plan.env_name,
            error = %err,
            "service binding secret resolution failed"
        );
        err
    })?;
    let values = parse_and_validate_resolve_response(plan, &response)?;
    info!(
        vault = %plan.vault,
        env_name = %plan.env_name,
        source = ?SecretBagSource::ServiceBinding,
        key_count = values.len(),
        "resolved secret bag"
    );
    Ok((values, SecretBagSource::ServiceBinding))
}

fn is_loopback_http_authority(rest: &str) -> bool {
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host_port = authority.rsplit('@').next().unwrap_or("");
    if host_port.starts_with('[') {
        let Some(close_idx) = host_port.find(']') else {
            return false;
        };
        let host = &host_port[..=close_idx];
        let after_bracket = &host_port[close_idx + 1..];
        let valid_port_suffix = after_bracket.is_empty() || after_bracket.starts_with(':');
        return valid_port_suffix && host.eq_ignore_ascii_case("[::1]");
    }
    let host = host_port.split(':').next().unwrap_or("");
    host.eq_ignore_ascii_case("localhost") || host == "127.0.0.1"
}

fn validate_vault_base_url(
    base_url: &str,
    allow_insecure_http: bool,
) -> Result<&str, SecretBagError> {
    let trimmed_base = base_url.trim_end_matches('/');
    if trimmed_base.starts_with("https://") {
        return Ok(trimmed_base);
    }
    if let Some(rest) = trimmed_base.strip_prefix("http://") {
        if allow_insecure_http || is_loopback_http_authority(rest) {
            return Ok(trimmed_base);
        }
        return Err(SecretBagError::Configuration(format!(
            "insecure http:// vault URL is only allowed for loopback hosts or when allow_insecure_http is true, got {base_url:?}"
        )));
    }
    Err(SecretBagError::Configuration(format!(
        "vault URL must start with https:// or http://, got {base_url:?}"
    )))
}

struct HttpsResolveTarget<'a> {
    base_url: &'a str,
    allow_insecure_http: bool,
    token: Zeroizing<String>,
    cf_access_headers: Vec<(String, Zeroizing<String>)>,
}

async fn resolve_via_https_token(
    plan: &ResolvedManifestPlan,
    route_path: String,
    body_json: String,
    target: HttpsResolveTarget<'_>,
    https_transport: Option<&dyn SecretBagTransport>,
) -> Result<(BTreeMap<String, Zeroizing<String>>, SecretBagSource), SecretBagError> {
    let trimmed_base = validate_vault_base_url(target.base_url, target.allow_insecure_http)?;
    let Some(transport) = https_transport else {
        return Err(SecretBagError::Configuration(
            "vault URL and token are configured but no HTTPS transport was provided".to_string(),
        ));
    };
    debug!(
        vault = %plan.vault,
        env_name = %plan.env_name,
        cf_access_header_count = target.cf_access_headers.len(),
        "resolving secrets via scoped vault token over HTTPS"
    );
    let request = SecretResolveHttpRequest {
        url: format!("{trimmed_base}{route_path}"),
        path: route_path,
        body_json,
        bearer_token: Some(target.token),
        cf_access_headers: target.cf_access_headers,
    };
    let response = transport.resolve(request).await.map_err(|err| {
        error!(
            vault = %plan.vault,
            env_name = %plan.env_name,
            error = %err,
            "HTTPS secret resolution failed"
        );
        err
    })?;
    let values = parse_and_validate_resolve_response(plan, &response)?;
    info!(
        vault = %plan.vault,
        env_name = %plan.env_name,
        source = ?SecretBagSource::ScopedVaultToken,
        key_count = values.len(),
        "resolved secret bag"
    );
    Ok((values, SecretBagSource::ScopedVaultToken))
}

async fn resolve_with_providers(
    manifest: &SecretManifest,
    env_name: &str,
    config: &SecretBagConfig,
    service_binding: Option<&dyn SecretBagTransport>,
    https_transport: Option<&dyn SecretBagTransport>,
    env_lookup: &dyn Fn(&str) -> Option<String>,
) -> Result<(BTreeMap<String, Zeroizing<String>>, SecretBagSource), SecretBagError> {
    let plan = manifest.resolve_for_env(env_name)?;
    let route_path = resolve_route_path(&plan.vault);
    let body_json = build_resolve_request_json(manifest, env_name)?;
    let vault_token = lookup_secret_trimmed(
        config.vault_token.as_ref(),
        &config.vault_token_env,
        env_lookup,
    );

    // Tier 1: Cloudflare Worker Service Binding.
    if let Some(binding_transport) = service_binding {
        return resolve_via_service_binding(
            &plan,
            route_path,
            body_json,
            vault_token,
            &config.service_binding,
            binding_transport,
        )
        .await;
    }

    // Tier 2: Scoped vault token over authenticated HTTPS.
    let vault_url = lookup_trimmed(
        config.vault_url.as_deref(),
        &config.vault_url_env,
        env_lookup,
    );
    match (vault_url, vault_token) {
        (Some(base_url), Some(token)) => {
            let cf_access_headers = collect_cf_access_headers(config, env_lookup);
            return resolve_via_https_token(
                &plan,
                route_path,
                body_json,
                HttpsResolveTarget {
                    base_url: &base_url,
                    allow_insecure_http: config.allow_insecure_http,
                    token,
                    cf_access_headers,
                },
                https_transport,
            )
            .await;
        }
        (Some(_), None) => {
            return Err(SecretBagError::Configuration(format!(
                "{} is set without {}; configure both or clear both",
                config.vault_url_env, config.vault_token_env
            )));
        }
        (None, Some(_)) => {
            return Err(SecretBagError::Configuration(format!(
                "{} is set without {}; configure both or clear both",
                config.vault_token_env, config.vault_url_env
            )));
        }
        (None, None) => {}
    }

    // Tier 3: Deploy-time environment fallback.
    debug!(
        vault = %plan.vault,
        env_name = %plan.env_name,
        "resolving secrets via deploy-time environment fallback"
    );
    let values = resolve_from_env_fallback(&plan, env_lookup)?;
    info!(
        vault = %plan.vault,
        env_name = %plan.env_name,
        source = ?SecretBagSource::EnvironmentFallback,
        key_count = values.len(),
        "resolved secret bag"
    );
    Ok((values, SecretBagSource::EnvironmentFallback))
}

#[cfg(all(target_family = "wasm", feature = "worker"))]
fn worker_env_lookup(env: &worker::Env, key: &str) -> Option<String> {
    env.secret(key)
        .ok()
        .map(|value| value.to_string())
        .or_else(|| env.var(key).ok().map(|value| value.to_string()))
        .filter(|value| !value.is_empty())
}

#[cfg(all(target_family = "wasm", feature = "worker"))]
fn build_worker_resolve_request(
    request: &SecretResolveHttpRequest,
) -> Result<worker::Request, SecretBagError> {
    let headers = worker::Headers::new();
    headers
        .set("Content-Type", "application/json")
        .map_err(|err| SecretBagError::Transport(format!("setting Content-Type header: {err}")))?;
    if let Some(ref token) = request.bearer_token {
        headers
            .set("Authorization", &format!("Bearer {}", token.as_str()))
            .map_err(|err| {
                SecretBagError::Transport(format!("setting Authorization header: {err}"))
            })?;
    }
    for (name, value) in &request.cf_access_headers {
        headers
            .set(name, value.as_str())
            .map_err(|err| SecretBagError::Transport(format!("setting header {name}: {err}")))?;
    }
    let mut init = worker::RequestInit::new();
    init.with_method(worker::Method::Post);
    init.with_headers(headers);
    init.with_body(Some(wasm_bindgen::JsValue::from_str(&request.body_json)));
    worker::Request::new_with_init(&request.url, &init)
        .map_err(|err| SecretBagError::Transport(format!("building Worker resolve request: {err}")))
}

#[cfg(all(target_family = "wasm", feature = "worker"))]
async fn read_worker_resolve_response(
    mut response: worker::Response,
    config: &SecretBagConfig,
) -> Result<SecretResolveHttpResponse, SecretBagError> {
    let status = response.status_code();
    let text = response
        .text()
        .await
        .map_err(|err| SecretBagError::Transport(format!("reading Worker resolve body: {err}")))?;
    if !(200..=299).contains(&status) {
        let mut bytes = text.into_bytes();
        if bytes.len() > config.max_error_bytes {
            bytes.truncate(config.max_error_bytes);
        }
        let message = extract_http_error_message(&bytes, status);
        return Err(SecretBagError::HttpStatus { status, message });
    }
    if text.len() > config.max_response_bytes {
        return Err(SecretBagError::Transport(format!(
            "resolve response exceeded limit of {} bytes",
            config.max_response_bytes
        )));
    }
    Ok(SecretResolveHttpResponse {
        status,
        body: Zeroizing::new(text),
    })
}

#[cfg(all(target_family = "wasm", feature = "worker"))]
async fn resolve_worker(
    manifest: &SecretManifest,
    env_name: &str,
    env: &worker::Env,
    config: &SecretBagConfig,
) -> Result<(BTreeMap<String, Zeroizing<String>>, SecretBagSource), SecretBagError> {
    let plan = manifest.resolve_for_env(env_name)?;
    let route_path = resolve_route_path(&plan.vault);
    let body_json = build_resolve_request_json(manifest, env_name)?;
    let env_lookup = |key: &str| worker_env_lookup(env, key);
    let vault_token = lookup_secret_trimmed(
        config.vault_token.as_ref(),
        &config.vault_token_env,
        &env_lookup,
    );

    // Tier 1: Cloudflare Worker Service Binding.
    if let Ok(fetcher) = env.service(&config.service_binding) {
        debug!(
            vault = %plan.vault,
            env_name = %plan.env_name,
            binding = %config.service_binding,
            "resolving worker secrets via service binding"
        );
        let req_spec = SecretResolveHttpRequest {
            url: format!("https://internal{route_path}"),
            path: route_path,
            body_json,
            bearer_token: vault_token,
            cf_access_headers: Vec::new(),
        };
        let worker_req = build_worker_resolve_request(&req_spec)?;
        let http_resp = fetcher.fetch_request(worker_req).await.map_err(|err| {
            SecretBagError::Transport(format!("service binding fetch failed: {err}"))
        })?;
        let response: worker::Response = http_resp.try_into().map_err(|err| {
            SecretBagError::Transport(format!("service binding response conversion failed: {err}"))
        })?;
        let parsed = read_worker_resolve_response(response, config).await?;
        let values = parse_and_validate_resolve_response(&plan, &parsed)?;
        info!(
            vault = %plan.vault,
            env_name = %plan.env_name,
            source = ?SecretBagSource::ServiceBinding,
            key_count = values.len(),
            "resolved worker secret bag"
        );
        return Ok((values, SecretBagSource::ServiceBinding));
    }

    // Tier 2: Scoped vault token over authenticated HTTPS via `worker::Fetch`.
    let vault_url = lookup_trimmed(
        config.vault_url.as_deref(),
        &config.vault_url_env,
        &env_lookup,
    );
    match (vault_url, vault_token) {
        (Some(base_url), Some(token)) => {
            let trimmed_base = validate_vault_base_url(&base_url, config.allow_insecure_http)?;
            let cf_access_headers = collect_cf_access_headers(config, &env_lookup);
            debug!(
                vault = %plan.vault,
                env_name = %plan.env_name,
                cf_access_header_count = cf_access_headers.len(),
                "resolving worker secrets via scoped vault token over HTTPS"
            );
            let req_spec = SecretResolveHttpRequest {
                url: format!("{trimmed_base}{route_path}"),
                path: route_path,
                body_json,
                bearer_token: Some(token),
                cf_access_headers,
            };
            let worker_req = build_worker_resolve_request(&req_spec)?;
            let response = worker::Fetch::Request(worker_req)
                .send()
                .await
                .map_err(|err| {
                    SecretBagError::Transport(format!("worker HTTPS fetch failed: {err}"))
                })?;
            let parsed = read_worker_resolve_response(response, config).await?;
            let values = parse_and_validate_resolve_response(&plan, &parsed)?;
            info!(
                vault = %plan.vault,
                env_name = %plan.env_name,
                source = ?SecretBagSource::ScopedVaultToken,
                key_count = values.len(),
                "resolved worker secret bag"
            );
            return Ok((values, SecretBagSource::ScopedVaultToken));
        }
        (Some(_), None) => {
            return Err(SecretBagError::Configuration(format!(
                "{} is set without {}; configure both or clear both",
                config.vault_url_env, config.vault_token_env
            )));
        }
        (None, Some(_)) => {
            return Err(SecretBagError::Configuration(format!(
                "{} is set without {}; configure both or clear both",
                config.vault_token_env, config.vault_url_env
            )));
        }
        (None, None) => {}
    }

    // Tier 3: Deploy-time Worker env fallback.
    debug!(
        vault = %plan.vault,
        env_name = %plan.env_name,
        "resolving worker secrets via deploy-time env fallback"
    );
    let values = resolve_from_env_fallback(&plan, &env_lookup)?;
    info!(
        vault = %plan.vault,
        env_name = %plan.env_name,
        source = ?SecretBagSource::EnvironmentFallback,
        key_count = values.len(),
        "resolved worker secret bag"
    );
    Ok((values, SecretBagSource::EnvironmentFallback))
}
