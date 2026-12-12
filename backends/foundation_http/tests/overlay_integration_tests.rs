// Tests build the effect sources on purpose (spec 84, section 6, item 2).
#![allow(clippy::disallowed_methods)]

//! `WireGuard` overlay HTTP integration test (spec-55, F11).
//!
//! Proves the full pipeline: `WgNode` mesh → `OverlayAcceptor` → `HttpServer` →
//! `OverlayConnector` → the HTTP client (`HttpClientBuilder::with_connector`).
//! Two nodes form a mesh, B serves HTTP on the overlay, A sends a request
//! through that client with `OverlayConnector` — zero raw HTTP, zero manual framing.

#![cfg(all(feature = "multi", unix))]

use std::sync::Arc;
use std::time::Duration;

use foundation_core::io::ioutils::SharedByteBufferStream;
use foundation_http::native::writer::send_text;
use foundation_http::ShutdownSignal;
use foundation_netio::native::connection::Connector;
use foundation_netio::netcap::RawStream;
use foundation_netio::shared::client::body_reader::try_collect_bytes;
use foundation_netio::shared::http::{
    SendSafeBody, SimpleIncomingRequest, SimpleMethod, SimpleResponse,
};
use foundation_netio::{HttpClientBuilder, PreparedRequestBuilder};
use foundation_wireguard::native::{
    overlay_acceptor::OverlayAcceptor, overlay_connector::OverlayConnector, WgNode,
};
use foundation_wireguard::{SeedBits, WgConfig, WgSeed};
use serial_test::serial;
use tracing_test::traced_test;

use foundation_http::{
    native::serve::{Serve, ServeFactory},
    native::server::{HttpServer, KeepAliveConfig, ServerConfig},
    shared::{
        app::HttpApp,
        context::Ctx,
        serve::{ConnectionResult, ServeError},
    },
};

// ── Echo handler ──────────────────────────────────────────────────────────

struct EchoHandler;

impl ServeFactory for EchoHandler {
    fn create(_ctx: &Ctx) -> Self {
        Self
    }
}

impl Serve for EchoHandler {
    fn serve(
        &self,
        _ctx: Ctx,
        req: SimpleIncomingRequest,
        conn: SharedByteBufferStream<RawStream>,
    ) -> ConnectionResult {
        let body_bytes = match req.body {
            Some(body) => match try_collect_bytes(body) {
                Ok(b) => b,
                Err(e) => {
                    return ConnectionResult::Close(Some(foundation_errstacks::ErrorTrace::new(
                        ServeError::InternalError {
                            status: 500,
                            reason: format!("body: {e}"),
                        },
                    )));
                }
            },
            None => Vec::new(),
        };
        let body_text = String::from_utf8_lossy(&body_bytes);
        send_text(
            conn,
            200,
            &body_text,
            &foundation_core::valtron::Ctx::host(),
        )
    }
}

// ── Integration test ──────────────────────────────────────────────────────

#[traced_test]
#[serial]
#[test]
fn overlay_connector_http_round_trip() {
    let _pool_guard = foundation_core::valtron::initialize_pool(42, None);

    let seed = WgSeed::generate(SeedBits::Bits256, &test_entropy()).expect("seed");
    let net = seed.derive_network_id();

    let handle_a = WgNode::from_config(WgConfig::seed(seed.clone(), net), test_ctx())
        .join()
        .expect("A join");
    let a_boot = handle_a.bootstrap_addr();

    let handle_b = WgNode::from_config(
        WgConfig::joiner(seed.clone(), net, vec![a_boot]),
        test_ctx(),
    )
    .join()
    .expect("B join");

    let dl = std::time::Instant::now() + Duration::from_secs(10);
    while std::time::Instant::now() < dl {
        if handle_a.wait_for_peer(handle_b.overlay_ip(), Duration::from_millis(100))
            && handle_b.wait_for_peer(handle_a.overlay_ip(), Duration::from_millis(100))
        {
            break;
        }
    }
    assert!(handle_a.wait_for_peer(handle_b.overlay_ip(), Duration::from_millis(10)));

    // ── B: HttpServer on overlay via OverlayAcceptor ────────────────
    let b_ip = handle_b.overlay_ip();
    let listener = handle_b.tcp_listen(8082).expect("overlay listen");
    let port = listener.local_addr().port();
    let acceptor = OverlayAcceptor::new(listener, b_ip, port);

    let mut app = HttpApp::new_serve();
    app.router
        .add_route_any("/", &(Arc::new(EchoHandler) as Arc<dyn Serve>));

    let server = HttpServer::with_config(
        app,
        &format!("{b_ip}:{port}"),
        ServerConfig::defaults().with_keep_alive(KeepAliveConfig::disabled()),
    );

    let shutdown = Arc::new(ShutdownSignal::new());
    let s = shutdown.clone();
    let acc = acceptor.clone();
    std::thread::spawn(move || {
        server.serve_with_acceptor(&acc, &s);
    });
    std::thread::sleep(Duration::from_millis(500));

    // ── A: the HTTP client with OverlayConnector ────────────────────
    // The connector opens overlay connections instead of DNS+TcpStream.
    let connector: Arc<dyn Connector> = Arc::new(OverlayConnector::new(Arc::new(handle_a)));
    // Keep Expect: 100-continue enabled (client default) so this test also
    // exercises interim (100 Continue) handling over the non-blocking overlay.
    let client = HttpClientBuilder::new().with_connector(connector).build();

    // Send request. The overlay URL uses the mesh IP (10.x.y.z).
    // The connector intercepts the connection, DNS is skipped.
    let req = PreparedRequestBuilder::new(SimpleMethod::POST, &format!("http://{b_ip}:{port}/"))
        .unwrap()
        .body_bytes(b"hello-overlay".to_vec())
        .build();

    let resp: SimpleResponse<SendSafeBody> = client.send(req).expect("send");
    let status = resp.get_status().into_usize();
    let body = try_collect_bytes(resp.take_body()).unwrap_or_default();
    let body_text = String::from_utf8_lossy(&body);

    assert_eq!(status, 200, "expected 200, got {body_text}");
    assert!(
        body_text.contains("hello-overlay"),
        "expected echo, got: {body_text}"
    );

    // ── GET (no body) over the overlay ──────────────────────────────
    // Exercises the parking-aware no-body response-head read (`ReadingHead`)
    // in RedirectingRequestTask: no Expect handshake, response read directly.
    let get_req = PreparedRequestBuilder::new(SimpleMethod::GET, &format!("http://{b_ip}:{port}/"))
        .unwrap()
        .build();

    let get_resp: SimpleResponse<SendSafeBody> = client.send(get_req).expect("get send");
    let get_status = get_resp.get_status().into_usize();
    let _ = try_collect_bytes(get_resp.take_body());
    assert_eq!(
        get_status, 200,
        "GET over overlay expected 200, got {get_status}"
    );

    shutdown.turn_on();
    handle_b.shutdown();
}

/// A deterministic entropy source with a new seed for each call.
fn test_entropy() -> foundation_context::env::SeededEntropy {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(1);
    foundation_context::env::SeededEntropy::new(NEXT.fetch_add(1, Ordering::Relaxed))
}

/// A context with the injected effects for the node timer and keys.
fn test_ctx() -> foundation_context::Ctx {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let seed = NEXT.fetch_add(1, Ordering::Relaxed);
    let ctx = foundation_context::Ctx::fixed(std::sync::Arc::new(
        foundation_context::MonotonicClock::new(),
    ));
    ctx.store(foundation_core::env::simulated(&ctx, seed).expect("simulated env"));
    ctx
}
