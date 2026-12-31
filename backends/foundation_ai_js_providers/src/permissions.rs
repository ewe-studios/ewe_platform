//! Deny-by-default provider permissions, canonical host validation, and snapshots.
//!
//! Each provider owns an immutable permission profile snapshot captured at
//! execution start. Outbound network calls validate Hypertext Transfer Protocol
//! Secure (HTTPS) schemes, canonical Internationalized Domain Name (IDN) hosts,
//! ports, connect-time Internet Protocol (IP) addresses, redirect hop limits,
//! and cross-origin header stripping.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::sync::Arc;

use foundation_context::sync::RwLock;
use serde::{Deserialize, Serialize};
use url::{Host, Url};

use crate::auth::AuthModeKind;
use crate::error::StructuredError;
use crate::host::AdapterSource;

/// Canonical allowed HTTPS host and Transmission Control Protocol (TCP) port.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct AllowedHost {
    /// Lowercase ASCII Punycode hostname.
    pub host: String,
    /// Target TCP port (`1..=65535`).
    pub port: u16,
}

impl AllowedHost {
    /// Creates an allowed HTTPS host on the default port `443`.
    ///
    /// # Errors
    ///
    /// Returns a `PermissionDenial` error when the host is empty, wildcard,
    /// malformed, contains userinfo, or names a disallowed IP address.
    pub fn https_default_port(host: &str) -> Result<Self, StructuredError> {
        Self::https(host, 443)
    }

    /// Creates a canonical allowed HTTPS host and port pair.
    ///
    /// # Errors
    ///
    /// Returns a `PermissionDenial` error when the host or port is invalid,
    /// wildcard, contains userinfo, or targets a private or metadata IP literal.
    pub fn https(raw_host: &str, port: u16) -> Result<Self, StructuredError> {
        if port == 0 {
            return Err(StructuredError::permission_denial(
                "allowed host port must be non-zero",
            ));
        }
        let canonical = canonicalize_allowed_host(raw_host)?;
        Ok(Self {
            host: canonical,
            port,
        })
    }
}

/// Canonicalizes a host string for an HTTPS allowlist entry.
///
/// Rejects empty strings, wildcards, schemes, paths, userinfo, and disallowed IP literals.
fn canonicalize_allowed_host(raw_host: &str) -> Result<String, StructuredError> {
    let trimmed = raw_host.trim();
    if trimmed.is_empty() {
        return Err(StructuredError::permission_denial(
            "allowed host must not be empty",
        ));
    }
    if trimmed.contains('*') {
        return Err(StructuredError::permission_denial(format!(
            "wildcard host '{trimmed}' is forbidden"
        )));
    }
    if trimmed.contains('@')
        || trimmed.contains("://")
        || trimmed.contains('/')
        || trimmed.contains('?')
        || trimmed.contains('#')
        || trimmed.chars().any(char::is_whitespace)
    {
        return Err(StructuredError::permission_denial(format!(
            "host '{trimmed}' contains forbidden URL syntax or userinfo"
        )));
    }

    // Reject bracketed or bare IP literals that belong to private/loopback/link-local/metadata ranges.
    let unbracketed = trimmed
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .unwrap_or(trimmed);
    if let Ok(ip) = unbracketed.parse::<IpAddr>() {
        if is_disallowed_ip(ip, false) {
            return Err(StructuredError::permission_denial(format!(
                "private, loopback, link-local, or reserved IP host '{ip}' is forbidden"
            )));
        }
        return Ok(ip.to_string());
    }

    // Reject host:port combined into the host parameter (caller passes port separately).
    if trimmed.contains(':') {
        return Err(StructuredError::permission_denial(format!(
            "host '{trimmed}' must not embed a port"
        )));
    }

    let ascii = idna::domain_to_ascii(trimmed).map_err(|err| {
        StructuredError::permission_denial(format!(
            "invalid internationalized domain name '{trimmed}': {err}"
        ))
    })?;
    let normalized = ascii.trim_end_matches('.').to_ascii_lowercase();
    if normalized.is_empty() {
        return Err(StructuredError::permission_denial(
            "normalized host must not be empty",
        ));
    }
    Ok(normalized)
}

/// Returns `true` when `ip` is private, loopback (unless opted in), link-local,
/// cloud metadata, unique local, unspecified, or reserved.
#[must_use]
pub fn is_disallowed_ip(ip: IpAddr, allow_loopback: bool) -> bool {
    match ip {
        IpAddr::V4(v4) => is_disallowed_ipv4(v4, allow_loopback),
        IpAddr::V6(v6) => is_disallowed_ipv6(v6, allow_loopback),
    }
}

fn is_disallowed_ipv4(ip: Ipv4Addr, allow_loopback: bool) -> bool {
    if ip.is_loopback() {
        return !allow_loopback;
    }
    let octets = ip.octets();
    let is_cgnat = octets[0] == 100 && (octets[1] & 0b1100_0000) == 64;
    let is_reserved_240 = octets[0] >= 240;
    let is_this_network = octets[0] == 0;
    ip.is_private()
        || ip.is_link_local()
        || ip.is_unspecified()
        || ip.is_broadcast()
        || ip.is_multicast()
        || ip.is_documentation()
        || is_cgnat
        || is_reserved_240
        || is_this_network
}

fn is_disallowed_ipv6(ip: Ipv6Addr, allow_loopback: bool) -> bool {
    if let Some(mapped_v4) = ip.to_ipv4_mapped() {
        return is_disallowed_ipv4(mapped_v4, allow_loopback);
    }
    if ip.is_loopback() {
        return !allow_loopback;
    }
    let segments = ip.segments();
    let is_unique_local = (segments[0] & 0xfe00) == 0xfc00; // fc00::/7 (includes fd00::/8)
    let is_link_local = (segments[0] & 0xffc0) == 0xfe80; // fe80::/10
    let is_site_local = (segments[0] & 0xffc0) == 0xfec0;
    ip.is_unspecified() || ip.is_multicast() || is_unique_local || is_link_local || is_site_local
}

/// Deny-by-default per-provider permission profile.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PermissionProfile {
    /// Canonical HTTPS hosts permitted for outbound requests.
    pub allowed_hosts: BTreeSet<AllowedHost>,
    /// Explicit environment key-value bindings visible to the provider adapter.
    pub env_vars: BTreeMap<String, String>,
    /// Explicit local loopback HTTP opt-in for controlled tests.
    pub allow_loopback_http: bool,
    /// Specific loopback ports allowed when `allow_loopback_http` is `true`.
    pub loopback_ports: Vec<u16>,
    /// Maximum redirect hops permitted for one fetch request.
    /// Default: `5` hops.
    pub max_redirect_hops: usize,
}

impl Default for PermissionProfile {
    fn default() -> Self {
        Self {
            allowed_hosts: BTreeSet::new(),
            env_vars: BTreeMap::new(),
            allow_loopback_http: false,
            loopback_ports: Vec::new(),
            max_redirect_hops: 5,
        }
    }
}

impl fmt::Debug for PermissionProfile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let redacted_env: BTreeMap<&String, &str> =
            self.env_vars.keys().map(|k| (k, "<redacted>")).collect();
        f.debug_struct("PermissionProfile")
            .field("allowed_hosts", &self.allowed_hosts)
            .field("env_vars", &redacted_env)
            .field("allow_loopback_http", &self.allow_loopback_http)
            .field("loopback_ports", &self.loopback_ports)
            .field("max_redirect_hops", &self.max_redirect_hops)
            .finish()
    }
}

impl PermissionProfile {
    /// Creates an empty deny-by-default permission profile.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a canonical HTTPS host on the given port.
    ///
    /// # Errors
    ///
    /// Returns a `PermissionDenial` error when the host or port is disallowed.
    pub fn allow_https_host(mut self, host: &str, port: u16) -> Result<Self, StructuredError> {
        let entry = AllowedHost::https(host, port)?;
        self.allowed_hosts.insert(entry);
        Ok(self)
    }

    /// Adds a canonical HTTPS host on default port `443`.
    ///
    /// # Errors
    ///
    /// Returns a `PermissionDenial` error when the host is disallowed.
    pub fn allow_https_default_port(self, host: &str) -> Result<Self, StructuredError> {
        self.allow_https_host(host, 443)
    }

    /// Adds an explicit environment binding for this provider.
    #[must_use]
    pub fn with_env_var(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.env_vars.insert(key.into(), value.into());
        self
    }

    /// Enables local loopback HTTP test access for specific non-zero ports.
    #[must_use]
    pub fn with_loopback_http(mut self, ports: Vec<u16>) -> Self {
        self.allow_loopback_http = true;
        self.loopback_ports = ports.into_iter().filter(|p| *p != 0).collect();
        self
    }

    /// Sets the maximum redirect hops allowed during one fetch.
    #[must_use]
    pub const fn with_max_redirect_hops(mut self, max_redirect_hops: usize) -> Self {
        self.max_redirect_hops = max_redirect_hops;
        self
    }
}

/// Validated outbound network target produced by `PermissionSnapshot::validate_url`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedTarget {
    /// Parsed canonical URL.
    pub url: Url,
    /// Lowercase ASCII Punycode hostname or IP literal.
    pub canonical_host: String,
    /// Effective TCP port (`443` for HTTPS default, `80` for HTTP default).
    pub port: u16,
    /// Origin string (`scheme://canonical_host:port`) used for cross-origin redirect checks.
    pub origin: String,
    /// `true` when this target matched the explicit loopback HTTP test opt-in.
    pub is_loopback_http: bool,
}

/// Immutable snapshot of a provider permission profile captured at execution start.
#[derive(Debug, Clone)]
pub struct PermissionSnapshot {
    profile: Arc<PermissionProfile>,
}

impl PermissionSnapshot {
    /// Captures an immutable snapshot of `profile`.
    #[must_use]
    pub fn capture(profile: PermissionProfile) -> Self {
        Self {
            profile: Arc::new(profile),
        }
    }

    /// Returns a reference to the snapshotted permission profile.
    #[must_use]
    pub fn profile(&self) -> &PermissionProfile {
        &self.profile
    }

    /// Looks up an explicit environment binding and blocks all undeclared keys.
    ///
    /// Never reads operating system ambient environment variables.
    ///
    /// # Errors
    ///
    /// Returns a `PermissionDenial` error when `key` is not explicitly declared.
    pub fn get_env(&self, key: &str) -> Result<&str, StructuredError> {
        self.profile
            .env_vars
            .get(key)
            .map(String::as_str)
            .ok_or_else(|| {
                StructuredError::permission_denial(format!(
                    "environment variable '{key}' is not declared in provider profile"
                ))
            })
    }

    /// Validates an outbound URL against the snapshotted permission profile.
    ///
    /// # Errors
    ///
    /// Returns a `PermissionDenial` error when the URL is malformed, contains
    /// userinfo, uses an unapproved scheme, uses a wildcard or private IP, or
    /// targets an undeclared host or port.
    pub fn validate_url(&self, raw_url: &str) -> Result<ValidatedTarget, StructuredError> {
        let parsed = Url::parse(raw_url).map_err(|err| {
            StructuredError::permission_denial(format!("invalid target URL: {err}"))
        })?;

        if !parsed.username().is_empty() || parsed.password().is_some() {
            return Err(StructuredError::permission_denial(
                "URL userinfo is forbidden",
            ));
        }

        let host = parsed
            .host()
            .ok_or_else(|| StructuredError::permission_denial("target URL must include a host"))?;

        let (canonical_host, is_literal_loopback) = match host {
            Host::Domain(domain) => {
                if domain.contains('*') {
                    return Err(StructuredError::permission_denial(
                        "wildcard host target is forbidden",
                    ));
                }
                let ascii = idna::domain_to_ascii(domain).map_err(|err| {
                    StructuredError::permission_denial(format!(
                        "invalid internationalized domain name: {err}"
                    ))
                })?;
                let normalized = ascii.trim_end_matches('.').to_ascii_lowercase();
                let loopback = normalized == "localhost";
                (normalized, loopback)
            }
            Host::Ipv4(v4) => {
                let ip = IpAddr::V4(v4);
                let loopback = v4.is_loopback();
                if is_disallowed_ip(ip, self.profile.allow_loopback_http && loopback) {
                    return Err(StructuredError::permission_denial(format!(
                        "target IP '{ip}' is forbidden"
                    )));
                }
                (v4.to_string(), loopback)
            }
            Host::Ipv6(v6) => {
                let ip = IpAddr::V6(v6);
                let loopback =
                    v6.is_loopback() || v6.to_ipv4_mapped().is_some_and(|v4| v4.is_loopback());
                if is_disallowed_ip(ip, self.profile.allow_loopback_http && loopback) {
                    return Err(StructuredError::permission_denial(format!(
                        "target IP '{ip}' is forbidden"
                    )));
                }
                (v6.to_string(), loopback)
            }
        };

        let scheme = parsed.scheme();
        let port = parsed.port_or_known_default().ok_or_else(|| {
            StructuredError::permission_denial(format!("unsupported URL scheme '{scheme}'"))
        })?;

        match scheme {
            "https" => {
                let candidate = AllowedHost {
                    host: canonical_host.clone(),
                    port,
                };
                if !self.profile.allowed_hosts.contains(&candidate) {
                    return Err(StructuredError::permission_denial(format!(
                        "host '{canonical_host}:{port}' is not declared in provider allowlist"
                    )));
                }
                let origin = format!("https://{canonical_host}:{port}");
                Ok(ValidatedTarget {
                    url: parsed,
                    canonical_host,
                    port,
                    origin,
                    is_loopback_http: false,
                })
            }
            "http" => {
                if !self.profile.allow_loopback_http
                    || !is_literal_loopback
                    || !self.profile.loopback_ports.contains(&port)
                {
                    return Err(StructuredError::permission_denial(format!(
                        "plain HTTP endpoint '{canonical_host}:{port}' is forbidden without loopback opt-in"
                    )));
                }
                let origin = format!("http://{canonical_host}:{port}");
                Ok(ValidatedTarget {
                    url: parsed,
                    canonical_host,
                    port,
                    origin,
                    is_loopback_http: true,
                })
            }
            other => Err(StructuredError::permission_denial(format!(
                "URL scheme '{other}' is forbidden"
            ))),
        }
    }

    /// Validates connect-time Domain Name System (DNS) resolved IP addresses.
    ///
    /// # Errors
    ///
    /// Returns `NetworkTransport` when no IP addresses resolve, or
    /// `PermissionDenial` when any resolved address is private, loopback
    /// (without opt-in), link-local, metadata, or reserved.
    pub fn validate_resolved_ips(
        &self,
        target: &ValidatedTarget,
        resolved_ips: &[IpAddr],
    ) -> Result<(), StructuredError> {
        if resolved_ips.is_empty() {
            return Err(StructuredError::network_transport(format!(
                "DNS resolution returned zero addresses for '{}'",
                target.canonical_host
            )));
        }
        let allow_loopback = self.profile.allow_loopback_http && target.is_loopback_http;
        for ip in resolved_ips {
            if is_disallowed_ip(*ip, allow_loopback) {
                return Err(StructuredError::permission_denial(format!(
                    "resolved IP '{ip}' for '{}' is blocked by sandbox policy",
                    target.canonical_host
                )));
            }
        }
        Ok(())
    }

    /// Validates one redirect hop, enforces `max_redirect_hops`, and strips
    /// sensitive headers when crossing origins.
    ///
    /// # Errors
    ///
    /// Returns `NetworkTransport` when `current_hop >= max_redirect_hops`, or
    /// `PermissionDenial` when the redirect target violates the permission profile.
    pub fn validate_redirect(
        &self,
        current: &ValidatedTarget,
        location: &str,
        current_hop: usize,
        headers: &mut Vec<(String, String)>,
        sensitive_headers: &[String],
    ) -> Result<ValidatedTarget, StructuredError> {
        if current_hop >= self.profile.max_redirect_hops {
            return Err(StructuredError::network_transport(format!(
                "redirect chain exceeded maximum {} hops",
                self.profile.max_redirect_hops
            )));
        }

        let resolved = current.url.join(location).map_err(|err| {
            StructuredError::permission_denial(format!("invalid redirect location: {err}"))
        })?;
        let next = self.validate_url(resolved.as_str())?;

        if next.origin != current.origin {
            headers.retain(|(name, _)| {
                let lower = name.trim().to_ascii_lowercase();
                !sensitive_headers.contains(&lower)
            });
        }

        Ok(next)
    }
}

/// Complete configuration for one registered provider.
#[derive(Debug, Clone)]
pub struct ProviderConfig {
    /// Unique non-empty provider identifier.
    pub provider_id: String,
    /// Non-empty set of authentication modes accepted by this provider.
    pub allowed_auth_modes: BTreeSet<AuthModeKind>,
    /// Deny-by-default permission profile for executions of this provider.
    pub permissions: PermissionProfile,
    /// Optional default adapter source executed when a request omits one.
    pub default_adapter: Option<AdapterSource>,
}

impl ProviderConfig {
    /// Creates a provider configuration with its identifier, allowed auth modes, and permissions.
    #[must_use]
    pub fn new(
        provider_id: impl Into<String>,
        allowed_auth_modes: impl IntoIterator<Item = AuthModeKind>,
        permissions: PermissionProfile,
    ) -> Self {
        Self {
            provider_id: provider_id.into(),
            allowed_auth_modes: allowed_auth_modes.into_iter().collect(),
            permissions,
            default_adapter: None,
        }
    }

    /// Attaches a default adapter source to this provider.
    #[must_use]
    pub fn with_default_adapter(mut self, adapter: AdapterSource) -> Self {
        self.default_adapter = Some(adapter);
        self
    }

    /// Validates that the provider identifier and allowed auth mode set are non-empty.
    ///
    /// # Errors
    ///
    /// Returns `InvalidRequest` when `provider_id` or `allowed_auth_modes` is empty.
    pub fn validate(&self) -> Result<(), StructuredError> {
        if self.provider_id.trim().is_empty() {
            return Err(StructuredError::invalid_request(
                "provider_id must not be empty",
            ));
        }
        if self.allowed_auth_modes.is_empty() {
            return Err(StructuredError::invalid_request(format!(
                "provider '{}' must allow at least one authentication mode",
                self.provider_id
            )));
        }
        Ok(())
    }
}

/// Thread-safe registry of configured providers.
///
/// Updates affect only future executions; running executions keep their
/// snapshotted `PermissionSnapshot`.
#[derive(Debug, Clone, Default)]
pub struct ProviderRegistry {
    providers: Arc<RwLock<BTreeMap<String, ProviderConfig>>>,
}

impl ProviderRegistry {
    /// Creates an empty provider registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers or replaces a provider configuration after validating it.
    ///
    /// # Errors
    ///
    /// Returns `InvalidRequest` when the provider configuration is invalid.
    #[tracing::instrument(skip(self, config), fields(provider_id = %config.provider_id))]
    pub fn register(&self, config: ProviderConfig) -> Result<(), StructuredError> {
        config.validate()?;
        let mut guard = recover_lock!(self.providers.write());
        tracing::info!(provider_id = %config.provider_id, "registered JS provider configuration");
        guard.insert(config.provider_id.clone(), config);
        Ok(())
    }

    /// Updates an existing provider configuration without affecting active executions.
    ///
    /// # Errors
    ///
    /// Returns `InvalidRequest` when `config` is invalid or `UnknownProvider` when unregistered.
    #[tracing::instrument(skip(self, config), fields(provider_id = %config.provider_id))]
    pub fn update(&self, config: ProviderConfig) -> Result<(), StructuredError> {
        config.validate()?;
        let mut guard = recover_lock!(self.providers.write());
        if !guard.contains_key(&config.provider_id) {
            return Err(StructuredError::unknown_provider(format!(
                "provider '{}' is not registered",
                config.provider_id
            )));
        }
        tracing::info!(provider_id = %config.provider_id, "updated JS provider configuration");
        guard.insert(config.provider_id.clone(), config);
        Ok(())
    }

    /// Removes a provider configuration by identifier.
    #[must_use]
    pub fn unregister(&self, provider_id: &str) -> bool {
        let mut guard = recover_lock!(self.providers.write());
        guard.remove(provider_id).is_some()
    }

    /// Returns a cloned copy of the provider configuration when registered.
    #[must_use]
    pub fn get(&self, provider_id: &str) -> Option<ProviderConfig> {
        let guard = recover_lock!(self.providers.read());
        guard.get(provider_id).cloned()
    }

    /// Snapshots allowed authentication modes, permissions, and default adapter atomically.
    ///
    /// # Errors
    ///
    /// Returns `UnknownProvider` when `provider_id` is not registered.
    pub fn snapshot(
        &self,
        provider_id: &str,
    ) -> Result<
        (
            BTreeSet<AuthModeKind>,
            PermissionSnapshot,
            Option<AdapterSource>,
        ),
        StructuredError,
    > {
        let guard = recover_lock!(self.providers.read());
        let config = guard.get(provider_id).ok_or_else(|| {
            StructuredError::unknown_provider(format!("provider '{provider_id}' is not registered"))
        })?;
        Ok((
            config.allowed_auth_modes.clone(),
            PermissionSnapshot::capture(config.permissions.clone()),
            config.default_adapter.clone(),
        ))
    }
}
