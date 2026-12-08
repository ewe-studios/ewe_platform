use std::collections::VecDeque;
use std::num::NonZeroUsize;
use std::sync::{Arc, Mutex};

use foundation_core::io::readers::Data;
use foundation_netio::shared::client::PreparedRequest;
use foundation_netio::shared::http::{
    SendSafeBody, SimpleHeader, SimpleHeaders, SimpleMethod, SimpleResponse, Status,
};
use foundation_sandbox::address_reporter::{
    AddressDiscovery, AddressFamily, Discovery, EffectError, GatewayHttpsDiscovery, Manifest,
};
use futures::executor::block_on;

use super::http_fixture::FixtureHttpClient;

const MANIFEST: &str = r#"
[service]
interval_seconds = 300

[discovery]
source = "gateway-https"
family = "ipv6"
url = "HTTPS://gateway.example.net/current-address"

[destination]
kind = "https"
url = "https://registry.example.net/hosts/tower/address"
token_env = "REGISTRY_TOKEN"
"#;
const GATEWAY_URL: &str = "https://gateway.example.net/current-address";

type Replies = Mutex<VecDeque<(Status, SendSafeBody)>>;

fn gateway_fixture(replies: Arc<Replies>) -> GatewayHttpsDiscovery {
    let client = FixtureHttpClient::new(move |request: PreparedRequest| {
        assert_eq!(request.url.to_string(), GATEWAY_URL);
        assert_eq!(request.method, SimpleMethod::GET);
        assert_eq!(
            request.headers.get(&SimpleHeader::ACCEPT).unwrap(),
            &["text/plain".to_owned()]
        );
        let (status, body) = replies.lock().unwrap().pop_front().unwrap();
        SimpleResponse::new(status, SimpleHeaders::new(), body)
    });
    GatewayHttpsDiscovery::new(Arc::new(client))
}

#[test]
fn reads_one_address_from_the_configured_https_gateway() {
    let config = Manifest::from_toml(MANIFEST).unwrap();
    assert_eq!(config.discovery().family(), AddressFamily::Ipv6);
    let fragments = [
        Data::Bytes(b"2606:4700:".to_vec()),
        Data::Bytes(b"4700::1111\r\n".to_vec()),
    ];
    let body = SendSafeBody::Stream(Some(Box::new(fragments.into_iter().map(Ok))));
    let gateway = gateway_fixture(Arc::new(Mutex::new([(Status::OK, body)].into())));
    assert_eq!(
        block_on(gateway.discover(config.discovery())),
        Ok("2606:4700:4700::1111".parse().unwrap())
    );
}

#[test]
fn rejects_wrong_sources_failed_statuses_and_invalid_bodies() {
    let config = Manifest::from_toml(MANIFEST).unwrap();
    let unreadable = SendSafeBody::Stream(Some(Box::new(std::iter::from_fn(|| {
        panic!("the gateway failure body was read")
    }))));
    let replies = Arc::new(Mutex::new(
        [
            (Status::NotFound, unreadable),
            (
                Status::OK,
                SendSafeBody::Text("8.8.4.4\n9.9.9.9".to_owned()),
            ),
            (Status::OK, SendSafeBody::Bytes(vec![b' '; 25])),
        ]
        .into(),
    ));
    let gateway =
        gateway_fixture(replies.clone()).with_maximum_body_size(NonZeroUsize::new(24).unwrap());
    assert_eq!(
        block_on(gateway.discover(&Discovery::RouterWan {
            family: AddressFamily::Ipv4,
        })),
        Err(EffectError::Invalid)
    );
    assert_eq!(replies.lock().unwrap().len(), 3);
    for error in [
        EffectError::Missing,
        EffectError::Invalid,
        EffectError::Invalid,
    ] {
        assert_eq!(block_on(gateway.discover(config.discovery())), Err(error));
    }
    assert!(replies.lock().unwrap().is_empty());
}
