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

#[valtron_test(seed = 0, threads = fixture::overlap_executor_threads())]
async fn native_held_probe_returns_before_the_action_arrives() {
    use foundation_netio::{shared::http::Status, PreparedRequestBuilder};

    let ctx = foundation_core::env::host();
    let (stub, _stop) = fixture::start(&ctx, Platform::Desktop);
    let client = foundation_netio::default_http_client();
    let hold = format!("{}/probe/hold-language", stub.endpoint());
    let held = format!("{}/probe/language-held", stub.endpoint());
    let response = client
        .send_async(PreparedRequestBuilder::post(hold.as_str()).unwrap().build())
        .await
        .unwrap();
    assert_eq!(response.get_status(), Status::OK);
    let observed = client
        .send_async(PreparedRequestBuilder::get(held.as_str()).unwrap().build())
        .await
        .map(|response| response.get_status());

    let mut stub = Arc::try_unwrap(stub).ok().unwrap();
    stub.shutdown().await.unwrap();
    assert_eq!(observed.unwrap(), Status::Accepted);
}

#[valtron_test(seed = 0, threads = fixture::overlap_executor_threads())]
fn native_held_probe_progresses_with_two_blocked_reads() {
    // Drive the assertion outside the pool under test.
    foundation_core::valtron::block_on_future_scoped(probe_with_blocked_reads());
}

async fn probe_with_blocked_reads() {
    use std::sync::mpsc;

    use foundation_core::valtron::{execute, from_future, Pipe};
    use foundation_netio::{
        shared::{client::ClientConfig, http::Status},
        PreparedRequestBuilder,
    };

    let ctx = foundation_core::env::host();
    let (stub, _stop) = fixture::start(&ctx, Platform::Desktop);
    let client = foundation_netio::default_http_client();
    let held = format!("{}/probe/language-held", stub.endpoint());
    let deadline = ClientConfig::default().get_expect_continue_read_timeout();
    let (entered, started) = Pipe::with_depth(2);
    let mut releases = Vec::new();
    let mut reads = Vec::new();
    for _ in 0..2 {
        let (release, socket) = mpsc::channel::<()>();
        let entered = entered.clone();
        let read = execute(
            from_future(async move {
                entered.try_send(()).unwrap();
                // Model a Windows socket read that holds its worker.
                let _closed = socket.recv();
            }),
            None,
        )
        .unwrap();
        releases.push(release);
        reads.push(read);
    }
    for _ in 0..2 {
        assert_eq!(
            timer::with_timeout(started.receive(), deadline, &ctx).await,
            Ok(Some(()))
        );
    }
    let observed = timer::with_timeout(
        client.send_async(PreparedRequestBuilder::get(held.as_str()).unwrap().build()),
        deadline,
        &ctx,
    )
    .await;
    drop(releases);
    drop(reads);

    let mut stub = Arc::try_unwrap(stub).ok().unwrap();
    stub.shutdown().await.unwrap();
    let response = observed
        .expect("The status probe must run while both reads block")
        .unwrap();
    assert_eq!(response.get_status(), Status::Accepted);
}
