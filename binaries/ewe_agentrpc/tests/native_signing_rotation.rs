//! Verify signing-key rotation through the `ewe_agentrpc` binary.

#![cfg(unix)]
#![recursion_limit = "256"]

use std::io::{BufRead, BufReader};
use std::net::{SocketAddr, TcpListener};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{mpsc, Arc};
use std::time::Duration;

use ed25519_compact::{KeyPair, Seed};
use foundation_ai::agentic::testing::{mock_text, MockModelProvider};
use foundation_ai_agentrpc::core::model::{
    select, AgentRpcFuture, CatalogEntry, Device, KindSupport, LoadState, ModelCapabilities,
    ModelCatalog, ModelDescriptor, ModelHandle, ModelKind, ModelRequest,
};
use foundation_ai_agentrpc::host::native::{
    NativeHost, NativeHostConfig, NativeSecurity, OperatorKeyConfig, RunningServer,
    SIGNING_KEY_FILE,
};
use foundation_ai_agentrpc::keys::KekConfig;
use foundation_ai_agentrpc::proto::v1::__buffa::oneof::enroll_request::Credential;
use foundation_ai_agentrpc::proto::v1::agent_service::AgentServiceClient;
use foundation_ai_agentrpc::proto::v1::bootstrap_service::BootstrapServiceClient;
use foundation_ai_agentrpc::proto::v1::{ClientKey, EnrollRequest, EnrollResponse, HealthRequest};
use foundation_ai_agentrpc::AgentRpcError;
use foundation_auth::keystore::{FsKeyStore, KeyId};
use foundation_auth::pki::{sha256_hex, CaKey, KeyAlgorithm};
use foundation_auth::secret::{
    DecodeLimits, SecretDomain, SecretIssuer, SecretRequest, SignedSecret, SigningKey,
};
use foundation_connectrpc::{
    ClientOptions, Code, ConnectResult, H1Transport, Request, RpcCtx, Transport,
};
use foundation_context::{Clock, Ctx, Instant, MonotonicClock, SystemTime};
use foundation_core::valtron::valtron_test;
use foundation_netio::netcap::ssl::SSLConnector;
use foundation_netio::shared::http::SimpleHeader;
use foundation_netio::HttpClientBuilder;
use serde_json::json;

struct OneModel {
    handle: ModelHandle,
    entry: CatalogEntry,
}

impl OneModel {
    fn new() -> Self {
        let mut mock = MockModelProvider::new();
        mock.on_any(vec![mock_text("hi")]);
        Self {
            handle: ModelHandle::from_router(
                "mock",
                ModelKind::Api,
                Device::Remote,
                "mock",
                mock.into_router(),
            ),
            entry: CatalogEntry {
                name: "mock".into(),
                kind: ModelKind::Api,
                device: Device::Remote,
            },
        }
    }
}

impl ModelCatalog for OneModel {
    fn capabilities(&self) -> ModelCapabilities {
        ModelCapabilities {
            kinds: vec![KindSupport {
                kind: ModelKind::Api,
                devices: vec![Device::Remote],
            }],
            models: vec![ModelDescriptor {
                name: "mock".into(),
                kind: ModelKind::Api,
                device: Device::Remote,
                state: LoadState::Loaded,
            }],
        }
    }

    fn resolve<'a>(&'a self, request: &'a ModelRequest) -> AgentRpcFuture<'a, ModelHandle> {
        Box::pin(async move {
            select(
                std::slice::from_ref(&self.entry),
                &self.capabilities().kinds,
                request,
            )
            .map_err(|code| {
                foundation_errstacks::ErrorTrace::new(AgentRpcError::ModelSelection {
                    code,
                    detail: "no match".into(),
                })
            })?;
            Ok(self.handle.clone())
        })
    }
}

fn write_operator_keys(dir: &Path, ctx: &Ctx) {
    let signing = SigningKey::generate_ed25519(ctx, None).expect("signing key");
    std::fs::write(
        dir.join(SIGNING_KEY_FILE),
        signing.to_pkcs8_pem().as_bytes(),
    )
    .expect("signing key file");
    let ca = CaKey::generate(KeyAlgorithm::Ed25519, ctx).expect("ca key");
    std::fs::write(dir.join("ca-key.pem"), ca.to_pem().as_bytes()).expect("ca key file");
    let server = CaKey::generate(KeyAlgorithm::Ed25519, ctx).expect("server key");
    std::fs::write(dir.join("server-key.pem"), server.to_pem().as_bytes())
        .expect("server key file");
}

fn pinned_transport(fingerprint: &str) -> Arc<dyn Transport> {
    let config = foundation_auth::mtls::client_config_pinned_default(fingerprint)
        .expect("the pinned client configuration");
    let connector = SSLConnector::with_config(config);
    Arc::new(H1Transport::new(
        HttpClientBuilder::new()
            .with_tls_connector(connector)
            .build(),
    ))
}

fn rpc() -> RpcCtx {
    RpcCtx::background().with_deadline(Duration::from_secs(30))
}

const AUDIENCE: &str = "https://localhost";

struct ShiftClock {
    clock: MonotonicClock,
    seconds: AtomicU64,
}

impl Clock for ShiftClock {
    fn now(&self) -> Instant {
        self.clock.now()
    }

    fn elapsed(&self) -> Duration {
        self.clock.elapsed()
    }

    fn wall_now(&self) -> SystemTime {
        self.clock.wall_now() + Duration::from_secs(self.seconds.load(Ordering::Relaxed))
    }
}

struct InitialHost(Child);

impl Drop for InitialHost {
    fn drop(&mut self) {
        if matches!(self.0.try_wait(), Ok(None)) {
            let _ = self.0.kill();
        }
        let _ = self.0.wait();
    }
}

impl InitialHost {
    fn start(state: &Path, bootstrap: SocketAddr) -> Self {
        let manifest = state.join("serve.json");
        std::fs::write(
            &manifest,
            serde_json::to_vec(&json!({
                "bind": "127.0.0.1:0",
                "bootstrap_bind": bootstrap.to_string(),
                "public_url": AUDIENCE,
                "state_dir": state,
                "token_policy": "signed_access",
                "model": {
                    "kind": "api",
                    "name": "fixture",
                    "provider": "openrouter",
                    "model_id": "test/model",
                    "api_key_secret": {"kind":"worker_secret","name":"TEST_ROTATION_MODEL_KEY"}
                }
            }))
            .expect("encode the old manifest"),
        )
        .expect("write the old manifest");
        let mut host = Self(
            Command::new(env!("CARGO_BIN_EXE_ewe_agentrpc"))
                .args(["serve", "--manifest"])
                .arg(manifest)
                .env("TEST_ROTATION_MODEL_KEY", "test")
                .stdout(Stdio::piped())
                .spawn()
                .expect("start the old host"),
        );
        let output = host.0.stdout.take().expect("old host output");
        let (send, receive) = mpsc::channel();
        std::thread::spawn(move || {
            let mut line = String::new();
            let result = BufReader::new(output).read_line(&mut line).map(|_| line);
            let _ = send.send(result);
        });
        let line = receive
            .recv_timeout(Duration::from_secs(30))
            .expect("old host startup deadline")
            .expect("old host startup output");
        assert_eq!(line.trim(), AUDIENCE);
        host
    }

    fn stop(&mut self) {
        assert!(Command::new("/bin/kill")
            .args(["-TERM", &self.0.id().to_string()])
            .status()
            .expect("stop the old host")
            .success());
        let deadline = std::time::Instant::now() + Duration::from_secs(30);
        loop {
            if let Some(status) = self.0.try_wait().expect("wait for the old host") {
                assert!(status.success(), "{status}");
                break;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "old host stop deadline"
            );
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

fn keys_command(command: &str, state: &Path, kek: &Path) {
    let result = Command::new(env!("CARGO_BIN_EXE_ewe_agentrpc"))
        .args(["keys", command, "--state-dir"])
        .arg(state)
        .arg("--kek-file")
        .arg(kek)
        .output()
        .expect("run the keys command");
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}

fn issuer(key: SigningKey, ctx: &Ctx) -> SecretIssuer {
    SecretIssuer::new(
        SecretDomain::AGENT_RPC,
        key,
        ctx.clone(),
        Duration::from_mins(15),
    )
}

fn enroll_token(issuer: &SecretIssuer, validity: Duration) -> SignedSecret {
    let mut request = SecretRequest::enroll(validity);
    request.audience = Some(AUDIENCE.into());
    issuer.issue(&request).expect("a test enrollment token")
}

async fn enroll(
    endpoint: &str,
    fingerprint: &str,
    token: &SignedSecret,
    seed: u8,
) -> ConnectResult<EnrollResponse> {
    let key = KeyPair::from_seed(Seed::new([seed; 32]));
    let bootstrap = BootstrapServiceClient::new(
        pinned_transport(fingerprint),
        endpoint,
        ClientOptions::new(),
    )?;
    bootstrap
        .enroll(
            rpc(),
            Request::new(EnrollRequest {
                token: token.encode().to_string(),
                client_name: format!("rotation-client-{seed}"),
                credential: Some(Credential::ClientKey(Box::new(ClientKey {
                    alg: "ed25519".into(),
                    public_key: key.pk[..].to_vec(),
                    ..Default::default()
                }))),
                nonce: [seed; 32].to_vec(),
                ..Default::default()
            }),
        )
        .await
        .map(|reply| reply.msg)
}

async fn use_access_secret(url: &str, fingerprint: &str, token: &str) -> ConnectResult<String> {
    let options =
        ClientOptions::new().with_header(SimpleHeader::AUTHORIZATION, format!("Bearer {token}"));
    let client = AgentServiceClient::new(pinned_transport(fingerprint), url, options)?;
    client
        .health(rpc(), Request::new(HealthRequest::default()))
        .await
        .map(|reply| reply.msg.status)
}

async fn verify_restarted_credentials(
    restarted: &RunningServer,
    previous_token: &SignedSecret,
    previous_access_secret: &str,
    expected_kid: Option<&str>,
) {
    let bootstrap = restarted
        .bootstrap_url()
        .expect("restart enrollment address");
    let fingerprint = restarted.tls_fingerprint().expect("restart fingerprint");
    let base_url = format!("https://{}", restarted.local_addr());
    let previous_result = enroll(bootstrap, fingerprint, previous_token, 8).await;
    let previous_access = use_access_secret(&base_url, fingerprint, previous_access_secret).await;

    if expected_kid.is_none() {
        assert_eq!(
            previous_result
                .expect_err("override excludes archived signer")
                .current_context()
                .code(),
            Code::Unauthenticated
        );
        assert_eq!(
            previous_access
                .expect_err("override excludes archived bearer")
                .current_context()
                .code(),
            Code::Unauthenticated
        );
    } else {
        previous_result.expect("previous indexed enrollment token survives rotation");
        assert_eq!(
            previous_access.expect("previous bearer survives rotation"),
            "serving"
        );
    }

    let next = restarted
        .issue_enroll_secret(Duration::from_secs(600))
        .expect("current token");
    assert_eq!(next.kid(), expected_kid);
    if expected_kid.is_none() {
        assert_ne!(next.public_key(), previous_token.public_key());
    }
    let next_enrollment = enroll(bootstrap, fingerprint, &next, 9)
        .await
        .expect("current enrollment");
    let next_access =
        SignedSecret::decode(&next_enrollment.access_secret, &DecodeLimits::default())
            .expect("current access token");
    assert_eq!(next_access.kid(), next.kid());
    assert_eq!(
        use_access_secret(&base_url, fingerprint, &next_enrollment.access_secret)
            .await
            .expect("current bearer"),
        "serving"
    );
}

async fn enroll_before_rotation(
    state: &std::path::Path,
    ctx: &Ctx,
) -> (String, EnrollResponse, SignedSecret) {
    write_operator_keys(state, ctx);
    let signing_pem = std::fs::read_to_string(state.join(SIGNING_KEY_FILE)).expect("old key file");
    let old_key = SigningKey::from_pkcs8_pem(&signing_pem, None).expect("old signing key");
    let old_issuer = issuer(old_key, ctx);
    let bootstrap_addr = TcpListener::bind("127.0.0.1:0")
        .expect("reserve enrollment port")
        .local_addr()
        .expect("enrollment port");
    let mut old = InitialHost::start(state, bootstrap_addr);
    let old_pem = std::fs::read(state.join("server-cert.pem")).expect("old server certificate");
    let (_, old_cert) = x509_parser::pem::parse_x509_pem(&old_pem).expect("decode old certificate");
    let enrollment = enroll(
        &format!("https://{bootstrap_addr}"),
        &sha256_hex(&old_cert.contents),
        &enroll_token(&old_issuer, Duration::from_secs(600)),
        7,
    )
    .await
    .expect("enroll before rotation");
    let old_access = SignedSecret::decode(&enrollment.access_secret, &DecodeLimits::default())
        .expect("old access token");
    old.stop();

    (signing_pem, enrollment, old_access)
}

async fn verify_expiration(
    clock: &ShiftClock,
    restarted: &foundation_ai_agentrpc::host::native::RunningServer,
    expiring_token: &SignedSecret,
    access_secret: &str,
    old_access: &SignedSecret,
) {
    let bootstrap = restarted
        .bootstrap_url()
        .expect("restart enrollment address");
    let fingerprint = restarted.tls_fingerprint().expect("restart fingerprint");
    let base_url = format!("https://{}", restarted.local_addr());
    clock.seconds.store(31, Ordering::Relaxed);
    let error = enroll(bootstrap, fingerprint, expiring_token, 10)
        .await
        .expect_err("expired previous enrollment token");
    assert_eq!(error.current_context().code(), Code::Unauthenticated);
    assert!(
        error.current_context().to_string().contains("expired"),
        "{error}"
    );
    clock.seconds.store(
        old_access.valid_until() - old_access.valid_from() + 301,
        Ordering::Relaxed,
    );
    let error = use_access_secret(&base_url, fingerprint, access_secret)
        .await
        .expect_err("expired previous bearer");
    assert_eq!(error.current_context().code(), Code::Unauthenticated);
}

async fn restart_after_rotation(
    state: &std::path::Path,
    kek: &std::path::Path,
    use_override: bool,
    ctx: Ctx,
) -> foundation_ai_agentrpc::host::native::RunningServer {
    let mut config = NativeHostConfig::default()
        .with_state_dir(state)
        .with_bind("127.0.0.1:0")
        .with_public_urls(Some(AUDIENCE.into()), None)
        .with_catalog(Arc::new(OneModel::new()))
        .with_preload(false)
        .with_security(NativeSecurity::Mtls {
            accept_access_secrets: true,
        });
    config.kek = Some(KekConfig::SecretFile {
        path: kek.to_path_buf(),
    });
    config.enroll.clock_skew = Duration::ZERO;
    config.http.shutdown_grace = Duration::from_millis(250);
    if use_override {
        let path = state.join("operator-signing");
        let key = SigningKey::generate_ed25519(&ctx, None).expect("operator override key");
        std::fs::write(&path, key.to_pkcs8_pem().as_bytes()).expect("operator override file");
        config.signing_key = Some(OperatorKeyConfig::file(path));
    }
    NativeHost::start(config, ctx)
        .await
        .expect("restart after CLI rotation")
}

fn rotation_test_context() -> (Arc<ShiftClock>, Ctx) {
    let clock = Arc::new(ShiftClock {
        clock: MonotonicClock::new(),
        seconds: AtomicU64::new(0),
    });
    let ctx = Ctx::fixed(clock.clone());
    foundation_core::env::install(&ctx, foundation_core::env::system).expect("host environment");
    (clock, ctx)
}

async fn verify_rotation(use_override: bool) {
    let dir = tempfile::tempdir().expect("rotation state directory");
    let state = dir.path();
    let (clock, ctx) = rotation_test_context();
    let (signing_pem, enrollment, old_access) = enroll_before_rotation(state, &ctx).await;

    let kek = state.join("fixture-kek");
    std::fs::write(&kek, [7; 32]).expect("fixture key encryption key");
    keys_command("migrate", state, &kek);
    let store = FsKeyStore::new(state);
    let id = KeyId::new(KeyId::SECRET_SIGNING).expect("signing record key");
    let previous = store
        .stored_record(&id)
        .await
        .expect("read previous key")
        .expect("previous key");
    let previous_kid = previous.kid();
    let previous_issuer = issuer(
        SigningKey::from_pkcs8_pem(&signing_pem, Some(previous_kid.clone()))
            .expect("indexed old key"),
        &ctx,
    );
    let previous_token = enroll_token(&previous_issuer, Duration::from_secs(600));
    let expiring_token = enroll_token(&previous_issuer, Duration::from_secs(30));
    keys_command("rotate", state, &kek);
    let current = store
        .stored_record(&id)
        .await
        .expect("read current key")
        .expect("current key");
    assert_ne!(previous_kid, current.kid());

    let restarted = restart_after_rotation(state, &kek, use_override, ctx).await;
    let current_kid = current.kid();
    verify_restarted_credentials(
        &restarted,
        &previous_token,
        &enrollment.access_secret,
        (!use_override).then_some(current_kid.as_str()),
    )
    .await;

    if !use_override {
        verify_expiration(
            &clock,
            &restarted,
            &expiring_token,
            &enrollment.access_secret,
            &old_access,
        )
        .await;
    }
    restarted
        .graceful_shutdown()
        .expect("stop the restarted host");
}

#[valtron_test(threads = 8)]
async fn native_rotation_keeps_previous_credentials_and_respects_override() {
    verify_rotation(false).await;
    verify_rotation(true).await;
}
