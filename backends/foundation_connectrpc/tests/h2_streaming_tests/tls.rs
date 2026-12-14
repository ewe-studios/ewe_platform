use std::{
    net::{SocketAddr, TcpListener},
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    },
    thread::JoinHandle,
    time::Duration,
};

use foundation_connectrpc::{H2TlsEndpoint, TransportError};
use foundation_context::Ctx;
use foundation_core::url::Uri;
use foundation_http::native::server::ServerConfig;
use foundation_netio::{
    native::ssl::rustls::RustlsAcceptor,
    shared::http::{Proto, RequestDescriptor, SimpleHeaders, SimpleMethod, SimpleUrl},
};

use super::{
    codecs, ctx, valtron_test, Client, ClientOptions, ConnectRpcServeH2, H2Serve, H2Transport,
    HandlerOptions, HttpApp, HttpServer, Msg, Request, Response, Router, RpcCtx, ServerApp,
    ShutdownSignal, StreamExt as _, Transport, UNARY,
};

const TRUSTED_CA: &[u8] = include_bytes!("../../../foundation_netio/tests/fixtures/quic_ca.pem");
const OTHER_CA: &[u8] =
    include_bytes!("../../../foundation_netio/tests/tcp_and_tls/fixtures/cert.pem");

struct TestServer {
    addr: SocketAddr,
    handled: Arc<AtomicUsize>,
    shutdown: Arc<ShutdownSignal>,
    thread: Option<JoinHandle<()>>,
}

impl TestServer {
    fn start(alpn: &[&[u8]]) -> Self {
        let acceptor = RustlsAcceptor::from_pem(
            include_bytes!("../../../foundation_netio/tests/fixtures/quic_cert.pem").to_vec(),
            include_bytes!("../../../foundation_netio/tests/fixtures/quic_key.pem")
                .to_vec()
                .into(),
        )
        .expect("load the TLS fixture keys")
        .with_alpn_protocols(alpn.iter().map(|protocol| protocol.to_vec()).collect());
        let handled = Arc::new(AtomicUsize::new(0));
        let counter = Arc::clone(&handled);
        let mut router = Router::new();
        router.unary(
            UNARY,
            codecs(),
            move |_ctx: RpcCtx, request: Request<Msg>| {
                counter.fetch_add(1, Ordering::Relaxed);
                async move { Ok(Response::new(request.msg)) }
            },
            HandlerOptions::new(),
        );
        let rpc: Arc<dyn H2Serve> = Arc::new(ConnectRpcServeH2::new(router.into_handler()));
        let mut app = HttpApp::new_h2_serve();
        app.route_any_h2(UNARY, rpc);

        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let addr = listener.local_addr().unwrap();
        let shutdown = Arc::new(ShutdownSignal::new());
        let signal = Arc::clone(&shutdown);
        let server = HttpServer::from_app_with_config(
            ServerApp::http2(app),
            &addr.to_string(),
            ServerConfig::defaults()
                .with_shutdown_grace(Duration::ZERO)
                .with_tls(Arc::new(acceptor)),
        );
        let thread = std::thread::spawn(move || server.serve_tls_with_listener(&listener, &signal));
        Self {
            addr,
            handled,
            shutdown,
            thread: Some(thread),
        }
    }

    fn target(&self, hostname: &str, trust: &[u8]) -> (String, H2Transport) {
        let authority = format!("https://{hostname}:{}", self.addr.port());
        let context = Ctx::host();
        context.store(H2TlsEndpoint::from_ca_pem(&authority, self.addr, trust).unwrap());
        (
            format!("{authority}{UNARY}"),
            H2Transport::tls(&context).expect("use the injected TLS endpoint"),
        )
    }
}

impl Drop for TestServer {
    fn drop(&mut self) {
        self.shutdown.turn_on();
        if let Some(thread) = self.thread.take() {
            thread.join().expect("the TLS fixture stops");
        }
    }
}

fn request(uri: &str) -> RequestDescriptor {
    RequestDescriptor {
        proto: Proto::HTTP20,
        request_url: SimpleUrl::url_only(uri.to_string()),
        request_uri: Uri::parse(uri).unwrap(),
        headers: SimpleHeaders::new(),
        method: SimpleMethod::POST,
    }
}

async fn handshake_error(transport: H2Transport, uri: &str) -> TransportError {
    let mut call = transport.open(request(uri)).expect("begin the dial");
    call.head.next().await.expect("the error head").unwrap_err()
}

#[valtron_test(timeout = 5_000)]
async fn unary_over_verified_tls() {
    let server = TestServer::start(&[b"h2"]);
    let (uri, transport) = server.target("localhost", TRUSTED_CA);
    let client = Client::new(
        Arc::new(transport),
        &uri,
        codecs(),
        ClientOptions::new().with_codec("json"),
    )
    .unwrap();
    let answer = client
        .unary(ctx(), Request::new(Msg::of("secure")))
        .await
        .unwrap();
    assert_eq!(answer.msg.text, "secure");
    assert_eq!(server.handled.load(Ordering::Relaxed), 1);
}

#[valtron_test(timeout = 5_000)]
async fn rejects_an_untrusted_certificate() {
    let server = TestServer::start(&[b"h2"]);
    let (uri, transport) = server.target("localhost", OTHER_CA);
    let error = handshake_error(transport, &uri).await;
    assert!(
        matches!(&error, TransportError::Connect(cause) if cause.to_string().contains("UnknownIssuer")),
        "unexpected certificate result: {error:?}"
    );
    assert_eq!(server.handled.load(Ordering::Relaxed), 0);
}

#[valtron_test(timeout = 5_000)]
async fn rejects_the_wrong_certificate_name() {
    let server = TestServer::start(&[b"h2"]);
    let (uri, transport) = server.target("different.invalid", TRUSTED_CA);
    let error = handshake_error(transport, &uri).await;
    assert!(
        matches!(&error, TransportError::Connect(cause) if cause.to_string().contains("different.invalid")),
        "unexpected certificate result: {error:?}"
    );
    assert_eq!(server.handled.load(Ordering::Relaxed), 0);
}

#[valtron_test(timeout = 5_000)]
async fn rejects_missing_http2_negotiation() {
    let server = TestServer::start(&[]);
    let (uri, transport) = server.target("localhost", TRUSTED_CA);
    assert!(matches!(
        handshake_error(transport, &uri).await,
        TransportError::Protocol(message) if message.contains("ALPN h2")
    ));
    assert_eq!(server.handled.load(Ordering::Relaxed), 0);
}

#[test]
fn rejects_an_unconfigured_authority_before_the_dial() {
    let address = SocketAddr::from(([127, 0, 0, 1], 443));
    let context = Ctx::host();
    context.store(H2TlsEndpoint::from_ca_pem("https://localhost", address, TRUSTED_CA).unwrap());
    let transport = H2Transport::tls(&context).unwrap();
    assert_eq!(transport.tls_origin(), Some("https://localhost"));
    for uri in [
        "https://different.invalid",
        "https://dummy@localhost",
        "http://localhost",
        "https://localhost:444",
    ] {
        assert!(matches!(
            transport.open(request(uri)),
            Err(TransportError::Protocol(_))
        ));
    }
}

#[test]
fn rejects_parts_outside_the_tls_origin() {
    let address = SocketAddr::from(([127, 0, 0, 1], 443));
    for origin in [
        "https://dummy@localhost",
        "https://localhost/service",
        "https://localhost/?part=1",
        "https://localhost/#part",
        "https://localhost:444",
    ] {
        assert!(matches!(
            H2TlsEndpoint::from_ca_pem(origin, address, TRUSTED_CA),
            Err(TransportError::Protocol(_))
        ));
    }
}
