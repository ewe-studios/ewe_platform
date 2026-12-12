use std::sync::Arc;

use foundation_auth::Secret;
use foundation_cloudflare_zones::shared::ApiClient;
use foundation_netio::shared::client::PreparedRequest;
use foundation_netio::shared::http::{
    SendSafeBody, SimpleHeader, SimpleHeaders, SimpleMethod, SimpleResponse, Status,
};
use foundation_sandbox::address_reporter::{
    AddressFamily, CloudflareDnsDestination, Credentials, Destination, EffectError, Publication,
    ReportingDestination,
};
use futures::executor::block_on;
use serde_json::{json, Value};
use url::Url;

use super::http_fixture::FixtureHttpClient;

const RECORD: &str = "tower.example.net";
const ZONE_ID: &str = "0123456789abcdef0123456789abcdef";
const RECORD_ID: &str = "abcdef0123456789abcdef0123456789";
const TOKEN: &str = "test-dns-token";

fn destination() -> Destination {
    Destination::CloudflareDns {
        record: RECORD.to_owned(),
        zone_id_env: "CF_ZONE_ID".to_owned(),
        token_env: "CF_DNS_TOKEN".to_owned(),
    }
}

fn credentials() -> Credentials {
    Credentials::CloudflareDns {
        zone_id: Secret::new(ZONE_ID),
        token: Secret::new(TOKEN),
    }
}

fn record(id: &str, family: &str, address: &str, proxied: bool) -> Value {
    json!({
        "id": id,
        "name": RECORD,
        "content": address,
        "type": family,
        "proxied": proxied,
        "proxiable": true,
        "meta": {},
        "created_on": "2026-12-09T00:00:00Z",
        "modified_on": "2026-12-09T00:00:00Z"
    })
}

fn response(result: &Value) -> SimpleResponse<SendSafeBody> {
    let body = json!({ "success": true, "errors": [], "messages": [], "result": result });
    SimpleResponse::new(
        Status::OK,
        SimpleHeaders::new(),
        SendSafeBody::Text(body.to_string()),
    )
}

fn request_url(request: &PreparedRequest) -> Url {
    assert_eq!(
        request.headers.get(&SimpleHeader::AUTHORIZATION).unwrap(),
        &[format!("Bearer {TOKEN}")]
    );
    let url = Url::parse(&request.url.to_string()).unwrap();
    assert_eq!(url.scheme(), "https");
    assert_eq!(url.host_str(), Some("api.cloudflare.com"));
    url
}

fn assert_list(request: &PreparedRequest, family: &str) {
    assert_eq!(request.method, SimpleMethod::GET);
    let url = request_url(request);
    assert_eq!(
        url.path(),
        format!("/client/v4/zones/{ZONE_ID}/dns_records")
    );
    let query: std::collections::HashMap<_, _> = url.query_pairs().collect();
    assert_eq!(query.len(), 4);
    assert_eq!(query["name.exact"], RECORD);
    assert_eq!(query["type"], family);
    assert_eq!(query["match"], "all");
    assert_eq!(query["per_page"], "2");
}

#[test]
fn updates_one_existing_address_and_confirms_dns_only_mode() {
    for (family, old, new) in [
        ("A", "8.8.4.4", "1.1.1.1"),
        ("AAAA", "2606:4700:4700::1001", "2606:4700:4700::1111"),
    ] {
        let mut calls = 0;
        let client = FixtureHttpClient::new(move |request: PreparedRequest| {
            calls += 1;
            match calls {
                1 => {
                    assert_list(&request, family);
                    response(&json!([record(RECORD_ID, family, old, true)]))
                }
                2 => {
                    assert_eq!(request.method, SimpleMethod::PATCH);
                    let url = request_url(&request);
                    assert_eq!(
                        url.path(),
                        format!("/client/v4/zones/{ZONE_ID}/dns_records/{RECORD_ID}")
                    );
                    let SendSafeBody::Text(body) = request.body else {
                        panic!("the patch does not have a serialized request body");
                    };
                    assert_eq!(
                        serde_json::from_str::<Value>(&body).unwrap(),
                        json!({"content": new, "proxied": false})
                    );
                    response(&record(RECORD_ID, family, new, false))
                }
                _ => panic!("the provider received an extra request"),
            }
        });
        let reporting = CloudflareDnsDestination::new(ApiClient::new(Arc::new(client)));
        let desired = Publication {
            address: new.parse().unwrap(),
            proxied: false,
        };
        assert_eq!(
            block_on(reporting.publish(&destination(), &credentials(), desired)),
            Ok(desired)
        );
    }
}

#[test]
fn refuses_ambiguous_record_names_without_sending_a_patch() {
    let client = FixtureHttpClient::new(|request: PreparedRequest| {
        assert_list(&request, "A");
        response(&json!([
            record(RECORD_ID, "A", "8.8.4.4", false),
            record(ZONE_ID, "A", "1.1.1.1", false)
        ]))
    });
    let reporting = CloudflareDnsDestination::new(ApiClient::new(Arc::new(client)));
    assert_eq!(
        block_on(reporting.read(&destination(), &credentials(), AddressFamily::Ipv4)),
        Err(EffectError::Invalid)
    );
    let desired = Publication {
        address: "9.9.9.9".parse().unwrap(),
        proxied: false,
    };
    assert_eq!(
        block_on(reporting.publish(&destination(), &credentials(), desired)),
        Err(EffectError::Invalid)
    );
}

#[test]
fn rejects_an_acknowledgement_that_keeps_the_record_proxied() {
    let client = FixtureHttpClient::new(|request: PreparedRequest| {
        if request.method == SimpleMethod::GET {
            assert_list(&request, "A");
            response(&json!([record(RECORD_ID, "A", "8.8.4.4", true)]))
        } else {
            assert_eq!(request.method, SimpleMethod::PATCH);
            response(&record(RECORD_ID, "A", "1.1.1.1", true))
        }
    });
    let reporting = CloudflareDnsDestination::new(ApiClient::new(Arc::new(client)));
    let desired = Publication {
        address: "1.1.1.1".parse().unwrap(),
        proxied: false,
    };
    assert_eq!(
        block_on(reporting.publish(&destination(), &credentials(), desired)),
        Err(EffectError::Invalid)
    );
}

#[test]
fn refuses_to_publish_a_nonpublic_address() {
    let client = FixtureHttpClient::new(
        |_request: PreparedRequest| -> SimpleResponse<SendSafeBody> {
            panic!("the provider received a request for a nonpublic address");
        },
    );
    let reporting = CloudflareDnsDestination::new(ApiClient::new(Arc::new(client)));
    let desired = Publication {
        address: "10.0.0.1".parse().unwrap(),
        proxied: false,
    };
    assert_eq!(
        block_on(reporting.publish(&destination(), &credentials(), desired)),
        Err(EffectError::Invalid)
    );
}

#[test]
fn sends_partial_dns_batch_updates() {
    use foundation_cloudflare_zones::zones::{
        dns_records_for_a_zone_batch_dns_records_request, DnsRecordsDnsRequestBatchObject,
        DnsRecordsForAZoneBatchDnsRecordsArgs,
    };

    let patches = json!([
        {"id": RECORD_ID, "content": "1.1.1.1", "proxied": false},
        {"id": "record-srv", "data": {"target": "example.net", "port": 443}}
    ]);
    let body: DnsRecordsDnsRequestBatchObject =
        serde_json::from_value(json!({"patches": patches})).unwrap();
    let client = FixtureHttpClient::new(move |request: PreparedRequest| {
        assert_eq!(request.method, SimpleMethod::POST);
        assert_eq!(
            Url::parse(&request.url.to_string()).unwrap().path(),
            format!("/client/v4/zones/{ZONE_ID}/dns_records/batch")
        );
        let SendSafeBody::Text(body) = request.body else {
            panic!("the batch patch has no request body");
        };
        let body: Value = serde_json::from_str(&body).unwrap();
        assert_eq!(body, json!({"patches": patches}));
        response(&json!({}))
    });
    let args = DnsRecordsForAZoneBatchDnsRecordsArgs {
        zone_id: ZONE_ID.to_owned(),
        body,
    };
    block_on(dns_records_for_a_zone_batch_dns_records_request(
        ApiClient::new(Arc::new(client)),
        &args,
        "https://api.cloudflare.com/client/v4",
        Some(|_: &mut _| {}),
    ))
    .unwrap();
}
