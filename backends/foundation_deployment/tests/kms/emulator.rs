//! The emulator layer of the KMS test-resource providers.
//!
//! Each test asks the provider to start the emulator and make the keys, then
//! asks it to remove them again. A test never starts a service itself.
//!
//! The Amazon Web Services (AWS) test skips with a printed reason when Docker
//! is absent. The Google Cloud Platform (GCP) test skips on Windows, where the
//! localgcp release is a zip that the provider does not unpack.

use std::net::{SocketAddr, TcpStream};
use std::process::Stdio;
use std::time::Duration;

use foundation_context::Ctx;
use foundation_core::valtron::valtron_test;
use foundation_db::core::state::FileStateStore;
use foundation_deployment::provider_client::ProviderClient;
use foundation_deployment::providers::kms::{AwsKmsDeployment, GcpKmsDeployment};
use foundation_deployment::Deployable as _;
use foundation_netio::HttpClientBuilder;

/// A provider client over a state store in `dir`.
fn client(dir: &tempfile::TempDir) -> ProviderClient<FileStateStore> {
    let store = FileStateStore::with_root(dir.path().join("state"));
    ProviderClient::with_client(
        HttpClientBuilder::new().build(),
        "kms-tests",
        "test",
        store,
        Ctx::host(),
    )
}

/// Whether the Docker command-line interface (CLI) answers.
fn docker_available() -> bool {
    std::process::Command::new("docker")
        .arg("info")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

/// The `host:port` of an origin such as `http://127.0.0.1:5055`.
fn authority(endpoint: &str) -> SocketAddr {
    endpoint
        .strip_prefix("http://")
        .unwrap_or(endpoint)
        .parse()
        .expect("the deployment endpoint is an IP address and a port")
}

/// Whether a TCP connection to `endpoint` succeeds.
fn answers(endpoint: &str) -> bool {
    TcpStream::connect_timeout(&authority(endpoint), Duration::from_millis(500)).is_ok()
}

#[valtron_test(threads = 2, timeout = 600_000)]
async fn aws_emulator_deployment_makes_and_removes_the_keys() {
    if !docker_available() {
        println!("skip: the AWS emulator deployment needs Docker");
        return;
    }
    let dir = tempfile::tempdir().expect("a temporary directory");
    let client = client(&dir);
    let deployment = AwsKmsDeployment::emulator("us-east-1");

    let deployed = deployment
        .deploy(0, client.clone())
        .await
        .expect("deploy the AWS KMS emulator");
    assert!(
        deployed.key_id().starts_with("arn:aws:kms:"),
        "the key identifier is an ARN: {}",
        deployed.key_id()
    );
    assert_ne!(deployed.key_id(), deployed.wrong_key_id());
    assert_eq!(deployed.region(), "us-east-1");
    let endpoint = deployed.endpoint().to_string();
    assert!(answers(&endpoint), "the moto service answers");

    deployment
        .destroy(0, client)
        .await
        .expect("destroy the AWS KMS emulator");
    assert!(!answers(&endpoint), "the moto service is gone");
}

#[valtron_test(threads = 2, timeout = 900_000)]
async fn gcp_emulator_deployment_makes_and_removes_the_keys() {
    if cfg!(windows) {
        println!("skip: the localgcp Windows release is a zip; set a localgcp binary");
        return;
    }
    let dir = tempfile::tempdir().expect("a temporary directory");
    let client = client(&dir);
    let deployment = GcpKmsDeployment::emulator("localgcp-project", "us-central1");

    let deployed = deployment
        .deploy(0, client.clone())
        .await
        .expect("deploy the GCP Cloud KMS emulator");
    assert!(
        deployed.key_name().ends_with("/cryptoKeys/ewe-live-test"),
        "the key name names the resource: {}",
        deployed.key_name()
    );
    assert_ne!(deployed.key_name(), deployed.wrong_key_name());
    let endpoint = deployed.endpoint().to_string();
    assert!(answers(&endpoint), "the localgcp service answers");

    deployment
        .destroy(0, client)
        .await
        .expect("destroy the GCP Cloud KMS emulator");
    assert!(!answers(&endpoint), "the localgcp service is gone");
}
