//! Test fixtures and controllable HTTP server helpers for `TypeSafe` Jev decision tests.

#![allow(clippy::disallowed_methods, clippy::missing_panics_doc)]

use std::net::SocketAddr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use foundation_ai::backends::jev_provider::{JevConfig, JevDecisionProvider, JEV_DEFAULT_MODEL};
use foundation_ai::types::{
    DecisionAsset, DecisionImageFormat, DecisionProvider, DecisionProviderLimits, DecisionQuestion,
    DecisionRequest, DecisionState, ModelId,
};
use foundation_context::Ctx;
use foundation_netio::shared::http::SendSafeBody;
use foundation_netio::{DynNetClient, HttpClientBuilder};
use foundation_testing::http::{HttpRequest, HttpResponse, TestHttpServer};

/// Sample 1x1 valid Portable Network Graphics (PNG) image bytes.
pub const TINY_PNG_BYTES: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F, 0x15, 0xC4,
    0x89, 0x00, 0x00, 0x00, 0x0A, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0x00, 0x01, 0x00, 0x00,
    0x05, 0x00, 0x01, 0x0D, 0x0A, 0x2D, 0xB4, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE,
    0x42, 0x60, 0x82,
];

/// Captured HTTP request metadata recorded by the mock Jev server.
#[derive(Debug, Clone)]
pub struct CapturedJevRequest {
    pub path: String,
    pub authorization: Option<String>,
    pub danger_zone_images: Option<String>,
    pub danger_zone_long_context: Option<String>,
    pub body: String,
}

/// Controllable local Hypertext Transfer Protocol (HTTP) server that simulates `TypeSafe` Jev.
pub struct MockJevServer {
    pub server: TestHttpServer,
    pub request_count: Arc<AtomicUsize>,
    pub captured: Arc<Mutex<Vec<CapturedJevRequest>>>,
}

impl MockJevServer {
    /// Start a mock Jev server with a custom handler closure.
    pub fn start<F>(handler: F) -> Self
    where
        F: Fn(&HttpRequest) -> HttpResponse + Send + Sync + 'static,
    {
        let request_count = Arc::new(AtomicUsize::new(0));
        let captured = Arc::new(Mutex::new(Vec::new()));
        let count_clone = Arc::clone(&request_count);
        let captured_clone = Arc::clone(&captured);

        let server = TestHttpServer::with_response(move |req| {
            count_clone.fetch_add(1, Ordering::SeqCst);
            let record = CapturedJevRequest {
                path: req.path.to_string(),
                authorization: header_value(req, "authorization"),
                danger_zone_images: header_value(req, "typesafe-danger-zone-images"),
                danger_zone_long_context: header_value(req, "typesafe-danger-zone-long-context"),
                body: body_to_string(&req.body),
            };
            captured_clone.lock().expect("lock captured").push(record);
            handler(req)
        });

        Self {
            server,
            request_count,
            captured,
        }
    }

    /// Return the base Uniform Resource Locator (URL) of this mock server.
    #[must_use]
    pub fn base_url(&self) -> &str {
        self.server.base_url()
    }

    /// Return the number of HTTP requests received by this mock server.
    #[must_use]
    pub fn calls(&self) -> usize {
        self.request_count.load(Ordering::SeqCst)
    }

    /// Return a snapshot of all captured HTTP requests.
    #[must_use]
    pub fn requests(&self) -> Vec<CapturedJevRequest> {
        self.captured.lock().expect("lock captured").clone()
    }
}

/// Extract a header value case-insensitively from a test HTTP request.
#[must_use]
pub fn header_value(req: &HttpRequest, name: &str) -> Option<String> {
    req.headers
        .iter()
        .find(|(k, _)| k.to_string().eq_ignore_ascii_case(name))
        .and_then(|(_, v)| v.first().cloned())
}

fn body_to_string(body: &SendSafeBody) -> String {
    match body {
        SendSafeBody::Text(text) => text.clone(),
        SendSafeBody::Bytes(bytes) => String::from_utf8_lossy(bytes).into_owned(),
        _ => String::new(),
    }
}

/// Build an HTTP JavaScript Object Notation (JSON) response with the given status and body.
#[must_use]
pub fn json_response(status: u16, status_text: &str, body: &[u8]) -> HttpResponse {
    HttpResponse {
        status,
        status_text: status_text.to_string(),
        headers: vec![
            ("Content-Type".to_string(), "application/json".to_string()),
            ("Content-Length".to_string(), body.len().to_string()),
            ("Connection".to_string(), "close".to_string()),
        ],
        body: body.to_vec(),
    }
}

/// Build a deterministic runtime context for tests.
#[must_use]
pub fn deterministic_ctx() -> Ctx {
    let ctx = Ctx::fixed(Arc::new(foundation_context::MonotonicClock::new()));
    foundation_core::env::install(&ctx, |ctx| foundation_core::env::simulated(ctx, 0))
        .expect("install simulated effect environment");
    ctx
}

/// Build a native HTTP client pinned to a local `TestHttpServer` with configured limits.
#[must_use]
pub fn local_http_client(base_url: &str, limits: &DecisionProviderLimits) -> DynNetClient {
    let addr: SocketAddr = base_url
        .strip_prefix("http://")
        .expect("local test server uses http://")
        .parse()
        .expect("valid socket address");
    let timeout = Duration::from_millis(limits.request_timeout_ms);
    HttpClientBuilder::new()
        .resolve_to(addr)
        .connect_timeout(timeout)
        .read_timeout(timeout)
        .ttfb_timeout(timeout)
        .max_redirects(0)
        .preserve_auth_on_redirect(false)
        .build()
}

/// Build a ready `JevDecisionProvider` pointing at `base_url`.
#[must_use]
pub fn configured_jev_provider(
    base_url: &str,
    api_key: Option<&str>,
    limits: DecisionProviderLimits,
) -> JevDecisionProvider {
    let client = local_http_client(base_url, &limits);
    let mut config = JevConfig::new().with_base_url(base_url).with_limits(limits);
    if let Some(key) = api_key {
        config = config.with_api_key(key);
    }
    JevDecisionProvider::with_http_client_and_config(client, config, deterministic_ctx())
        .create(None)
        .expect("valid Jev provider configuration")
}

/// Return the default Jev model identifier.
#[must_use]
pub fn default_jev_model_id() -> ModelId {
    ModelId::Name(JEV_DEFAULT_MODEL.to_string(), None)
}

/// Build a valid sample PNG `DecisionAsset`.
#[must_use]
pub fn sample_png_asset() -> DecisionAsset {
    DecisionAsset::from_bytes(DecisionImageFormat::Png, TINY_PNG_BYTES.to_vec())
}

/// Build a simple valid `noul` decision request.
#[must_use]
pub fn simple_noul_request() -> DecisionRequest {
    let mut request = DecisionRequest::new(
        DecisionState::text("Customer asks for an invoice refund."),
        std::collections::BTreeMap::new(),
    );
    request.questions.insert(
        "is_billing".to_string(),
        DecisionQuestion::noul(
            "Is this state about billing?",
            Some("Mentions invoice, payment, or refund."),
            Some("Unrelated to billing."),
        ),
    );
    request
}
