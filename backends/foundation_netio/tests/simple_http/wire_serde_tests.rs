use foundation_netio::shared::http::{
    SimpleHeader, SimpleHeaders, SimpleMethod, SimpleUrl, Status,
};

#[test]
fn serializes_http_methods_statuses_targets_and_header_values() {
    let method = SimpleMethod::Custom("REPORT2".into());
    let target = SimpleUrl::url_with_query("/report+ready?item=first&item=second");
    let status = Status::Numbered(598, String::new());
    let headers = SimpleHeaders::from([(
        SimpleHeader::SET_COOKIE,
        vec![
            "a=one; Expires=Wed, 21 Oct 2015 07:28:00 GMT".into(),
            "b=two".into(),
        ],
    )]);

    let json = serde_json::to_value((&method, &target, &status, &headers)).unwrap();
    assert_eq!(json[0], "REPORT2");
    assert_eq!(json[1], "/report+ready?item=first&item=second");
    assert_eq!(json[2], 598);
    assert_eq!(json[3]["set-cookie"][1], "b=two");

    let decoded: (SimpleMethod, SimpleUrl, Status, SimpleHeaders) =
        serde_json::from_value(json).unwrap();
    assert_eq!(decoded.0, method);
    assert_eq!(decoded.1.url, target.url);
    assert!(decoded.1.matcher.is_none());
    assert_eq!(decoded.2, status);
    assert_eq!(decoded.3, headers);
}

#[test]
fn rejects_invalid_http_wire_values() {
    assert!(serde_json::from_str::<SimpleMethod>(r#""BAD METHOD""#).is_err());
    assert!(serde_json::from_str::<SimpleUrl>(r#""/bad path""#).is_err());
    assert!(serde_json::from_str::<Status>("600").is_err());
    assert!(serde_json::from_str::<SimpleHeaders>(r#"{"bad name":["value"]}"#).is_err());
}
