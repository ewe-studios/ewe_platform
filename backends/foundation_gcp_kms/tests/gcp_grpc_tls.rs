use std::{
    net::{SocketAddr, TcpListener},
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    },
    thread::JoinHandle,
    time::Duration,
};

use foundation_connectrpc::H2TlsEndpoint;
use foundation_context::Ctx;
use foundation_http::native::server::ServerConfig;
use foundation_netio::{native::ssl::rustls::RustlsAcceptor, shared::http::SimpleHeader};

use foundation_auth::keystore::{KeyStoreError, KmsBackend, SecretRef};
use foundation_compact::crypto::SecureBytes;
use foundation_connectrpc::{
    Code, ConnectError, ConnectRpcServeH2, HandlerOptions, ProcedureCodecs, ProtoCodec, Request,
    Response, Router, RpcCtx,
};
use foundation_core::valtron::valtron_test;
use foundation_gcp_kms::proto::google::cloud::kms::v1::{EncryptRequest, EncryptResponse};
use foundation_gcp_kms::{GcpKmsGrpcBackend, GcpKmsGrpcConfig};
use foundation_http::{
    native::{app::ServerApp, serve::H2Serve, server::HttpServer},
    shared::app::HttpApp,
    ShutdownSignal,
};

const ENCRYPT: &str = "/google.cloud.kms.v1.KeyManagementService/Encrypt";
const DUMMY_TOKEN: &str = "dummy-fixture-token";

const TRUSTED_CA: &[u8] = include_bytes!("../../foundation_netio/tests/fixtures/quic_ca.pem");
const OTHER_CA: &[u8] =
    include_bytes!("../../foundation_netio/tests/tcp_and_tls/fixtures/cert.pem");

struct TestServer {
    addr: SocketAddr,
    handled: Arc<AtomicUsize>,
    shutdown: Arc<ShutdownSignal>,
    thread: Option<JoinHandle<()>>,
}

impl TestServer {
    fn start(alpn: &[&[u8]]) -> Self {
        let acceptor = RustlsAcceptor::from_pem(
            include_bytes!("../../foundation_netio/tests/fixtures/quic_cert.pem").to_vec(),
            include_bytes!("../../foundation_netio/tests/fixtures/quic_key.pem")
                .to_vec()
                .into(),
        )
        .expect("load the TLS fixture keys")
        .with_alpn_protocols(alpn.iter().map(|protocol| protocol.to_vec()).collect());
        let handled = Arc::new(AtomicUsize::new(0));
        let counter = Arc::clone(&handled);
        let mut router = Router::new();
        router.unary(
            ENCRYPT,
            ProcedureCodecs::only(ProtoCodec),
            move |_ctx: RpcCtx, request: Request<EncryptRequest>| {
                counter.fetch_add(1, Ordering::Relaxed);
                let authorization = request.headers().get(&SimpleHeader::AUTHORIZATION);
                assert!(authorization
                    .is_some_and(|values| values == &[format!("Bearer {DUMMY_TOKEN}")]));
                assert_eq!(request.msg.name, "fixture-key");
                assert_eq!(request.msg.additional_authenticated_data, b"context");
                async move {
                    if request.msg.plaintext == b"reject" {
                        return Err(ConnectError::new(Code::PermissionDenied, DUMMY_TOKEN).into());
                    }
                    assert_eq!(request.msg.plaintext, b"plaintext");
                    Ok(Response::new(EncryptResponse {
                        ciphertext: b"wrapped".to_vec(),
                        ..Default::default()
                    }))
                }
            },
            HandlerOptions::new(),
        );
        let rpc: Arc<dyn H2Serve> = Arc::new(ConnectRpcServeH2::new(router.into_handler()));
        let mut app = HttpApp::new_h2_serve();
        app.route_any_h2(ENCRYPT, rpc);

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

    fn backend(&self, hostname: &str, trust: &[u8]) -> GcpKmsGrpcBackend {
        let authority = format!("https://{hostname}:{}", self.addr.port());
        let context = Ctx::host();
        context.store(H2TlsEndpoint::from_ca_pem(&authority, self.addr, trust).unwrap());
        let config = GcpKmsGrpcConfig::tls(&context).unwrap();
        assert_eq!(config.endpoint(), authority);
        GcpKmsGrpcBackend::new(
            "fixture-key",
            with_test_settings(config).with_token(test_token()),
        )
        .unwrap()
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

fn with_test_settings(config: GcpKmsGrpcConfig) -> GcpKmsGrpcConfig {
    config
        .with_project("fixture-project")
        .with_location("fixture-location")
        .with_key_ring("fixture-ring")
        .with_timeout(Duration::from_secs(2))
}

fn test_token() -> SecretRef {
    SecretRef::Inline(SecureBytes::new(DUMMY_TOKEN.as_bytes().to_vec()))
}

#[valtron_test(timeout = 8_000)]
async fn encrypts_over_verified_tls_and_hides_a_token_echoed_in_an_error() {
    let server = TestServer::start(&[b"h2"]);
    let backend = server.backend("localhost", TRUSTED_CA);
    assert!(!format!("{backend:?}").contains(DUMMY_TOKEN));
    assert_eq!(
        backend.encrypt(b"plaintext", b"context").await.unwrap(),
        b"wrapped"
    );
    let error = backend.encrypt(b"reject", b"context").await.unwrap_err();
    assert!(matches!(error, KeyStoreError::Storage(_)));
    assert!(!error.to_string().contains(DUMMY_TOKEN));
    assert_eq!(server.handled.load(Ordering::Relaxed), 2);
}

#[valtron_test(timeout = 8_000)]
async fn rejects_untrusted_tls_and_the_wrong_server_name() {
    let server = TestServer::start(&[b"h2"]);
    for (host, roots) in [("localhost", OTHER_CA), ("different.invalid", TRUSTED_CA)] {
        let backend = server.backend(host, roots);
        let error = backend.encrypt(b"plaintext", b"context").await.unwrap_err();
        assert!(matches!(error, KeyStoreError::Storage(_)));
    }
    assert_eq!(server.handled.load(Ordering::Relaxed), 0);
}

#[valtron_test(timeout = 8_000)]
async fn requires_http2_negotiation() {
    let server = TestServer::start(&[b"http/1.1"]);
    let backend = server.backend("localhost", TRUSTED_CA);
    let error = backend.encrypt(b"plaintext", b"context").await.unwrap_err();
    assert!(matches!(error, KeyStoreError::Storage(_)));
    assert_eq!(server.handled.load(Ordering::Relaxed), 0);
}

#[test]
fn requires_a_loopback_address_or_a_verified_endpoint() {
    for endpoint in [
        "192.0.2.1:443",
        "https://127.0.0.1:443",
        "http://localhost:8091",
    ] {
        let config = with_test_settings(GcpKmsGrpcConfig::new(endpoint)).with_token(test_token());
        assert!(matches!(
            GcpKmsGrpcBackend::new("key", config),
            Err(KeyStoreError::Config(_))
        ));
    }
    assert!(matches!(
        GcpKmsGrpcConfig::tls(&Ctx::host()),
        Err(KeyStoreError::Config(_))
    ));
    for endpoint in ["http://127.0.0.1:8091", "http://[::1]:8091"] {
        let config = with_test_settings(GcpKmsGrpcConfig::new(endpoint)).with_token(test_token());
        assert!(GcpKmsGrpcBackend::new("key", config).is_ok());
    }
}

#[test]
fn requires_a_resolved_valid_token() {
    let local = with_test_settings(GcpKmsGrpcConfig::new("127.0.0.1:8091"));
    for config in [
        local.clone(),
        local
            .clone()
            .with_token(SecretRef::Environment("UNUSED_KMS_FIXTURE".into())),
    ] {
        assert!(matches!(
            GcpKmsGrpcBackend::new("key", config),
            Err(KeyStoreError::KekUnavailable(_))
        ));
    }
    for token in [b"".as_slice(), b"dummy\r\nheader", b"\xff"] {
        let config = local
            .clone()
            .with_token(SecretRef::Inline(SecureBytes::new(token.to_vec())));
        assert!(matches!(
            GcpKmsGrpcBackend::new("key", config),
            Err(KeyStoreError::Config(_))
        ));
    }
}
