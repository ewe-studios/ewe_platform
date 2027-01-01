//! Verify migration and restart with an existing native agent identity.

#![cfg(unix)]
#![recursion_limit = "256"]

use std::io::{BufRead, BufReader};
use std::net::{SocketAddr, TcpListener};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

use foundation_ai_agentrpc::client::{connect_mtls, generate_csr_seeded, ClientIdentity};
use foundation_ai_agentrpc::host::native::SIGNING_KEY_FILE;
use foundation_ai_agentrpc::proto::v1::__buffa::oneof::enroll_request::Credential;
use foundation_ai_agentrpc::proto::v1::bootstrap_service::BootstrapServiceClient;
use foundation_ai_agentrpc::proto::v1::{EnrollRequest, HealthRequest};
use foundation_auth::keystore::{FsKeyStore, KeyId, StoredPrivateKey};
use foundation_auth::pki::{sha256_hex, CaKey, KeyAlgorithm, CA_CERT_FILE};
use foundation_auth::secret::{
    SecretDomain, SecretIssuer, SecretRequest, SignedSecret, SigningKey,
};
use foundation_connectrpc::{ClientOptions, Code, ConnectResult, H1Transport, Request, RpcCtx};
use foundation_context::env::EntropySourceExt as _;
use foundation_context::{Ctx, MonotonicClock};
use foundation_core::valtron::valtron_test;
use foundation_netio::netcap::ssl::SSLConnector;
use foundation_netio::HttpClientBuilder;
use serde_json::json;

fn ctx() -> Ctx {
    let ctx = Ctx::fixed(Arc::new(MonotonicClock::new()));
    foundation_core::env::install(&ctx, foundation_core::env::system).expect("Env");
    ctx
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

fn rpc() -> RpcCtx {
    RpcCtx::background().with_deadline(Duration::from_secs(60))
}

const AGENT_AUDIENCE: &str = "https://localhost";
const SERVICE_MANIFEST: &str = "../service/serve.json";

fn server_certificate(state_dir: &Path) -> x509_parser::pem::Pem {
    let bytes = std::fs::read(state_dir.join("server-cert.pem")).expect("server certificate file");
    let (_, pem) = x509_parser::pem::parse_x509_pem(&bytes).expect("server certificate PEM");
    pem
}

fn server_public_key(pem: &x509_parser::pem::Pem) -> Vec<u8> {
    let cert = pem.parse_x509().expect("server certificate");
    cert.public_key().raw.to_vec()
}

async fn enroll_client(
    url: &str,
    fingerprint: &str,
    token: &SignedSecret,
    name: &str,
    ctx: &Ctx,
) -> ConnectResult<ClientIdentity> {
    let (key_pem, csr_pem) = generate_csr_seeded(name, ctx).expect("client key and request");
    let nonce: [u8; 32] = ctx
        .require_env()
        .expect("host environment")
        .entropy()
        .fill_new()
        .expect("enrollment nonce");
    let tls = foundation_auth::mtls::client_config_pinned_default(fingerprint)
        .expect("the pinned client configuration");
    let transport = Arc::new(H1Transport::new(
        HttpClientBuilder::new()
            .with_tls_connector(SSLConnector::with_config(tls))
            .build(),
    ));
    let client = BootstrapServiceClient::new(transport, url, ClientOptions::new())?;
    let reply = client
        .enroll(
            rpc(),
            Request::new(EnrollRequest {
                token: token.encode().to_string(),
                client_name: name.to_owned(),
                credential: Some(Credential::CsrPem(csr_pem)),
                nonce: nonce.to_vec(),
                ..Default::default()
            }),
        )
        .await?
        .msg;
    Ok(ClientIdentity {
        cert_pem: reply.client_cert_pem,
        key_pem,
        ca_pem: reply.ca_cert_pem,
    })
}

struct ServiceProcess {
    child: Child,
    error_log: PathBuf,
}

impl ServiceProcess {
    fn start(cwd: &Path, manifest: &Path, label: &str) -> Self {
        let error_log = cwd.join(format!("{label}.stderr"));
        let log = std::fs::File::create(&error_log).expect("service error log");
        let child = Command::new(env!("CARGO_BIN_EXE_ewe_agentrpc"))
            .current_dir(cwd)
            .arg("serve")
            .arg("--manifest")
            .arg(manifest)
            .env("TEST_MODEL_KEY", "test")
            .stdout(Stdio::piped())
            .stderr(Stdio::from(log))
            .spawn()
            .expect("run the serve command");
        Self { child, error_log }
    }

    fn ready_line(&mut self) -> String {
        let output = self.child.stdout.take().expect("service output");
        let (send, receive) = mpsc::channel();
        let reader = std::thread::spawn(move || {
            let mut line = String::new();
            let output = BufReader::new(output).read_line(&mut line).map(|_| line);
            let _ = send.send(output);
        });
        let line = receive
            .recv_timeout(Duration::from_secs(30))
            .unwrap_or_else(|error| {
                panic!("service startup {error}: {}", self.errors());
            });
        reader.join().expect("service output reader");
        line.expect("read the service output")
    }

    fn stop(&mut self) {
        assert!(
            Command::new("/bin/kill")
                .args(["-TERM", &self.child.id().to_string()])
                .status()
                .expect("send the stop signal")
                .success(),
            "{}",
            self.errors()
        );
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            if let Some(status) = self.child.try_wait().expect("wait for the stopped service") {
                assert!(status.success(), "{status}: {}", self.errors());
                break;
            }
            assert!(
                Instant::now() < deadline,
                "service did not stop: {}",
                self.errors()
            );
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    fn errors(&self) -> String {
        std::fs::read_to_string(&self.error_log).expect("read the service error log")
    }
}

impl Drop for ServiceProcess {
    fn drop(&mut self) {
        if matches!(self.child.try_wait(), Ok(None)) {
            let _ = self.child.kill();
        }
        let _ = self.child.wait();
    }
}

fn service_ports() -> (SocketAddr, SocketAddr) {
    let agent = TcpListener::bind("127.0.0.1:0").expect("reserve the agent port");
    let enroll = TcpListener::bind("127.0.0.1:0").expect("reserve the enrollment port");
    (
        agent.local_addr().expect("agent address"),
        enroll.local_addr().expect("enrollment address"),
    )
}

fn write_manifest(
    manifest: &Path,
    agent_addr: SocketAddr,
    enroll_addr: SocketAddr,
    state_dir: &str,
    key_file: &str,
) {
    let manifest_data = json!({
        "bind": agent_addr.to_string(),
        "bootstrap_bind": enroll_addr.to_string(),
        "public_url": AGENT_AUDIENCE,
        "state_dir": state_dir,
        "kek_file": key_file,
        "token_policy": "mtls",
        "model": {
            "kind": "api",
            "name": "fixture-model",
            "provider": "openrouter",
            "model_id": "test/model",
            "api_key_secret": {"kind":"worker_secret","name":"TEST_MODEL_KEY"}
        }
    });
    let bytes = serde_json::to_vec(&manifest_data).expect("encode the manifest");
    std::fs::write(manifest, bytes).expect("write the manifest");
}

fn migrate_keys(
    command_dir: &Path,
    manifest: &Path,
    key_file: &Path,
    agent_addr: SocketAddr,
    enroll_addr: SocketAddr,
    use_legacy_identifier: bool,
) {
    std::fs::write(key_file, [7; 32]).expect("test key encryption key");
    let mut migration = Command::new(env!("CARGO_BIN_EXE_ewe_agentrpc"));
    migration
        .current_dir(command_dir)
        .args(["keys", "migrate", "--manifest", SERVICE_MANIFEST]);
    if use_legacy_identifier {
        write_manifest(
            manifest,
            agent_addr,
            enroll_addr,
            "unused-state",
            "unused-kek",
        );
        migration.args([
            "--state-dir",
            "../service/state",
            "--kek-file",
            "../service/fixture-kek",
        ]);
    }
    let result = migration.output().expect("run the migration command");
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}

fn reject_wrong_key(command_dir: &Path, manifest: &Path, key_file: &Path) {
    std::fs::write(key_file, [8; 32]).expect("wrong test key");
    let mut wrong = ServiceProcess::start(command_dir, manifest, "wrong-key");
    assert!(wrong.ready_line().is_empty(), "wrong key must stop startup");
    assert!(!wrong
        .child
        .wait()
        .expect("wait for the failed service")
        .success());
    let errors = wrong.errors();
    assert!(errors.contains("server key store"), "{errors}");
    std::fs::write(key_file, [7; 32]).expect("restore the test key");
}

fn migration_fixture_tokens(state_dir: &Path, ctx: &Ctx) -> (SignedSecret, SignedSecret) {
    write_operator_keys(state_dir, ctx);
    let mut request = SecretRequest::enroll(Duration::from_secs(300));
    request.audience = Some(AGENT_AUDIENCE.into());
    let signing_pem =
        std::fs::read_to_string(state_dir.join(SIGNING_KEY_FILE)).expect("fixture signing key");
    let signing_key = SigningKey::from_pkcs8_pem(&signing_pem, None).expect("read the signing key");
    let issuer = SecretIssuer::new(
        SecretDomain::AGENT_RPC,
        signing_key,
        ctx.clone(),
        Duration::from_secs(300),
    );
    let spent = issuer.issue(&request).expect("enrollment token");
    let unused = issuer.issue(&request).expect("unused enrollment token");
    (spent, unused)
}

fn verify_legacy_keys_removed(state_dir: &Path) {
    for name in [SIGNING_KEY_FILE, "ca-key.pem", "server-key.pem"] {
        assert!(
            !state_dir.join(name).exists(),
            "legacy private key remains: {name}"
        );
    }
}

async fn verify_upgrade(use_legacy_identifier: bool) {
    let root = tempfile::tempdir().expect("test directory");
    let service_dir = root.path().join("service");
    let command_dir = root.path().join("command");
    let state_dir = service_dir.join("state");
    std::fs::create_dir_all(&state_dir).expect("agent state directory");
    std::fs::create_dir(&command_dir).expect("command directory");
    let manifest = service_dir.join("serve.json");
    let key_file = service_dir.join("fixture-kek");
    let ctx = ctx();
    let (spent, unused) = migration_fixture_tokens(&state_dir, &ctx);
    let (agent_addr, enroll_addr) = service_ports();
    let endpoint = format!("https://{enroll_addr}");
    write_manifest(&manifest, agent_addr, enroll_addr, "state", "fixture-kek");

    let mut before = ServiceProcess::start(&command_dir, &manifest, "legacy");
    assert_eq!(
        before.ready_line().trim(),
        AGENT_AUDIENCE,
        "{}",
        before.errors()
    );
    let ca = std::fs::read_to_string(state_dir.join(CA_CERT_FILE)).expect("CA certificate");
    let cert = server_certificate(&state_dir);
    let public_key = server_public_key(&cert);
    let identity = enroll_client(
        &endpoint,
        &sha256_hex(&cert.contents),
        &spent,
        "before-migration",
        &ctx,
    )
    .await
    .expect("enroll the client before migration");
    before.stop();

    migrate_keys(
        &command_dir,
        &manifest,
        &key_file,
        agent_addr,
        enroll_addr,
        use_legacy_identifier,
    );
    verify_legacy_keys_removed(&state_dir);
    let store = FsKeyStore::new(&state_dir);
    let id = KeyId::new(KeyId::SECRET_SIGNING).expect("signing key identifier");
    let record_path = store.record_path(&id);
    let sealed_before = std::fs::read(&record_path).expect("sealed signing record");
    if use_legacy_identifier {
        let record = store
            .stored_record(&id)
            .await
            .expect("read the signing record")
            .expect("the signing record exists");
        let StoredPrivateKey::Sealed(blob) = record.private else {
            panic!("the signing key must be sealed");
        };
        assert_eq!(blob.kek_id, "secret-file:../service/fixture-kek");
        assert!(!service_dir.join("unused-state").exists());
        write_manifest(&manifest, agent_addr, enroll_addr, "state", "fixture-kek");
    }

    reject_wrong_key(&command_dir, &manifest, &key_file);

    let mut restarted = ServiceProcess::start(&command_dir, &manifest, "restart");
    assert_eq!(
        restarted.ready_line().trim(),
        AGENT_AUDIENCE,
        "{}",
        restarted.errors()
    );
    assert_eq!(
        std::fs::read_to_string(state_dir.join(CA_CERT_FILE)).expect("CA certificate"),
        ca
    );
    let cert = server_certificate(&state_dir);
    assert_eq!(server_public_key(&cert), public_key);

    let agent_url = format!("https://{agent_addr}");
    let client = connect_mtls(&agent_url, &identity).expect("reuse the enrolled client");
    let response = client
        .health(rpc(), Request::new(HealthRequest::default()))
        .await
        .expect("the existing client is still trusted");
    assert_eq!(response.msg.status, "serving");

    let fingerprint = sha256_hex(&cert.contents);
    enroll_client(&endpoint, &fingerprint, &unused, "after-migration", &ctx)
        .await
        .expect("an unused token from before migration still works");
    let replay = enroll_client(&endpoint, &fingerprint, &spent, "replay", &ctx)
        .await
        .expect_err("a spent token stays spent");
    assert_eq!(replay.current_context().code(), Code::Unauthenticated);
    assert_eq!(
        std::fs::read(record_path).expect("sealed signing record after restart"),
        sealed_before
    );
    drop(client);
    restarted.stop();
}

#[valtron_test(threads = 8)]
async fn native_key_migration_preserves_certificate_and_client_trust() {
    verify_upgrade(false).await;
    verify_upgrade(true).await;
}
