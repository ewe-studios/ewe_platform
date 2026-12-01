//! The AWS KMS backend against the real service (spec 92 feature 13).
//!
//! The `foundation_deployment` provider uses the credentials of the
//! environment (or the AWS command-line interface) to make two keys in the real
//! account. The test consumes that typed deployment and destroys it again.
//!
//! The live layer is behind the `kms-aws` feature. Without it each test prints
//! the reason and returns: a skip is not a pass. The workflow that sets the
//! feature installs the AWS command-line interface and injects the credentials.

use std::sync::Arc;

use foundation_auth::keystore::kms::AwsKmsBackend;
use foundation_auth::keystore::{EnvelopeSealer, KeySealer, KeyStoreError};
use foundation_core::valtron::valtron_test;
use foundation_deployment::providers::kms::AwsKmsDeployment;
use foundation_deployment::Deployable as _;
use foundation_netio::HttpClientBuilder;
use futures_util::FutureExt as _;

use crate::common::{deployment_client, test_ctx};

/// The key encryption key (KEK) ID of both sealers. It is the same on purpose:
/// the wrong-key case must reach the KMS, not stop at the sealer's own check.
const KEK_ID: &str = "aws-kms-live";

/// Whether the live layer is enabled at compile time.
#[cfg(feature = "kms-aws")]
const LIVE_ENABLED: bool = true;
/// Whether the live layer is enabled at compile time.
#[cfg(not(feature = "kms-aws"))]
const LIVE_ENABLED: bool = false;

/// The region of the real account.
fn region() -> String {
    std::env::var("AWS_REGION")
        .or_else(|_| std::env::var("AWS_DEFAULT_REGION"))
        .unwrap_or_else(|_| "us-east-1".to_string())
}

/// A sealer over the real AWS KMS for `key_id`.
fn sealer(
    region: &str,
    key_id: &str,
    deployed: &foundation_deployment::providers::kms::AwsKmsTestResource,
    env: &foundation_core::env::Env,
    ctx: &foundation_context::Ctx,
) -> EnvelopeSealer {
    let backend = AwsKmsBackend::new(
        region.to_string(),
        key_id.to_string(),
        HttpClientBuilder::new().build(),
        ctx.clock(),
    )
    .with_credentials(
        deployed.access_key().to_string(),
        deployed.secret_key().to_string(),
        deployed.session_token().map(str::to_string),
    );
    EnvelopeSealer::new(KEK_ID, Arc::new(backend), env.clone())
}

#[valtron_test(threads = 2, timeout = 600_000)]
async fn aws_live_seals_opens_refuses_a_wrong_key_and_cleans_up() {
    if !LIVE_ENABLED {
        println!("skip: the AWS live KMS test is off; build with --features kms-aws");
        return;
    }
    let region = region();
    let dir = tempfile::tempdir().expect("a temporary directory");
    let client = deployment_client(&dir);
    let deployment = AwsKmsDeployment::live(region.clone());
    let deployed = deployment
        .deploy(0, client.clone())
        .await
        .expect("deploy the real AWS KMS keys");

    let (ctx, env) = test_ctx();
    let cipher = sealer(&region, deployed.key_id(), &deployed, &env, &ctx);
    let wrong = sealer(&region, deployed.wrong_key_id(), &deployed, &env, &ctx);

    // Catch a failed assertion so the deployment still removes both keys.
    let outcome = std::panic::AssertUnwindSafe(async {
        let aad = b"record:ca:1";
        let secret = b"a private key in PKCS#8 DER";
        let sealed = cipher.seal(aad, secret).await.expect("seal");
        assert_eq!(sealed.alg, "kms-envelope+chacha20poly1305");
        let opened = cipher.open(aad, &sealed).await.expect("open");
        assert_eq!(opened.as_slice(), secret);

        match wrong.open(aad, &sealed).await {
            Ok(_) => panic!("the wrong AWS KMS key opened the blob"),
            // A storage error is the KMS refusal. Any other error would mean
            // the sealer refused the blob before the KMS call, which proves
            // nothing.
            Err(KeyStoreError::Storage(message)) => {
                eprintln!("the wrong AWS KMS key was refused: {message}");
            }
            Err(other) => panic!("the wrong key was refused before the KMS call: {other}"),
        }
    })
    .catch_unwind()
    .await;

    // The deployment removes both keys.
    let destroyed = deployment.destroy(0, client).await;
    if let Err(payload) = outcome {
        std::panic::resume_unwind(payload);
    }
    destroyed.expect("destroy the AWS KMS keys");

    let aad = b"record:ca:1";

    // A key that is scheduled for deletion no longer encrypts.
    let after = sealer(&region, deployed.key_id(), &deployed, &env, &ctx);
    let refused = after
        .seal(aad, b"a private key in PKCS#8 DER")
        .await
        .is_err();
    assert!(refused, "the deleted AWS KMS key still encrypts");
}
