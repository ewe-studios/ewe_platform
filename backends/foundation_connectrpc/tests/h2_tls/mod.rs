#![cfg(not(target_family = "wasm"))]

use std::net::TcpListener;
use std::sync::Arc;
use std::thread;

use foundation_connectrpc::{
    Client, ClientOptions, ConnectRpcServeH2, H2Transport, HandlerOptions, JsonCodec,
    ProcedureCodecs, Request, Response, Router, RpcCtx,
};
use foundation_core::valtron::valtron_test;
use foundation_http::native::app::ServerApp;
use foundation_http::native::server::HttpServer;
#[cfg(feature = "h2-tls")]
use foundation_http::native::server::ServerConfig;
use foundation_http::shared::app::HttpApp;
use foundation_http::ShutdownSignal;
#[cfg(feature = "h2-tls")]
use foundation_netio::netcap::ssl::SSLAcceptor;
#[cfg(feature = "h2-tls")]
use rustls::pki_types::{CertificateDer, PrivatePkcs8KeyDer};

const UNARY: &str = "/test.Echo/Unary";

type Message = serde_json::Value;

fn codecs() -> ProcedureCodecs<Message, Message> {
    ProcedureCodecs::of((JsonCodec,))
}

fn echo_app() -> ServerApp {
    let mut router = Router::new();
    router.unary(
        UNARY,
        codecs(),
        |_ctx: RpcCtx, req: Request<Message>| async move { Ok(Response::new(req.msg)) },
        HandlerOptions::new(),
    );
    let mut app = HttpApp::new_h2_serve();
    app.route_any_h2(
        UNARY,
        Arc::new(ConnectRpcServeH2::new(router.into_handler())),
    );

    ServerApp::http2(app)
}

#[cfg(feature = "h2-tls")]
fn start_tls_server(
    alpn: &[u8],
) -> (
    std::net::SocketAddr,
    CertificateDer<'static>,
    Arc<ShutdownSignal>,
) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = listener.local_addr().expect("listener address");
    let shutdown = Arc::new(ShutdownSignal::new());
    let server_shutdown = Arc::clone(&shutdown);
    let (tls, cert) = server_tls_config(alpn);
    let config =
        ServerConfig::defaults().with_tls(Arc::new(SSLAcceptor::with_config(Arc::new(tls))));
    let server = HttpServer::from_app_with_config(echo_app(), &addr.to_string(), config);
    thread::spawn(move || server.serve_tls_with_listener(&listener, &server_shutdown));
    (addr, cert, shutdown)
}

#[cfg(feature = "h2-tls")]
fn server_tls_config(alpn: &[u8]) -> (rustls::ServerConfig, CertificateDer<'static>) {
    let rcgen::CertifiedKey { cert, signing_key } =
        rcgen::generate_simple_self_signed(vec!["localhost".to_string()]).expect("certificate");
    let cert = cert.der().clone();
    let mut tls = rustls::ServerConfig::builder_with_provider(Arc::new(
        rustls::crypto::ring::default_provider(),
    ))
    .with_safe_default_protocol_versions()
    .expect("TLS versions")
    .with_no_client_auth()
    .with_single_cert(
        vec![cert.clone()],
        PrivatePkcs8KeyDer::from(signing_key.serialize_der()).into(),
    )
    .expect("TLS configuration");
    if !alpn.is_empty() {
        tls.alpn_protocols = vec![alpn.to_vec()];
    }
    (tls, cert)
}

fn client_for(url: &str) -> Client<Message, Message> {
    client_with_transport(url, H2Transport::new())
}

fn client_with_transport(url: &str, transport: H2Transport) -> Client<Message, Message> {
    Client::new(
        Arc::new(transport),
        url,
        codecs(),
        ClientOptions::new().with_codec("json"),
    )
    .expect("client")
}

const CALL_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(3);
const TRANSPORT_TIMEOUT: std::time::Duration = std::time::Duration::from_millis(150);

async fn assert_call_cancels(client: Client<Message, Message>, ctx: RpcCtx) {
    let cancel = ctx.cancel_signal().clone();
    let delay_ctx = ctx.ctx.clone();
    let cancel_call = async {
        foundation_core::valtron::sleep_async(TRANSPORT_TIMEOUT, &delay_ctx).await;
        cancel.cancel();
    };
    let (result, ()) = futures::join!(
        client.unary(
            ctx.with_deadline(CALL_TIMEOUT),
            Request::new(serde_json::json!("hello")),
        ),
        cancel_call,
    );
    let error = result.expect_err("caller canceled");
    assert_eq!(
        error.current_context().code(),
        foundation_connectrpc::Code::Canceled
    );
}

#[valtron_test(timeout = 10_000)]
async fn caller_cancels_cleartext_call_before_the_head() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = listener.local_addr().expect("listener address");
    assert_call_cancels(
        client_for(&format!("http://{addr}{UNARY}")),
        RpcCtx::background(),
    )
    .await;
}

#[valtron_test(timeout = 10_000)]
async fn cleartext_h2_returns_the_reply() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    assert_cleartext_reply(listener).await;
}

#[valtron_test(timeout = 10_000)]
async fn cleartext_h2_returns_the_reply_on_ipv6() {
    let listener = match TcpListener::bind("[::1]:0") {
        Ok(listener) => listener,
        Err(error)
            if matches!(
                error.kind(),
                std::io::ErrorKind::AddrNotAvailable | std::io::ErrorKind::Unsupported,
            ) =>
        {
            eprintln!("This host cannot bind the IPv6 loopback address: {error}");
            return;
        }
        Err(error) => panic!("Could not bind the IPv6 loopback address: {error}"),
    };
    assert_cleartext_reply(listener).await;
}

async fn assert_cleartext_reply(listener: TcpListener) {
    let addr = listener.local_addr().expect("listener address");
    let shutdown = Arc::new(ShutdownSignal::new());
    let server_shutdown = Arc::clone(&shutdown);
    let server = HttpServer::from_app(echo_app(), &addr.to_string());
    thread::spawn(move || server.serve_with_listener(&listener, &server_shutdown));
    let response = client_for(&format!("http://{addr}{UNARY}"))
        .unary(
            RpcCtx::background().with_deadline(CALL_TIMEOUT),
            Request::new(serde_json::json!("hello")),
        )
        .await;
    shutdown.turn_on();
    assert_eq!(
        response.expect("cleartext reply").msg,
        serde_json::json!("hello")
    );
}

#[valtron_test(timeout = 10_000)]
async fn https_without_settings_fails_before_dialing() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    listener
        .set_nonblocking(true)
        .expect("nonblocking listener");
    let addr = listener.local_addr().expect("listener address");
    let error = client_for(&format!("https://{addr}{UNARY}"))
        .unary(
            RpcCtx::background().with_deadline(CALL_TIMEOUT),
            Request::new(serde_json::json!("hello")),
        )
        .await
        .expect_err("HTTPS must fail before dialing");

    #[cfg(not(feature = "h2-tls"))]
    let message = "requires the h2-tls feature";
    #[cfg(feature = "h2-tls")]
    let message = "requires H2TlsConfig";
    assert!(error.to_string().contains(message), "{error}");
    let socket_error = listener.accept().expect_err("the client must not dial");
    assert_eq!(socket_error.kind(), std::io::ErrorKind::WouldBlock);
}

#[cfg(feature = "h2-tls")]
mod secure {
    use super::*;
    use foundation_connectrpc::{H2TlsConfig, TransportError};
    use foundation_context::Ctx;
    use foundation_netio::shared::client::dns::BoxedDnsResolver;

    use foundation_netio::shared::client::dns::{async_trait, DnsResolver};
    use foundation_netio::shared::http::DnsError;

    struct PendingResolver;

    #[async_trait]
    impl DnsResolver for PendingResolver {
        async fn resolve(&self, _: &str, _: u16) -> Result<Vec<std::net::SocketAddr>, DnsError> {
            futures::future::pending().await
        }
    }

    struct OrderedAddresses(Vec<std::net::SocketAddr>);

    #[async_trait]
    impl DnsResolver for OrderedAddresses {
        async fn resolve(&self, _: &str, _: u16) -> Result<Vec<std::net::SocketAddr>, DnsError> {
            Ok(self.0.clone())
        }
    }

    fn pending_dns() -> Ctx {
        let ctx = Ctx::host();
        let tls = H2TlsConfig::with_webpki_roots("localhost").expect("TLS settings");
        assert!(ctx.insert(Arc::new(tls)).is_none());
        let resolver: BoxedDnsResolver = Arc::new(PendingResolver);
        assert!(ctx.insert(Arc::new(resolver)).is_none());
        ctx
    }

    #[valtron_test(timeout = 10_000)]
    async fn connect_budget_limits_dns() {
        let client = client_with_transport(
            &format!("https://localhost{UNARY}"),
            H2Transport::new().with_connect_timeout(TRANSPORT_TIMEOUT),
        );
        let error = client
            .unary(
                RpcCtx::client(pending_dns()).with_deadline(CALL_TIMEOUT),
                Request::new(serde_json::json!("hello")),
            )
            .await
            .expect_err("DNS transport deadline");
        assert!(
            matches!(
                error.downcast_ref::<TransportError>(),
                Some(TransportError::Timeout)
            ),
            "{error}"
        );
    }

    #[valtron_test(timeout = 10_000)]
    async fn shorter_call_deadline_limits_dns() {
        let error = client_for(&format!("https://localhost{UNARY}"))
            .unary(
                RpcCtx::client(pending_dns()).with_deadline(TRANSPORT_TIMEOUT),
                Request::new(serde_json::json!("hello")),
            )
            .await
            .expect_err("call deadline");
        assert_eq!(
            error.current_context().code(),
            foundation_connectrpc::Code::DeadlineExceeded
        );
        assert!(error.downcast_ref::<TransportError>().is_none(), "{error}");
    }

    #[valtron_test(timeout = 10_000)]
    async fn handshake_budget_limits_a_silent_tls_peer() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let addr = listener.local_addr().expect("listener address");
        let ctx = Ctx::host();
        let tls = H2TlsConfig::with_webpki_roots("localhost").expect("TLS settings");
        assert!(ctx.insert(Arc::new(tls)).is_none());
        let client = client_with_transport(
            &format!("https://{addr}{UNARY}"),
            H2Transport::new().with_handshake_timeout(TRANSPORT_TIMEOUT),
        );
        let error = client
            .unary(
                RpcCtx::client(ctx).with_deadline(CALL_TIMEOUT),
                Request::new(serde_json::json!("hello")),
            )
            .await
            .expect_err("TLS handshake deadline");
        assert!(
            matches!(
                error.downcast_ref::<TransportError>(),
                Some(TransportError::Timeout)
            ),
            "{error}"
        );
    }

    #[valtron_test(timeout = 10_000)]
    async fn caller_cancels_during_dns() {
        assert_call_cancels(
            client_for(&format!("https://localhost{UNARY}")),
            RpcCtx::client(pending_dns()),
        )
        .await;
    }

    #[valtron_test(timeout = 10_000)]
    async fn caller_cancels_during_the_tls_handshake() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let addr = listener.local_addr().expect("listener address");
        let ctx = Ctx::host();
        let tls = H2TlsConfig::with_webpki_roots("localhost").expect("TLS settings");
        assert!(ctx.insert(Arc::new(tls)).is_none());
        assert_call_cancels(
            client_for(&format!("https://{addr}{UNARY}")),
            RpcCtx::client(ctx),
        )
        .await;
    }

    fn client_with_tls(
        alpn: &[u8],
        trust_server: bool,
        server_name: &str,
        first_address: Option<std::net::SocketAddr>,
    ) -> (Client<Message, Message>, RpcCtx, Arc<ShutdownSignal>) {
        let (addr, cert, shutdown) = start_tls_server(alpn);
        let (client, ctx) = configured_client(addr, cert, trust_server, server_name, first_address);
        (client, ctx, shutdown)
    }

    fn configured_client(
        addr: std::net::SocketAddr,
        cert: CertificateDer<'static>,
        trust_server: bool,
        server_name: &str,
        first_address: Option<std::net::SocketAddr>,
    ) -> (Client<Message, Message>, RpcCtx) {
        let mut roots = rustls::RootCertStore::empty();
        if trust_server {
            roots.add(cert).expect("trust root");
        }
        let tls = H2TlsConfig::with_trust_roots(server_name, roots).expect("TLS settings");
        let ctx = Ctx::host();
        assert!(ctx.insert(Arc::new(tls)).is_none());
        let addresses = first_address.into_iter().chain([addr]).collect();
        let resolver: BoxedDnsResolver = Arc::new(OrderedAddresses(addresses));
        assert!(ctx.insert(Arc::new(resolver)).is_none());
        (
            client_for(&format!("https://localhost:{}{UNARY}", addr.port())),
            RpcCtx::client(ctx).with_deadline(CALL_TIMEOUT),
        )
    }

    async fn call(
        alpn: &[u8],
        trust_server: bool,
        server_name: &str,
    ) -> foundation_connectrpc::ConnectResult<Response<Message>> {
        let (client, ctx, shutdown) = client_with_tls(alpn, trust_server, server_name, None);
        let result = client
            .unary(ctx, Request::new(serde_json::json!("hello")))
            .await;
        shutdown.turn_on();
        result
    }

    #[valtron_test(timeout = 10_000)]
    async fn dns_tries_the_next_address_after_a_refusal() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind the first address");
        let refused = listener.local_addr().expect("first address");
        let (client, ctx, shutdown) = client_with_tls(b"h2", true, "localhost", Some(refused));
        drop(listener);
        let refusal = std::net::TcpStream::connect_timeout(&refused, CALL_TIMEOUT)
            .expect_err("the first address refuses connections");
        assert_eq!(refusal.kind(), std::io::ErrorKind::ConnectionRefused);
        let result = client
            .unary(ctx, Request::new(serde_json::json!("hello")))
            .await;
        shutdown.turn_on();
        assert_eq!(
            result.expect("secure reply from second address").msg,
            serde_json::json!("hello")
        );
    }

    #[valtron_test(timeout = 10_000)]
    async fn streaming_call_keeps_the_typed_protocol_error() {
        let (client, ctx, shutdown) = client_with_tls(b"", true, "localhost", None);
        let result = match client
            .server_stream(ctx, Request::new(serde_json::json!("hello")))
            .await
        {
            Ok(mut stream) => stream.receive().await.map(|_| ()),
            Err(error) => Err(error),
        };
        shutdown.turn_on();
        let error = result.expect_err("missing ALPN");
        assert!(
            matches!(error.downcast_ref::<TransportError>(), Some(TransportError::Protocol(message)) if message.contains("h2")),
            "{error}"
        );
    }

    #[valtron_test(timeout = 10_000)]
    async fn trusted_server_returns_the_reply() {
        let response = call(b"h2", true, "localhost").await.expect("secure reply");
        assert_eq!(response.msg, serde_json::json!("hello"));
    }

    #[valtron_test(timeout = 10_000)]
    async fn untrusted_certificate_has_a_typed_error() {
        let error = call(b"h2", false, "localhost")
            .await
            .expect_err("unknown issuer");
        assert!(
            matches!(
                error.downcast_ref::<TransportError>(),
                Some(TransportError::TlsCertificate(_))
            ),
            "{error}"
        );
    }

    #[valtron_test(timeout = 10_000)]
    async fn mismatched_identity_has_a_typed_certificate_error() {
        let error = call(b"h2", true, "wrong.example")
            .await
            .expect_err("wrong identity");
        assert!(
            matches!(
                error.downcast_ref::<TransportError>(),
                Some(TransportError::TlsCertificate(_))
            ),
            "{error}"
        );
    }

    #[valtron_test(timeout = 10_000)]
    async fn missing_alpn_has_a_typed_protocol_error() {
        let error = call(b"", true, "localhost")
            .await
            .expect_err("missing ALPN");
        assert!(
            matches!(error.downcast_ref::<TransportError>(), Some(TransportError::Protocol(message)) if message.contains("h2")),
            "{error}"
        );
    }

    #[valtron_test(timeout = 10_000)]
    async fn incompatible_alpn_has_a_typed_protocol_error() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let addr = listener.local_addr().expect("listener address");
        let (tls, cert) = server_tls_config(b"http/1.1");
        let peer = thread::spawn(move || {
            let (mut socket, _) = listener.accept().expect("accept the client");
            socket
                .set_read_timeout(Some(CALL_TIMEOUT))
                .expect("read timeout");
            socket
                .set_write_timeout(Some(CALL_TIMEOUT))
                .expect("write timeout");
            let mut server = rustls::ServerConnection::new(Arc::new(tls)).expect("TLS session");
            let error = server
                .complete_io(&mut socket)
                .expect_err("no shared protocol");
            assert!(
                matches!(
                    error
                        .get_ref()
                        .and_then(|cause| cause.downcast_ref::<rustls::Error>()),
                    Some(rustls::Error::NoApplicationProtocol)
                ),
                "{error}"
            );
        });
        let (client, ctx) = configured_client(addr, cert, true, "localhost", None);
        let result = client
            .unary(ctx, Request::new(serde_json::json!("hello")))
            .await;
        let error = result.expect_err("wrong ALPN");
        assert!(
            matches!(error.downcast_ref::<TransportError>(), Some(TransportError::Protocol(message)) if message.contains("h2")),
            "{error}"
        );
        peer.join().expect("TLS peer");
    }
}
