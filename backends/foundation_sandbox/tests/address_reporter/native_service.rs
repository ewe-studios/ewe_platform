use std::process::Command;
use std::sync::Arc;

use foundation_auth::Secret;
use foundation_netio::shared::client::PreparedRequest;
use foundation_netio::shared::http::{
    SendSafeBody, SimpleHeader, SimpleHeaders, SimpleMethod, SimpleResponse, Status,
};
use foundation_sandbox::address_reporter::service::HttpsAddressDestination;
use foundation_sandbox::address_reporter::{
    AddressFamily, Credentials, Destination, EffectError, Publication, ReportingDestination,
};
use futures::executor::block_on;

use super::http_fixture::FixtureHttpClient;

const ENDPOINT: &str = "https://registry.example.net/hosts/tower/address";
const TOKEN: &str = "test-registry-token";

fn configured_destination() -> Destination {
    Destination::Https {
        url: ENDPOINT.to_owned(),
        token_env: "REGISTRY_TOKEN".to_owned(),
    }
}

fn credentials() -> Credentials {
    Credentials::Https {
        token: Secret::new(TOKEN),
    }
}

#[test]
fn reads_and_reports_addresses_with_the_selected_bearer_token() {
    let mut calls = 0;
    let client = FixtureHttpClient::new(move |request: PreparedRequest| {
        assert_eq!(request.url.to_string(), ENDPOINT);
        assert_eq!(
            request.headers.get(&SimpleHeader::AUTHORIZATION).unwrap(),
            &[format!("Bearer {TOKEN}")]
        );
        assert_eq!(
            request.headers.get(&SimpleHeader::ACCEPT).unwrap(),
            &["text/plain".to_owned()]
        );
        calls += 1;
        match calls {
            1 => {
                assert_eq!(request.method, SimpleMethod::GET);
                SimpleResponse::new(Status::NotFound, SimpleHeaders::new(), SendSafeBody::None)
            }
            2 => {
                assert_eq!(request.method, SimpleMethod::PUT);
                assert_eq!(
                    request.headers.get(&SimpleHeader::CONTENT_TYPE).unwrap(),
                    &["text/plain".to_owned()]
                );
                let SendSafeBody::Text(address) = request.body else {
                    panic!("the endpoint did not receive a plain text address");
                };
                assert_eq!(address, "1.1.1.1");
                SimpleResponse::new(
                    Status::OK,
                    SimpleHeaders::new(),
                    SendSafeBody::Text(address),
                )
            }
            3 => {
                assert_eq!(request.method, SimpleMethod::GET);
                SimpleResponse::new(
                    Status::OK,
                    SimpleHeaders::new(),
                    SendSafeBody::Text("1.1.1.1\n".to_owned()),
                )
            }
            _ => panic!("the endpoint received an extra request"),
        }
    });
    let reporter = HttpsAddressDestination::new(Arc::new(client));
    let desired = Publication {
        address: "1.1.1.1".parse().unwrap(),
        proxied: false,
    };
    let destination = configured_destination();
    let credentials = credentials();
    assert_eq!(
        block_on(reporter.read(&destination, &credentials, AddressFamily::Ipv4)),
        Ok(None)
    );
    assert_eq!(
        block_on(reporter.publish(&destination, &credentials, desired)),
        Ok(desired)
    );
    assert_eq!(
        block_on(reporter.read(&destination, &credentials, AddressFamily::Ipv4)),
        Ok(Some(desired))
    );
}

#[test]
fn rejects_success_if_the_endpoint_echoes_a_different_address() {
    let client = FixtureHttpClient::new(|request: PreparedRequest| {
        assert_eq!(request.method, SimpleMethod::PUT);
        SimpleResponse::new(
            Status::OK,
            SimpleHeaders::new(),
            SendSafeBody::Text("8.8.4.4".to_owned()),
        )
    });
    let reporter = HttpsAddressDestination::new(Arc::new(client));
    let desired = Publication {
        address: "1.1.1.1".parse().unwrap(),
        proxied: false,
    };
    assert_eq!(
        block_on(reporter.publish(&configured_destination(), &credentials(), desired)),
        Err(EffectError::Invalid)
    );
}

#[test]
fn standalone_command_reads_and_checks_the_manifest_before_reporting() {
    let executable = env!("CARGO_BIN_EXE_sandbox-address-reporter");
    let help = Command::new(executable).arg("--help").output().unwrap();
    assert!(help.status.success());
    let help = String::from_utf8(help.stdout).unwrap();
    assert!(help.contains("--manifest"));
    assert!(help.contains("--state"));

    let invalid_manifest = concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml");
    let rejected = Command::new(executable)
        .args(["--manifest", invalid_manifest])
        .output()
        .unwrap();
    assert!(!rejected.status.success());
    let message = String::from_utf8(rejected.stderr).unwrap();
    assert!(message.contains("invalid address reporter manifest syntax or fields"));

    let same_file = Command::new(executable)
        .args(["--manifest", invalid_manifest, "--state", invalid_manifest])
        .output()
        .unwrap();
    assert!(!same_file.status.success());
    let message = String::from_utf8(same_file.stderr).unwrap();
    assert!(message.contains("the reporter state file path is not available"));
}
