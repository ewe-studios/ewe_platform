//! Tests for `CloudflareRestEmailSender`.

use std::sync::Arc;
use std::time::Duration;

use foundation_context::Ctx;
use foundation_core::valtron::SimulatedClock;
use foundation_email::{
    CloudflareRestEmailSender, EmailAddress, EmailError, EmailLimits, EmailMessage, EmailSender,
};
use foundation_netio::shared::http::{SimpleHeader, SimpleMethod, Status};

use crate::mock_http::{body_text, MockHttpClient, MockResponse};

fn test_ctx(wall_ms: u64) -> Ctx {
    let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
    clock.advance_wall(Duration::from_millis(wall_ms));
    Ctx::with_seed(clock, 11)
}

fn sample_message() -> EmailMessage {
    EmailMessage::new(
        EmailAddress::new("noreply@example.com").with_name("Platform"),
        [EmailAddress::new("alice@example.com").with_name("Alice")],
        "Verify your email",
    )
    .with_cc([EmailAddress::new("audit@example.com")])
    .with_reply_to(EmailAddress::new("support@example.com").with_name("Support"))
    .with_text("Code: 654321")
    .with_html("<p>Code: 654321</p>")
    .with_idempotency_key("idem-001")
    .with_header("X-Tenant", "acme")
}

#[test]
fn sends_expected_cloudflare_request_and_parses_message_id() {
    let mock = MockHttpClient::new([MockResponse::ok(
        r#"{"success":true,"result":{"message_id":"cf-msg-123"}}"#,
    )]);
    let sender = CloudflareRestEmailSender::new("acct-123", "cf-secret-token", mock.clone())
        .expect("build sender");

    assert!(!format!("{sender:?}").contains("cf-secret-token"));

    let ctx = test_ctx(1_700_000_010_000);
    let receipt =
        futures_lite::future::block_on(sender.send(&sample_message(), &ctx)).expect("send email");

    assert_eq!(receipt.message_id, "cf-msg-123");
    assert_eq!(receipt.provider, "cloudflare_rest");
    assert_eq!(receipt.accepted_at_ms, 1_700_000_010_000);

    let requests = mock.take_requests();
    assert_eq!(requests.len(), 1);
    let req = &requests[0];
    assert_eq!(req.method, SimpleMethod::POST);
    assert_eq!(
        req.url.to_string(),
        "https://api.cloudflare.com/client/v4/accounts/acct-123/email/sending/send"
    );
    assert_eq!(
        req.headers.get(&SimpleHeader::AUTHORIZATION),
        Some(&vec!["Bearer cf-secret-token".to_string()])
    );
    assert_eq!(
        req.headers.get(&SimpleHeader::custom("Idempotency-Key")),
        Some(&vec!["idem-001".to_string()])
    );
    assert_eq!(
        req.headers.get(&SimpleHeader::CONTENT_TYPE),
        Some(&vec!["application/json".to_string()])
    );

    let json: serde_json::Value = serde_json::from_str(body_text(&req.body)).expect("json body");
    assert_eq!(json["from"]["address"], "noreply@example.com");
    assert_eq!(json["from"]["name"], "Platform");
    assert_eq!(json["to"][0]["address"], "alice@example.com");
    assert_eq!(json["to"][0]["name"], "Alice");
    assert_eq!(json["cc"][0]["address"], "audit@example.com");
    assert!(json["cc"][0].get("name").is_none());
    assert_eq!(json["reply_to"]["address"], "support@example.com");
    assert_eq!(json["reply_to"]["name"], "Support");
    assert_eq!(json["subject"], "Verify your email");
    assert_eq!(json["text"], "Code: 654321");
    assert_eq!(json["html"], "<p>Code: 654321</p>");
    assert_eq!(json["headers"]["X-Tenant"], "acme");
    mock.assert_drained();
}

#[test]
fn accepts_delivery_array_response_and_generates_context_id() {
    let mock = MockHttpClient::new([MockResponse::ok(
        r#"{"success":true,"errors":[],"messages":[],"result":{"delivered":["alice@example.com"],"queued":[],"permanent_bounces":[]}}"#,
    )]);
    let sender = CloudflareRestEmailSender::new("acct-1", "tok", mock.clone())
        .expect("build sender")
        .with_base_url("http://127.0.0.1:8080/")
        .expect("custom base url");

    let ctx = test_ctx(1_700_000_020_000);
    let receipt =
        futures_lite::future::block_on(sender.send(&sample_message(), &ctx)).expect("send email");

    assert_ne!(receipt.message_id, "");
    assert_eq!(receipt.provider, "cloudflare_rest");
    assert_eq!(receipt.accepted_at_ms, 1_700_000_020_000);

    let req = &mock.take_requests()[0];
    assert_eq!(
        req.url.to_string(),
        "http://127.0.0.1:8080/client/v4/accounts/acct-1/email/sending/send"
    );
}

#[test]
fn bounds_error_response_body_and_rejects_failed_envelope() {
    let oversized_error = "x".repeat(200);
    let mock = MockHttpClient::new([
        MockResponse::with_status(Status::BadRequest, oversized_error),
        MockResponse::ok(r#"{"success":false,"errors":[{"code":1000,"message":"denied"}]}"#),
        MockResponse::ok(
            r#"{"success":true,"result":{"delivered":[],"queued":[],"permanent_bounces":["alice@example.com"]}}"#,
        ),
    ]);
    let sender = CloudflareRestEmailSender::new("acct-1", "tok", mock.clone())
        .expect("build sender")
        .with_limits(EmailLimits::default().with_max_error_body_bytes(32));

    let ctx = test_ctx(1_700_000_030_000);
    let err = futures_lite::future::block_on(sender.send(&sample_message(), &ctx))
        .expect_err("400 must fail");
    match err {
        EmailError::ProviderRejected { status, body } => {
            assert_eq!(status, 400);
            assert_eq!(body.len(), 32);
        }
        other => panic!("unexpected error: {other:?}"),
    }

    let err_false = futures_lite::future::block_on(sender.send(&sample_message(), &ctx))
        .expect_err("success=false must fail");
    assert!(matches!(
        err_false,
        EmailError::ProviderRejected { status: 200, .. }
    ));

    let err_bounce = futures_lite::future::block_on(sender.send(&sample_message(), &ctx))
        .expect_err("permanent bounce must fail");
    assert!(matches!(
        err_bounce,
        EmailError::ProviderRejected { status: 200, .. }
    ));
    mock.assert_drained();
}

#[test]
fn rejects_invalid_cloudflare_config() {
    let mock = MockHttpClient::new([]);
    assert!(matches!(
        CloudflareRestEmailSender::new("", "tok", mock.clone()),
        Err(EmailError::InvalidConfig(_))
    ));
    assert!(matches!(
        CloudflareRestEmailSender::new("acct/bad", "tok", mock.clone()),
        Err(EmailError::InvalidConfig(_))
    ));
    assert!(matches!(
        CloudflareRestEmailSender::new("acct", "tok\r\ninjected", mock.clone()),
        Err(EmailError::InvalidConfig(_))
    ));
    let sender = CloudflareRestEmailSender::new("acct", "tok", mock).expect("valid sender");
    assert!(matches!(
        sender.with_base_url("ftp://api.cloudflare.com"),
        Err(EmailError::InvalidConfig(_))
    ));
}
