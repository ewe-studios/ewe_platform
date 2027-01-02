//! Drive ordinary clients against one controlled loopback server.

use super::*;
use base64::{
    engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD},
    Engine as _,
};
use foundation_context::timer::{sleep_for, with_timeout};
use foundation_core::valtron::block_on_future_scoped;
use foundation_netio::{
    http::NativeHttpClient,
    shared::client::{AsyncSendSafeBody, HttpClient},
    PreparedRequest,
};
use foundation_ui_native::infrastructure::testing::{
    BacklogConfig, RecoveryClient, RecoveryControl, RecoveryStatus, SimpleHeaders, SimpleResponse,
    StubError,
};
use foundation_ui_runtime::network::client_hello;
use foundation_ui_wire::{read_frame, writer::ClientCaps, Platform, WireLimits};
use futures_lite::future::zip;
use std::{
    future::Future,
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

fn host() -> Ctx {
    let ctx = Ctx::host();
    foundation_core::env::install(&ctx, foundation_core::env::system).unwrap();
    ctx
}

async fn bounded<T>(ctx: &Ctx, task: impl Future<Output = T>) -> T {
    with_timeout(task, Duration::from_secs(30), ctx)
        .await
        .expect("complete the loopback exchange")
}

// Run test orchestration on the caller thread so Windows blocking HTTP reads
// inside Valtron workers cannot trap the test driver in a worker queue.
fn drive_bounded<T>(ctx: &Ctx, task: impl Future<Output = T>) -> T {
    block_on_future_scoped(bounded(ctx, task))
}

fn wait_ready(control: &RecoveryControl, ready: impl Fn(RecoveryStatus) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(30);
    while !ready(control.status()) {
        assert!(Instant::now() < deadline, "complete the loopback exchange");
        thread::sleep(Duration::from_millis(10));
    }
}

fn spawn_pending_request(
    ctx: &Ctx,
    client: &Arc<dyn HttpClient>,
    req: PreparedRequest,
) -> JoinHandle<bool> {
    let ctx = ctx.clone();
    let client = Arc::clone(client);
    thread::spawn(move || drive_bounded(&ctx, async move { client.send_async(req).await.is_err() }))
}

fn recovery_http_client() -> Arc<dyn HttpClient> {
    // Windows handoffs read response bodies in blocking mode; keep SO_RCVTIMEO
    // above the test's bounded exchange budget so loaded runners do not trip
    // the 3s default expect-continue timeout with LineReadFailed(TimedOut).
    Arc::new(NativeHttpClient::default().read_timeout(Duration::from_secs(30)))
}

async fn wait(ctx: &Ctx, control: &RecoveryControl, ready: impl Fn(RecoveryStatus) -> bool) {
    bounded(ctx, async {
        while !ready(control.status()) {
            sleep_for(Duration::from_millis(10), ctx).await;
        }
    })
    .await;
}

fn request(stub: &ServerStub, platform: Platform, path: &str) -> PreparedRequest {
    let url = format!("{}{path}", stub.endpoint());
    let mut builder = if path == "/action" {
        PreparedRequestBuilder::new(SimpleMethod::POST, &url)
            .unwrap()
            .body_text("apply")
    } else {
        PreparedRequestBuilder::get(&url).unwrap()
    };
    if platform != Platform::Web {
        builder = builder.header(
            SimpleHeader::custom("x-ewe-hello"),
            URL_SAFE_NO_PAD.encode(client_hello(&ClientCaps::native_current(platform))),
        );
    }
    if path.starts_with("/live") {
        builder = builder.header(SimpleHeader::ACCEPT, "text/event-stream");
    }
    builder.build()
}

async fn response(request: PreparedRequest) -> (usize, Vec<u8>) {
    let reply = recovery_http_client().send_async(request).await.unwrap();
    let status = reply.get_status().into_usize();
    let mut body = reply.take_async_body();
    let mut bytes = Vec::new();
    while let Some(chunk) = body.next().await {
        bytes.extend(chunk.unwrap());
    }
    (status, bytes)
}

fn feed(stub: &ServerStub, platform: Platform, cursor: u64) -> PreparedRequest {
    request(
        stub,
        platform,
        &format!("/live?stream_id=7&resume_from={cursor}"),
    )
}

async fn open(req: PreparedRequest) -> AsyncSendSafeBody {
    let reply = recovery_http_client().send_async(req).await.unwrap();
    assert_eq!(reply.get_status().into_usize(), 200);
    reply.take_async_body()
}

fn publish(stub: &ServerStub, sequence: u64) {
    let mut message = MessageT::default();
    message.operation = Some(Box::new(ops::set_text(1, &format!("message {sequence}"))));
    assert_eq!(stub.publish(vec![message]).unwrap(), sequence);
}

async fn frame(stream: &mut AsyncSendSafeBody, expected: u64) {
    let bytes = next_frame(stream).await;
    let frame = read_frame(&bytes, &WireLimits::default()).unwrap();
    assert_eq!((frame.stream_id(), frame.sequence_id()), (7, expected));
}

#[valtron_test(threads = 16)]
fn disconnect_preserves_peer_and_replays_only_missing_updates() {
    let ctx = host();
    let mut stub = ServerStub::start(ctx.clone(), Some((7, "/live"))).unwrap();
    let web = stub.recovery(RecoveryClient::Web);
    let all = stub.recovery(RecoveryClient::All);
    drive_bounded(&ctx, async {
        let mut first = open(feed(&stub, Platform::Web, 0)).await;
        let mut peer = open(feed(&stub, Platform::Ios, 0)).await;
        assert_eq!(all.status().active_feeds, 2);
        publish(&stub, 1);
        frame(&mut first, 1).await;
        frame(&mut peer, 1).await;
        web.pause_reconnects().unwrap();
        web.disconnect_feeds().unwrap();
        assert_eq!(all.status().active_feeds, 1);
        assert!(first.next().await.is_none_or(|result| result.is_err()));
        let (mut resumed, ()) = zip(open(feed(&stub, Platform::Web, 1)), async {
            wait(&ctx, &web, |s| s.waiting == 1).await;
            assert_eq!(web.status().active_feeds, 0);
            assert_eq!(web.status().resumes, 2);
            publish(&stub, 2);
            frame(&mut peer, 2).await;
            web.resume_reconnects().unwrap();
        })
        .await;
        frame(&mut resumed, 2).await;
        publish(&stub, 3);
        frame(&mut resumed, 3).await;
        frame(&mut peer, 3).await;
        assert_eq!(web.status().waiting, 0);
        assert_eq!(all.status().active_feeds, 2);
        all.disconnect_feeds().unwrap();
        assert_eq!(all.status().active_feeds, 0);
    });
    block_on_future_scoped(stub.shutdown()).unwrap();
}

#[valtron_test(threads = 16)]
fn bounded_replay_and_forced_expiry_preserve_the_next_valid_resume() {
    let ctx = host();
    let mut stub = ServerStub::start_with_backlog(
        ctx.clone(),
        Some((7, "/live")),
        BacklogConfig::default().max_frames(2),
    )
    .unwrap();
    let control = stub.recovery(RecoveryClient::Android);
    drive_bounded(&ctx, async {
        for sequence in 1..=3 {
            publish(&stub, sequence);
        }
        assert_eq!(response(feed(&stub, Platform::Android, 0)).await.0, 410);
        control.pause_reconnects().unwrap();
        let (expired, ()) = zip(response(feed(&stub, Platform::Android, 1)), async {
            wait(&ctx, &control, |s| s.waiting == 1).await;
            control.expire_reconnects().unwrap();
        })
        .await;
        assert_eq!(expired.0, 410);
        assert_eq!(control.status().active_feeds, 0);
        let mut valid = open(feed(&stub, Platform::Android, 1)).await;
        frame(&mut valid, 2).await;
        frame(&mut valid, 3).await;
        assert_eq!(control.status().resumes, 3);
    });
    block_on_future_scoped(stub.shutdown()).unwrap();
}

fn views(stub: &ServerStub, method: SimpleMethod, path: &str) -> Arc<AtomicUsize> {
    let count = Arc::new(AtomicUsize::new(0));
    let calls = count.clone();
    stub.register_view(
        method,
        path,
        move |_, _| {
            let current = calls.fetch_add(1, Ordering::SeqCst) + 1;
            async move {
                Ok::<_, String>(SimpleResponse::new(
                    Status::OK,
                    SimpleHeaders::new(),
                    Arc::from(current.to_string().into_bytes()),
                ))
            }
        },
        false,
    )
    .unwrap();
    count
}

#[valtron_test(threads = 16)]
fn views_keep_their_captured_bytes_and_actions_wait_before_side_effects() {
    let ctx = host();
    let mut stub = ServerStub::start(ctx.clone(), None).unwrap();
    let loads = views(&stub, SimpleMethod::GET, "/");
    let actions = views(&stub, SimpleMethod::POST, "/action");
    let android = stub.recovery(RecoveryClient::Android);
    let all = stub.recovery(RecoveryClient::All);
    drive_bounded(&ctx, async {
        android.hold_snapshots().unwrap();
        let (snapshot, ()) = zip(response(request(&stub, Platform::Android, "/")), async {
            wait(&ctx, &android, |s| s.held_snapshots == 1).await;
            assert_eq!(loads.load(Ordering::SeqCst), 1);
            assert_eq!(
                response(request(&stub, Platform::Desktop, "/")).await,
                (200, b"2".to_vec())
            );
            assert_eq!(stub.recovery(RecoveryClient::Other).status().loads, 1);
            android.release_snapshots().unwrap();
        })
        .await;
        assert_eq!(snapshot, (200, b"1".to_vec()));
        assert_eq!(all.status().loads, 2);
        android.hold_actions().unwrap();
        let (failed, ()) = zip(
            response(request(&stub, Platform::Android, "/action")),
            async {
                wait(&ctx, &android, |s| s.held_actions == 1).await;
                assert_eq!(actions.load(Ordering::SeqCst), 0);
                assert_eq!(
                    response(request(&stub, Platform::Ios, "/action")).await,
                    (200, b"1".to_vec())
                );
                android.fail_actions().unwrap();
            },
        )
        .await;
        assert_eq!(failed.0, 503);
        assert_eq!(actions.load(Ordering::SeqCst), 1);
        all.hold_actions().unwrap();
        let (success, ()) = zip(response(request(&stub, Platform::Web, "/action")), async {
            wait(&ctx, &all, |s| s.held_actions == 1).await;
            assert_eq!(actions.load(Ordering::SeqCst), 1);
            all.release_actions().unwrap();
        })
        .await;
        assert_eq!(success, (200, b"2".to_vec()));
        assert_eq!(actions.load(Ordering::SeqCst), 2);
        assert_eq!(all.status().held_actions, 0);
        assert_eq!(all.status().held_snapshots, 0);
        assert_eq!(all.status().loads, 2);
    });
    block_on_future_scoped(stub.shutdown()).unwrap();
    assert!(matches!(all.hold_actions(), Err(StubError::Closed)));
}

#[valtron_test(threads = 16)]
fn shutdown_and_drop_cancel_pending_work_without_dispatching_actions() {
    let ctx = host();
    for explicit in [true, false] {
        let mut stub = ServerStub::start(ctx.clone(), Some((7, "/live"))).unwrap();
        let actions = views(&stub, SimpleMethod::POST, "/action");
        views(&stub, SimpleMethod::GET, "/");
        let all = stub.recovery(RecoveryClient::All);
        all.hold_actions().unwrap();
        all.hold_snapshots().unwrap();
        all.pause_reconnects().unwrap();
        let client = recovery_http_client();
        // Stagger held requests so server handlers park before later blocking client tasks start.
        let feed = spawn_pending_request(&ctx, &client, feed(&stub, Platform::Web, 0));
        wait_ready(&all, |s| s.waiting == 1);
        let view = spawn_pending_request(&ctx, &client, request(&stub, Platform::Ios, "/"));
        wait_ready(&all, |s| s.held_snapshots == 1);
        let action =
            spawn_pending_request(&ctx, &client, request(&stub, Platform::Android, "/action"));
        wait_ready(&all, |s| s.held_actions == 1);
        if explicit {
            drive_bounded(&ctx, async {
                stub.shutdown().await.unwrap();
            });
        } else {
            drop(stub);
        }
        assert!(feed.join().unwrap() && view.join().unwrap() && action.join().unwrap());
        assert_eq!(actions.load(Ordering::SeqCst), 0);
        assert!(matches!(all.resume_reconnects(), Err(StubError::Closed)));
        let status = all.status();
        assert_eq!(
            (status.waiting, status.held_snapshots, status.held_actions),
            (0, 0, 0)
        );
    }
}

fn resume(stub: &ServerStub, session: u64, after: u64) -> PreparedRequest {
    use foundation_ui_wire::subscription::resume_subscription;
    let bytes = resume_subscription(
        session.try_into().unwrap(),
        42_u64.try_into().unwrap(),
        7_u64.try_into().unwrap(),
        after,
    )
    .unwrap();
    PreparedRequestBuilder::new(SimpleMethod::POST, &format!("{}/live", stub.endpoint()))
        .unwrap()
        .header(SimpleHeader::CONTENT_TYPE, "application/primal-frame")
        .body_bytes(bytes)
        .build()
}

async fn next_frame(body: &mut AsyncSendSafeBody) -> Vec<u8> {
    let data = body.next().await.expect("receive a frame").unwrap();
    STANDARD
        .decode(std::str::from_utf8(&data).unwrap().trim())
        .unwrap()
}

#[valtron_test(threads = 16)]
fn managed_resume_sends_replay_to_the_original_session_after_expiry() {
    let ctx = host();
    let mut stub =
        ServerStub::start_with_delivery(ctx.clone(), (7, "/live"), BacklogConfig::default())
            .unwrap();
    let web = stub.recovery(RecoveryClient::Web);
    drive_bounded(&ctx, async {
        publish(&stub, 1);
        let hello = URL_SAFE_NO_PAD.encode(client_hello(&ClientCaps::web_current()));
        let req = PreparedRequestBuilder::get(&format!("{}/live", stub.endpoint()))
            .unwrap()
            .header(SimpleHeader::ACCEPT, "text/event-stream")
            .header(SimpleHeader::custom("x-ewe-hello"), hello)
            .build();
        let mut body = open(req).await;
        let greeting = next_frame(&mut body).await;
        let session = read_frame(&greeting, &WireLimits::default())
            .unwrap()
            .stream_id();
        assert_ne!(session, 0);
        assert_eq!(web.status().active_feeds, 1);
        web.pause_reconnects().unwrap();
        let (expired, ()) = zip(response(resume(&stub, session, 0)), async {
            wait(&ctx, &web, |s| s.waiting == 1).await;
            web.expire_reconnects().unwrap();
        })
        .await;
        assert_eq!(expired.0, 410);
        assert_eq!(response(resume(&stub, session, 0)).await.0, 204);
        assert_eq!(web.status().resumes, 2);
        let replay = next_frame(&mut body).await;
        let update = read_frame(&replay, &WireLimits::default()).unwrap();
        assert_eq!((update.stream_id(), update.sequence_id()), (7, 1));
        assert_eq!(
            update.kind_as_frame_message().unwrap().subscription_id(),
            42
        );
        publish(&stub, 2);
        frame(&mut body, 2).await;
        web.disconnect_feeds().unwrap();
        assert!(body.next().await.is_none_or(|result| result.is_err()));
    });
    block_on_future_scoped(stub.shutdown()).unwrap();
}

#[valtron_test(threads = 16)]
fn a_held_fourth_revision_replays_the_fifth_while_another_platform_stays_live() {
    let ctx = host();
    let mut stub = ServerStub::start_with_backlog(
        ctx.clone(),
        Some((7, "/live")),
        BacklogConfig::default().max_frames(2),
    )
    .unwrap();
    let revision = Arc::new(AtomicUsize::new(0));
    let state = revision.clone();
    stub.register_view(
        SimpleMethod::GET,
        "/",
        move |_, _| {
            let captured = state.load(Ordering::SeqCst).to_string().into_bytes();
            async move {
                Ok::<_, String>(SimpleResponse::new(
                    Status::OK,
                    SimpleHeaders::new(),
                    Arc::from(captured),
                ))
            }
        },
        false,
    )
    .unwrap();
    let android = stub.recovery(RecoveryClient::Android);
    drive_bounded(&ctx, async {
        let mut peer = open(feed(&stub, Platform::Ios, 0)).await;
        let mut client = open(feed(&stub, Platform::Android, 0)).await;
        for sequence in 1..=4 {
            revision.fetch_add(1, Ordering::SeqCst);
            publish(&stub, sequence);
            frame(&mut peer, sequence).await;
            if sequence == 1 {
                frame(&mut client, 1).await;
                android.disconnect_feeds().unwrap();
            }
        }
        assert_eq!(response(feed(&stub, Platform::Android, 1)).await.0, 410);
        android.hold_snapshots().unwrap();
        let (snapshot, ()) = zip(response(request(&stub, Platform::Android, "/")), async {
            wait(&ctx, &android, |s| s.held_snapshots == 1).await;
            revision.fetch_add(1, Ordering::SeqCst);
            publish(&stub, 5);
            frame(&mut peer, 5).await;
            assert_eq!(
                response(request(&stub, Platform::Ios, "/")).await,
                (200, b"5".to_vec())
            );
            android.release_snapshots().unwrap();
        })
        .await;
        assert_eq!(snapshot, (200, b"4".to_vec()));
        let cursor = std::str::from_utf8(&snapshot.1).unwrap().parse().unwrap();
        let mut recovered = open(feed(&stub, Platform::Android, cursor)).await;
        frame(&mut recovered, 5).await;
        publish(&stub, 6);
        frame(&mut recovered, 6).await;
        frame(&mut peer, 6).await;
    });
    block_on_future_scoped(stub.shutdown()).unwrap();
}

#[valtron_test(threads = 16)]
fn controls_do_not_pause_the_same_platform_on_another_stub() {
    let ctx = host();
    let mut first = ServerStub::start(ctx.clone(), Some((7, "/live"))).unwrap();
    let mut second = ServerStub::start(ctx.clone(), Some((7, "/live"))).unwrap();
    let paused = first.recovery(RecoveryClient::Web);
    let normal = second.recovery(RecoveryClient::Web);
    paused.pause_reconnects().unwrap();
    drive_bounded(&ctx, async {
        let (mut recovered, mut peer) = zip(open(feed(&first, Platform::Web, 0)), async {
            wait(&ctx, &paused, |s| s.waiting == 1).await;
            let mut peer = open(feed(&second, Platform::Web, 0)).await;
            assert_eq!(normal.status().active_feeds, 1);
            assert_eq!(normal.status().waiting, 0);
            publish(&second, 1);
            frame(&mut peer, 1).await;
            assert!(first.publications().is_empty());
            paused.resume_reconnects().unwrap();
            peer
        })
        .await;
        publish(&first, 1);
        frame(&mut recovered, 1).await;
        paused.disconnect_feeds().unwrap();
        publish(&second, 2);
        frame(&mut peer, 2).await;
    });
    block_on_future_scoped(first.shutdown()).unwrap();
    block_on_future_scoped(second.shutdown()).unwrap();
}
