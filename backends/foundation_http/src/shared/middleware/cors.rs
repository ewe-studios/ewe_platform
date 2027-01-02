//! Cross-Origin Resource Sharing (CORS) middleware.
//!
//! Answers `OPTIONS` preflight requests in [`HttpMiddleware::on_request`] and
//! injects response CORS headers in [`HttpMiddleware::on_response_head`] for
//! non-upgrade responses.

use foundation_netio::shared::http::{
    SendSafeBody, SimpleHeader, SimpleIncomingRequest, SimpleMethod, SimpleOutgoingResponse, Status,
};

use crate::shared::context::Ctx;
use crate::shared::middleware::{
    append_vary_token, find_header_value, set_header_ci, BodyTransform, BoxFuture, HttpMiddleware,
    RequestAction, RequestMeta, ResponseHead,
};

/// Configuration for [`CorsMiddleware`].
#[derive(Clone)]
pub struct CorsConfig {
    /// Allowed origins. Use `"*"` for any origin, or exact origins such as `"https://example.com"`.
    pub allowed_origins: Vec<String>,
    /// Allowed HTTP methods for preflight responses.
    pub allowed_methods: Vec<String>,
    /// Allowed request headers for preflight responses.
    pub allowed_headers: Vec<String>,
    /// Headers exposed to browser scripts in normal responses.
    pub exposed_headers: Vec<String>,
    /// Preflight cache duration in seconds.
    pub max_age: u32,
    /// Allow browser credentials (cookies and authorization headers).
    pub allow_credentials: bool,
}

impl CorsConfig {
    /// Create a permissive CORS configuration that allows all origins and common methods.
    #[must_use]
    pub fn permissive() -> Self {
        Self {
            allowed_origins: vec!["*".to_string()],
            allowed_methods: vec!["GET", "POST", "PUT", "DELETE", "PATCH", "OPTIONS", "HEAD"]
                .into_iter()
                .map(String::from)
                .collect(),
            allowed_headers: vec!["Content-Type", "Authorization", "X-Request-Id"]
                .into_iter()
                .map(String::from)
                .collect(),
            exposed_headers: vec!["X-Request-Id".to_string()],
            max_age: 86400,
            allow_credentials: false,
        }
    }

    /// Create a restrictive CORS configuration with no allowed origins.
    #[must_use]
    pub fn restrictive() -> Self {
        Self {
            allowed_origins: Vec::new(),
            allowed_methods: Vec::new(),
            allowed_headers: Vec::new(),
            exposed_headers: Vec::new(),
            max_age: 0,
            allow_credentials: false,
        }
    }

    /// Add an allowed origin.
    #[must_use]
    pub fn with_origin(mut self, origin: impl Into<String>) -> Self {
        self.allowed_origins.push(origin.into());
        self
    }

    /// Add an allowed preflight method.
    #[must_use]
    pub fn with_method(mut self, method: impl Into<String>) -> Self {
        self.allowed_methods.push(method.into());
        self
    }

    /// Add an allowed preflight request header.
    #[must_use]
    pub fn with_header(mut self, header: impl Into<String>) -> Self {
        self.allowed_headers.push(header.into());
        self
    }

    /// Add a response header to expose to browser scripts.
    #[must_use]
    pub fn with_exposed_header(mut self, header: impl Into<String>) -> Self {
        self.exposed_headers.push(header.into());
        self
    }

    /// Set the preflight cache max age in seconds.
    #[must_use]
    pub fn with_max_age(mut self, seconds: u32) -> Self {
        self.max_age = seconds;
        self
    }

    /// Enable credentialed cross-origin requests.
    #[must_use]
    pub fn with_credentials(mut self) -> Self {
        self.allow_credentials = true;
        self
    }

    /// Return `true` when `origin` matches the allowlist.
    #[must_use]
    pub fn is_origin_allowed(&self, origin: &str) -> bool {
        self.allowed_origins
            .iter()
            .any(|o| o == "*" || o.eq_ignore_ascii_case(origin))
    }
}

impl Default for CorsConfig {
    fn default() -> Self {
        Self::restrictive()
    }
}

/// Cross-Origin Resource Sharing (CORS) middleware.
///
/// Handles `OPTIONS` preflight requests in `on_request` and injects CORS
/// response headers in `on_response_head` for non-`101` responses.
pub struct CorsMiddleware {
    config: CorsConfig,
}

impl CorsMiddleware {
    /// Create a new CORS middleware with the given configuration.
    #[must_use]
    pub fn new(config: CorsConfig) -> Self {
        Self { config }
    }

    /// Create a permissive CORS middleware that allows all origins.
    #[must_use]
    pub fn permissive() -> Self {
        Self::new(CorsConfig::permissive())
    }

    /// Create a restrictive CORS middleware with no allowed origins.
    #[must_use]
    pub fn restrictive() -> Self {
        Self::new(CorsConfig::restrictive())
    }

    /// Return a mutable reference to the configuration.
    pub fn config_mut(&mut self) -> &mut CorsConfig {
        &mut self.config
    }

    fn extract_origin(req: &SimpleIncomingRequest) -> Option<String> {
        find_header_value(&req.headers, "origin")
    }

    fn build_preflight_headers(&self, origin: Option<&str>) -> Vec<(SimpleHeader, String)> {
        let mut headers = Vec::new();

        if let Some(origin) = origin {
            if self.config.is_origin_allowed(origin) {
                headers.push((
                    SimpleHeader::custom("Access-Control-Allow-Origin"),
                    origin.to_string(),
                ));
                headers.push((SimpleHeader::custom("Vary"), "Origin".to_string()));
            }
        } else if self.config.allowed_origins.iter().any(|o| o == "*") {
            headers.push((
                SimpleHeader::custom("Access-Control-Allow-Origin"),
                "*".to_string(),
            ));
        }

        if !self.config.allowed_methods.is_empty() {
            headers.push((
                SimpleHeader::custom("Access-Control-Allow-Methods"),
                self.config.allowed_methods.join(", "),
            ));
        }

        if !self.config.allowed_headers.is_empty() {
            headers.push((
                SimpleHeader::custom("Access-Control-Allow-Headers"),
                self.config.allowed_headers.join(", "),
            ));
        }

        if !self.config.exposed_headers.is_empty() {
            headers.push((
                SimpleHeader::custom("Access-Control-Expose-Headers"),
                self.config.exposed_headers.join(", "),
            ));
        }

        if self.config.max_age > 0 {
            headers.push((
                SimpleHeader::custom("Access-Control-Max-Age"),
                self.config.max_age.to_string(),
            ));
        }

        if self.config.allow_credentials {
            headers.push((
                SimpleHeader::custom("Access-Control-Allow-Credentials"),
                "true".to_string(),
            ));
        }

        headers
    }
}

impl HttpMiddleware for CorsMiddleware {
    fn on_request<'a>(
        &'a self,
        _ctx: &'a Ctx,
        req: &'a mut SimpleIncomingRequest,
    ) -> BoxFuture<'a, RequestAction> {
        if matches!(req.method, SimpleMethod::OPTIONS) {
            let origin = Self::extract_origin(req);

            if let Some(ref origin_str) = origin {
                if !self.config.is_origin_allowed(origin_str) {
                    let response = SimpleOutgoingResponse::builder()
                        .with_status(Status::Forbidden)
                        .with_body(SendSafeBody::Text("CORS: Origin not allowed".into()))
                        .build()
                        .expect("valid 403 response");
                    return Box::pin(std::future::ready(RequestAction::ShortCircuit(response)));
                }
            }

            let mut builder = SimpleOutgoingResponse::builder()
                .with_status(Status::OK)
                .with_body(SendSafeBody::None);

            for (header, value) in self.build_preflight_headers(origin.as_deref()) {
                builder = builder.add_header(header, value);
            }

            let response = builder.build().expect("valid preflight response");
            return Box::pin(std::future::ready(RequestAction::ShortCircuit(response)));
        }

        Box::pin(std::future::ready(RequestAction::Continue))
    }

    fn on_response_head(
        &self,
        _ctx: &Ctx,
        req: &RequestMeta,
        head: &mut ResponseHead,
    ) -> BodyTransform {
        // Never modify protocol upgrade responses (101 Switching Protocols).
        if head.status == Status::SwitchingProtocols {
            return BodyTransform::Passthrough;
        }

        let already_set =
            find_header_value(&head.headers, "access-control-allow-origin").is_some();

        if let Some(origin) = req.origin.as_deref() {
            if self.config.is_origin_allowed(origin) {
                if !already_set {
                    set_header_ci(
                        &mut head.headers,
                        "Access-Control-Allow-Origin",
                        origin.to_string(),
                    );
                }
                append_vary_token(&mut head.headers, "Origin");
                if self.config.allow_credentials {
                    set_header_ci(
                        &mut head.headers,
                        "Access-Control-Allow-Credentials",
                        "true".to_string(),
                    );
                }
                if !self.config.exposed_headers.is_empty() {
                    set_header_ci(
                        &mut head.headers,
                        "Access-Control-Expose-Headers",
                        self.config.exposed_headers.join(", "),
                    );
                }
            }
        } else if self.config.allowed_origins.iter().any(|o| o == "*")
            && !self.config.allow_credentials
        {
            if !already_set {
                set_header_ci(
                    &mut head.headers,
                    "Access-Control-Allow-Origin",
                    "*".to_string(),
                );
            }
            if !self.config.exposed_headers.is_empty() {
                set_header_ci(
                    &mut head.headers,
                    "Access-Control-Expose-Headers",
                    self.config.exposed_headers.join(", "),
                );
            }
        }

        BodyTransform::Passthrough
    }
}
