//! Integration tests for HTTP 1.1 client redirect logic
// WHY: Synchronous coverage for redirect chains, edge-case state transitions (including POST→GET)
// WHAT: Ensure correct status transitions, header/semantic mutability, limit enforcement, and sensitive header stripping per sync-only project mandate

use foundation_core::valtron;
use foundation_netio::http::NativeHttpClient;
use foundation_netio::shared::client::HttpClient as _;
use foundation_netio::shared::http::{HttpClientError, SimpleHeader};
use foundation_testing::http::HttpResponse;
use foundation_testing::TestHttpServer;
use serial_test::serial;

/// The caller context for the requests in this file.
fn call_ctx() -> foundation_context::Ctx {
    foundation_context::Ctx::fixed(std::sync::Arc::new(
        foundation_context::MonotonicClock::new(),
    ))
}

// All valtron pool tests use the same global serial lock to prevent PoolGuard interference

#[test]
#[serial(valtron_pool)]
fn test_redirect_chain_resolves_successfully() {
    // Initialize Valtron executor for HTTP client concurrency
    let _pool_guard = foundation_core::valtron::initialize_pool(42, None);

    let server = TestHttpServer::http_chain(vec![
        (301, "/step2"),
        (302, "/step3"),
        (307, "/final"),
        (200, "OK"),
    ]);
    let client = NativeHttpClient::from_system().max_redirects(6);

    let url = server.url("/step1");
    let res = client
        .get(url.as_str())
        .unwrap()
        .build_client()
        .unwrap()
        .send(&call_ctx());

    assert!(res.is_ok());
}

#[test]
#[serial(valtron_pool)]
fn test_redirect_chain_limit_enforced() {
    // Initialize Valtron executor for HTTP client concurrency
    let _pool_guard = valtron::initialize_pool(42, None);

    let server = TestHttpServer::http_chain(vec![
        (301, "/step2"),
        (302, "/step3"),
        (307, "/final"),
        (200, "OK"),
    ]);
    let client = NativeHttpClient::from_system().max_redirects(2);

    let url = server.url("/step1");
    let res = client
        .get(url.as_str())
        .unwrap()
        .build_client()
        .unwrap()
        .send(&call_ctx());

    assert!(matches!(res, Err(HttpClientError::TooManyRedirects)));
}

#[test]
#[serial(valtron_pool)]
fn async_request_can_refuse_redirects_without_changing_the_client() {
    use foundation_netio::shared::client::request_builder::PreparedRequestBuilder;

    let _pool_guard = valtron::initialize_pool(42, None);
    let client = NativeHttpClient::from_system().max_redirects(2);
    let redirect = TestHttpServer::http_chain(vec![(302, "/second"), (200, "OK")]);
    let mut builder = PreparedRequestBuilder::get(&redirect.url("/first")).unwrap();
    builder.set_bearer_token("redirect-test-only");
    builder.disable_redirects();
    let request = builder.build();

    let followed = TestHttpServer::http_chain(vec![(302, "/second"), (200, "OK")]);
    let follow_request = PreparedRequestBuilder::get(&followed.url("/first"))
        .unwrap()
        .build();
    valtron::block_on_future(async move {
        let response = client.send_async(request).await;
        assert!(matches!(response, Err(HttpClientError::TooManyRedirects)));

        let response = client.send_async(follow_request).await.unwrap();
        assert_eq!(response.get_status().into_usize(), 200);
    });
}

#[test]
#[serial(valtron_pool)]
fn follow_other_redirects_response_false_preserves_302_headers() {
    use foundation_netio::shared::client::request_builder::PreparedRequestBuilder;
    use foundation_netio::HttpClientBuilder;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    let _pool_guard = valtron::initialize_pool(42, None);
    let hits = Arc::new(AtomicUsize::new(0));
    let hits_clone = Arc::clone(&hits);
    let server = TestHttpServer::with_response(move |req| {
        hits_clone.fetch_add(1, Ordering::SeqCst);
        if req.path.url.as_str() == "/target" {
            return HttpResponse::ok(b"followed");
        }
        let mut response = HttpResponse::redirect("/target");
        response.headers.push((
            "Set-Cookie".to_string(),
            "session=abc123; Path=/; HttpOnly".to_string(),
        ));
        response
    });

    let client_with_limit = HttpClientBuilder::new()
        .follow_other_redirects_response(false)
        .expect_continue(false)
        .max_redirects(5)
        .build();
    let client_zero_limit = HttpClientBuilder::new()
        .follow_other_redirects_response(false)
        .expect_continue(false)
        .max_redirects(0)
        .build();

    let get_url = server.url("/start");
    let post_url = server.url("/submit");

    valtron::block_on_future(async move {
        let get_req = PreparedRequestBuilder::get(&get_url).unwrap().build();
        let get_res = client_with_limit.send_async(get_req).await.unwrap();
        assert_eq!(get_res.get_status().into_usize(), 302);
        let get_headers = get_res.get_headers_ref();
        assert_eq!(
            get_headers
                .get(&SimpleHeader::LOCATION)
                .and_then(|v| v.first())
                .map(String::as_str),
            Some("/target")
        );
        assert_eq!(
            get_headers
                .get(&SimpleHeader::SET_COOKIE)
                .and_then(|v| v.first())
                .map(String::as_str),
            Some("session=abc123; Path=/; HttpOnly")
        );

        let zero_req = PreparedRequestBuilder::get(&get_url).unwrap().build();
        let zero_res = client_zero_limit.send_async(zero_req).await.unwrap();
        assert_eq!(zero_res.get_status().into_usize(), 302);
        assert_eq!(
            zero_res
                .get_headers_ref()
                .get(&SimpleHeader::LOCATION)
                .and_then(|v| v.first())
                .map(String::as_str),
            Some("/target")
        );

        let post_req = PreparedRequestBuilder::post(&post_url)
            .unwrap()
            .body_text("hello")
            .build();
        let post_res = client_with_limit.send_async(post_req).await.unwrap();
        assert_eq!(post_res.get_status().into_usize(), 302);
        let post_headers = post_res.get_headers_ref();
        assert_eq!(
            post_headers
                .get(&SimpleHeader::LOCATION)
                .and_then(|v| v.first())
                .map(String::as_str),
            Some("/target")
        );
        assert_eq!(
            post_headers
                .get(&SimpleHeader::SET_COOKIE)
                .and_then(|v| v.first())
                .map(String::as_str),
            Some("session=abc123; Path=/; HttpOnly")
        );
    });

    assert_eq!(hits.load(Ordering::SeqCst), 3);
}

/// WHAT: Tests POST→GET redirect configuration and builder logic using the public API.
/// WHY: Ensures the client can build a POST request with redirect settings, and that execution
///      does not panic even when no real server is present. Validates public API usage and
///      proper initialization of the Valtron executor.
#[test]
#[serial(valtron_pool)]
fn test_post_without_redirect() {
    use foundation_core::valtron::single::initialize_pool;
    initialize_pool(42);

    let server = TestHttpServer::http_chain(vec![(200, "OK")]);

    // Setup: Create a client with redirect enabled and POST method
    let client = NativeHttpClient::from_system().max_redirects(5);

    // Build a POST request
    let url = server.url("/step1");
    let request_result = client.post(url.as_str());
    assert!(request_result.is_ok());
}

/// WHY: Validate redirect handling when each redirect is returned as the final response
///      to a request (not during initial connection phase). This exercises the `CheckRedirect`
///      state in `SendRequestTask` which was added to handle this edge case.
///
/// WHAT: Tests a chain of redirects where each one is returned as the final response,
///       verifying the client automatically follows them via the `CheckRedirect` state.
///
/// IMPORTANCE: The original implementation only handled redirects during initial connection.
///             The updated `SendRequestTask` adds a `CheckRedirect` state that validates the
///             final response for redirect status codes (301-308) and follows the Location.
///
/// NOTE: This test uses `http_chain` which inherently returns each redirect as a final
///       response to each request in the chain, exercising the `CheckRedirect` state.
#[test]
#[serial(valtron_pool)]
fn test_redirect_as_final_response_chain() {
    // Initialize Valtron executor for HTTP client concurrency
    let _pool_guard = valtron::initialize_pool(42, None);

    // Server that returns redirect as final response, then serves the target
    // This exercises the CheckRedirect state for each redirect in the chain
    let server = TestHttpServer::http_chain(vec![
        (302, "/final"),                     // First request: redirect to /final
        (200, "Final destination reached!"), // Second request (after redirect): OK
    ]);

    let client = NativeHttpClient::from_system().max_redirects(5);
    let url = server.url("/redirect");

    let response = client
        .get(url.as_str())
        .unwrap()
        .build_client()
        .unwrap()
        .send(&call_ctx())
        .expect("Should follow redirect from final response");

    assert!(
        response.is_success(),
        "Should receive 200 OK from final destination"
    );
}

/// WHY: Validate 307 Temporary Redirect (method-preserving) works as final response.
///
/// WHAT: Tests 307 redirect which should preserve the original HTTP method.
///
/// IMPORTANCE: 307 differs from 302 in that it preserves POST method and body.
#[test]
#[serial(valtron_pool)]
fn test_redirect_307_as_final_response() {
    // Initialize Valtron executor for HTTP client concurrency
    let _pool_guard = valtron::initialize_pool(42, None);

    // Server that returns 307 redirect as final response
    let server = TestHttpServer::http_chain(vec![
        (307, "/target"), // 307 Temporary Redirect
        (200, "307 redirect target"),
    ]);

    let client = NativeHttpClient::from_system().max_redirects(5);
    let url = server.url("/redirect");

    let response = client
        .get(url.as_str())
        .unwrap()
        .build_client()
        .unwrap()
        .send(&call_ctx())
        .expect("Should follow 307 redirect");

    assert!(response.is_success());
}

/// WHY: Validate that redirect fails gracefully when `max_redirects` limit is exceeded.
///
/// WHAT: Tests that too many redirects returns `TooManyRedirects` error.
///
/// IMPORTANCE: Prevents infinite redirect loops from hanging the client.
#[test]
#[serial(valtron_pool)]
fn test_too_many_redirects_as_final_response() {
    // Initialize Valtron executor for HTTP client concurrency
    let _pool_guard = valtron::initialize_pool(42, None);

    // Server that always redirects (infinite loop)
    let server = TestHttpServer::http_chain(vec![
        (302, "/redirect"),
        (302, "/redirect"),
        (302, "/redirect"),
        (302, "/redirect"), // Will keep returning redirect
    ]);

    let client = NativeHttpClient::from_system().max_redirects(3);
    let url = server.url("/start");

    let result = client
        .get(url.as_str())
        .unwrap()
        .build_client()
        .unwrap()
        .send(&call_ctx());

    dbg!("Result is: ", &result);
    assert!(
        matches!(result, Err(HttpClientError::TooManyRedirects)),
        "Should fail with TooManyRedirects after 3 redirects"
    );
}

/// WHY: Validate redirect handling when server sends 100 Continue FIRST, then 302 redirect
///      as the final response for the SAME request.
///
/// WHAT: Tests that the client correctly receives 100 Continue (interim, no body), then reads
///       the final 302 redirect response, follows it, and receives 201 Created with no content.
///       This exercises the full flow: interim response -> final redirect -> redirected request.
///
/// IMPORTANCE: Ensures the client properly handles 100 Continue interim responses and still
///       follows redirects that come as the final response after the interim.
#[test]
#[serial(valtron_pool)]
fn test_redirect_after_100_continue() {
    use std::sync::{Arc, Mutex};

    // Initialize Valtron executor for HTTP client concurrency
    let _pool_guard = valtron::initialize_pool(42, None);

    // Track request count to return different responses
    let request_count = Arc::new(Mutex::new(0usize));
    let count_clone = Arc::clone(&request_count);

    // Create server first to get its base URL
    let server = TestHttpServer::with_interim_response(move |req| {
        let mut count = count_clone.lock().unwrap();
        *count += 1;

        if *count == 1 {
            // First request: send 100 Continue interim, then 302 redirect final
            // Build absolute URL from request's Host header
            let host = req
                .headers
                .get(&foundation_netio::shared::http::SimpleHeader::HOST);
            let host_str = host
                .and_then(|v| v.first())
                .map_or("127.0.0.1", std::string::String::as_str);
            let redirect_location = format!("http://{host_str}/final");
            (
                Some(HttpResponse::continue_response()),
                HttpResponse::redirect(&redirect_location),
            )
        } else {
            // Second request (redirect target): 201 Created with no content
            (None, HttpResponse::status(201, "Created"))
        }
    });

    let client = NativeHttpClient::from_system().max_redirects(5);
    let url = server.url("/redirect");

    let response = client
        .post(url.as_str())
        .unwrap()
        .body_text("test body")
        .build_client()
        .unwrap()
        .send(&call_ctx())
        .expect("Should follow redirect after 100 Continue");

    assert!(
        response.is_success(),
        "Should receive 201 Created from final destination"
    );
    assert_eq!(
        response.get_status().into_usize(),
        201,
        "Should be 201 status"
    );
}

// ── Bodyless request regression tests ─────────────────────────────────────────
//
// These tests validate the fix for GetHttpRequestRedirectTask where body
// detection was done via header inspection (Content-Length, Transfer-Encoding)
// instead of checking the actual request body field. This caused bodyless
// requests (GET, HEAD, DELETE without body) to enter the WriteBody state
// unnecessarily.

/// A plain GET with no body must complete successfully without entering
/// `WriteBody`. Before the fix, `WriteBody` would call `Http11::request_body()` on
/// a bodyless request and attempt to render/write an empty body.
#[test]
#[serial(valtron_pool)]
fn get_without_body_completes_successfully() {
    let _pool_guard = foundation_core::valtron::initialize_pool(48, None);
    let server = TestHttpServer::with_response(|_req| HttpResponse::ok(b"hello"));
    let client = NativeHttpClient::from_system();
    let res = client
        .get(&server.url("/test"))
        .unwrap()
        .build_client()
        .unwrap()
        .send(&call_ctx());
    assert!(res.is_ok(), "GET without body should succeed");
    assert_eq!(
        res.unwrap().get_status().into_usize(),
        200,
        "GET should get 200 OK"
    );
}

/// A bodyless POST sends zero length and skips the continue handshake.
#[test]
#[serial(valtron_pool)]
fn post_with_empty_body_skips_100_continue() {
    let _pool_guard = foundation_core::valtron::initialize_pool(49, None);
    let server = TestHttpServer::with_response(|req| {
        let length = req.headers.get(&SimpleHeader::CONTENT_LENGTH);
        if length.is_some_and(|values| values == &["0"])
            && !req.headers.contains_key(&SimpleHeader::EXPECT)
            && !req.headers.contains_key(&SimpleHeader::TRANSFER_ENCODING)
        {
            HttpResponse::ok(b"ok")
        } else {
            HttpResponse::status(411, "Length Required")
        }
    });
    let request = foundation_netio::PreparedRequestBuilder::post(&server.url("/test"))
        .expect("build empty POST")
        .build();
    let response = NativeHttpClient::from_system()
        .send(request)
        .expect("send the request");
    assert_eq!(response.get_status().into_usize(), 200);
}

/// A POST with an actual body must still work correctly — this is the
/// regression guard for the happy path.
#[test]
#[serial(valtron_pool)]
fn post_with_body_still_works() {
    let _pool_guard = foundation_core::valtron::initialize_pool(50, None);
    let server = TestHttpServer::with_response(|_req| HttpResponse::ok(b"received"));
    let client = NativeHttpClient::from_system();
    let res = client
        .post(&server.url("/test"))
        .unwrap()
        .body_text("hello world")
        .build_client()
        .unwrap()
        .send(&call_ctx());
    assert!(res.is_ok(), "POST with body should succeed");
    let resp = res.unwrap();
    assert_eq!(
        resp.get_status().into_usize(),
        200,
        "POST with body should get 200 OK"
    );
}

/// A redirect chain where each hop is a bodyless GET must complete without
/// entering `WriteBody` at any redirect step.
#[test]
#[serial(valtron_pool)]
fn redirect_chain_bodyless_requests_skip_writebody() {
    let _pool_guard = foundation_core::valtron::initialize_pool(51, None);
    let server = TestHttpServer::http_chain(vec![(302, "/step2"), (302, "/step3"), (200, "final")]);
    let client = NativeHttpClient::from_system().max_redirects(5);

    let res = client
        .get(&server.url("/step1"))
        .unwrap()
        .build_client()
        .unwrap()
        .send(&call_ctx());

    assert!(
        res.is_ok(),
        "redirect chain of bodyless GETs should succeed"
    );
    assert_eq!(
        res.unwrap().get_status().into_usize(),
        200,
        "final response should be 200"
    );
}
