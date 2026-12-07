//! The GCP Cloud KMS backend against the real service (spec 92 feature 13).
//!
//! The `foundation_deployment` provider uses the access token of the
//! environment (or the Google Cloud command-line interface) to make a key ring
//! and two keys in the real project. The test consumes that typed deployment
//! and schedules destruction of the versions it creates.
//!
//! The live layer is behind the `kms-gcp` feature. Without it each test prints
//! the reason and returns: a skip is not a pass. The workflow that sets the
//! feature installs the Google Cloud command-line interface and injects the
//! credentials.

use std::sync::Arc;

use foundation_auth::keystore::kms::GcpKmsBackend;
use foundation_auth::keystore::{EnvelopeSealer, KeySealer, KeyStoreError, SecretRef};
use foundation_compact::crypto::SecureBytes;
use foundation_core::valtron::valtron_test;
use foundation_deployment_gcp::kms::GcpKmsDeployment;
use foundation_deployment_gcp::Deployable as _;
use foundation_netio::HttpClientBuilder;
use futures_util::FutureExt as _;

use crate::common::test_ctx;

/// The key encryption key (KEK) ID of both sealers. It is the same on purpose:
/// the wrong-key case must reach the KMS, not stop at the sealer's own check.
const KEK_ID: &str = "gcp-kms-live";

/// Whether the live layer is enabled at compile time.
#[cfg(feature = "kms-gcp")]
const LIVE_ENABLED: bool = true;
/// Whether the live layer is enabled at compile time.
#[cfg(not(feature = "kms-gcp"))]
const LIVE_ENABLED: bool = false;

/// A sealer over the real Cloud KMS for `key_name`.
fn sealer(key_name: &str, token: &str, env: &foundation_core::env::Env) -> EnvelopeSealer {
    let backend = GcpKmsBackend::new(key_name.to_string(), HttpClientBuilder::new().build())
        .with_token(SecretRef::Inline(SecureBytes::new(
            token.as_bytes().to_vec(),
        )));
    EnvelopeSealer::new(KEK_ID, Arc::new(backend), env.clone())
}

#[valtron_test(threads = 2, timeout = 600_000)]
async fn gcp_live_seals_opens_refuses_a_wrong_key_and_cleans_up() {
    if !LIVE_ENABLED {
        println!("skip: the GCP live KMS test is off; build with --features kms-gcp");
        return;
    }
    let project = std::env::var("GCP_PROJECT").expect("the GCP live KMS test needs GCP_PROJECT");
    let location = std::env::var("GCP_LOCATION").unwrap_or_else(|_| "global".to_string());
    let dir = tempfile::tempdir().expect("a temporary directory");
    let client = foundation_deployment_gcp::test_client(dir.path());
    let (_, env) = test_ctx();
    client.ctx.store(env.clone());
    let deployment = GcpKmsDeployment::live(project, location);
    let deployed = deployment
        .deploy(0, client.clone())
        .await
        .expect("deploy the real Cloud KMS keys");

    let cipher = sealer(deployed.key_name(), deployed.token(), &env);
    let wrong = sealer(deployed.wrong_key_name(), deployed.token(), &env);

    // Catch a failed assertion so cleanup still attempts both versions.
    let outcome = std::panic::AssertUnwindSafe(async {
        let aad = b"record:ca:1";
        let secret = b"a private key in PKCS#8 DER";
        let sealed = cipher.seal(aad, secret).await.expect("seal");
        assert_eq!(sealed.alg, "kms-envelope+chacha20poly1305");
        let opened = cipher.open(aad, &sealed).await.expect("open");
        assert_eq!(opened.as_slice(), secret);

        match wrong.open(aad, &sealed).await {
            Ok(_) => panic!("the wrong Cloud KMS key opened the blob"),
            Err(KeyStoreError::Storage(_)) => {
                println!("Cloud KMS refused the wrong test key.");
            }
            Err(other) => panic!("the wrong key was refused before the KMS call: {other}"),
        }
    })
    .catch_unwind()
    .await;

    // The deployment checks that the service schedules both versions for destruction.
    let destroyed = deployment.destroy(0, client).await;
    if let Err(payload) = outcome {
        if let Err(error) = destroyed {
            eprintln!("Cloud KMS cleanup also failed: {error}");
        }
        std::panic::resume_unwind(payload);
    }
    destroyed.expect("schedule both Cloud KMS key versions for destruction");
    println!(
        "Cloud KMS scheduled destruction of version 1 for {} and {}.",
        deployed.key_name(),
        deployed.wrong_key_name(),
    );

    for cipher in [cipher, wrong] {
        let after = cipher
            .seal(b"record:ca:1", b"a private key in PKCS#8 DER")
            .await;
        assert!(
            matches!(after, Err(KeyStoreError::Storage(_))),
            "Cloud KMS must reject encryption after scheduling destruction"
        );
    }
    println!("Cloud KMS confirmed destruction scheduling and refused use of both versions.");
}
