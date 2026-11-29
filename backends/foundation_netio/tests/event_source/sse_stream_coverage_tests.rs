//! End-to-end coverage of the native server-sent event (SSE) reader and body
//! stream against a local fake HTTP server.
//!
//! WHY: the SSE client is a separate HTTP consumer from the request path. It
//! must deliver events in order, end on a clean close, surface a status other
//! than `200 OK` as a typed failure, honour `FrameLimits::max_sse_event` and
//! `ClientConfig::max_body_size`, and stop reading when the consumer goes away.
//! A regression in any of these either hangs the agent loop or hides a server
//! error behind a silent end of stream.
//!
//! WHAT: one test per server behaviour: one chunk, several chunks, a slow
//! chunk, a `429`, a clean connection close, a cancelled consumer, an
//! oversized event and an oversized body.
//!
//! HOW: `SseTestServer` writes the bytes, the real `HttpClientBuilder` client
//! reads them from loopback, and the assertions check the public `send_sse` /
//! `send_sse_async` surface and the typed `EventSourceFailure`.

use std::net::SocketAddr;
use std::time::{Duration, Instant};

use foundation_context::Ctx;
use foundation_core::valtron::{valtron_test, Stream, TaskIterator, TaskStatus};
use foundation_netio::event_source::{
    Event, EventSourceCloseReason, EventSourceFailure, EventSourceProgress, EventSourceTask,
    ParseResult,
};
use foundation_netio::shared::client::http_client::SseProgress;
use foundation_netio::shared::client::request::PreparedRequest;
use foundation_netio::shared::client::request_builder::PreparedRequestBuilder;
use foundation_netio::shared::client::StaticSocketAddr;
use foundation_netio::shared::http::framing::FrameLimits;
use foundation_netio::shared::http::{SimpleHeader, SimpleMethod};
use foundation_netio::{DynNetClient, HttpClientBuilder};
use foundation_testing::http::{
    HttpRequest, HttpResponse, SseConnectionResult, SseStreamWriter, SseTestServer, TestHttpServer,
};
use futures_lite::StreamExt;

fn addr_of(base_url: &str) -> SocketAddr {
    base_url
        .strip_prefix("http://")
        .expect("http url")
        .parse()
        .expect("socket address")
}

fn sse_request(base_url: &str) -> PreparedRequest {
    PreparedRequestBuilder::new(SimpleMethod::GET, base_url)
        .expect("url")
        .header(SimpleHeader::ACCEPT, "text/event-stream".to_string())
        .build()
}

/// The data of a message event; comments and restart markers are skipped.
fn event_data(parse_result: &ParseResult) -> Option<String> {
    match &parse_result.event {
        Event::Message { data, .. } => Some(data.clone()),
        Event::Reconnect | Event::Comment(_) => None,
    }
}

/// Drain an async SSE stream into its event data and its in-band failure.
async fn collect_events(client: &DynNetClient, base_url: &str) -> (Vec<String>, Option<String>) {
    let mut stream = client
        .send_sse_async(sse_request(base_url))
        .await
        .expect("send_sse_async");
    let mut events = Vec::new();
    let mut failure = None;
    while let Some(item) = stream.next().await {
        match item {
            Stream::Next(parse_result) => {
                if let Some(data) = event_data(&parse_result) {
                    events.push(data);
                }
            }
            Stream::Pending(SseProgress::Failed(message)) => failure = Some(message),
            _ => {}
        }
    }
    (events, failure)
}

/// Drive the public `EventSourceTask` to its end and return the typed failure
/// and the close reason.
fn drive_task_to_end(
    mut task: EventSourceTask<StaticSocketAddr>,
) -> (Option<EventSourceFailure>, Option<EventSourceCloseReason>) {
    let mut failure = None;
    loop {
        match task.next_status(Ctx::host()) {
            Some(TaskStatus::Pending(EventSourceProgress::Failed(value))) => {
                // Stop before the next poll takes the `Closed` state out of the
                // task: `close_reason` reads that state.
                failure = Some(value);
                break;
            }
            Some(_) => {}
            None => break,
        }
    }
    (failure, task.close_reason())
}

/// A server that writes every event in one chunk.
#[valtron_test]
async fn one_chunk_delivers_events_in_order_and_the_final_event() {
    let server = SseTestServer::with_handler(
        |_req: &HttpRequest, writer: &mut SseStreamWriter, _conn: usize| {
            writer
                .raw("data: one\n\ndata: two\n\ndata: three\n\n")
                .expect("write one chunk");
            SseConnectionResult::clean_close()
        },
    );
    let client = HttpClientBuilder::new()
        .resolve_to(addr_of(server.base_url()))
        .build();

    let (events, failure) = collect_events(&client, server.base_url()).await;

    assert_eq!(
        events,
        vec!["one", "two", "three"],
        "each event once, in order"
    );
    assert_eq!(
        events.last().map(String::as_str),
        Some("three"),
        "the final event"
    );
    assert!(
        failure.is_none(),
        "no failure on a clean stream: {failure:?}"
    );
}

/// A server that writes each event as its own chunk.
#[valtron_test]
async fn several_chunks_deliver_events_in_order() {
    let server = SseTestServer::with_handler(
        |_req: &HttpRequest, writer: &mut SseStreamWriter, _conn: usize| {
            for word in ["one", "two", "three"] {
                writer.event(word).expect("write one chunk");
                std::thread::sleep(Duration::from_millis(40));
            }
            SseConnectionResult::clean_close()
        },
    );
    let client = HttpClientBuilder::new()
        .resolve_to(addr_of(server.base_url()))
        .build();

    let (events, failure) = collect_events(&client, server.base_url()).await;

    assert_eq!(
        events,
        vec!["one", "two", "three"],
        "each event once, in order"
    );
    assert_eq!(
        events.last().map(String::as_str),
        Some("three"),
        "the final event"
    );
    assert!(
        failure.is_none(),
        "no failure on a clean stream: {failure:?}"
    );
}

/// A slow chunk reaches the consumer after its pause, not at the idle timeout.
#[valtron_test(timeout = 15_000)]
async fn a_slow_chunk_arrives_after_its_pause() {
    let server = SseTestServer::with_handler(
        |_req: &HttpRequest, writer: &mut SseStreamWriter, _conn: usize| {
            writer.event("first").expect("write the first event");
            std::thread::sleep(Duration::from_millis(300));
            writer.event("second").expect("write the slow event");
            SseConnectionResult::clean_close()
        },
    );
    let client = HttpClientBuilder::new()
        .resolve_to(addr_of(server.base_url()))
        .build();

    let started = Instant::now();
    let (events, failure) = collect_events(&client, server.base_url()).await;
    let elapsed = started.elapsed();

    assert_eq!(
        events,
        vec!["first", "second"],
        "both events arrived in order"
    );
    assert!(
        failure.is_none(),
        "no failure on a clean stream: {failure:?}"
    );
    assert!(
        elapsed >= Duration::from_millis(250),
        "the consumer must wait for the slow event, took {elapsed:?}"
    );
}

/// A `429` answers one typed failure, not a silent end of stream.
#[valtron_test(timeout = 15_000)]
async fn status_429_is_a_typed_failure() {
    let server = TestHttpServer::with_response(|_req| HttpResponse {
        status: 429,
        status_text: "Too Many Requests".to_string(),
        headers: vec![
            ("Content-Type".to_string(), "text/event-stream".to_string()),
            ("Content-Length".to_string(), "12".to_string()),
        ],
        body: b"rate limited".to_vec(),
    });
    let url = server.url("/chat/completions");
    let addr = addr_of(server.base_url());
    let client = HttpClientBuilder::new().resolve_to(addr).build();

    let (events, failure) = collect_events(&client, &url).await;
    assert!(events.is_empty(), "a 429 delivers no event: {events:?}");
    let message = failure.expect("a 429 must surface a failure");
    assert!(
        message.contains("429"),
        "the failure names the status: {message}"
    );

    // The typed task surface carries the status code and the close reason.
    let task = EventSourceTask::connect(StaticSocketAddr::new(addr), &url).expect("task");
    let (typed, reason) = drive_task_to_end(task);
    assert_eq!(typed, Some(EventSourceFailure::HttpStatus(429)));
    assert_eq!(reason, Some(EventSourceCloseReason::HttpStatus(429)));
}

/// A clean connection close ends the stream after its last event.
#[valtron_test(timeout = 15_000)]
async fn a_clean_connection_close_ends_the_stream() {
    let server = SseTestServer::with_handler(
        |_req: &HttpRequest, writer: &mut SseStreamWriter, _conn: usize| {
            writer.event("last").expect("write the event");
            SseConnectionResult::clean_close()
        },
    );
    let url = server.url("/events");
    let addr = addr_of(server.base_url());
    let client = HttpClientBuilder::new().resolve_to(addr).build();

    let (events, failure) = collect_events(&client, &url).await;
    assert_eq!(
        events,
        vec!["last"],
        "the final event arrives before the close"
    );
    assert!(
        failure.is_none(),
        "a clean close is not a failure: {failure:?}"
    );

    let task = EventSourceTask::connect(StaticSocketAddr::new(addr), &url).expect("task");
    let (typed, reason) = drive_task_to_end(task);
    assert!(typed.is_none(), "a clean close has no failure: {typed:?}");
    assert_eq!(reason, Some(EventSourceCloseReason::Eof));
}

/// Dropping the consumer while the server is still writing is clean: the
/// handle goes away at once and the test does not hang.
///
/// NOTE: the server keeps its connection until it writes the next event. A
/// native SSE consumer drop does not yet shut the socket down, unlike the wasm
/// reader's `Drop` (issue #1345). This test covers the client-side contract;
/// the server-side close is tracked there.
#[valtron_test(timeout = 20_000)]
fn dropping_the_consumer_is_clean() {
    let (release, wait_for_release) = std::sync::mpsc::channel::<()>();
    let server = SseTestServer::with_handler(move |_req, writer, _conn| {
        writer.event("first").expect("write the first event");
        // Keep the stream open until the test has dropped its handle.
        let _ = wait_for_release.recv_timeout(Duration::from_secs(5));
        SseConnectionResult::clean_close()
    });
    let client = HttpClientBuilder::new()
        .resolve_to(addr_of(server.base_url()))
        .build();

    let mut stream = client
        .send_sse(sse_request(server.base_url()))
        .expect("send_sse");
    // The first polls report connection progress. Read up to the first event
    // without a busy loop, then leave the transfer.
    let mut first_event = None;
    for _ in 0..2000 {
        match stream.next() {
            Some(Stream::Next(result)) => {
                first_event = event_data(&result);
                break;
            }
            Some(_) => {}
            None => break,
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(
        first_event.as_deref(),
        Some("first"),
        "the consumer reads one event before it leaves"
    );

    let started = Instant::now();
    drop(stream);
    assert!(
        started.elapsed() < Duration::from_secs(1),
        "dropping the SSE consumer must not block, took {:?}",
        started.elapsed()
    );

    // Let the server finish so its thread joins.
    let _ = release.send(());
}

/// Dropping the consumer closes the server's connection (issue #1345).
///
/// The old consumer dropped only the handle: the spawned task kept the socket
/// open and kept reading, so the server could write forever. The task now
/// records its connection with a cancellation guard; the guard shuts the
/// socket down on drop and the next server write fails.
#[valtron_test(timeout = 20_000)]
fn dropping_the_consumer_closes_the_server_connection() {
    let (release, wait_for_release) = std::sync::mpsc::channel::<()>();
    let (closed_sender, closed_receiver) = std::sync::mpsc::channel::<bool>();
    let server = SseTestServer::with_handler(move |_req, writer, _conn| {
        writer.event("first").expect("write the first event");
        let _ = wait_for_release.recv_timeout(Duration::from_secs(5));
        // The client must shut the socket down. Keep writing until one fails.
        let mut closed = false;
        for _ in 0..400 {
            if writer.event("tick").is_err() {
                closed = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        let _ = closed_sender.send(closed);
        SseConnectionResult::clean_close()
    });
    let client = HttpClientBuilder::new()
        .resolve_to(addr_of(server.base_url()))
        .build();

    let mut stream = client
        .send_sse(sse_request(server.base_url()))
        .expect("send_sse");
    let mut first_event = None;
    for _ in 0..2000 {
        match stream.next() {
            Some(Stream::Next(result)) => {
                first_event = event_data(&result);
                break;
            }
            Some(_) => {}
            None => break,
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(
        first_event.as_deref(),
        Some("first"),
        "the consumer reads one event before it leaves"
    );

    drop(stream);
    release.send(()).expect("release the server");

    assert!(
        closed_receiver
            .recv_timeout(Duration::from_secs(5))
            .unwrap_or(false),
        "the server write must fail after the consumer drops"
    );
}

/// An event bigger than `max_sse_event` fails at the configured cap.
#[valtron_test(timeout = 15_000)]
async fn an_oversized_event_fails_at_the_configured_cap() {
    const LIMIT: usize = 128;
    let server = SseTestServer::with_handler(
        |_req: &HttpRequest, writer: &mut SseStreamWriter, _conn: usize| {
            let data = "x".repeat(4096);
            writer.raw(&format!("data: {data}\n\n")).expect("write");
            SseConnectionResult::clean_close()
        },
    );
    let url = server.url("/events");
    let addr = addr_of(server.base_url());
    let limits = FrameLimits {
        max_sse_event: LIMIT,
        ..FrameLimits::default()
    };
    let client = HttpClientBuilder::new()
        .resolve_to(addr)
        .frame_limits(limits)
        .build();

    let (events, failure) = collect_events(&client, &url).await;
    assert!(
        events.is_empty(),
        "the oversized event is not delivered: {events:?}"
    );
    let message = failure.expect("the cap must surface a failure");
    assert!(
        message.contains(&LIMIT.to_string()),
        "the failure names the cap: {message}"
    );

    let task = EventSourceTask::connect(StaticSocketAddr::new(addr), &url)
        .expect("task")
        .with_frame_limits(limits);
    let (typed, _) = drive_task_to_end(task);
    assert_eq!(
        typed,
        Some(EventSourceFailure::SseEventTooLarge { limit: LIMIT })
    );
}

/// A body bigger than `max_body_size` fails at the configured byte cap.
#[valtron_test(timeout = 15_000)]
async fn an_oversized_body_fails_at_the_configured_cap() {
    const LIMIT: u64 = 64;
    let server = SseTestServer::with_handler(
        |_req: &HttpRequest, writer: &mut SseStreamWriter, _conn: usize| {
            let data = "x".repeat(512);
            writer.raw(&format!("data: {data}\n\n")).expect("write");
            SseConnectionResult::clean_close()
        },
    );
    let url = server.url("/events");
    let addr = addr_of(server.base_url());
    let client = HttpClientBuilder::new()
        .resolve_to(addr)
        .max_body_size(Some(LIMIT))
        .build();

    let (events, failure) = collect_events(&client, &url).await;
    assert!(
        events.is_empty(),
        "the oversized body is not delivered: {events:?}"
    );
    let message = failure.expect("the body cap must surface a failure");
    assert!(
        message.contains("max_body_size"),
        "the failure names the body cap: {message}"
    );

    let task = EventSourceTask::connect(StaticSocketAddr::new(addr), &url)
        .expect("task")
        .with_max_body_size(Some(LIMIT));
    let (typed, _) = drive_task_to_end(task);
    assert_eq!(
        typed,
        Some(EventSourceFailure::BodyTooLarge {
            limit: usize::try_from(LIMIT).expect("the test cap fits a usize")
        })
    );
}
