//! The emulator layer of the AWS KMS test-resource provider.
//!
//! The test asks the provider to start moto and make the keys, then asks it to
//! remove them again. The test never starts a service itself.
//!
//! The test requires a Docker daemon that can run the Linux emulator image.

use std::net::{SocketAddr, TcpStream};
use std::process::Stdio;
use std::time::Duration;

use foundation_core::valtron::valtron_test;
use foundation_deployment_aws::kms::AwsKmsDeployment;
use foundation_deployment_aws::{test_client, Deployable as _};

/// Whether Docker reports a Linux container engine.
fn linux_docker_available() -> bool {
    std::process::Command::new("docker")
        .args(["info", "--format", "{{.OSType}}"])
        .stderr(Stdio::null())
        .output()
        .is_ok_and(|output| {
            output.status.success() && String::from_utf8_lossy(&output.stdout).trim() == "linux"
        })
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
    if !linux_docker_available() {
        println!("skip: the AWS emulator deployment needs Docker with Linux containers");
        return;
    }
    let dir = tempfile::tempdir().expect("a temporary directory");
    let client = test_client(dir.path());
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
