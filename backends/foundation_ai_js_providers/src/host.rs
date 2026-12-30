//! Host port traits, injected context integration, and guarded Hypertext Transfer Protocol (HTTP) client.
//!
//! All external side effects (clocks, entropy, Domain Name System (DNS)
//! resolution, network transport, and runtime backends) sit behind traits and
//! `foundation_context::Ctx`. Core logic performs zero global clock or random
//! number calls.

use std::net::IpAddr;
use std::sync::Arc;

use async_trait::async_trait;
use foundation_context::Ctx;
use serde::{Deserialize, Serialize};

use crate::auth::AuthMode;
use crate::config::{ExecutionLimits, RedactionConfig};
use crate::error::StructuredError;
use crate::permissions::{PermissionSnapshot, ValidatedTarget};
use crate::redaction::SecretRedactor;
use crate::state::{AbortToken, NetworkHandleGuard, ResourceSnapshot, RuntimeResourceCounters};
use crate::stream::JsExecutionStream;

/// Adapter script or prebuilt handler selected for one execution.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AdapterSource {
    /// Inline JavaScript (JS) module or script executed by a JS runtime backend.
    InlineScript {
        /// Human-readable adapter script name.
        name: String,
        /// JavaScript source code to evaluate.
        source: String,
    },
    /// Named handler resolved by an injected edge or mock executor.
    PrebuiltHandler {
        /// Handler identifier.
        name: String,
    },
}

impl AdapterSource {
    /// Creates an inline JavaScript adapter source.
    #[must_use]
    pub fn inline_script(name: impl Into<String>, source: impl Into<String>) -> Self {
        Self::InlineScript {
            name: name.into(),
            source: source.into(),
        }
    }

    /// Creates a named prebuilt adapter source.
    #[must_use]
    pub fn prebuilt_handler(name: impl Into<String>) -> Self {
        Self::PrebuiltHandler { name: name.into() }
    }
}

/// Outbound HTTP request passed through `GuardedHttpClient` to a `NetworkTransport`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HttpRequest {
    /// HTTP method (`GET`, `POST`, etc.).
    pub method: String,
    /// Target URL string.
    pub url: String,
    /// Request headers as ordered name-value pairs.
    pub headers: Vec<(String, String)>,
    /// Optional request body bytes.
    pub body: Option<Vec<u8>>,
    /// Connect-time resolved IP addresses pinned by `GuardedHttpClient`.
    #[serde(default)]
    pub resolved_ips: Vec<IpAddr>,
}

impl HttpRequest {
    /// Creates a simple `GET` request.
    #[must_use]
    pub fn get(url: impl Into<String>) -> Self {
        Self {
            method: "GET".to_string(),
            url: url.into(),
            headers: Vec::new(),
            body: None,
            resolved_ips: Vec::new(),
        }
    }

    /// Creates a `POST` request with body bytes.
    #[must_use]
    pub fn post(url: impl Into<String>, body: impl Into<Vec<u8>>) -> Self {
        Self {
            method: "POST".to_string(),
            url: url.into(),
            headers: Vec::new(),
            body: Some(body.into()),
            resolved_ips: Vec::new(),
        }
    }

    /// Appends one HTTP header.
    #[must_use]
    pub fn with_header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.push((name.into(), value.into()));
        self
    }
}

/// HTTP response returned by a `NetworkTransport`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HttpResponse {
    /// HTTP status code.
    pub status: u16,
    /// Response headers as ordered name-value pairs.
    pub headers: Vec<(String, String)>,
    /// Response body bytes.
    pub body: Vec<u8>,
}

impl HttpResponse {
    /// Looks up the first matching header value case-insensitively.
    #[must_use]
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

/// Port trait for connect-time DNS resolution so tests can inject deterministic records.
#[async_trait]
pub trait DnsResolver: Send + Sync {
    /// Resolves `host:port` into IP addresses for connect-time sandbox validation.
    async fn resolve(&self, host: &str, port: u16) -> Result<Vec<IpAddr>, StructuredError>;
}

/// Port trait for outbound HTTP transport execution.
#[async_trait]
pub trait NetworkTransport: Send + Sync {
    /// Sends one already-validated HTTP request without following redirects automatically.
    async fn send(
        &self,
        request: HttpRequest,
        abort: AbortToken,
    ) -> Result<HttpResponse, StructuredError>;
}

/// Native DNS resolver backed by the operating system resolver.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemDnsResolver;

#[cfg(not(target_arch = "wasm32"))]
#[async_trait]
impl DnsResolver for SystemDnsResolver {
    async fn resolve(&self, host: &str, port: u16) -> Result<Vec<IpAddr>, StructuredError> {
        if let Ok(ip) = host.parse::<IpAddr>() {
            return Ok(vec![ip]);
        }
        let target = format!("{host}:{port}");
        std::net::ToSocketAddrs::to_socket_addrs(&target)
            .map(|iter| iter.map(|addr| addr.ip()).collect::<Vec<_>>())
            .map_err(|err| {
                StructuredError::network_transport(format!("DNS lookup failed for '{host}': {err}"))
            })
    }
}

/// In-memory DNS resolver for edge worker or deterministic tests when no native DNS exists.
#[derive(Debug, Default, Clone)]
pub struct StaticDnsResolver {
    records: std::collections::BTreeMap<String, Vec<IpAddr>>,
}

impl StaticDnsResolver {
    /// Creates an empty static DNS table.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers resolved IP addresses for a lowercase hostname.
    #[must_use]
    pub fn with_record(mut self, host: impl Into<String>, ips: Vec<IpAddr>) -> Self {
        self.records.insert(host.into().to_ascii_lowercase(), ips);
        self
    }
}

#[async_trait]
impl DnsResolver for StaticDnsResolver {
    async fn resolve(&self, host: &str, _port: u16) -> Result<Vec<IpAddr>, StructuredError> {
        let lower = host.to_ascii_lowercase();
        if let Ok(ip) = lower.parse::<IpAddr>() {
            return Ok(vec![ip]);
        }
        if let Some(ips) = self.records.get(&lower) {
            return Ok(ips.clone());
        }
        if lower == "localhost" {
            return Ok(vec![IpAddr::from([127, 0, 0, 1])]);
        }
        // Public documentation fallback only when explicitly registered; otherwise fail transport.
        Err(StructuredError::network_transport(format!(
            "no DNS record configured for '{host}'"
        )))
    }
}

/// Guarded HTTP client shared by native Deno and edge worker runtimes.
///
/// Enforces URL canonicalization, HTTPS scheme rules, connect-time DNS IP
/// validation, redirect hop limits, cross-origin sensitive header stripping,
/// handle tracking, and abort checks identically across platforms.
#[derive(Clone)]
pub struct GuardedHttpClient {
    permissions: PermissionSnapshot,
    dns: Arc<dyn DnsResolver>,
    transport: Arc<dyn NetworkTransport>,
    redaction_config: RedactionConfig,
    redactor: Arc<SecretRedactor>,
    counters: Arc<RuntimeResourceCounters>,
}

impl GuardedHttpClient {
    /// Creates a new guarded HTTP client bound to one execution's immutable permission snapshot.
    #[must_use]
    pub fn new(
        permissions: PermissionSnapshot,
        dns: Arc<dyn DnsResolver>,
        transport: Arc<dyn NetworkTransport>,
        redaction_config: RedactionConfig,
        redactor: Arc<SecretRedactor>,
        counters: Arc<RuntimeResourceCounters>,
    ) -> Self {
        Self {
            permissions,
            dns,
            transport,
            redaction_config,
            redactor,
            counters,
        }
    }

    /// Executes an HTTP request with full sandbox validation, redirect handling, and redaction.
    ///
    /// # Errors
    ///
    /// Returns `Cancellation`, `PermissionDenial`, or `NetworkTransport` with redacted text.
    #[tracing::instrument(skip(self, request, abort), fields(method = %request.method))]
    pub async fn execute(
        &self,
        mut request: HttpRequest,
        abort: AbortToken,
    ) -> Result<HttpResponse, StructuredError> {
        if abort.is_aborted() {
            return Err(StructuredError::cancellation(
                "HTTP request cancelled before dispatch",
            ));
        }

        let mut target: ValidatedTarget = self
            .permissions
            .validate_url(&request.url)
            .map_err(|err| self.redactor.redact_error(err))?;

        let mut hop: usize = 0;
        loop {
            if abort.is_aborted() {
                return Err(StructuredError::cancellation(
                    "HTTP request cancelled before send",
                ));
            }

            let resolved_ips = self
                .dns
                .resolve(&target.canonical_host, target.port)
                .await
                .map_err(|err| self.redactor.redact_error(err))?;

            self.permissions
                .validate_resolved_ips(&target, &resolved_ips)
                .map_err(|err| self.redactor.redact_error(err))?;

            request.url = target.url.to_string();
            request.resolved_ips = resolved_ips;

            let handle_guard = NetworkHandleGuard::acquire(Arc::clone(&self.counters));
            let response = self
                .transport
                .send(request.clone(), abort.clone())
                .await
                .map_err(|err| self.redactor.redact_error(err))?;
            drop(handle_guard);

            if is_redirect_status(response.status) {
                let Some(location) = response.header("location") else {
                    return Ok(response);
                };
                let next_target = self
                    .permissions
                    .validate_redirect(
                        &target,
                        location,
                        hop,
                        &mut request.headers,
                        &self.redaction_config.sensitive_headers,
                    )
                    .map_err(|err| self.redactor.redact_error(err))?;

                if response.status == 303 {
                    request.method = "GET".to_string();
                    request.body = None;
                }
                target = next_target;
                hop = hop.saturating_add(1);
                continue;
            }

            return Ok(response);
        }
    }
}

const fn is_redirect_status(status: u16) -> bool {
    matches!(status, 301 | 302 | 303 | 307 | 308)
}

/// Validated execution plan passed from `JsProviderRuntime` into a `RuntimeBackend`.
#[derive(Clone)]
pub struct ExecutionPlan {
    /// Target registered provider identifier.
    pub provider_id: String,
    /// Validated explicit caller authentication mode.
    pub auth_mode: AuthMode,
    /// Validated opaque request payload bytes.
    pub payload: Vec<u8>,
    /// Validated execution limits.
    pub limits: ExecutionLimits,
    /// Immutable permission snapshot captured at execution start.
    pub permissions: PermissionSnapshot,
    /// Selected adapter source.
    pub adapter_source: AdapterSource,
    /// Redaction configuration.
    pub redaction_config: RedactionConfig,
    /// Prebuilt secret redactor seeded with caller auth and explicit provider env bindings.
    pub redactor: Arc<SecretRedactor>,
    /// Unforgeable per-execution stream handle token generated from injected `Ctx` entropy.
    pub execution_token: String,
    /// Injected execution context providing clock, entropy, and identifier sources.
    pub ctx: Ctx,
}

impl std::fmt::Debug for ExecutionPlan {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ExecutionPlan")
            .field("provider_id", &self.provider_id)
            .field("auth_mode", &self.auth_mode)
            .field("payload_len", &self.payload.len())
            .field("limits", &self.limits)
            .field("permissions", &self.permissions)
            .field("adapter_source", &self.adapter_source)
            .finish_non_exhaustive()
    }
}

/// Generates an unforgeable per-execution handle token from injected `Ctx` entropy.
///
/// # Errors
///
/// Returns `AdapterRuntime` when the injected `Ctx` lacks an `Env` bundle.
pub fn generate_execution_token(ctx: &Ctx) -> Result<String, StructuredError> {
    let env = ctx.env().ok_or_else(|| {
        StructuredError::adapter_runtime("missing injected Env bundle in execution Ctx")
    })?;
    let mut bytes = [0u8; 16];
    env.entropy().fill(&mut bytes).map_err(|err| {
        StructuredError::adapter_runtime(format!(
            "entropy source failed for execution token: {err}"
        ))
    })?;
    let mut out = String::with_capacity(32);
    for byte in bytes {
        let hi = byte >> 4;
        let lo = byte & 0x0f;
        out.push(hex_char(hi));
        out.push(hex_char(lo));
    }
    Ok(out)
}

const fn hex_char(nibble: u8) -> char {
    match nibble {
        0..=9 => (b'0' + nibble) as char,
        10..=15 => (b'a' + (nibble - 10)) as char,
        _ => '0',
    }
}

/// Backend contract implemented by native Deno and edge worker runtimes.
pub trait RuntimeBackend: Send + Sync {
    /// Launches one validated, snapshotted execution and returns its ordered stream.
    ///
    /// # Errors
    ///
    /// Returns `ResourceLimit` when concurrent execution limits are reached, or
    /// `AdapterRuntime` when backend launch fails.
    fn start(&self, plan: ExecutionPlan) -> Result<JsExecutionStream, StructuredError>;

    /// Returns the backend's current runtime-wide resource snapshot.
    fn resource_snapshot(&self) -> ResourceSnapshot;
}
