//! The GCP Cloud KMS backend against the real service (spec 92 feature 13).
//!
//! The `foundation_deployment` provider uses the access token of the
//! environment (or the Google Cloud command-line interface) to make a key ring
//! and two keys in the real project. The test consumes that typed deployment
//! and schedules destruction of the versions it creates.
//!
//! The test exists only with the `kms-gcp` feature. The workflow supplies the
//! test credentials.

use std::sync::Arc;

use foundation_auth::keystore::kms::GcpKmsBackend;
use foundation_auth::keystore::{EnvelopeSealer, KeySealer, KeyStoreError, SecretRef};
use foundation_compact::crypto::SecureBytes;
use foundation_core::valtron::valtron_test;
use foundation_deployment_gcp::kms::GcpKmsDeployment;
use foundation_deployment_gcp::Deployable as _;
use foundation_netio::HttpClientBuilder;

use crate::common::{
    has_live_value, live_state_directory, test_ctx, with_live_test_state, with_test_resource,
};

/// The key encryption key (KEK) ID of both sealers. It is the same on purpose:
/// the wrong-key case must reach the KMS, not stop at the sealer's own check.
const KEK_ID: &str = "gcp-kms-live";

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
    if std::env::var("EWE_KMS_RUN_LIVE").as_deref() != Ok("gcp") {
        println!("skip: use the live-kms selector to enable this test");
        return;
    }
    assert!(
        has_live_value("GCP_ACCESS_TOKEN")
            || std::env::var("EWE_KMS_USE_CLI_CREDENTIALS").as_deref() == Ok("1"),
        "the Google Cloud live test needs an access token or explicit CLI credentials"
    );

    let project = std::env::var("GCP_PROJECT").expect("the GCP live KMS test needs GCP_PROJECT");
    let location = std::env::var("GCP_LOCATION").unwrap_or_else(|_| "global".to_string());
    let dir = live_state_directory("ewe-live-gcp-kms-", &std::env::temp_dir())
        .expect("a live state directory");
    let mut client = foundation_deployment_gcp::test_client(dir.path());
    Arc::get_mut(&mut client.state_store)
        .expect("the live test owns the new state store")
        .set_state_file_creator(foundation_nativeapis::native::vfs::create_new_owned_file);
    let (_, env) = test_ctx();
    client.ctx.store(env.clone());
    let deployment = GcpKmsDeployment::live(project, location);
    let store = deployment.store(&client);
    let state_exists = async {
        store
            .get_typed::<serde_json::Value>("0")
            .await
            .map(|state| state.is_some())
    };
    let proof = with_test_resource(
        "the Cloud KMS key versions",
        deployment.deploy(0, client.clone()),
        |deployed| {
            let cipher = sealer(deployed.key_name(), deployed.token(), &env);
            let wrong = sealer(deployed.wrong_key_name(), deployed.token(), &env);
            async move {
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
                    Err(other) => {
                        panic!("the wrong key was refused before the KMS call: {other}")
                    }
                }
                (deployed, cipher, wrong)
            }
        },
        || deployment.destroy(0, client),
    );
    let (deployed, cipher, wrong) = with_live_test_state(dir, state_exists, proof).await;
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
    println!("\nGoogle Cloud live key service verification passed.");
}

/// Retry cleanup of the explicitly selected original provider state.
#[cfg(unix)]
#[valtron_test(threads = 2, timeout = 600_000)]
#[ignore = "explicit recovery of live resources from original private state"]
async fn retry_gcp_live_cleanup() {
    use foundation_db::state::StateStore as _;

    let path = std::env::var_os("EWE_KMS_RECOVERY_DIR").expect("select EWE_KMS_RECOVERY_DIR");
    crate::common::retry_live_cleanup(
        path.into(),
        &["ewe-live-gcp-kms-", "ewe-live-gcp-kms-grpc-"],
        async |path| {
            let mut client = foundation_deployment_gcp::test_client(&path);
            Arc::get_mut(&mut client.state_store)
                .expect("the recovery test owns the state store")
                .set_state_file_creator(foundation_nativeapis::native::vfs::create_new_owned_file);
            let (_, env) = test_ctx();
            client.ctx.store(env);
            let grpc = path
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("ewe-live-gcp-kms-grpc-"));
            let token = has_live_value("GCP_ACCESS_TOKEN");
            if !token
                && (grpc || std::env::var("EWE_KMS_USE_CLI_CREDENTIALS").as_deref() != Ok("1"))
            {
                return Err(
                    "the selected recovery requires authorized Google Cloud credentials".into(),
                );
            }
            let project = std::env::var("GCP_PROJECT").map_err(|e| e.to_string())?;
            let location = std::env::var("GCP_LOCATION")
                .or_else(|error| {
                    if grpc {
                        Err(error)
                    } else {
                        Ok("global".into())
                    }
                })
                .map_err(|e| e.to_string())?;
            let mut deployment = GcpKmsDeployment::live(project, location);
            if grpc {
                deployment = deployment
                    .with_key_ring(std::env::var("GCP_KEY_RING").map_err(|e| e.to_string())?);
            }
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
        },
    )
    .await
    .expect("retry cleanup of the original owned resources");
    println!("GCP live key service cleanup passed.");
}
