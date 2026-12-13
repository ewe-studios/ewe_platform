//! The emulator layer of the GCP Cloud KMS test-resource provider.
//!
//! The test asks the provider to start localgcp and make the keys, then asks it
//! to remove them again. The test never starts a service itself.
//!
//! The test skips with a printed reason on Windows, where the localgcp release
//! is a zip that the provider does not unpack.

use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

use foundation_core::valtron::valtron_test;
use foundation_deployment_gcp::kms::GcpKmsDeployment;
use foundation_deployment_gcp::{test_client, Deployable as _};

/// The `host:port` of an origin such as `http://127.0.0.1:8091`.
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

#[valtron_test(threads = 2, timeout = 900_000)]
async fn gcp_emulator_deployment_makes_and_removes_the_keys() {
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
    assert!(
        deployed.key_name().ends_with("/cryptoKeys/ewe-live-test"),
        "the key name names the resource: {}",
        deployed.key_name()
    );
    assert_ne!(deployed.key_name(), deployed.wrong_key_name());
    let endpoint = deployed.endpoint().to_string();
    assert!(answers(&endpoint), "the localgcp service answers");

    let second = deployment.deploy(1, client.clone()).await;
    deployment
        .destroy(0, client.clone())
        .await
        .expect("destroy the first GCP Cloud KMS emulator");
    let second = second.expect("deploy the second GCP Cloud KMS emulator");
    let second_endpoint = second.endpoint();
    let first_stopped = !answers(&endpoint);
    let second_still_running = answers(second_endpoint);

    deployment
        .destroy(1, client)
        .await
        .expect("destroy the second GCP Cloud KMS emulator");
    assert_ne!(endpoint, second_endpoint);
    assert!(first_stopped, "the first localgcp service is gone");
    assert!(
        second_still_running,
        "the second localgcp service still answers"
    );
    assert!(
        !answers(second_endpoint),
        "the second localgcp service is gone"
    );
}
