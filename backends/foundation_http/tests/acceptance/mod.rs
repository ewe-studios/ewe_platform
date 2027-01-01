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

/// Scenario: Short-circuit response body is actually gzip-compressed when
/// `CompressionMiddleware` sets `Content-Encoding: gzip`.
pub fn scenario_short_circuit_response_is_gzip_compressed() {
    use foundation_http::shared::context::Ctx;
    use foundation_http::shared::middleware::{BoxFuture, HttpMiddleware, RequestAction};
    use foundation_http::{
        SendSafeBody, SimpleHeader, SimpleIncomingRequest, SimpleOutgoingResponse, Status,
    };

    struct ShortCircuitWithBody(String);

    impl HttpMiddleware for ShortCircuitWithBody {
        fn on_request<'a>(
            &'a self,
            _ctx: &'a Ctx,
            _req: &'a mut SimpleIncomingRequest,
        ) -> BoxFuture<'a, RequestAction> {
            let body = self.0.clone();
            Box::pin(async move {
                let resp = SimpleOutgoingResponse::builder()
                    .with_status(Status::Forbidden)
                    .add_header(SimpleHeader::CONTENT_TYPE, "text/plain")
                    .with_body(SendSafeBody::Text(body))
                    .build()
                    .expect("valid short-circuit response");
                RequestAction::ShortCircuit(resp)
            })
        }
    }

    let expected = "h1 short-circuit gzip compression verification payload! ".repeat(24);
    let fixture = H1ServerFixture::start(|app| {
        app.middleware(CompressionMiddleware::new(
            CompressionConfig::new().with_min_size(16),
        ));
        app.middleware(ShortCircuitWithBody(expected.clone()));
    });
    let mut dsl = MiddlewareDsl::new(fixture);

    dsl.when_client_sends("GET", "/large", &[("Accept-Encoding", "gzip")], &[]);

    dsl.then_status_is(403);
    dsl.then_header_is("Content-Encoding", "gzip");
    dsl.then_gzip_body_decompresses_to(&expected);
    dsl.then_completion_hook_recorded(1, 403);
}

/// Scenario: Concurrent HTTP/1.1 requests isolate per-request `Ctx` across
/// `on_request`, handler execution, `on_response_head`, and `on_response_complete`.
pub fn scenario_h1_concurrent_requests_isolate_per_request_ctx() {
    use std::sync::{Arc, Mutex};
    use std::thread;

    use foundation_core::io::ioutils::SharedByteBufferStream;
    use foundation_http::native::serve::{Serve, ServeFactory};
    use foundation_http::native::writer::send_text;
    use foundation_http::shared::context::Ctx;
    use foundation_http::shared::middleware::{
        BodyTransform, BoxFuture, HttpMiddleware, RequestAction, RequestMeta, ResponseHead,
        ResponseSummary,
    };
    use foundation_http::shared::serve::ConnectionResult;
    use foundation_http::{RawStream, SimpleHeader, SimpleIncomingRequest, SimpleMethod};

    use crate::infra::helpers::send_raw_http1;
    use crate::infra::utils::HttpMiddlewareProtocol;

    #[derive(Clone, Debug)]
    struct ReqToken(String);

    struct CtxIsolationMiddleware {
        completed_tokens: Arc<Mutex<Vec<String>>>,
    }

    struct YieldOnce(bool);

    impl std::future::Future for YieldOnce {
        type Output = ();

        fn poll(
            mut self: std::pin::Pin<&mut Self>,
            cx: &mut std::task::Context<'_>,
        ) -> std::task::Poll<()> {
            if self.0 {
                std::task::Poll::Ready(())
            } else {
                self.0 = true;
                cx.waker().wake_by_ref();
                std::task::Poll::Pending
            }
        }
    }

    impl HttpMiddleware for CtxIsolationMiddleware {
        fn on_request<'a>(
            &'a self,
            ctx: &'a Ctx,
            req: &'a mut SimpleIncomingRequest,
        ) -> BoxFuture<'a, RequestAction> {
            let token = req
                .headers
                .iter()
                .find(|(k, _)| format!("{k}").eq_ignore_ascii_case("x-req-token"))
                .and_then(|(_, vals)| vals.first().cloned())
                .unwrap_or_else(|| "missing".to_string());
            ctx.store(ReqToken(token));
            Box::pin(async {
                YieldOnce(false).await;
                RequestAction::Continue
            })
        }

        fn on_response_head(
            &self,
            ctx: &Ctx,
            _req: &RequestMeta,
            head: &mut ResponseHead,
        ) -> BodyTransform {
            let token = ctx
                .get::<ReqToken>()
                .map_or_else(|| "none".to_string(), |t| t.0.clone());
            head.headers
                .insert(SimpleHeader::custom("X-Ctx-Head-Token"), vec![token]);
            BodyTransform::Passthrough
        }

        fn on_response_complete(&self, ctx: &Ctx, _summary: &ResponseSummary) {
            let token = ctx
                .get::<ReqToken>()
                .map_or_else(|| "none".to_string(), |t| t.0.clone());
            self.completed_tokens
                .lock()
                .expect("completed tokens lock")
                .push(token);
        }
    }

    struct EchoCtxTokenHandler;

    impl ServeFactory for EchoCtxTokenHandler {
        fn create(_ctx: &Ctx) -> Self {
            Self
        }
    }

    impl Serve for EchoCtxTokenHandler {
        fn serve(
            &self,
            ctx: Ctx,
            _req: SimpleIncomingRequest,
            conn: SharedByteBufferStream<RawStream>,
        ) -> ConnectionResult {
            let token = ctx
                .get::<ReqToken>()
                .map_or_else(|| "none".to_string(), |t| t.0.clone());
            send_text(conn, 200, &token, &ctx)
        }
    }

    let completed_tokens = Arc::new(Mutex::new(Vec::new()));
    let tokens_for_mw = Arc::clone(&completed_tokens);
    let fixture = H1ServerFixture::start(|app| {
        app.middleware(CtxIsolationMiddleware {
            completed_tokens: tokens_for_mw,
        });
        app.route::<EchoCtxTokenHandler>(SimpleMethod::GET, "/ctx-echo");
    });

    let addr = fixture.addr();
    // Wait briefly so the accept loop is listening before the concurrent burst.
    std::thread::sleep(std::time::Duration::from_millis(50));

    let count = 8usize;
    let barrier = Arc::new(std::sync::Barrier::new(count));
    let mut handles = Vec::with_capacity(count);
    for i in 0..count {
        let token = format!("req-token-{i:02}");
        let barrier = Arc::clone(&barrier);
        handles.push(thread::spawn(move || {
            barrier.wait();
            let obs = send_raw_http1(addr, "GET", "/ctx-echo", &[("X-Req-Token", &token)], &[]);
            assert_eq!(obs.status, 200, "token {token} expected 200");
            let body = String::from_utf8_lossy(&obs.body).to_string();
            assert_eq!(body, token, "handler saw wrong Ctx token");
            let head_token = obs
                .headers
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case("x-ctx-head-token"))
                .and_then(|(_, v)| v.first().map(String::as_str));
            assert_eq!(
                head_token,
                Some(token.as_str()),
                "on_response_head saw wrong Ctx token"
            );
            token
        }));
    }

    let mut expected_tokens: Vec<String> = handles
        .into_iter()
        .map(|h| h.join().expect("client thread"))
        .collect();
    expected_tokens.sort();

    // Give completion callbacks a brief moment to settle after socket close.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
    while fixture.completed_response_count() < count && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(10));
    }

    let mut observed_completed = completed_tokens
        .lock()
        .expect("completed tokens lock")
        .clone();
    observed_completed.sort();
    assert_eq!(
        observed_completed, expected_tokens,
        "on_response_complete saw leaked or missing per-request Ctx tokens"
    );
}
