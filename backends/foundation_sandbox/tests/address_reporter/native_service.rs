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
