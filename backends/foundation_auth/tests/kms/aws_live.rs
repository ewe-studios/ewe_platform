//! The AWS KMS backend against the real service (spec 92 feature 13).
//!
//! The `foundation_deployment` provider uses the credentials of the
//! environment (or the AWS command-line interface) to make two keys in the real
//! account. The test consumes that typed deployment and destroys it again.
//!
//! The test exists only with the `kms-aws` feature. The workflow supplies the
//! test credentials.

use std::sync::Arc;

use foundation_auth::keystore::kms::AwsKmsBackend;
use foundation_auth::keystore::{EnvelopeSealer, KeySealer, KeyStoreError};
use foundation_core::valtron::valtron_test;
use foundation_deployment_aws::kms::AwsKmsDeployment;
use foundation_deployment_aws::Deployable as _;
use foundation_netio::HttpClientBuilder;

use crate::common::{
    has_live_value, live_state_directory, test_ctx, with_live_test_state, with_test_resource,
};

/// The key encryption key (KEK) ID of both sealers. It is the same on purpose:
/// the wrong-key case must reach the KMS, not stop at the sealer's own check.
const KEK_ID: &str = "aws-kms-live";

/// The region of the real account.
fn region() -> String {
    std::env::var("AWS_REGION")
        .or_else(|_| std::env::var("AWS_DEFAULT_REGION"))
        .expect("the AWS live KMS test needs AWS_REGION or AWS_DEFAULT_REGION")
}

/// A sealer over the real AWS KMS for `key_id`.
fn sealer(
    region: &str,
    key_id: &str,
    deployed: &foundation_deployment_aws::kms::AwsKmsTestResource,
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
    if std::env::var("EWE_KMS_RUN_LIVE").as_deref() != Ok("aws") {
        println!("skip: use the live-kms selector to enable this test");
        return;
    }
    let supplied = has_live_value("AWS_ACCESS_KEY_ID");
    let secret = has_live_value("AWS_SECRET_ACCESS_KEY");
    assert_eq!(
        supplied, secret,
        "both AWS credential variables are required"
    );
    assert!(
        supplied || std::env::var("EWE_KMS_USE_CLI_CREDENTIALS").as_deref() == Ok("1"),
        "the AWS live test needs environment credentials or explicit CLI credentials"
    );

    let region = region();
    let dir = live_state_directory("ewe-live-aws-kms-", &std::env::temp_dir())
        .expect("a live state directory");
    let mut client = foundation_deployment_aws::test_client(dir.path());
    Arc::get_mut(&mut client.state_store)
        .expect("the live test owns the new state store")
        .set_state_file_creator(foundation_nativeapis::native::vfs::create_new_owned_file);
    let deployment = AwsKmsDeployment::live(region.clone());
    let (ctx, env) = test_ctx();
    let store = deployment.store(&client);
    let state_exists = async {
        store
            .get_typed::<serde_json::Value>("0")
            .await
            .map(|state| state.is_some())
    };
    let proof = with_test_resource(
        "the AWS KMS keys",
        deployment.deploy(0, client.clone()),
        |deployed| {
            let cipher = sealer(&region, deployed.key_id(), &deployed, &env, &ctx);
            let wrong = sealer(&region, deployed.wrong_key_id(), &deployed, &env, &ctx);
            async move {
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
                    Err(other) => {
                        panic!("the wrong key was refused before the KMS call: {other}")
                    }
                }
                deployed
            }
        },
        || deployment.destroy(0, client),
    );
    let deployed = with_live_test_state(dir, state_exists, proof).await;

    let aad = b"record:ca:1";

    // A key that is scheduled for deletion no longer encrypts.
    let after = sealer(&region, deployed.key_id(), &deployed, &env, &ctx);
    let refused = after
        .seal(aad, b"a private key in PKCS#8 DER")
        .await
        .is_err();
    assert!(refused, "the deleted AWS KMS key still encrypts");
    println!("\nAWS live key service verification passed.");
}

/// Retry cleanup of the explicitly selected original provider state.
#[cfg(unix)]
#[valtron_test(threads = 2, timeout = 600_000)]
#[ignore = "explicit recovery of live resources from original private state"]
async fn retry_aws_live_cleanup() {
    use foundation_db::state::StateStore as _;

    let access_key = has_live_value("AWS_ACCESS_KEY_ID");
    let secret_key = has_live_value("AWS_SECRET_ACCESS_KEY");
    assert!(
        access_key == secret_key
            && (access_key || std::env::var("EWE_KMS_USE_CLI_CREDENTIALS").as_deref() == Ok("1")),
        "the selected recovery requires authorized AWS credentials"
    );
    let path = std::env::var_os("EWE_KMS_RECOVERY_DIR").expect("select EWE_KMS_RECOVERY_DIR");
    crate::common::retry_live_cleanup(path.into(), &["ewe-live-aws-kms-"], async |path| {
        let mut client = foundation_deployment_aws::test_client(&path);
        Arc::get_mut(&mut client.state_store)
            .expect("the recovery test owns the state store")
            .set_state_file_creator(foundation_nativeapis::native::vfs::create_new_owned_file);
        let (_, env) = test_ctx();
        client.ctx.store(env);
        let deployment = AwsKmsDeployment::live(region());
        let store = deployment.store(&client);
        if store.get("0").await.map_err(|e| e.to_string())?.is_none() {
            return Err("the selected provider recovery record is absent".into());
        }
        deployment
            .destroy(0, client)
            .await
            .map_err(|e| e.to_string())?;
        if store.get("0").await.map_err(|e| e.to_string())?.is_some() {
            return Err("the provider retained owned resources".into());
        }
        Ok(())
    })
    .await
    .expect("retry cleanup of the original owned resources");
    println!("AWS live key service cleanup passed.");
}
