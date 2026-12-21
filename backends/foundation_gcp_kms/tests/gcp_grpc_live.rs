//! Opt-in native Google Cloud Key Management Service (KMS) proof (issue #2362).
//! The typed deployment creates two keys and schedules destruction of their versions.

#![cfg(unix)]

use std::net::ToSocketAddrs as _;
use std::os::unix::fs::{OpenOptionsExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use foundation_auth::keystore::{EnvelopeSealer, KeySealer, KeyStoreError, SecretRef};
use foundation_compact::crypto::SecureBytes;
use foundation_connectrpc::H2TlsEndpoint;
use foundation_context::Ctx;
use foundation_core::env::Env;
use foundation_core::valtron::valtron_test;
use foundation_deployment_gcp::kms::{GcpKmsDeployment, GcpKmsTestResource};
use foundation_deployment_gcp::{test_client, Deployable as _};
use foundation_gcp_kms::proto::google::cloud::kms::v1::crypto_key_version::CryptoKeyVersionState;
use foundation_gcp_kms::{GcpKmsGrpcBackend, GcpKmsGrpcConfig};

const SELECTOR: &str = "EWE_KMS_RUN_LIVE";
const HOST: &str = "cloudkms.googleapis.com";
const ORIGIN: &str = "https://cloudkms.googleapis.com";
const KEK_ID: &str = "gcp-kms-grpc-live";
const INSTANCE: usize = 0;

struct LiveScope {
    project: String,
    location: String,
    key_ring: String,
    ca_bundle: PathBuf,
}

fn selected_scope(
    read: impl Fn(&str) -> Option<String>,
) -> Result<Option<LiveScope>, &'static str> {
    if read(SELECTOR).as_deref() != Some("gcp-grpc") {
        return Ok(None);
    }
    let require = |name| {
        read(name)
            .filter(|value| !value.trim().is_empty() && value.trim() == value)
            .ok_or(name)
    };
    Ok(Some(LiveScope {
        project: require("GCP_PROJECT")?,
        location: require("GCP_LOCATION")?,
        key_ring: require("GCP_KEY_RING")?,
        ca_bundle: require("GCP_KMS_CA_BUNDLE")?.into(),
    }))
}

fn private_file(path: &Path) -> std::io::Result<std::fs::File> {
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)
}

async fn exercise(
    right: Arc<GcpKmsGrpcBackend>,
    wrong: Arc<GcpKmsGrpcBackend>,
    env: Env,
) -> Result<(), String> {
    let cipher = EnvelopeSealer::new(KEK_ID, right, env.clone());
    let other = EnvelopeSealer::new(KEK_ID, wrong, env);
    let aad = b"record:ca:1";
    let plaintext = b"an example private key";
    let sealed = cipher
        .seal(aad, plaintext)
        .await
        .map_err(|error| error.to_string())?;
    let opened = cipher
        .open(aad, &sealed)
        .await
        .map_err(|error| error.to_string())?;
    if opened.as_slice() != plaintext {
        return Err("The decrypted plaintext differs.".into());
    }

    match other.open(aad, &sealed).await {
        Err(KeyStoreError::Storage(message))
            if message == "Cloud KMS gRPC call failed with code invalid_argument" =>
        {
            Ok(())
        }
        Ok(_) => Err("The wrong Cloud KMS key opened the record.".into()),
        Err(error) => Err(format!("Unexpected wrong-key result: {error}")),
    }
}

fn backend(
    config: &GcpKmsGrpcConfig,
    deployed: &GcpKmsTestResource,
    name: &str,
) -> Result<Arc<GcpKmsGrpcBackend>, KeyStoreError> {
    GcpKmsGrpcBackend::new(
        name.to_string(),
        config
            .clone()
            .with_token(SecretRef::Inline(SecureBytes::new(
                deployed.token().as_bytes().to_vec(),
            ))),
    )
    .map(Arc::new)
}

#[test]
fn live_scope_requires_the_grpc_selector_and_every_scope_field() {
    for selector in [None, Some("gcp"), Some("both"), Some("GCP-GRPC")] {
        let scope = selected_scope(|name| {
            assert_eq!(name, SELECTOR);
            selector.map(str::to_string)
        });
        assert!(matches!(scope, Ok(None)));
    }
    for missing in [
        "GCP_PROJECT",
        "GCP_LOCATION",
        "GCP_KEY_RING",
        "GCP_KMS_CA_BUNDLE",
    ] {
        let scope = selected_scope(|name| match name {
            SELECTOR => Some("gcp-grpc".into()),
            name if name == missing => Some(" ".into()),
            _ => Some("fixture".into()),
        });
        assert!(matches!(scope, Err(name) if name == missing));
    }
    let scope = selected_scope(|name| match name {
        SELECTOR => Some("gcp-grpc".into()),
        "GCP_PROJECT" => Some("fixture-project".into()),
        "GCP_LOCATION" => Some("fixture-location".into()),
        "GCP_KEY_RING" => Some("fixture-ring".into()),
        "GCP_KMS_CA_BUNDLE" => Some("/fixture/ca.pem".into()),
        _ => panic!("unexpected environment variable"),
    })
    .unwrap()
    .unwrap();
    assert_eq!(scope.project, "fixture-project");
    assert_eq!(scope.location, "fixture-location");
    assert_eq!(scope.key_ring, "fixture-ring");
    assert_eq!(scope.ca_bundle, Path::new("/fixture/ca.pem"));
}

#[valtron_test(threads = 2, timeout = 600_000)]
#[ignore = "requires approval for a billed Google Cloud project and a scoped access token"]
async fn gcp_grpc_live_seals_opens_refuses_a_wrong_key_and_cleans_up() {
    let Some(scope) = selected_scope(|name| std::env::var(name).ok())
        .unwrap_or_else(|name| panic!("Set {name} to enable the native gRPC proof."))
    else {
        println!("skip: set EWE_KMS_RUN_LIVE=gcp-grpc to enable this test");
        return;
    };
    let token = std::env::var("GCP_ACCESS_TOKEN")
        .ok()
        .filter(|value| !value.trim().is_empty() && value.trim() == value)
        .expect("Set GCP_ACCESS_TOKEN to a short-lived, scoped access token.");
    let roots = std::fs::read(&scope.ca_bundle).expect("Read the configured CA bundle.");
    let address = (HOST, 443)
        .to_socket_addrs()
        .expect("Resolve the Google Cloud KMS host.")
        .next()
        .expect("The Google Cloud KMS host has an address.");
    let ctx = Ctx::host();
    ctx.store(H2TlsEndpoint::from_ca_pem(ORIGIN, address, &roots).expect("Set up TLS."));
    let config = GcpKmsGrpcConfig::tls(&ctx)
        .expect("Build the native TLS config.")
        .with_project(&scope.project)
        .with_location(&scope.location)
        .with_key_ring(&scope.key_ring);
    let env = foundation_core::env::install(&ctx, foundation_core::env::system)
        .expect("Install the effect sources.");
    let deployment = GcpKmsDeployment::live(scope.project, scope.location)
        .with_key_ring(scope.key_ring)
        .with_access_token(token.into());

    // Keep the private directory if the proof stops before cleanup finishes.
    let state = tempfile::Builder::new()
        .prefix("ewe-live-gcp-kms-grpc-")
        .permissions(std::fs::Permissions::from_mode(0o700))
        .tempdir()
        .expect("Create the private deployment state directory.")
        .keep();
    println!("Private cleanup state: {}", state.display());
    let mut client = test_client(&state);
    Arc::get_mut(&mut client.state_store)
        .expect("The test owns its state store.")
        .set_state_file_creator(private_file);
    client.ctx.store(env.clone());

    // The deployment handles partial creation failures and retains owned state if needed.
    let deployed = deployment
        .deploy(INSTANCE, client.clone())
        .await
        .expect("Deploy two temporary Cloud KMS keys.");
    let proof = async {
        let right =
            backend(&config, &deployed, deployed.key_name()).map_err(|error| error.to_string())?;
        let wrong = backend(&config, &deployed, deployed.wrong_key_name())
            .map_err(|error| error.to_string())?;
        exercise(right, wrong, env).await
    }
    .await;

    deployment
        .destroy(INSTANCE, client)
        .await
        .unwrap_or_else(|error| panic!("Cleanup failed: {error}. Proof result: {proof:?}"));
    std::fs::remove_dir_all(&state).expect("Remove the completed deployment state.");
    proof.expect("Native Cloud KMS encryption and decryption checks pass.");

    let reader =
        backend(&config, &deployed, deployed.key_name()).expect("Build the version reader.");
    for key in [deployed.key_name(), deployed.wrong_key_name()] {
        let name = format!("{key}/cryptoKeyVersions/1");
        let version = reader
            .describe_key_version(&name)
            .await
            .expect("Read the owned key version.");
        assert_eq!(version.name, name);
        assert!(matches!(
            version.state,
            buffa::EnumValue::Known(
                CryptoKeyVersionState::DESTROY_SCHEDULED | CryptoKeyVersionState::DESTROYED
            )
        ));
    }
}
