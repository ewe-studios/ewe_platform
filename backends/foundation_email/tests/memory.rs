//! Tests for `MemoryEmailSender`.

use std::sync::Arc;
use std::time::Duration;

use foundation_context::{Ctx, MinimumElement};
use foundation_core::valtron::SimulatedClock;
use foundation_email::{EmailAddress, EmailError, EmailMessage, EmailSender, MemoryEmailSender};

fn deterministic_ctx(wall_ms: u64, seed: u64) -> Ctx {
    let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
    clock.advance_wall(Duration::from_millis(wall_ms));
    Ctx::with_seed(clock, seed)
}

#[test]
fn captures_sent_emails_with_deterministic_receipts() {
    let sender_a = MemoryEmailSender::new();
    let sender_b = MemoryEmailSender::new();
    let ctx_a = deterministic_ctx(1_700_000_000_000, 42);
    let ctx_b = deterministic_ctx(1_700_000_000_000, 42);

    let msg = EmailMessage::new(
        EmailAddress::new("auth@example.com").with_name("Auth Service"),
        [EmailAddress::new("member@example.com")],
        "Your one-time code",
    )
    .with_text("Code: 482913")
    .with_html("<p>Invite: https://app.example.com/invite/tok-abc</p>");

    let receipt_a = futures_lite::future::block_on(sender_a.send(&msg, &ctx_a)).expect("send a");
    let receipt_b = futures_lite::future::block_on(sender_b.send(&msg, &ctx_b)).expect("send b");

    assert_eq!(receipt_a, receipt_b);
    assert_eq!(receipt_a.provider, "memory");
    assert_eq!(receipt_a.accepted_at_ms, 1_700_000_000_000);
    assert_eq!(sender_a.len(), 1);
    assert!(!sender_a.is_empty());

    let captured = sender_a.last().expect("captured email");
    assert_eq!(captured.receipt, receipt_a);
    assert_eq!(captured.message, msg);

    sender_a.clear();
    assert!(sender_a.is_empty());
    assert_eq!(sender_a.sent(), Vec::new());
}

#[test]
fn injects_failures_in_fifo_order_without_recording() {
    let sender = MemoryEmailSender::new();
    let ctx = deterministic_ctx(1_700_000_001_000, 7);
    let msg = EmailMessage::new(
        EmailAddress::new("auth@example.com"),
        [EmailAddress::new("member@example.com")],
        "Magic link",
    )
    .with_text("https://app.example.com/magic?token=xyz");

    sender.fail_next(EmailError::Transport("first failure".to_string()));
    sender.fail_next(EmailError::ProviderRejected {
        status: 503,
        body: "service unavailable".to_string(),
    });

    let err1 = futures_lite::future::block_on(sender.send(&msg, &ctx)).expect_err("first error");
    assert_eq!(err1, EmailError::Transport("first failure".to_string()));

    let err2 = futures_lite::future::block_on(sender.send(&msg, &ctx)).expect_err("second error");
    assert_eq!(
        err2,
        EmailError::ProviderRejected {
            status: 503,
            body: "service unavailable".to_string(),
        }
    );
    assert!(sender.is_empty());

    let receipt = futures_lite::future::block_on(sender.send(&msg, &ctx)).expect("third succeeds");
    assert_eq!(receipt.accepted_at_ms, 1_700_000_001_000);
    assert_eq!(sender.len(), 1);
}

#[test]
fn returns_missing_context_error_without_env() {
    let sender = MemoryEmailSender::new();
    let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
    let incomplete = Ctx::incomplete_for_test(clock, MinimumElement::Rng);
    let msg = EmailMessage::new(
        EmailAddress::new("auth@example.com"),
        [EmailAddress::new("member@example.com")],
        "OTP",
    )
    .with_text("Code: 000111");

    let err = futures_lite::future::block_on(sender.send(&msg, &incomplete))
        .expect_err("missing env must fail");
    assert!(matches!(err, EmailError::MissingContext(_)));
}
