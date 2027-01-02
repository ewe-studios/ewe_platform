//! Cross-Site Request Forgery (CSRF) protection middleware.
//!
//! Inspects browser Fetch Metadata (`Sec-Fetch-Site`) and `Origin` headers on
//! state-changing requests (and optionally `GET`/`HEAD` requests, matching
//! oRPC's `GetMethodCSRFProtectionHandlerPlugin` semantics).

use foundation_netio::shared::http::{
    SendSafeBody, SimpleHeader, SimpleIncomingRequest, SimpleMethod, SimpleOutgoingResponse, Status,
};

use crate::shared::context::Ctx;
use crate::shared::middleware::{
    find_header_value, BoxFuture, HttpMiddleware, RequestAction,
};

/// Configuration for [`CsrfMiddleware`].
#[derive(Clone, Debug)]
pub struct CsrfConfig {
    /// Trusted cross-site origins permitted even when `Sec-Fetch-Site` is `cross-site`.
    pub allowed_origins: Vec<String>,
    /// Protect `GET` and `HEAD` requests in addition to state-changing methods.
    pub protect_safe_methods: bool,
    /// Allow `Sec-Fetch-Site: same-site` requests (subdomains of the same registrable domain).
    pub allow_same_site: bool,
    /// Allow requests that include neither `Sec-Fetch-Site` nor `Origin` (for non-browser clients).
    pub allow_missing_headers: bool,
    /// Exact path prefixes exempt from CSRF checks.
    pub exempt_paths: Vec<String>,
}

impl CsrfConfig {
    /// Create a default configuration that protects state-changing methods
    /// (`POST`, `PUT`, `PATCH`, `DELETE`) and allows non-browser requests with
    /// no Fetch Metadata or `Origin` headers.
    #[must_use]
    pub fn new() -> Self {
        Self {
            allowed_origins: Vec::new(),
            protect_safe_methods: false,
            allow_same_site: false,
            allow_missing_headers: true,
            exempt_paths: Vec::new(),
        }
    }

    /// Create a strict configuration that protects both state-changing methods
    /// and `GET`/`HEAD` requests (matching oRPC GET CSRF protection).
    #[must_use]
    pub fn strict() -> Self {
        Self {
            protect_safe_methods: true,
            ..Self::new()
        }
    }

    /// Add one trusted origin to the allowlist.
    #[must_use]
    pub fn with_allowed_origin(mut self, origin: impl Into<String>) -> Self {
        self.allowed_origins.push(origin.into());
        self
    }

    /// Add multiple trusted origins to the allowlist.
    #[must_use]
    pub fn with_allowed_origins<I, S>(mut self, origins: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.allowed_origins
            .extend(origins.into_iter().map(Into::into));
        self
    }

    /// Enable or disable CSRF verification on `GET` and `HEAD` requests.
    #[must_use]
    pub fn protect_get_requests(mut self, enabled: bool) -> Self {
        self.protect_safe_methods = enabled;
        self
    }

    /// Allow or reject `Sec-Fetch-Site: same-site` requests.
    #[must_use]
    pub fn allow_same_site(mut self, enabled: bool) -> Self {
        self.allow_same_site = enabled;
        self
    }

    /// Allow or reject requests that omit both `Sec-Fetch-Site` and `Origin`.
    #[must_use]
    pub fn allow_missing_headers(mut self, enabled: bool) -> Self {
        self.allow_missing_headers = enabled;
        self
    }

    /// Exempt a path or path prefix from CSRF verification.
    #[must_use]
    pub fn with_exempt_path(mut self, path: impl Into<String>) -> Self {
        self.exempt_paths.push(path.into());
        self
    }

    /// Return `true` when `origin` matches an entry in [`Self::allowed_origins`].
    #[must_use]
    pub fn is_origin_allowed(&self, origin: &str) -> bool {
        self.allowed_origins
            .iter()
            .any(|allowed| allowed.eq_ignore_ascii_case(origin))
    }

    /// Return `true` when `path` matches an exempt path on a `/` segment boundary.
    ///
    /// For example, `"/webhook"` exempts `"/webhook"` and `"/webhook/stripe"`,
    /// and rejects `"/webhook-admin"`.
    #[must_use]
    pub fn is_exempt(&self, path: &str) -> bool {
        self.exempt_paths.iter().any(|prefix| {
            if prefix.ends_with('/') {
                path.starts_with(prefix)
            } else {
                path == prefix
                    || path
                        .strip_prefix(prefix)
                        .is_some_and(|rest| rest.starts_with('/'))
            }
        })
    }
}

impl Default for CsrfConfig {
    fn default() -> Self {
        Self::new()
    }
}

/// Cross-Site Request Forgery (CSRF) protection middleware.
pub struct CsrfMiddleware {
    config: CsrfConfig,
}

impl CsrfMiddleware {
    /// Create a new CSRF middleware with the given configuration.
    #[must_use]
    pub fn new(config: CsrfConfig) -> Self {
        Self { config }
    }

    /// Create a CSRF middleware with default state-changing method protection.
    #[must_use]
    pub fn defaults() -> Self {
        Self::new(CsrfConfig::default())
    }

    /// Create a strict CSRF middleware that also checks `GET` and `HEAD` requests.
    #[must_use]
    pub fn strict() -> Self {
        Self::new(CsrfConfig::strict())
    }

    fn origin_matches_host(origin: &str, host: &str) -> bool {
        let stripped = origin
            .strip_prefix("https://")
            .or_else(|| origin.strip_prefix("http://"))
            .unwrap_or(origin);
        let origin_authority = stripped.split('/').next().unwrap_or(stripped);
        origin_authority.eq_ignore_ascii_case(host.trim())
    }

    fn is_allowed(&self, req: &SimpleIncomingRequest) -> bool {
        // Always let CORS preflight OPTIONS requests reach CorsMiddleware.
        if matches!(req.method, SimpleMethod::OPTIONS) {
            return true;
        }

        let path = req
            .request_url
            .url
            .split('?')
            .next()
            .unwrap_or(&req.request_url.url);
        if self.config.is_exempt(path) {
            return true;
        }

        let is_safe = matches!(req.method, SimpleMethod::GET | SimpleMethod::HEAD);
        if is_safe && !self.config.protect_safe_methods {
            return true;
        }

        let fetch_site = find_header_value(&req.headers, "sec-fetch-site");
        let origin = find_header_value(&req.headers, "origin");
        let host = find_header_value(&req.headers, "host");

        if let Some(site) = fetch_site.as_deref().map(str::trim) {
            if site.eq_ignore_ascii_case("same-origin") || site.eq_ignore_ascii_case("none") {
                return true;
            }
            if site.eq_ignore_ascii_case("same-site") && self.config.allow_same_site {
                return true;
            }
            // Cross-site (or disallowed same-site / unknown token): only allow if Origin is allowlisted.
            return origin
                .as_deref()
                .is_some_and(|orig| self.config.is_origin_allowed(orig.trim()));
        }

        if let Some(orig) = origin.as_deref().map(str::trim) {
            if self.config.is_origin_allowed(orig) {
                return true;
            }
            if let Some(host_val) = host.as_deref() {
                if Self::origin_matches_host(orig, host_val) {
                    return true;
                }
            }
            return false;
        }

        self.config.allow_missing_headers
    }

    fn forbidden_response() -> SimpleOutgoingResponse {
        SimpleOutgoingResponse::builder()
            .with_status(Status::Forbidden)
            .add_header(SimpleHeader::CONTENT_TYPE, "text/plain")
            .with_body(SendSafeBody::Text(
                "CSRF: cross-site request blocked".into(),
            ))
            .build()
            .expect("valid 403 CSRF response")
    }
}

impl Default for CsrfMiddleware {
    fn default() -> Self {
        Self::defaults()
    }
}

impl HttpMiddleware for CsrfMiddleware {
    fn on_request<'a>(
        &'a self,
        _ctx: &'a Ctx,
        req: &'a mut SimpleIncomingRequest,
    ) -> BoxFuture<'a, RequestAction> {
        if self.is_allowed(req) {
            Box::pin(std::future::ready(RequestAction::Continue))
        } else {
            Box::pin(std::future::ready(RequestAction::ShortCircuit(
                Self::forbidden_response(),
            )))
        }
    }
}
