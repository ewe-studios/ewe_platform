//! Tests for address, message, header injection, and limit validation.

use foundation_email::{EmailAddress, EmailError, EmailLimits, EmailMessage};

fn base_message() -> EmailMessage {
    EmailMessage::new(
        EmailAddress::new("sender@example.com").with_name("Ewe Auth"),
        [EmailAddress::new("user@example.com").with_name("Alice")],
        "Your login code",
    )
    .with_text("Your code is 123456.")
}

#[test]
fn accepts_valid_text_html_and_combined_messages() {
    let limits = EmailLimits::default();
    assert!(base_message().validate(&limits).is_ok());

    let html_only = EmailMessage::new(
        EmailAddress::new("sender@example.com"),
        [EmailAddress::new("user@example.com")],
        "Magic link",
    )
    .with_html("<p>Click to sign in</p>");
    assert!(html_only.validate(&limits).is_ok());

    let combined = base_message().with_html("<p>Your code is 123456.</p>");
    assert!(combined.validate(&limits).is_ok());
}

#[test]
fn rejects_empty_recipients_subject_and_body() {
    let limits = EmailLimits::default();

    let no_recipients = EmailMessage::new(
        EmailAddress::new("sender@example.com"),
        Vec::<EmailAddress>::new(),
        "Subject",
    )
    .with_text("Body");
    assert!(matches!(
        no_recipients.validate(&limits),
        Err(EmailError::InvalidMessage(_))
    ));

    let empty_subject = EmailMessage::new(
        EmailAddress::new("sender@example.com"),
        [EmailAddress::new("user@example.com")],
        "   ",
    )
    .with_text("Body");
    assert!(matches!(
        empty_subject.validate(&limits),
        Err(EmailError::InvalidMessage(_))
    ));

    let no_body = EmailMessage::new(
        EmailAddress::new("sender@example.com"),
        [EmailAddress::new("user@example.com")],
        "Subject",
    );
    assert!(matches!(
        no_body.validate(&limits),
        Err(EmailError::InvalidMessage(_))
    ));

    let empty_bodies = no_body.with_text("").with_html("");
    assert!(matches!(
        empty_bodies.validate(&limits),
        Err(EmailError::InvalidMessage(_))
    ));
}

#[test]
fn rejects_malformed_addresses() {
    let limits = EmailLimits::default();
    for bad in [
        "",
        "   ",
        "no-at-sign",
        "@example.com",
        "user@",
        "a@b@c.com",
        "user name@example.com",
    ] {
        let msg = EmailMessage::new(
            EmailAddress::new("sender@example.com"),
            [EmailAddress::new(bad)],
            "Subject",
        )
        .with_text("Body");
        assert!(
            matches!(msg.validate(&limits), Err(EmailError::InvalidMessage(_))),
            "expected malformed address to fail: {bad:?}"
        );
    }
}

#[test]
fn rejects_header_injection_characters() {
    let limits = EmailLimits::default();
    let cases = [
        base_message().with_header("X-Test", "ok\r\nBcc: evil@example.com"),
        base_message().with_header("X-Test\nInjected", "value"),
        base_message().with_header("X-Test:Injected", "value"),
        base_message().with_header("X-Test", "bad\0value"),
        base_message().with_idempotency_key("key\r\ninjected"),
        base_message().with_reply_to(EmailAddress::new("reply\r\n@example.com")),
        base_message().with_reply_to(EmailAddress::new("reply@example.com").with_name("A\nB")),
        EmailMessage::new(
            EmailAddress::new("sender@example.com").with_name("Evil\r\nName"),
            [EmailAddress::new("user@example.com")],
            "Subject",
        )
        .with_text("Body"),
        EmailMessage::new(
            EmailAddress::new("sender@example.com"),
            [EmailAddress::new("user@example.com")],
            "Hello\r\nBcc: attacker@example.com",
        )
        .with_text("Body"),
    ];
    for message in cases {
        assert!(
            matches!(
                message.validate(&limits),
                Err(EmailError::InvalidMessage(_))
            ),
            "expected header injection message to fail: {message:?}"
        );
    }
}

#[test]
fn enforces_configurable_limits() {
    let limits = EmailLimits::default()
        .with_max_recipients(2)
        .with_max_subject_bytes(10)
        .with_max_body_bytes(12);

    let too_many_recipients = base_message()
        .with_cc([EmailAddress::new("cc@example.com")])
        .with_bcc([EmailAddress::new("bcc@example.com")]);
    assert!(matches!(
        too_many_recipients.validate(&limits),
        Err(EmailError::InvalidMessage(_))
    ));

    let long_subject = EmailMessage::new(
        EmailAddress::new("sender@example.com"),
        [EmailAddress::new("user@example.com")],
        "12345678901",
    )
    .with_text("ok");
    assert!(matches!(
        long_subject.validate(&limits),
        Err(EmailError::InvalidMessage(_))
    ));

    let long_body = EmailMessage::new(
        EmailAddress::new("sender@example.com"),
        [EmailAddress::new("user@example.com")],
        "short",
    )
    .with_text("1234567")
    .with_html("123456");
    assert!(matches!(
        long_body.validate(&limits),
        Err(EmailError::InvalidMessage(_))
    ));
}

#[test]
fn formats_rfc5322_address_with_escaped_display_name() {
    let plain = EmailAddress::new("user@example.com");
    assert_eq!(plain.format_rfc5322(), "user@example.com");

    let named = EmailAddress::new("user@example.com").with_name("Ops \"Team\" \\ East");
    assert_eq!(
        named.format_rfc5322(),
        "\"Ops \\\"Team\\\" \\\\ East\" <user@example.com>"
    );
}
