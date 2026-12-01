//! The AWS KMS backend against moto, a local AWS emulator (spec 92 feature 13).
//!
//! The `foundation_deployment` provider starts moto, makes the two keys and
//! returns them in a typed deployment. The test consumes that deployment: it
//! never starts a service and never makes a key itself. The deployment destroys
//! the keys and the service again.
//!
//! The test skips with a printed reason when Docker is absent.

use std::net::{SocketAddr, TcpStream};
use std::sync::Arc;
use std::time::Duration;

use foundation_auth::keystore::kms::AwsKmsBackend;
use foundation_auth::keystore::{EnvelopeSealer, KeySealer};
use foundation_core::valtron::valtron_test;
use foundation_deployment_aws::kms::AwsKmsDeployment;
use foundation_deployment_aws::Deployable as _;
use foundation_netio::HttpClientBuilder;
use futures_util::FutureExt as _;

use crate::common::{docker_available, test_ctx};

/// The region of the emulator. moto uses the credential scope of the request.
const REGION: &str = "us-east-1";

/// The key encryption key (KEK) ID of both sealers. It is the same on purpose:
/// the wrong-key case must reach the KMS, not stop at the sealer's own check.
const KEK_ID: &str = "aws-kms-local";

/// Whether a TCP connection to an origin such as `http://127.0.0.1:5055`
/// succeeds.
fn answers(endpoint: &str) -> bool {
    let authority = endpoint.strip_prefix("http://").unwrap_or(endpoint);
    let address: SocketAddr = authority.parse().expect("the endpoint is IP and port");
    TcpStream::connect_timeout(&address, Duration::from_millis(500)).is_ok()
}

#[valtron_test(threads = 2, timeout = 600_000)]
async fn aws_kms_local_seals_opens_and_refuses_a_wrong_key() {
    if !docker_available() {
        println!("skip: the AWS KMS emulator test needs Docker");
        return;
    }
    let dir = tempfile::tempdir().expect("a temporary directory");
    let client = foundation_deployment_aws::test_client(dir.path());
    let deployment = AwsKmsDeployment::emulator(REGION);
    let deployed = deployment
        .deploy(0, client.clone())
        .await
        .expect("deploy the AWS KMS emulator");

    let (ctx, env) = test_ctx();
    let http = HttpClientBuilder::new().build();
    let endpoint = deployed.endpoint().to_string();
    let backend = AwsKmsBackend::new(
        REGION.to_string(),
        deployed.key_id().to_string(),
        http.clone(),
        ctx.clock(),
    )
    .with_endpoint(endpoint.clone())
    .with_credentials(
        deployed.access_key().to_string(),
        deployed.secret_key().to_string(),
        deployed.session_token().map(str::to_string),
    );
    let sealer = EnvelopeSealer::new(KEK_ID, Arc::new(backend), env.clone());

    let other = AwsKmsBackend::new(
        REGION.to_string(),
        deployed.wrong_key_id().to_string(),
        http,
        ctx.clock(),
    )
    .with_endpoint(endpoint.clone())
    .with_credentials(
        deployed.access_key().to_string(),
        deployed.secret_key().to_string(),
        deployed.session_token().map(str::to_string),
    );
    let other = EnvelopeSealer::new(KEK_ID, Arc::new(other), env);

    // Catch a failed assertion so the deployment still removes the service.
    let outcome = std::panic::AssertUnwindSafe(async {
        let aad = b"record:local-kms:1";
        let secret = b"a private key in PKCS#8 DER";
        let sealed = sealer.seal(aad, secret).await.expect("seal");
        assert_eq!(sealed.alg, "kms-envelope+chacha20poly1305");
        let opened = sealer.open(aad, &sealed).await.expect("open");
        assert_eq!(opened.as_slice(), secret);

        assert!(
            other.open(aad, &sealed).await.is_err(),
            "a backend for another key must not open the blob"
        );
    })
    .catch_unwind()
    .await;

    let destroyed = deployment.destroy(0, client).await;
    if let Err(payload) = outcome {
        std::panic::resume_unwind(payload);
    }
    destroyed.expect("destroy the AWS KMS emulator");
    assert!(!answers(&endpoint), "the moto service is gone");
}
