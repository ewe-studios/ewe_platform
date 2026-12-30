//! Tests for `AwsSesEmailSender`.

use std::sync::Arc;
use std::time::Duration;

use chrono::DateTime;
use foundation_context::Ctx;
use foundation_core::valtron::SimulatedClock;
use foundation_email::{
    AwsCredentials, AwsSesEmailSender, EmailAddress, EmailError, EmailLimits, EmailMessage,
    EmailSender,
};
use foundation_infracore::signer::{sign, Credentials, SigV4};
use foundation_netio::shared::http::{SimpleHeader, SimpleMethod, Status};
use sha2::{Digest as _, Sha256};

use crate::mock_http::{body_text, MockHttpClient, MockResponse};

const FIXED_WALL_MS: u64 = 1_700_000_000_000;

fn test_ctx() -> Ctx {
    let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
    clock.advance_wall(Duration::from_millis(FIXED_WALL_MS));
    Ctx::with_seed(clock, 99)
}

fn sample_message() -> EmailMessage {
    EmailMessage::new(
        EmailAddress::new("sender@example.com").with_name("Ewe Mail"),
        [EmailAddress::new("to@example.com")],
        "Tenant invite",
    )
    .with_cc([EmailAddress::new("cc@example.com")])
    .with_bcc([EmailAddress::new("bcc@example.com")])
    .with_reply_to(EmailAddress::new("reply@example.com"))
    .with_text("Join workspace")
    .with_html("<p>Join workspace</p>")
    .with_header("X-Invite-Id", "inv-1")
}

#[test]
fn signs_ses_v2_request_with_sigv4_and_parses_message_id() {
    let mock = MockHttpClient::new([MockResponse::ok(r#"{"MessageId":"ses-msg-789"}"#)]);
    let creds = AwsCredentials::new("fixture-ak", "fixture-sk")
        .expect("creds")
        .with_session_token("fixture-token")
        .expect("session token");
    let sender = AwsSesEmailSender::new("us-west-2", creds, mock.clone()).expect("build sender");

    let debug_text = format!("{sender:?}");
    assert!(!debug_text.contains("fixture-sk"));
    assert!(!debug_text.contains("fixture-token"));

    let ctx = test_ctx();
    let receipt =
        futures_lite::future::block_on(sender.send(&sample_message(), &ctx)).expect("send email");

    assert_eq!(receipt.message_id, "ses-msg-789");
    assert_eq!(receipt.provider, "aws_ses");
    assert_eq!(receipt.accepted_at_ms, 1_700_000_000_000);

    let requests = mock.take_requests();
    assert_eq!(requests.len(), 1);
    let req = &requests[0];
    assert_eq!(req.method, SimpleMethod::POST);
    assert_eq!(
        req.url.to_string(),
        "https://email.us-west-2.amazonaws.com/v2/email/outbound-emails"
    );

    let body = body_text(&req.body);
    let expected_hash = hex::encode(Sha256::digest(body.as_bytes()));
    let expected_ts =
        DateTime::from_timestamp_millis(1_700_000_000_000).expect("valid fixed timestamp");
    let expected_sig = sign(
        &SigV4 {
            service: "ses",
            region: "us-west-2",
            host: "email.us-west-2.amazonaws.com",
            method: "POST",
            path: "/v2/email/outbound-emails",
            query: "",
            headers: &[
                ("content-type", "application/json"),
                ("x-amz-content-sha256", &expected_hash),
            ],
            body: body.as_bytes(),
            timestamp: expected_ts,
        },
        &Credentials {
            access_key: "fixture-ak",
            secret_key: "fixture-sk",
            session_token: Some("fixture-token"),
        },
    )
    .expect("expected sig");

    assert_eq!(
        req.headers.get(&SimpleHeader::AUTHORIZATION),
        Some(&vec![expected_sig.authorization])
    );
    assert_eq!(
        req.headers.get(&SimpleHeader::custom("X-Amz-Date")),
        Some(&vec![expected_sig.amz_date])
    );
    assert_eq!(
        req.headers
            .get(&SimpleHeader::custom("X-Amz-Content-Sha256")),
        Some(&vec![expected_hash])
    );
    assert_eq!(
        req.headers
            .get(&SimpleHeader::custom("X-Amz-Security-Token")),
        Some(&vec!["fixture-token".to_string()])
    );

    let json: serde_json::Value = serde_json::from_str(body).expect("json body");
    assert_eq!(
        json["FromEmailAddress"],
        "\"Ewe Mail\" <sender@example.com>"
    );
    assert_eq!(json["Destination"]["ToAddresses"][0], "to@example.com");
    assert_eq!(json["Destination"]["CcAddresses"][0], "cc@example.com");
    assert_eq!(json["Destination"]["BccAddresses"][0], "bcc@example.com");
    assert_eq!(json["ReplyToAddresses"][0], "reply@example.com");
    assert_eq!(
        json["Content"]["Simple"]["Subject"]["Data"],
        "Tenant invite"
    );
    assert_eq!(
        json["Content"]["Simple"]["Body"]["Text"]["Data"],
        "Join workspace"
    );
    assert_eq!(
        json["Content"]["Simple"]["Body"]["Html"]["Data"],
        "<p>Join workspace</p>"
    );
    assert_eq!(
        json["Content"]["Simple"]["Headers"][0]["Name"],
        "X-Invite-Id"
    );
    assert_eq!(json["Content"]["Simple"]["Headers"][0]["Value"], "inv-1");
    mock.assert_drained();
}

#[test]
fn omits_session_token_header_and_bounds_errors_with_custom_endpoint() {
    let oversized_error = "e".repeat(128);
    let mock = MockHttpClient::new([
        MockResponse::ok(r#"{"MessageId":"ses-local-1"}"#),
        MockResponse::with_status(Status::InternalServerError, oversized_error),
    ]);
    let creds = AwsCredentials::new("local-ak", "local-sk").expect("creds");
    let sender = AwsSesEmailSender::new("eu-central-1", creds, mock.clone())
        .expect("build sender")
        .with_endpoint("http://127.0.0.1:4566")
        .expect("custom endpoint")
        .with_limits(EmailLimits::default().with_max_error_body_bytes(24));

    let ctx = test_ctx();
    let receipt =
        futures_lite::future::block_on(sender.send(&sample_message(), &ctx)).expect("send email");
    assert_eq!(receipt.message_id, "ses-local-1");

    let req = &mock.take_requests()[0];
    assert_eq!(
        req.url.to_string(),
        "http://127.0.0.1:4566/v2/email/outbound-emails"
    );
    assert!(!req
        .headers
        .contains_key(&SimpleHeader::custom("X-Amz-Security-Token")));

    let err = futures_lite::future::block_on(sender.send(&sample_message(), &ctx))
        .expect_err("500 must fail");
    match err {
        EmailError::ProviderRejected { status, body } => {
            assert_eq!(status, 500);
            assert_eq!(body.len(), 24);
        }
        other => panic!("unexpected error: {other:?}"),
    }
    mock.assert_drained();
}

#[test]
fn rejects_invalid_aws_config() {
    let mock = MockHttpClient::new([]);
    assert!(matches!(
        AwsCredentials::new("", "secret"),
        Err(EmailError::InvalidConfig(_))
    ));
    assert!(matches!(
        AwsCredentials::new("ak", "sk\n"),
        Err(EmailError::InvalidConfig(_))
    ));

    let creds = AwsCredentials::new("ak", "sk").expect("creds");
    assert!(matches!(
        AwsSesEmailSender::new("us east 1", creds.clone(), mock.clone()),
        Err(EmailError::InvalidConfig(_))
    ));
    let sender = AwsSesEmailSender::new("us-east-1", creds, mock).expect("sender");
    assert!(matches!(
        sender.with_endpoint("https://example.com/subpath"),
        Err(EmailError::InvalidConfig(_))
    ));
}
