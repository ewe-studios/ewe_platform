//! Verify initial and replayed requests against local server-sent event (SSE) servers.

use std::sync::mpsc;
use std::time::Duration;

use foundation_context::Ctx;
use foundation_core::valtron::{
    block_on_future, execute, Stream, StreamExt as _, StreamIteratorExt as _,
};
use foundation_netio::event_source::native::ReconnectingEventSourceTask;
use foundation_netio::event_source::Event;
use foundation_netio::shared::client::StaticSocketAddr;
use foundation_netio::shared::http::{SendSafeBody, SimpleHeader, SimpleMethod};
use foundation_testing::http::{
    HttpRequest, HttpResponse, SseConnectionResult, SseTestServer, TestHttpServer,
};
use serial_test::serial;

const BODY: &str = r#"{"model":"qwen2.5"}"#;
const AUTH: &str = "Bearer test-key-123";
const TIME_LIMIT: Duration = Duration::from_secs(10);

#[derive(Debug, PartialEq, Eq)]
struct CapturedRequest {
    method: SimpleMethod,
    body: Vec<u8>,
    auth: String,
    host: String,
    accept: String,
}

impl CapturedRequest {
    fn read(request: &HttpRequest) -> Self {
        let header = |name| {
            request
                .headers
                .get(&name)
                .map_or_else(String::new, |values| values.join(", "))
        };
        let body = match &request.body {
            SendSafeBody::Bytes(bytes) => bytes.clone(),
            _ => Vec::new(),
        };
        Self {
            method: request.method.clone(),
            body,
            auth: header(SimpleHeader::AUTHORIZATION),
            host: header(SimpleHeader::HOST),
            accept: header(SimpleHeader::ACCEPT),
        }
    }

    fn check(&self) {
        assert_eq!(self.method, SimpleMethod::POST);
        assert_eq!(self.body, BODY.as_bytes());
        assert_eq!(self.auth, AUTH);
        assert_eq!(self.host, "model.example");
        assert_eq!(self.accept, "text/event-stream");
    }
}

fn task(url: &str, retries: u32) -> ReconnectingEventSourceTask<StaticSocketAddr> {
    let addr = url.strip_prefix("http://").unwrap().parse().unwrap();
    ReconnectingEventSourceTask::connect(StaticSocketAddr::new(addr), url)
        .unwrap()
        .with_body(SendSafeBody::Text(BODY.into()))
        .with_header(SimpleHeader::AUTHORIZATION, AUTH)
        .with_header(SimpleHeader::HOST, "model.example")
        .with_max_retries(retries)
}

fn events(
    task: ReconnectingEventSourceTask<StaticSocketAddr>,
    seen: impl Fn(&Event) + Send + 'static,
) -> Vec<Event> {
    let ctx = Ctx::host();
    let deadline = ctx.clock().now() + TIME_LIMIT;
    let timer = ctx.timer();
    let mut stream = execute(task, None).unwrap().into_future_stream();
    let collect = async move {
        let mut events = Vec::new();
        while let Some(item) = stream.next().await {
            if let Stream::Next(parsed) = item {
                seen(&parsed.event);
                events.push(parsed.event);
            }
        }
        Some(events)
    };
    let timeout = async move {
        timer.sleep_until(ctx, deadline).await;
        None
    };
    block_on_future(futures_lite::future::race(collect, timeout))
        .expect("the SSE fixture completes within its deadline")
}

#[test]
#[serial(valtron_pool)]
fn test_reconnecting_task_initial_connection_sends_post_with_body() {
    let _pool = foundation_core::valtron::initialize_pool(42, None);
    let (capture, requests) = mpsc::channel();
    let server = TestHttpServer::with_response(move |request: &HttpRequest| {
        capture.send(CapturedRequest::read(request)).unwrap();
        HttpResponse {
            status: 200,
            status_text: "OK".into(),
            headers: vec![
                ("Content-Type".into(), "text/event-stream".into()),
                ("Connection".into(), "close".into()),
            ],
            body: b"data: initial\n\n".to_vec(),
        }
    });

    let received = events(task(server.base_url(), 0), |_| {});
    assert!(matches!(received.as_slice(), [Event::Message { data, .. }] if data == "initial"));
    requests
        .try_recv()
        .expect("the server accepted the initial request")
        .check();
    assert!(requests.try_recv().is_err());
}

#[test]
#[serial(valtron_pool)]
fn test_reconnecting_task_replays_headers_and_body_on_reconnect() {
    let _pool = foundation_core::valtron::initialize_pool(42, None);
    let (capture, requests) = mpsc::channel();
    let (observed, first_event) = mpsc::sync_channel(1);
    let server = SseTestServer::with_handler(move |request, writer, connection| {
        capture.send(CapturedRequest::read(request)).unwrap();
        if connection == 0 {
            writer.event("initial").unwrap();
            // A reset can discard data still in the socket send buffer.
            first_event
                .recv_timeout(TIME_LIMIT)
                .expect("the client consumes the first event");
            SseConnectionResult::abrupt_drop()
        } else {
            writer.event("replay").unwrap();
            SseConnectionResult::clean_close()
        }
    });

    let received = events(task(server.base_url(), 3), move |event| {
        if matches!(event, Event::Message { data, .. } if data == "initial") {
            observed
                .try_send(())
                .expect("the client consumes the first event once");
        }
    });
    assert!(
        matches!(
            received.as_slice(),
            [Event::Message { data: first, .. }, Event::Reconnect, Event::Message { data: second, .. }]
                if first == "initial" && second == "replay"
        ),
        "{received:?}"
    );
    let requests = requests.try_iter().collect::<Vec<_>>();
    assert_eq!(requests.len(), 2);
    for request in requests {
        request.check();
    }
}
