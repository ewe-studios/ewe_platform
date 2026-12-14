//! Expose the shared overlap fixture to an isolated native host driver.

use std::{sync::Arc, time::Duration};

use foundation_context::timer;
use foundation_core::valtron::valtron_test;
use foundation_ui_wire::Platform;

#[path = "fixtures/native_server_overlap.rs"]
mod fixture;

#[valtron_test]
#[ignore = "Run one loopback endpoint and drive an isolated desktop or mobile host"]
async fn serve_native_overlap_fixture() {
    let platform = match std::env::var("EWE_NATIVE_OVERLAP_PLATFORM")
        .unwrap()
        .as_str()
    {
        "ios" => Platform::Ios,
        "android" => Platform::Android,
        "desktop" => Platform::Desktop,
        value => panic!("Expected ios, android or desktop, received {value}"),
    };
    let ctx = foundation_core::env::host();
    let (stub, stop) = fixture::start(&ctx, platform);
    println!("Native overlap fixture {}", stub.endpoint());
    timer::with_timeout(stop.receive(), Duration::from_mins(5), &ctx)
        .await
        .unwrap()
        .unwrap();
    let mut stub = Arc::try_unwrap(stub)
        .ok()
        .expect("Complete publication before stopping");
    stub.shutdown().await.unwrap();
}
