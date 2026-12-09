//! Wire checks for generated Domain Name System (DNS) record types.

use foundation_cloudflare_zones::zones::{
    DnsRecordsAddressOnlyPatch, DnsRecordsDnsRecordPatch, DnsRecordsDnsResponseCollection,
    DnsRecordsDnsResponseSingle, DnsRecordsForAZoneListDnsRecordsArgs,
    DnsRecordsForAZonePatchDnsRecordArgs,
};
use serde_json::{json, Value};

fn record(id: &str, kind: &str, address: &str, proxied: bool) -> Value {
    json!({
        "id": id,
        "type": kind,
        "name": "tower.example.net",
        "content": address,
        "proxied": proxied,
        "proxiable": true,
        "ttl": 300,
        "meta": {},
        "created_on": "2026-12-09T00:00:00Z",
        "modified_on": "2026-12-09T00:00:00Z"
    })
}

#[test]
fn selects_both_address_families_and_confirms_the_dns_only_patch() {
    let list: DnsRecordsDnsResponseCollection = serde_json::from_value(json!({
        "success": true,
        "errors": [],
        "messages": [],
        "result": [
            record("record-v4", "A", "192.0.2.1", true),
            record("record-v6", "AAAA", "2001:db8::1", false)
        ]
    }))
    .unwrap();
    assert!(list.success);
    let records = list.result.unwrap();
    for (id, kind, previous, changed, proxy) in [
        ("record-v4", "A", "192.0.2.1", "192.0.2.2", true),
        ("record-v6", "AAAA", "2001:db8::1", "2001:db8::2", false),
    ] {
        let query = DnsRecordsForAZoneListDnsRecordsArgs {
            zone_id: "zone".to_owned(),
            name_exact: Some("tower.example.net".to_owned()),
            r#type: Some(kind.to_owned()),
            ..DnsRecordsForAZoneListDnsRecordsArgs::default()
        };
        let selected = records
            .iter()
            .find(|record| record.name == query.name_exact && record.r#type == query.r#type)
            .unwrap();
        assert_eq!(selected.id, id);
        assert_eq!(selected.content.as_deref(), Some(previous));
        assert_eq!(selected.proxied, Some(proxy));

        let patch = DnsRecordsForAZonePatchDnsRecordArgs {
            dns_record_id: selected.id.clone(),
            zone_id: query.zone_id,
            body: DnsRecordsDnsRecordPatch::DnsRecordsAddressOnlyPatch(
                DnsRecordsAddressOnlyPatch {
                    content: changed.to_owned(),
                    proxied: false,
                },
            ),
        };
        assert_eq!(patch.dns_record_id, id);
        assert_eq!(
            serde_json::to_value(patch.body).unwrap(),
            json!({"content": changed, "proxied": false})
        );

        let acknowledgement: DnsRecordsDnsResponseSingle = serde_json::from_value(json!({
            "success": true,
            "errors": [],
            "messages": [],
            "result": record(id, kind, changed, false),
        }))
        .unwrap();
        assert!(acknowledgement.success);
        let confirmed = acknowledgement.result.unwrap();
        assert_eq!(confirmed.id, id);
        assert_eq!(confirmed.content.as_deref(), Some(changed));
        assert_eq!(confirmed.proxied, Some(false));
    }
}

#[test]
fn keeps_the_general_patch_for_other_record_formats() {
    let prior = json!({
        "type": "HTTPS",
        "name": "tower.example.net",
        "content": "formatted HTTPS record",
        "proxied": false,
        "data": {"priority": 1, "target": ".", "value": "alpn=h2"},
        "settings": {"flatten_cname": true},
        "tags": ["owner:ops"]
    });
    let mut response = record("record-https", "HTTPS", "formatted HTTPS record", false);
    response["data"] = prior["data"].clone();
    response["settings"] = prior["settings"].clone();
    let from_wire: DnsRecordsDnsResponseSingle = serde_json::from_value(json!({
        "success": true,
        "errors": [],
        "messages": [],
        "result": response,
    }))
    .unwrap();
    let record = serde_json::to_value(from_wire.result.unwrap()).unwrap();
    assert_eq!(record["type"], "HTTPS");
    assert_eq!(record["data"], prior["data"]);
    assert_eq!(record["settings"], prior["settings"]);

    let from_wire: DnsRecordsDnsRecordPatch = serde_json::from_value(prior.clone()).unwrap();
    assert_eq!(serde_json::to_value(from_wire).unwrap(), prior);
}
