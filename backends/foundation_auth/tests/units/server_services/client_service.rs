//! `ClientService` tests.

use foundation_auth::server::services::client_service::create_client_record;
use foundation_context::{Ctx, MonotonicClock};
use std::sync::Arc;

fn test_clock() -> Ctx {
    let ctx = Ctx::fixed(Arc::new(MonotonicClock::new()));
    ctx.store(foundation_testing::dst::simulated_env(&ctx, 1));
    ctx
}

#[test]
fn test_create_client_record() {
    let (client, secret) = create_client_record(
        "My App",
        vec!["https://app.example.com/cb".into()],
        vec!["authorization_code".into()],
        vec!["openid".into()],
        false,
        &test_clock(),
    )
    .expect("create client");

    assert_ne!(client.id, "");
    assert_eq!(client.name, "My App");
    assert_ne!(secret, "");
    assert!(client.verify_secret(&secret));
}
