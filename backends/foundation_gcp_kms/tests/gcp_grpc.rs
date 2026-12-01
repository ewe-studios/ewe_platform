//! The Google Cloud KMS gRPC backend against localgcp (spec 92 feature 13).
//!
//! The `foundation_deployment` provider starts localgcp, makes the key ring and
//! both keys, and returns them in a typed deployment. The test consumes that
//! deployment: it never starts a service and never makes a key itself. The
//! deployment stops the service and removes its in-memory data again.
//!
//! The test skips with a printed reason on Windows, where the localgcp release
//! is a zip that the provider does not unpack.

use std::net::{SocketAddr, TcpStream};
use std::sync::Arc;
use std::time::Duration;

use foundation_auth::keystore::{
    EnvelopeSealer, KeySealer, KeyStoreError, KmsBackend as _, SecretRef,
};
use foundation_compact::crypto::SecureBytes;
use foundation_context::Ctx;
use foundation_core::env::Env;
use foundation_core::valtron::valtron_test;
use foundation_deployment::providers::kms::{test_client, GcpKmsDeployment};
use foundation_deployment::Deployable as _;
use foundation_gcp_kms::proto::google::cloud::kms::v1::{
    CryptoKey, GetCryptoKeyRequest,
};
use foundation_gcp_kms::{GcpKmsGrpcBackend, GcpKmsGrpcConfig};

/// The key encryption key (KEK) ID of both sealers. It is the same on purpose:
/// the wrong-key case must reach the KMS, not stop at the sealer's own check.
const KEK_ID: &str = "gcp-kms-grpc";

/// A host context.
fn test_ctx() -> Ctx {
    Ctx::host()
}

/// A host environment for the envelope sealer.
fn test_env(ctx: &Ctx) -> Env {
    foundation_core::env::install(ctx, foundation_core::env::system)
        .expect("install the effect sources")
}

/// A backend for the key `key_name` on the deployed emulator.
fn backend_for(
    deployed: &foundation_deployment::providers::kms::GcpKmsTestResource,
    key_name: &str,
) -> GcpKmsGrpcBackend {
    let config = GcpKmsGrpcConfig::new(deployed.endpoint())
        .with_project(deployed.project())
        .with_location(deployed.location())
        .with_key_ring(deployed.key_ring())
        .with_token(SecretRef::Inline(SecureBytes::new(
            deployed.token().as_bytes().to_vec(),
        )));
    GcpKmsGrpcBackend::new(key_name.to_string(), config).expect("the gRPC backend")
}

/// Whether a TCP connection to an origin such as `http://127.0.0.1:8091`
/// succeeds.
fn answers(endpoint: &str) -> bool {
    let authority = endpoint.strip_prefix("http://").unwrap_or(endpoint);
    let address: SocketAddr = authority.parse().expect("the endpoint is IP and port");
    TcpStream::connect_timeout(&address, Duration::from_millis(500)).is_ok()
}

#[valtron_test(threads = 2, timeout = 900_000)]
async fn gcp_grpc_seals_opens_refuses_a_wrong_key_and_stops_the_service() {
    if cfg!(windows) {
        println!("skip: the localgcp Windows release is a zip; set a localgcp binary");
        return;
    }
    let dir = tempfile::tempdir().expect("a temporary directory");
    let client = test_client(dir.path());
    let deployment = GcpKmsDeployment::emulator("localgcp-project", "us-central1");
    let deployed = deployment
        .deploy(0, client.clone())
        .await
        .expect("deploy the GCP Cloud KMS emulator");

    let ctx = test_ctx();
    let env = test_env(&ctx);
    let right = Arc::new(backend_for(&deployed, deployed.key_name()));
    let wrong = backend_for(&deployed, deployed.wrong_key_name());
    let cipher = EnvelopeSealer::new(KEK_ID, right.clone(), env.clone());
    let other = EnvelopeSealer::new(KEK_ID, Arc::new(wrong), env);

    let aad = b"record:ca:1";
    let secret = b"a private key in PKCS#8 DER";
    let sealed = cipher.seal(aad, secret).await.expect("seal");
    assert_eq!(sealed.alg, "kms-envelope+chacha20poly1305");
    let opened = cipher.open(aad, &sealed).await.expect("open");
    assert_eq!(opened.as_slice(), secret);

    match other.open(aad, &sealed).await {
        Ok(_) => panic!("the wrong Cloud KMS key opened the blob"),
        // localgcp does not authenticate Decrypt: the sealer's own
        // ChaCha20-Poly1305 tag refuses the plaintext, which still proves that
        // the wrong key cannot open the record.
        Err(error) => eprintln!("the wrong Cloud KMS key was refused: {error}"),
    }

    // `GenerateDataKey` belongs to the Amazon Web Services (AWS) KMS API.
    // `google.cloud.kms.v1.KeyManagementService` has no such method, so the
    // emulator answers `unimplemented`. The line below records the answer.
    let request = GetCryptoKeyRequest {
        name: deployed.key_name().to_string(),
        ..Default::default()
    };
    match right
        .invoke::<_, CryptoKey>("GenerateDataKey", request)
        .await
    {
        Ok(_) => panic!("localgcp served GenerateDataKey, which Cloud KMS v1 does not define"),
        Err(KeyStoreError::Storage(message)) => {
            assert!(
                message.contains("unimplemented"),
                "unexpected GenerateDataKey answer: {message}"
            );
            eprintln!("localgcp GenerateDataKey: {message}");
        }
        Err(other) => panic!("GenerateDataKey failed before the service: {other}"),
    }

    deployment
        .destroy(0, client)
        .await
        .expect("destroy the GCP Cloud KMS emulator");
    assert!(
        !answers(deployed.endpoint()),
        "the localgcp service is gone"
    );
}
