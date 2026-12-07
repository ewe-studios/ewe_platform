//! Restart the native server with migrated private keys.

use std::path::Path;
use std::process::Command;
use std::sync::Arc;
use std::time::Duration;

use foundation_ai_agentrpc::host::native::{NativeHost, NativeHostConfig, SIGNING_KEY_FILE};
use foundation_ai_agentrpc::keys::KekConfig;
use foundation_ai_agentrpc::proto::v1::HealthRequest;
use foundation_connectrpc::Request;
use foundation_core::valtron::valtron_test;

use super::{ctx, rpc, write_operator_keys, OneModel};

fn server_public_key(dir: &Path) -> Vec<u8> {
    let bytes = std::fs::read(dir.join("server-cert.pem")).expect("server certificate file");
    let (_, pem) = x509_parser::pem::parse_x509_pem(&bytes).expect("server certificate PEM");
    let cert = pem.parse_x509().expect("server certificate");
    cert.public_key().raw.to_vec()
}

#[valtron_test(threads = 8)]
async fn native_key_migration_preserves_certificate_and_client_trust() {
    use foundation_ai_agentrpc::client::{connect_mtls, enroll};

    let state = tempfile::tempdir().expect("agent state directory");
    let ctx = ctx();
    write_operator_keys(state.path(), &ctx);
    let config = NativeHostConfig::default()
        .with_state_dir(state.path())
        .with_bind("127.0.0.1:0")
        .with_public_urls(Some("https://localhost".into()), None)
        .with_catalog(Arc::new(OneModel::new()));
    let before = NativeHost::start(config.clone(), ctx.clone())
        .await
        .expect("legacy host starts");
    let ca = before.ca_cert_pem().expect("CA certificate").to_owned();
    let server_public_key_before = server_public_key(state.path());

    let secret = before
        .issue_enroll_secret(Duration::from_secs(300))
        .expect("enrollment secret");
    let identity = enroll(
        before.bootstrap_url().expect("enrollment URL"),
        before.tls_fingerprint().expect("server fingerprint"),
        &secret.encode(),
        "before-migration",
    )
    .await
    .expect("enroll the client");
    let outstanding = before
        .issue_enroll_secret(Duration::from_secs(300))
        .expect("unused enrollment secret");
    before.graceful_shutdown().expect("stop the legacy host");

    let kek_file = state.path().join("fixture-kek");
    std::fs::write(&kek_file, [7; 32]).expect("fixture KEK");
    let migration = Command::new(env!("CARGO_BIN_EXE_ai_agentrpc"))
        .args(["keys", "migrate", "--state-dir"])
        .arg(state.path())
        .arg("--kek-file")
        .arg(&kek_file)
        .output()
        .expect("execute the migration command");
    assert!(
        migration.status.success(),
        "{}",
        String::from_utf8_lossy(&migration.stderr)
    );
    for key in [SIGNING_KEY_FILE, "ca-key.pem", "server-key.pem"] {
        assert!(
            !state.path().join(key).exists(),
            "legacy private key remains: {key}"
        );
    }

    let mut migrated = config;
    migrated.kek = Some(KekConfig::SecretFile {
        path: kek_file.clone(),
    });
    std::fs::write(&kek_file, [8; 32]).expect("wrong fixture KEK");
    assert!(NativeHost::start(migrated.clone(), ctx.clone())
        .await
        .is_err());
    std::fs::write(&kek_file, [7; 32]).expect("restore the fixture KEK");
    let after = NativeHost::start(migrated, ctx.clone())
        .await
        .expect("migrated host starts");
    assert_eq!(after.ca_cert_pem().expect("CA certificate"), ca);
    assert_eq!(server_public_key(state.path()), server_public_key_before);

    let agent_url = format!("https://{}", after.local_addr());
    let client = connect_mtls(&agent_url, &identity).expect("reuse the enrolled client");
    let response = client
        .health(rpc(), Request::new(HealthRequest::default()))
        .await
        .expect("the old client is still trusted");
    assert_eq!(response.msg.status, "serving");
    enroll(
        after.bootstrap_url().expect("enrollment URL"),
        after.tls_fingerprint().expect("server fingerprint"),
        &outstanding.encode(),
        "after-migration",
    )
    .await
    .expect("an unused legacy enrollment token still works");

    drop(client);
    after.graceful_shutdown().expect("stop the migrated host");
}
