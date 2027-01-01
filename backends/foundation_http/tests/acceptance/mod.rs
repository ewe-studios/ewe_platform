//! Acceptance scenarios for Story 01: `RouteParams`, protocol-safe async
//! `HttpMiddleware`, and upgraded built-in middlewares.

use foundation_http::shared::middleware::{
    CompressionConfig, CompressionMiddleware, CorsConfig, CorsMiddleware, CsrfConfig,
    CsrfMiddleware, LoggerMiddleware,
};

use crate::infra::fixtures::{AsyncHeaderMiddleware, H1ServerFixture};
use crate::infra::utils::MiddlewareDsl;

/// Scenario: Route parameters are preserved in request extensions on dispatch.
pub fn scenario_route_params_preserved_in_request_extensions() {
    let fixture = H1ServerFixture::start(|app| {
        app.middleware(AsyncHeaderMiddleware {
            header_name: "X-Async-Mw".to_string(),
            header_value: "verified".to_string(),
        });
    });
    let mut dsl = MiddlewareDsl::new(fixture);

    dsl.when_client_sends("GET", "/users/42/posts/hello-world", &[], &[]);

    dsl.then_status_is(200);
    dsl.then_body_text_is(r#"{"injected":"verified","post_id":"hello-world","user_id":42}"#);
    dsl.then_completion_hook_recorded(1, 200);
}

/// Scenario: CORS middleware handles preflight and injects response headers on GET.
pub fn scenario_cors_injects_headers_on_normal_and_preflight_responses() {
    let fixture = H1ServerFixture::start(|app| {
        let cors = CorsConfig::restrictive()
            .with_origin("https://app.example.com")
            .with_method("GET")
            .with_method("POST")
            .with_header("Content-Type")
            .with_credentials();
        app.middleware(CorsMiddleware::new(cors));
    });
    let mut dsl = MiddlewareDsl::new(fixture);

    // Preflight OPTIONS request
    dsl.when_client_sends(
        "OPTIONS",
        "/users/7/posts/abc",
        &[("Origin", "https://app.example.com")],
        &[],
    );
    dsl.then_status_is(200);
    dsl.then_header_is("Access-Control-Allow-Origin", "https://app.example.com");
    dsl.then_header_is("Access-Control-Allow-Credentials", "true");

    // Normal GET response receives CORS response headers via `on_response_head`
    dsl.when_client_sends(
        "GET",
        "/users/7/posts/abc",
        &[("Origin", "https://app.example.com")],
        &[],
    );
    dsl.then_status_is(200);
    dsl.then_header_is("Access-Control-Allow-Origin", "https://app.example.com");
    dsl.then_header_is("Access-Control-Allow-Credentials", "true");
    dsl.then_header_contains("Vary", "Origin");
}

/// Scenario: Compression middleware streams gzip encoding when client accepts gzip.
pub fn scenario_compression_streams_gzip_response() {
    let fixture = H1ServerFixture::start(|app| {
        app.middleware(CompressionMiddleware::new(
            CompressionConfig::new().with_min_size(64),
        ));
    });
    let mut dsl = MiddlewareDsl::new(fixture);

    dsl.when_client_sends("GET", "/large", &[("Accept-Encoding", "gzip")], &[]);

    dsl.then_status_is(200);
    dsl.then_header_is("Content-Encoding", "gzip");
    dsl.then_header_contains("Vary", "Accept-Encoding");
    let expected = "foundation_http streaming compression payload! ".repeat(64);
    dsl.then_gzip_body_decompresses_to(&expected);
    dsl.then_completion_hook_recorded(1, 200);
}

/// Scenario: CSRF middleware blocks cross-site mutations and allows trusted origins.
pub fn scenario_csrf_blocks_cross_site_and_allows_trusted_origin() {
    let fixture = H1ServerFixture::start(|app| {
        let csrf = CsrfConfig::strict().with_allowed_origin("https://trusted.example.com");
        app.middleware(CsrfMiddleware::new(csrf));
    });
    let mut dsl = MiddlewareDsl::new(fixture);

    // Cross-site POST is blocked
    dsl.when_client_sends(
        "POST",
        "/mutate",
        &[
            ("Sec-Fetch-Site", "cross-site"),
            ("Origin", "https://evil.example.com"),
        ],
        b"{}",
    );
    dsl.then_status_is(403);

    // Cross-site GET on strict CSRF config is also blocked
    dsl.when_client_sends(
        "GET",
        "/rpc/query",
        &[
            ("Sec-Fetch-Site", "cross-site"),
            ("Origin", "https://evil.example.com"),
        ],
        &[],
    );
    dsl.then_status_is(403);

    // Allowlisted Origin passes
    dsl.when_client_sends(
        "POST",
        "/mutate",
        &[
            ("Sec-Fetch-Site", "cross-site"),
            ("Origin", "https://trusted.example.com"),
        ],
        b"{}",
    );
    dsl.then_status_is(200);
    dsl.then_body_text_is("mutated");

    // Same-origin passes
    dsl.when_client_sends("GET", "/rpc/query", &[("Sec-Fetch-Site", "same-origin")], &[]);
    dsl.then_status_is(200);
    dsl.then_body_text_is("mutated");
}

/// Scenario: Logger middleware logs request arrival and response completion.
pub fn scenario_logger_logs_arrival_and_completion() {
    let fixture = H1ServerFixture::start(|app| {
        app.middleware(LoggerMiddleware::info());
    });
    let mut dsl = MiddlewareDsl::new(fixture);

    dsl.when_client_sends("GET", "/users/9/posts/log-check", &[], &[]);

    dsl.then_status_is(200);
    dsl.then_completion_hook_recorded(1, 200);
}
