//! Unit tests for `RouteParams`, `HttpMiddleware`, streaming encoders,
//! `CorsMiddleware`, `CompressionMiddleware`, `CsrfMiddleware`, and `LoggerMiddleware`.

use std::collections::HashMap;
use std::io::Read;

use foundation_core::valtron::block_on_future_scoped;
use foundation_http::shared::context::Ctx;
use foundation_http::shared::middleware::{
    BodyTransform, CompressionConfig, CompressionMiddleware, CorsConfig,
    CorsMiddleware, CsrfConfig, CsrfMiddleware, DeflateStreamingEncoder, GzipStreamingEncoder,
    HttpMiddleware, LoggerConfig, LoggerMiddleware, MiddlewareResult, RequestAction,
    RequestMeta, RequestMiddleware, ResponseHead, ResponseSummary, StreamingBodyEncoder,
};
use foundation_http::shared::router::{ParamError, RouteParams, Router};
use foundation_http::{
    Proto, SendSafeBody, SimpleHeader, SimpleHeaders, SimpleIncomingRequest, SimpleMethod,
    SimpleOutgoingResponse, Status,
};

fn build_request(method: SimpleMethod, path: &str, headers: &[(&str, &str)]) -> SimpleIncomingRequest {
    let mut map = SimpleHeaders::new();
    for (k, v) in headers {
        map.entry(SimpleHeader::custom(*k))
            .or_default()
            .push((*v).to_string());
    }
    SimpleIncomingRequest::builder()
        .with_parsed_url(path)
        .with_method(method)
        .with_proto(Proto::HTTP11)
        .with_headers(map)
        .build()
        .expect("valid request")
}

fn header_value(headers: &SimpleHeaders, name: &str) -> Option<String> {
    headers
        .iter()
        .find(|(k, _)| format!("{k}").eq_ignore_ascii_case(name))
        .and_then(|(_, vals)| vals.first().cloned())
}

// ---------------------------------------------------------------------------
// RouteParams & Router::dispatch_with_params

#[test]
fn route_params_get_and_parse_cover_present_missing_and_invalid() {
    let mut map = HashMap::new();
    map.insert("id".to_string(), "42".to_string());
    map.insert("slug".to_string(), "hello-world".to_string());
    let params = RouteParams(map);

    assert!(!params.is_empty());
    assert_eq!(params.len(), 2);
    assert_eq!(params.get("id"), Some("42"));
    assert_eq!(params.get("slug"), Some("hello-world"));
    assert_eq!(params.get("missing"), None);

    assert_eq!(params.parse::<u64>("id"), Ok(42));
    assert_eq!(
        params.parse::<u64>("missing"),
        Err(ParamError::Missing {
            key: "missing".to_string(),
        })
    );
    match params.parse::<u64>("slug") {
        Err(ParamError::Parse { key, value, .. }) => {
            assert_eq!(key, "slug");
            assert_eq!(value, "hello-world");
        }
        other => panic!("expected ParamError::Parse, got {other:?}"),
    }
}

#[test]
fn router_dispatch_with_params_extracts_dynamic_and_restricted_segments() {
    let mut router: Router<&'static str> = Router::new();
    router.add_route(
        SimpleMethod::GET,
        "/orgs/:org/users/:id::numbers/items/:code::([A-Z]+)",
        "handler",
    );

    let (handler, params) = router
        .dispatch_with_params(&SimpleMethod::GET, "/orgs/acme/users/1234/items/ABC?verbose=1")
        .expect("route should match");

    assert_eq!(handler, "handler");
    assert_eq!(params.get("org"), Some("acme"));
    assert_eq!(params.parse::<u32>("id"), Ok(1234));
    assert_eq!(params.get("code"), Some("ABC"));
}

// ---------------------------------------------------------------------------
// StreamingBodyEncoder differential oracle (chunked streaming vs single-shot)

#[test]
fn gzip_streaming_encoder_matches_roundtrip_across_chunk_boundaries() {
    let original = "streaming gzip payload check 0123456789abcdef\n".repeat(40);
    let mut encoder: Box<dyn StreamingBodyEncoder + Send> = Box::new(GzipStreamingEncoder::new(6));

    let mut compressed = Vec::new();
    for chunk in original.as_bytes().chunks(17) {
        compressed.extend_from_slice(&encoder.encode(chunk).expect("encode chunk"));
    }
    // Empty chunk is a no-op.
    compressed.extend_from_slice(&encoder.encode(&[]).expect("encode empty chunk"));
    compressed.extend_from_slice(&encoder.finish().expect("finish gzip"));

    let mut decoder = flate2::read::GzDecoder::new(&compressed[..]);
    let mut decoded = String::new();
    decoder.read_to_string(&mut decoded).expect("gunzip");
    assert_eq!(decoded, original);
}

#[test]
fn deflate_streaming_encoder_matches_roundtrip_across_chunk_boundaries() {
    let original = "streaming deflate payload check!\n".repeat(32);
    let mut encoder: Box<dyn StreamingBodyEncoder + Send> =
        Box::new(DeflateStreamingEncoder::new(6));

    let mut compressed = Vec::new();
    for chunk in original.as_bytes().chunks(23) {
        compressed.extend_from_slice(&encoder.encode(chunk).expect("encode chunk"));
    }
    compressed.extend_from_slice(&encoder.finish().expect("finish deflate"));

    let mut decoder = flate2::read::DeflateDecoder::new(&compressed[..]);
    let mut decoded = String::new();
    decoder.read_to_string(&mut decoded).expect("inflate");
    assert_eq!(decoded, original);
}

// ---------------------------------------------------------------------------
// CorsMiddleware::on_response_head

#[test]
fn cors_on_response_head_injects_headers_and_skips_101() {
    let ctx = Ctx::host();
    let cors = CorsMiddleware::new(
        CorsConfig::restrictive()
            .with_origin("https://app.example.com")
            .with_exposed_header("X-Trace-Id")
            .with_credentials(),
    );
    let req_meta = RequestMeta {
        method: SimpleMethod::GET,
        path: "/api/items".to_string(),
        accept_encoding: None,
        origin: Some("https://app.example.com".to_string()),
    };

    // Normal 200 response receives CORS headers and Vary: Origin.
    let mut head = ResponseHead {
        status: Status::OK,
        headers: SimpleHeaders::new(),
    };
    assert!(matches!(
        cors.on_response_head(&ctx, &req_meta, &mut head),
        BodyTransform::Passthrough
    ));
    assert_eq!(
        header_value(&head.headers, "access-control-allow-origin").as_deref(),
        Some("https://app.example.com")
    );
    assert_eq!(
        header_value(&head.headers, "access-control-allow-credentials").as_deref(),
        Some("true")
    );
    assert_eq!(
        header_value(&head.headers, "access-control-expose-headers").as_deref(),
        Some("X-Trace-Id")
    );
    assert_eq!(header_value(&head.headers, "vary").as_deref(), Some("Origin"));

    // 101 Switching Protocols must remain untouched.
    let mut upgrade_head = ResponseHead {
        status: Status::SwitchingProtocols,
        headers: SimpleHeaders::new(),
    };
    assert!(matches!(
        cors.on_response_head(&ctx, &req_meta, &mut upgrade_head),
        BodyTransform::Passthrough
    ));
    assert!(header_value(&upgrade_head.headers, "access-control-allow-origin").is_none());
}

// ---------------------------------------------------------------------------
// CompressionMiddleware::on_response_head

#[test]
fn compression_on_response_head_respects_status_content_type_size_and_encoding() {
    let ctx = Ctx::host();
    let mw = CompressionMiddleware::new(CompressionConfig::new().with_min_size(100));
    let req_meta = RequestMeta {
        method: SimpleMethod::GET,
        path: "/data".to_string(),
        accept_encoding: Some("gzip, deflate".to_string()),
        origin: None,
    };

    // Compressible JSON above min_size wraps body and strips Content-Length.
    let mut headers = SimpleHeaders::new();
    headers.insert(SimpleHeader::CONTENT_TYPE, vec!["application/json; charset=utf-8".to_string()]);
    headers.insert(SimpleHeader::CONTENT_LENGTH, vec!["2048".to_string()]);
    let mut head = ResponseHead {
        status: Status::OK,
        headers,
    };
    assert!(matches!(
        mw.on_response_head(&ctx, &req_meta, &mut head),
        BodyTransform::Wrap(_)
    ));
    assert_eq!(
        header_value(&head.headers, "content-encoding").as_deref(),
        Some("gzip")
    );
    assert_eq!(
        header_value(&head.headers, "vary").as_deref(),
        Some("Accept-Encoding")
    );
    assert!(header_value(&head.headers, "content-length").is_none());

    // Below min_size skips compression.
    let mut small_headers = SimpleHeaders::new();
    small_headers.insert(SimpleHeader::CONTENT_TYPE, vec!["application/json".to_string()]);
    small_headers.insert(SimpleHeader::CONTENT_LENGTH, vec!["16".to_string()]);
    let mut small_head = ResponseHead {
        status: Status::OK,
        headers: small_headers,
    };
    assert!(matches!(
        mw.on_response_head(&ctx, &req_meta, &mut small_head),
        BodyTransform::Passthrough
    ));

    // Incompressible binary content skips compression.
    let mut bin_headers = SimpleHeaders::new();
    bin_headers.insert(SimpleHeader::CONTENT_TYPE, vec!["image/png".to_string()]);
    let mut bin_head = ResponseHead {
        status: Status::OK,
        headers: bin_headers,
    };
    assert!(matches!(
        mw.on_response_head(&ctx, &req_meta, &mut bin_head),
        BodyTransform::Passthrough
    ));

    // 101 Switching Protocols skips compression.
    let mut upgrade_headers = SimpleHeaders::new();
    upgrade_headers.insert(SimpleHeader::CONTENT_TYPE, vec!["text/plain".to_string()]);
    let mut upgrade_head = ResponseHead {
        status: Status::SwitchingProtocols,
        headers: upgrade_headers,
    };
    assert!(matches!(
        mw.on_response_head(&ctx, &req_meta, &mut upgrade_head),
        BodyTransform::Passthrough
    ));
}

// ---------------------------------------------------------------------------
// CsrfMiddleware

#[test]
fn csrf_middleware_enforces_fetch_metadata_origin_and_allowlist() {
    let ctx = Ctx::host();
    let mw = CsrfMiddleware::new(
        CsrfConfig::new()
            .protect_get_requests(true)
            .with_allowed_origin("https://partner.example.com")
            .with_exempt_path("/health"),
    );

    // Same-origin allowed.
    let mut r1 = build_request(SimpleMethod::POST, "/api", &[("Sec-Fetch-Site", "same-origin")]);
    assert!(matches!(
        block_on_future_scoped(mw.on_request(&ctx, &mut r1)),
        RequestAction::Continue
    ));

    // Cross-site without allowlisted origin blocked.
    let mut r2 = build_request(
        SimpleMethod::POST,
        "/api",
        &[("Sec-Fetch-Site", "cross-site"), ("Origin", "https://evil.test")],
    );
    match block_on_future_scoped(mw.on_request(&ctx, &mut r2)) {
        RequestAction::ShortCircuit(resp) => assert_eq!(resp.status, Status::Forbidden),
        _ => panic!("expected 403 short-circuit"),
    }

    // Cross-site with allowlisted origin allowed.
    let mut r3 = build_request(
        SimpleMethod::GET,
        "/rpc",
        &[
            ("Sec-Fetch-Site", "cross-site"),
            ("Origin", "https://partner.example.com"),
        ],
    );
    assert!(matches!(
        block_on_future_scoped(mw.on_request(&ctx, &mut r3)),
        RequestAction::Continue
    ));

    // Origin matching Host when Sec-Fetch-Site is absent is allowed.
    let mut r4 = build_request(
        SimpleMethod::POST,
        "/api",
        &[("Origin", "https://app.example.com"), ("Host", "app.example.com")],
    );
    assert!(matches!(
        block_on_future_scoped(mw.on_request(&ctx, &mut r4)),
        RequestAction::Continue
    ));

    // Exempt path allowed even when cross-site.
    let mut r5 = build_request(
        SimpleMethod::GET,
        "/health",
        &[("Sec-Fetch-Site", "cross-site")],
    );
    assert!(matches!(
        block_on_future_scoped(mw.on_request(&ctx, &mut r5)),
        RequestAction::Continue
    ));

    // OPTIONS preflight is always allowed through to CorsMiddleware.
    let mut r6 = build_request(
        SimpleMethod::OPTIONS,
        "/api",
        &[("Sec-Fetch-Site", "cross-site")],
    );
    assert!(matches!(
        block_on_future_scoped(mw.on_request(&ctx, &mut r6)),
        RequestAction::Continue
    ));
}

#[test]
fn csrf_config_is_exempt_enforces_path_segment_boundary() {
    let config = CsrfConfig::new()
        .with_exempt_path("/webhook")
        .with_exempt_path("/hooks/");

    assert!(config.is_exempt("/webhook"));
    assert!(config.is_exempt("/webhook/"));
    assert!(config.is_exempt("/webhook/stripe"));
    assert!(!config.is_exempt("/webhook-admin"));
    assert!(!config.is_exempt("/webhook2"));
    assert!(config.is_exempt("/hooks/github"));
    assert!(!config.is_exempt("/hooks-extra"));

    let ctx = Ctx::host();
    let mw = CsrfMiddleware::new(config);
    let mut blocked = build_request(
        SimpleMethod::POST,
        "/webhook-admin",
        &[
            ("Sec-Fetch-Site", "cross-site"),
            ("Origin", "https://evil.test"),
        ],
    );
    match block_on_future_scoped(mw.on_request(&ctx, &mut blocked)) {
        RequestAction::ShortCircuit(resp) => assert_eq!(resp.status, Status::Forbidden),
        _ => panic!("expected 403 for /webhook-admin when only /webhook is exempt"),
    }

    let mut allowed = build_request(
        SimpleMethod::POST,
        "/webhook/stripe",
        &[
            ("Sec-Fetch-Site", "cross-site"),
            ("Origin", "https://evil.test"),
        ],
    );
    assert!(matches!(
        block_on_future_scoped(mw.on_request(&ctx, &mut allowed)),
        RequestAction::Continue
    ));
}

// ---------------------------------------------------------------------------
// Blanket impl: RequestMiddleware -> HttpMiddleware

struct SyncLegacyMiddleware;

impl RequestMiddleware for SyncLegacyMiddleware {
    fn handle(&self, _ctx: &Ctx, _req: &mut SimpleIncomingRequest) -> MiddlewareResult {
        MiddlewareResult::Response(
            SimpleOutgoingResponse::builder()
                .with_status(Status::Unauthorized)
                .with_body(SendSafeBody::Text("legacy sync reject".into()))
                .build()
                .expect("valid response"),
        )
    }
}

#[test]
fn blanket_impl_adapts_legacy_request_middleware_to_http_middleware() {
    let ctx = Ctx::host();
    let mw = SyncLegacyMiddleware;
    let mut req = build_request(SimpleMethod::GET, "/secure", &[]);
    match block_on_future_scoped(HttpMiddleware::on_request(&mw, &ctx, &mut req)) {
        RequestAction::ShortCircuit(resp) => assert_eq!(resp.status, Status::Unauthorized),
        _ => panic!("expected ShortCircuit from blanket impl"),
    }
}

// ---------------------------------------------------------------------------
// LoggerMiddleware::on_response_complete

#[tracing_test::traced_test]
#[test]
fn logger_on_response_complete_emits_status_bytes_and_elapsed() {
    let ctx = Ctx::host();
    let logger = LoggerMiddleware::new(LoggerConfig::default());
    logger.on_response_complete(
        &ctx,
        &ResponseSummary {
            status: Status::OK,
            bytes_written: 128,
            elapsed_ms: 4,
            error: None,
        },
    );
    logs_assert(|lines| {
        if lines.iter().any(|l| {
            l.contains("HTTP response completed")
                && l.contains("status=200")
                && l.contains("bytes_written=128")
                && l.contains("elapsed_ms=4")
        }) {
            Ok(())
        } else {
            Err(format!("missing completion log in {lines:?}"))
        }
    });
}
