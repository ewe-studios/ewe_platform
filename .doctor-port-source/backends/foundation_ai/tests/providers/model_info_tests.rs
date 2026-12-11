//! Model metadata lookup tests.
//!
//! WHY: `get_model` starts the optional metadata lookup as its own valtron
//! task. If that task reads the response body synchronously, one poll holds a
//! worker for the whole body transfer: the slow-poll watchdog warns and a
//! timed-out test binary dies with `SIGKILL` (issue #1199).
//!
//! WHAT: serves the response headers at once and the body after a delay, then
//! records the longest single poll of the lookup future. It also asserts that
//! the delayed body still parses, so a collector that gives up early cannot
//! pass by returning nothing.
//!
//! HOW: the lookup runs through `block_on_future`, so its poll runs on a
//! valtron worker, the same place the watchdog measures.

use std::future::Future;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener};
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::{Duration, Instant};

use foundation_ai::backends::model_info;
use foundation_ai::backends::openai_provider::{
    parse_openai_error, OpenAIModelInfo, OpenAIModelResponse,
};
use foundation_core::valtron::{block_on_future, valtron_test};
use foundation_netio::{DynNetClient, HttpClientBuilder, PreparedRequestBuilder};

/// How long the server waits between the response headers and the body.
const BODY_DELAY: Duration = Duration::from_secs(1);

/// The longest single poll a parked lookup may take. It is half the body
/// delay, so a poll that waits for the body cannot pass.
const SLOW_POLL_LIMIT: Duration = Duration::from_millis(500);

const BODY: &[u8] = br#"{"id":"gpt-4","object":"model","created":7,"owned_by":"metadata-test"}"#;

/// Serve one response: headers now, body after [`BODY_DELAY`].
fn serve_headers_then_body() -> (SocketAddr, std::thread::JoinHandle<()>) {
    let listener = TcpListener::bind(("127.0.0.1", 0)).expect("bind a local port");
    let address = listener.local_addr().expect("read the local address");
    let handle = std::thread::spawn(move || {
        let (mut socket, _) = listener.accept().expect("accept the lookup request");
        let mut request = Vec::new();
        let mut chunk = [0_u8; 1024];
        while !request.windows(4).any(|window| window == b"\r\n\r\n") {
            let read = socket.read(&mut chunk).expect("read the request head");
            if read == 0 {
                break;
            }
            request.extend_from_slice(&chunk[..read]);
        }
        write!(
            socket,
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            BODY.len()
        )
        .expect("write the response head");
        socket.flush().expect("flush the response head");
        std::thread::sleep(BODY_DELAY);
        socket.write_all(BODY).expect("write the response body");
        socket.flush().expect("flush the response body");
    });
    (address, handle)
}

/// Record the longest single poll of a future.
struct PollTimer<F> {
    inner: Pin<Box<F>>,
    longest: Duration,
}

impl<F: Future> Future for PollTimer<F> {
    type Output = F::Output;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.get_mut();
        let started = Instant::now();
        let result = this.inner.as_mut().poll(cx);
        this.longest = this.longest.max(started.elapsed());
        result
    }
}

#[valtron_test(timeout = 30000)]
fn model_info_lookup_parks_while_the_body_arrives() {
    let (address, server) = serve_headers_then_body();
    let client: DynNetClient = HttpClientBuilder::new().resolve_to(address).build();
    let request = PreparedRequestBuilder::get("http://lookup.test/models/gpt-4")
        .expect("build the lookup URL")
        .build();
    let lookup = model_info::fetch(
        client,
        request,
        parse_openai_error,
        <OpenAIModelInfo as From<OpenAIModelResponse>>::from,
        8192,
    );

    let (result, longest) = block_on_future(async move {
        let mut timer = PollTimer {
            inner: Box::pin(lookup),
            longest: Duration::ZERO,
        };
        let result = (&mut timer).await;
        (result, timer.longest)
    });
    server.join().expect("join the lookup server");

    let info = result.expect("the lookup must read the delayed body");
    assert_eq!(info.id, "gpt-4");
    assert_eq!(info.owned_by, "metadata-test");
    assert!(
        longest < SLOW_POLL_LIMIT,
        "one lookup poll held a worker for {longest:?}, the body needs {BODY_DELAY:?}; \
         the poll must park instead of blocking"
    );
}
